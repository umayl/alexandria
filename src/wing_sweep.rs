use alexandria::hyper::{fast_gate_pass, Book, HyperGlyph, GATE_MASK_LUT};
use alexandria::query::FlatBookEntry;
use std::collections::HashSet;
use std::thread;

#[derive(Debug, Clone)]
pub struct HyperBookRecord {
    pub dimension: usize,
    pub seed_n: usize,
    pub seed_cells: Vec<u64>,
    pub final_shape: Vec<usize>,
    pub final_cells: usize,
    pub halted: bool,
    pub ticks: usize,
    pub k_star: usize,
    pub l_star: usize,
    pub dim_d: f64,
    pub kappa_f: f64,
    pub dirs: usize,
    pub nested_dirs: usize,
    pub bit_len: u16,
    pub behavior_words: Vec<u64>,
}

impl HyperBookRecord {
    pub fn pareto_score(&self) -> f64 {
        self.dim_d * 2.0
            + (self.nested_dirs as f64).ln_1p() * 1.2
            + (self.k_star as f64).ln_1p() * 0.8
            + self.kappa_f.abs() * 0.6
    }
}

struct Rng64(u64);
impl Rng64 {
    #[inline(always)]
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

#[inline(always)]
pub fn canonicalize_glyph<const D: usize>(gid: u64) -> u64 {
    let mut hg = HyperGlyph::<D>::decode(gid);
    let mut globally_inert = true;
    let v_idx = hg.v as usize;

    for d in 0..D {
        let mask = GATE_MASK_LUT[hg.gates[d] as usize][v_idx];
        if mask != 0b11111 {
            globally_inert = false;
        }
        for cand_g in 0..hg.gates[d] {
            if GATE_MASK_LUT[cand_g as usize][v_idx] == mask {
                hg.gates[d] = cand_g;
                break;
            }
        }
    }

    if globally_inert {
        return hg.v as u64;
    }
    if hg.a != 4 {
        hg.omega = 0;
    }

    let mut id = hg.omega as u64;
    for d in (0..D).rev() {
        id = id * 5 + hg.offsets[d] as u64;
    }
    id = id * 5 + hg.a as u64;
    for d in (0..D).rev() {
        id = id * 5 + hg.gates[d] as u64;
    }
    id * 5 + hg.v as u64
}

#[inline(always)]
fn has_active_transition<const D: usize>(n: usize, cells: &[u64]) -> bool {
    let total = cells.len();
    for idx in 0..total {
        let hg = HyperGlyph::<D>::decode(cells[idx]);
        let mut rem = idx;
        let mut stride = 1usize;
        for d in (0..D).rev() {
            let c = rem % n;
            rem /= n;
            let nb_idx = if c > 0 { idx - stride } else { idx };
            let nb_v = HyperGlyph::<D>::decode(cells[nb_idx]).v;
            if !fast_gate_pass(hg.gates[d], hg.v, nb_v) {
                return true;
            }
            stride *= n;
        }
    }
    false
}

#[inline]
fn extract_behavior_var<const D: usize>(book: &Book<D>, max_bits: usize) -> (u16, Vec<u64>) {
    let total_spans: usize = book.axis_spans.iter().map(|s| s.len()).sum();
    let cap = max_bits.min(total_spans);
    let mut bits = Vec::with_capacity(cap);
    for d in 0..D {
        for span in &book.axis_spans[d] {
            bits.push((span.fill_id % 5) as u8 & 1);
            if bits.len() >= cap {
                return FlatBookEntry::pack_bits_var(&bits);
            }
        }
    }
    FlatBookEntry::pack_bits_var(&bits)
}
pub fn sweep_wing<const D: usize>(max_n_cap: usize, rollout_ticks: usize, horizon_bits: usize) -> (usize, Vec<HyperBookRecord>) {
    let alpha = HyperGlyph::<D>::alphabet_size();
    let num_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);

