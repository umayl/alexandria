use crate::hyper::{Folio, HyperGlyph};
use crate::{Scroll, Glyph1D, RULE_SPACE};
use std::collections::HashMap;
use std::thread;

#[derive(Debug, Clone)]
pub struct DiscoveredLaw {
    pub dimension: usize,
    pub book_seed: Vec<u64>,
    pub symbol_map: HashMap<u8, u64>,
    pub train_accuracy: f64,
    pub reversible_verified: bool,
}

fn test_1d_program(
    prog: &[u16],
    train_pairs: &[(Vec<u8>, Vec<u8>)],
    sym_to_vid: &HashMap<u8, u16>,
    vid_to_sym: &HashMap<u16, u8>,
    alphabet_syms: &[u8],
    max_ticks: usize,
) -> bool {
    for (inp, target) in train_pairs {
        let mut scroll = Vec::with_capacity(inp.len() + prog.len());
        scroll.extend_from_slice(prog);
        for &b in inp {
            scroll.push(sym_to_vid[&b]);
        }
        let mut tape = Scroll::from_glyphs(scroll);
        tape.run(max_ticks);

        let pred: Vec<u8> = tape
            .glyphs
            .iter()
            .skip(prog.len())
            .take(target.len())
            .map(|&v| {
                *vid_to_sym
                    .get(&v)
                    .unwrap_or(&alphabet_syms[(Glyph1D::decode(v).v as usize) % alphabet_syms.len()])
            })
            .collect();

        if pred != *target {
            return false;
        }
    }
    true
}

pub fn synthesize_1d_law(
    train_pairs: &[(Vec<u8>, Vec<u8>)],
    max_ticks: usize,
) -> Option<DiscoveredLaw> {
    let mut alphabet_syms: Vec<u8> = train_pairs
        .iter()
        .flat_map(|(inp, out)| inp.iter().chain(out.iter()).copied())
        .collect();
    alphabet_syms.sort_unstable();
    alphabet_syms.dedup();

    let mut sym_to_vid = HashMap::new();
    let mut vid_to_sym = HashMap::new();
    for (idx, &sym) in alphabet_syms.iter().enumerate() {
        let vid = (idx % 5) as u16 + ((idx / 5) as u16) * 125;
        sym_to_vid.insert(sym, vid);
        vid_to_sym.insert(vid, sym);
    }

    let num_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let vids: Vec<u16> = (0..RULE_SPACE as u16).collect();
    let chunk_size = (RULE_SPACE + num_threads - 1) / num_threads;

    let sym_ref = &sym_to_vid;
    let vid_ref = &vid_to_sym;
    let syms_ref = &alphabet_syms;

    let found_1: Option<Vec<u16>> = thread::scope(|s| {
        let mut handles = Vec::new();
        for chunk in vids.chunks(chunk_size) {
            handles.push(s.spawn(move || {
                for &g0 in chunk {
                    if test_1d_program(&[g0], train_pairs, sym_ref, vid_ref, syms_ref, max_ticks) {
                        return Some(vec![g0]);
                    }
                }
                None
            }));
        }
        handles.into_iter().find_map(|h| h.join().unwrap())
    });

    let found_prog = found_1.or_else(|| {
        let active: Vec<u16> = (0..RULE_SPACE as u16).filter(|&v| v % 125 != 0 || v < 25).collect();
        let a_chunk = (active.len() + num_threads - 1) / num_threads;
        let act_ref = &active;
        thread::scope(|s| {
            let mut handles = Vec::new();
            for chunk in act_ref.chunks(a_chunk.max(1)) {
                handles.push(s.spawn(move || {
                    for &g0 in chunk {
                        for &g1 in act_ref {
                            if test_1d_program(&[g0, g1], train_pairs, sym_ref, vid_ref, syms_ref, max_ticks) {
                                return Some(vec![g0, g1]);
                            }
                        }
                    }
                    None
                }));
            }
            handles.into_iter().find_map(|h| h.join().unwrap())
        })
    });
    if let Some(prog) = found_prog {
        let reversible_verified = train_pairs.iter().all(|(input, _)| {
            let mut seed = prog.clone();
            seed.extend(input.iter().map(|b| sym_to_vid[b]));
            let initial = Scroll::from_glyphs(seed);
            let mut tape = initial.clone();
            tape.run(max_ticks);
            tape.reverse_all();
            tape == initial
        });

        let book_seed: Vec<u64> = prog.iter().map(|&v| v as u64).collect();
        let symbol_map = sym_to_vid.into_iter().map(|(k, v)| (k, v as u64)).collect();
        return Some(DiscoveredLaw {
            dimension: 1,
            book_seed,
            symbol_map,
            train_accuracy: 1.0,
            reversible_verified,
        });
    }
    None
}