    let mut canonical_set = HashSet::new();
    for gid in 0..alpha {
        canonical_set.insert(canonicalize_glyph::<D>(gid));
    }
    let mut canonical_atoms: Vec<u64> = canonical_set.into_iter().collect();
    canonical_atoms.sort_unstable();

    println!(
        "\n  Sweeping {}D Wing: Raw 5^{} = {} -> {} exact canonical atoms (100% zero-loss quotient)",
        D,
        2 * D + 3,
        alpha,
        canonical_atoms.len()
    );

    let n1_records: Vec<HyperBookRecord> = thread::scope(|s| {
        let mut handles = Vec::new();
        let atoms_ref = &canonical_atoms;
        let a_chunk = (atoms_ref.len() + num_threads - 1) / num_threads;
        for chunk in atoms_ref.chunks(a_chunk.max(1)) {
            handles.push(s.spawn(move || {
                let mut local = Vec::new();
                for &gid in chunk {
                    if !has_active_transition::<D>(1, &[gid]) {
                        continue;
                    }
                    let mut book = Book::<D>::from_nd_cube(1, vec![gid]);
                    let (ticks, halted) = book.run(rollout_ticks);
                    let m = book.evaluate_metrics();
                    let (bit_len, behavior_words) = extract_behavior_var(&book, if halted { usize::MAX } else { horizon_bits });
                    local.push(HyperBookRecord {
                        dimension: D,
                        seed_n: 1,
                        seed_cells: vec![gid],
                        final_shape: book.shape.to_vec(),
                        final_cells: book.total_cells(),
                        halted,
                        ticks,
                        k_star: m.k_star,
                        l_star: m.l_star,
                        dim_d: m.dim_d,
                        kappa_f: m.kappa_f,
                        dirs: m.dirs,
                        nested_dirs: m.nested_dirs,
                        bit_len,
                        behavior_words,
                    });
                }
                local
            }));
        }
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    let mut all_distinct = Vec::new();
    let mut global_seen = HashSet::new();
    for r in n1_records {
        let key = (
            r.halted,
            r.final_shape.clone(),
            r.k_star,
            r.dirs,
            r.nested_dirs,
            (r.dim_d * 100.0).round() as i32,
            (r.kappa_f * 100.0).round() as i32,
            r.behavior_words.clone(),
        );
        if global_seen.insert(key) {
            all_distinct.push(r);
        }
    }

    println!(
        "    1^{} Exhaustive (100% Zero-Loss): {} distinct behavioral & structural classes.",
        D,
        all_distinct.len()
    );

    all_distinct.sort_by(|a, b| b.pareto_score().partial_cmp(&a.pareto_score()).unwrap());
    let mut beam: Vec<HyperBookRecord> = all_distinct.iter().take(256).cloned().collect();

    let mut best_d = all_distinct.iter().map(|r| r.dim_d).fold(D as f64, f64::max);
    let mut best_nested = all_distinct.iter().map(|r| r.nested_dirs).max().unwrap_or(0);
    let mut best_k = all_distinct.iter().map(|r| r.k_star).max().unwrap_or(0);
    let mut best_neg_curv = all_distinct.iter().map(|r| r.kappa_f).fold(0.0f64, f64::min);

    let mut saturation_n = max_n_cap;
    let mut zero_gain_streak = 0usize;

    for n_side in 2..=max_n_cap {
        let cube_cells = n_side.pow(D as u32);
        let prev_side = n_side - 1;
        let candidates_per_thread = (12288 / num_threads).max(512);

        let batch: Vec<HyperBookRecord> = thread::scope(|s| {
            let mut handles = Vec::new();
            let atoms_ref = &canonical_atoms;
            let beam_ref = &beam;
            for tid in 0..num_threads {
                handles.push(s.spawn(move || {
                    let mut rng = Rng64(0xCAFE_BABE_0000_0000 + (D as u64) * 997 + (n_side as u64) * 131 + tid as u64);
                    let mut local = Vec::new();

                    for step in 0..candidates_per_thread {
                        let mut seed_cells = Vec::with_capacity(cube_cells);
                        if !beam_ref.is_empty() && step % 4 != 0 {
                            let parent = &beam_ref[(rng.next() as usize) % beam_ref.len()];
                            for flat in 0..cube_cells {
                                let mut rem = flat;
                                let mut in_parent = true;
                                let mut p_idx = 0usize;
                                let mut p_stride = 1usize;
                                for _ in 0..D {
                                    let c = rem % n_side;
                                    rem /= n_side;
                                    if c >= prev_side {
                                        in_parent = false;
                                    } else {
                                        p_idx += c * p_stride;
                                        p_stride *= prev_side;
                                    }
                                }
                                if in_parent && p_idx < parent.seed_cells.len() && (rng.next() % 5) != 0 {
                                    seed_cells.push(parent.seed_cells[p_idx]);
                                } else {
                                    seed_cells.push(atoms_ref[(rng.next() as usize) % atoms_ref.len()]);
                                }
                            }
                        } else {
                            for _ in 0..cube_cells {
                                seed_cells.push(atoms_ref[(rng.next() as usize) % atoms_ref.len()]);
                            }
                        }

                        if !has_active_transition::<D>(n_side, &seed_cells) {
                            continue;
                        }

                        let mut book = Book::<D>::from_nd_cube(n_side, seed_cells.clone());
                        let (ticks, halted) = book.run(rollout_ticks);
                        if book.total_cells() > cube_cells {
                            let m = book.evaluate_metrics();
                            let (bit_len, behavior_words) = extract_behavior_var(&book, if halted { usize::MAX } else { horizon_bits });
                            local.push(HyperBookRecord {
                                dimension: D,
                                seed_n: n_side,
                                seed_cells,
                                final_shape: book.shape.to_vec(),
                                final_cells: book.total_cells(),
                                halted,
                                ticks,
                                k_star: m.k_star,
                                l_star: m.l_star,
                                dim_d: m.dim_d,
                                kappa_f: m.kappa_f,
                                dirs: m.dirs,
                                nested_dirs: m.nested_dirs,
                                bit_len,
                                behavior_words,
                            });
                        }
                    }
                    local
                }));
            }
            handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });

        let mut improved = false;
        let mut gen_pool = Vec::new();
        for r in batch {
            if r.dim_d > best_d + 1e-4 { best_d = r.dim_d; improved = true; }
            if r.nested_dirs > best_nested { best_nested = r.nested_dirs; improved = true; }
            if r.k_star > best_k { best_k = r.k_star; improved = true; }
            if r.kappa_f < best_neg_curv - 1e-4 { best_neg_curv = r.kappa_f; improved = true; }

            let key = (
                r.halted,
                r.final_shape.clone(),
                r.k_star,
                r.dirs,
                r.nested_dirs,
                (r.dim_d * 100.0).round() as i32,
                (r.kappa_f * 100.0).round() as i32,
                r.behavior_words.clone(),
            );
            if global_seen.insert(key) {
                all_distinct.push(r.clone());
            }
            gen_pool.push(r);
        }

        if !gen_pool.is_empty() {
            gen_pool.sort_by(|a, b| b.pareto_score().partial_cmp(&a.pareto_score()).unwrap());
            beam = gen_pool.into_iter().take(256).collect();
        }

        println!(
            "    {}^{} Frontier | D_max={:.3} | Nested_max={} | k*_max={:>3} | Min_kappa_F={:.3} | Distinct_Books={} | Gain={}",
            n_side, D, best_d, best_nested, best_k, best_neg_curv, all_distinct.len(), improved
        );

        if improved {
            zero_gain_streak = 0;
        } else {
            zero_gain_streak += 1;
            if zero_gain_streak >= 3 {
                saturation_n = n_side - 2;
                println!("    -> {}D Frontier Saturated at N*({}) = {} (3 consecutive zero-gain cube sizes).", D, D, saturation_n);
                break;
            }
        }
    }

    (saturation_n, all_distinct)
}