pub fn synthesize_2d_law(
    train_grids: &[(Vec<Vec<u8>>, Vec<Vec<u8>>)],
    max_ticks: usize,
) -> Option<DiscoveredLaw> {
    let alpha_2d = HyperGlyph::<2>::alphabet_size();
    let num_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let chunk_size = (alpha_2d as usize + num_threads - 1) / num_threads;

    let found = thread::scope(|s| {
        let mut handles = Vec::new();
        for tid in 0..num_threads {
            let start = (tid * chunk_size) as u64;
            let end = ((tid + 1) * chunk_size).min(alpha_2d as usize) as u64;
            handles.push(s.spawn(move || {
                for rule_id in start..end {
                    let mut all_exact = true;
                    for (inp, target) in train_grids {
                        let h = inp.len();
                        let w = inp[0].len();
                        let mut cells = Vec::with_capacity(h * w);
                        for row in inp {
                            for &c in row {
                                cells.push((rule_id - (rule_id % 5) + (c as u64 % 5)) % alpha_2d);
                            }
                        }
                        let mut folio = Folio::new([h, w], cells);
                        folio.run(max_ticks);

                        if folio.shape != [target.len(), target[0].len()] {
                            all_exact = false;
                            break;
                        }
                        let mut exact = true;
                        for y in 0..target.len() {
                            for x in 0..target[0].len() {
                                let out_v = HyperGlyph::<2>::decode(folio.get(&[y, x])).v;
                                if out_v != target[y][x] {
                                    exact = false;
                                    break;
                                }
                            }
                            if !exact {
                                break;
                            }
                        }
                        if !exact {
                            all_exact = false;
                            break;
                        }
                    }
                    if all_exact {
                        return Some(rule_id);
                    }
                }
                None
            }));
        }
        handles.into_iter().find_map(|h| h.join().unwrap())
    });

    if let Some(rule_id) = found {
        let (inp0, _) = &train_grids[0];
        let h = inp0.len();
        let w = inp0[0].len();
        let cells: Vec<u64> = inp0
            .iter()
            .flatten()
            .map(|&c| (rule_id - (rule_id % 5) + (c as u64 % 5)) % alpha_2d)
            .collect();
        let mut folio = Folio::new([h, w], cells.clone());
        folio.run(max_ticks);
        folio.reverse_all();

        let mut restored_ok = folio.shape == [h, w];
        if restored_ok {
            for y in 0..h {
                for x in 0..w {
                    if folio.get(&[y, x]) != cells[y * w + x] {
                        restored_ok = false;
                        break;
                    }
                }
            }
        }

        let mut symbol_map = HashMap::new();
        for c in 0..5u8 {
            symbol_map.insert(c, (rule_id - (rule_id % 5) + c as u64) % alpha_2d);
        }

        return Some(DiscoveredLaw {
            dimension: 2,
            book_seed: vec![rule_id],
            symbol_map,
            train_accuracy: 1.0,
            reversible_verified: restored_ok,
        });
    }
    None
}
