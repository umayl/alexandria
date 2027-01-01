mod library_gen;
mod library_readme;
mod wing_sweep;

use alexandria::query::{BookQuery, FlatBookEntry, LibraryIndex};
use alexandria::{eval_gate, synthesize_glyph, Glyph1D, GrammarAnalyzer, Scroll, RULE_SPACE};
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::thread;
use std::time::Instant;

struct XorShift64(u64);

impl XorShift64 {
    #[inline]
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

struct FastBook {
    glyphs: Vec<u16>,
    len: usize,
}

impl FastBook {
    #[inline]
    fn run_fast(seed: &[u16], max_ticks: usize) -> (Self, usize, bool) {
        let max_possible_len = seed.len() + max_ticks;
        let mut glyphs = vec![0u16; max_possible_len];
        glyphs[..seed.len()].copy_from_slice(seed);
        let mut book = Self {
            glyphs,
            len: seed.len(),
        };

        let mut reader = 0usize;
        let mut ticks = 0usize;
        let mut last_pass = book.glyphs[0];
        let mut last_fail = book.glyphs[0];

        while reader < book.len && ticks < max_ticks {
            let curr_id = book.glyphs[reader];
            let g1 = Glyph1D::decode(curr_id);
            let back_idx = reader.saturating_sub(1);
            let back_id = book.glyphs[back_idx];
            let back_v = Glyph1D::decode(back_id).v;

            if eval_gate(g1.g, g1.v, back_v) {
                last_pass = curr_id;
            } else {
                let synth_id = match g1.a {
                    0 => back_id,
                    1 => last_fail,
                    2 => last_pass,
                    3 => curr_id,
                    _ => synthesize_glyph(curr_id, back_id, g1.omega),
                };
                last_fail = curr_id;
                let insert_at = (reader + g1.o as usize).min(book.len);
                book.glyphs.copy_within(insert_at..book.len, insert_at + 1);
                book.glyphs[insert_at] = synth_id;
                book.len += 1;
            }
            reader += 1;
            ticks += 1;
        }
        let halted = reader >= book.len;
        (book, ticks, halted)
    }

    #[inline]
    fn is_homogeneous_quine(&self) -> bool {
        self.len > 2 && self.glyphs[..self.len].windows(2).all(|w| w[0] == w[1])
    }
}

fn count_nested_directories(dirs: &[(usize, usize)]) -> usize {
    let mut nested = 0;
    for i in 0..dirs.len() {
        let (u1, v1) = dirs[i];
        for j in (i + 1)..dirs.len() {
            let (u2, v2) = dirs[j];
            if u2 >= v1 {
                break;
            }
            if u1 < u2 && v2 < v1 {
                nested += 1;
            }
        }
    }
    nested
}

#[derive(Debug, Clone)]
pub struct BookRecord {
    pub seed: Vec<u16>,
    pub regime: &'static str,
    pub ticks: usize,
    pub halted: bool,
    pub final_len: usize,
    pub k_star: usize,
    pub l_star: usize,
    pub sophistication_c: f64,
    pub dim_d: f64,
    pub kappa_f: f64,
    pub dirs: usize,
    pub nested_dirs: usize,
    pub hotspot_ratio: f64,
    pub terminal_glyphs: Vec<u16>,
}

fn evaluate_book_full(seed: Vec<u16>, max_ticks: usize) -> BookRecord {
    let mut scroll = Scroll::from_glyphs(seed.clone());
    let (ticks, halted) = scroll.run(max_ticks);

    let is_quine = !halted && scroll.glyphs.windows(2).all(|w| w[0] == w[1]);
    let regime = if halted && ticks == seed.len() && scroll.glyphs.len() == seed.len() {
        "Inert"
    } else if halted {
        "Self-Halting"
    } else if is_quine {
        "Homogeneous-Quine"
    } else {
        "Heterogeneous-Expander"
    };

    let grammar = GrammarAnalyzer::analyze_sequence(&scroll.glyphs);
    let dim_d = scroll.topological_dimension();
    let kappa_f = scroll.mean_forman_curvature();
    let dirs_vec = scroll.detect_directories();
    let nested_dirs = count_nested_directories(&dirs_vec);
    let hotspot_ratio = scroll.hotspot_ratio();

    BookRecord {
        seed,
        regime,
        ticks,
        halted,
        final_len: scroll.glyphs.len(),
        k_star: grammar.k_star,
        l_star: grammar.l_star,
        sophistication_c: grammar.sophistication,
        dim_d,
        kappa_f,
        dirs: dirs_vec.len(),
        nested_dirs,
        hotspot_ratio,
        terminal_glyphs: scroll.glyphs,
    }
}
fn record_to_json(rec: &BookRecord, title: &str) -> serde_json::Value {
    serde_json::json!({
        "title": title,
        "seed": rec.seed,
        "regime": rec.regime,
        "halted": rec.halted,
        "ticks": rec.ticks,
        "book_len": rec.final_len,
        "k_star": rec.k_star,
        "l_star": rec.l_star,
        "sophistication_c": rec.sophistication_c,
        "c_over_l_star": rec.sophistication_c / (rec.l_star.max(1) as f64),
        "dim_d": rec.dim_d,
        "kappa_f": rec.kappa_f,
        "dirs": rec.dirs,
        "nested_dirs": rec.nested_dirs,
        "hotspot_ratio": rec.hotspot_ratio,
        "book_preview": rec.terminal_glyphs.iter().take(32).copied().collect::<Vec<_>>()
    })
}

fn cmd_build(max_len_cap: usize, horizon_bits: usize) {
    let t0 = Instant::now();
    let num_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    println!(
        "Compiling Alexandria Library (1D Scroll, 2D Folio, 3D Codex | Expander Horizon={} bits) on {} threads...",
        horizon_bits, num_threads
    );

    let alphabet: Vec<u16> = (0..RULE_SPACE as u16).collect();
    let chunk_size = (RULE_SPACE + num_threads - 1) / num_threads;

    let n1_books: Vec<BookRecord> = thread::scope(|s| {
        let mut handles = Vec::new();
        for chunk in alphabet.chunks(chunk_size) {
            handles.push(s.spawn(move || {
                chunk.iter().map(|&v| evaluate_book_full(vec![v], RULE_SPACE)).collect::<Vec<_>>()
            }));
        }
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    let n1_finite = n1_books.iter().filter(|b| b.halted).count();
    let n1_infinite = n1_books.len() - n1_finite;
    println!("  1D N=1 Alphabet: {} finite books, {} infinite expanders.", n1_finite, n1_infinite);

    let rollout_ticks = horizon_bits.max(150);
    let (n2_total_halted, n2_unique_finite, mut frontier_pool) = thread::scope(|s| {
        let mut handles = Vec::new();
        for a_chunk in alphabet.chunks(chunk_size) {
            handles.push(s.spawn(move || {
                let mut local_halted = 0usize;
                let mut local_unique: HashMap<Vec<u16>, BookRecord> = HashMap::new();
                let mut local_top: Vec<BookRecord> = Vec::new();

                for &a in a_chunk {
                    for b in 0..RULE_SPACE as u16 {
                        let (fb, ticks, halted) = FastBook::run_fast(&[a, b], rollout_ticks);
                        if halted {
                            local_halted += 1;
                            if ticks == 2 && fb.len == 2 {
                                continue;
                            }
                            let term = fb.glyphs[..fb.len].to_vec();
                            if !local_unique.contains_key(&term) {
                                let rec = evaluate_book_full(vec![a, b], rollout_ticks);
                                if rec.dim_d >= 1.58 || rec.nested_dirs > 0 || rec.final_len >= 8 {
                                    local_top.push(rec.clone());
                                }
                                local_unique.insert(term, rec);
                            }
                        } else if !fb.is_homogeneous_quine() {
                            let rec = evaluate_book_full(vec![a, b], rollout_ticks);
                            if rec.k_star >= 6 || rec.dim_d >= 1.35 || rec.nested_dirs > 0 || rec.kappa_f <= -2.0 {
                                local_top.push(rec);
                            }
                        }
                    }
                }
                (local_halted, local_unique, local_top)
            }));
        }

        let mut total_halted = 0usize;
        let mut unique_map: HashMap<Vec<u16>, BookRecord> = HashMap::new();
        let mut top_all = Vec::new();
        for h in handles {
            let (lh, lu, mut lt) = h.join().unwrap();
            total_halted += lh;
            for (k, v) in lu {
                unique_map.entry(k).or_insert(v);
            }
            top_all.append(&mut lt);
        }
        (total_halted, unique_map, top_all)
    });

    println!(
        "  1D N=2 Pairwise: {} / 9,765,625 finite books -> {} unique non-trivial terminal books.",
        n2_total_halted,
        n2_unique_finite.len()
    );

    let mut active_alphabet: Vec<u16> = n1_books
        .iter()
        .filter(|b| b.regime != "Inert")
        .map(|b| b.seed[0])
        .collect();
    active_alphabet.extend_from_slice(&[0, 1, 2, 3, 4]);

    let mut best_d = frontier_pool.iter().map(|b| b.dim_d).fold(0.0f64, f64::max);
    let mut best_nested = frontier_pool.iter().map(|b| b.nested_dirs).max().unwrap_or(0);
    let mut best_k = frontier_pool.iter().map(|b| b.k_star).max().unwrap_or(0);
    let mut best_neg_curv = frontier_pool.iter().map(|b| b.kappa_f).fold(0.0f64, f64::min);

    let mut beam: Vec<Vec<u16>> = frontier_pool.iter().take(256).map(|b| b.seed.clone()).collect();
    let mut saturation_n = max_len_cap;
    let mut zero_gain_streak = 0usize;
    let mut beam_history = Vec::new();

    println!("\n  1D Pareto Beam Frontier Progression (N = 3..{}):", max_len_cap);
    for n_len in 3..=max_len_cap {
        let beam_ref = &beam;
        let act_ref = &active_alphabet;
        let b_chunk = (beam.len() + num_threads - 1) / num_threads;

        let next_candidates: Vec<BookRecord> = thread::scope(|s| {
            let mut handles = Vec::new();
            for (tid, chunk) in beam_ref.chunks(b_chunk.max(1)).enumerate() {
                handles.push(s.spawn(move || {
                    let mut rng = XorShift64(0x9876_5432_0000_0000 + (n_len as u64) * 131 + tid as u64);
                    let mut out = Vec::new();
                    for parent in chunk {
                        for step in 0..96 {
                            let g = if step < 48 {
                                act_ref[(rng.next_u64() as usize) % act_ref.len()]
                            } else {
                                (rng.next_u64() as usize % RULE_SPACE) as u16
                            };
                            let mut child = parent.clone();
                            child.push(g);
                            let (fb, ticks, halted) = FastBook::run_fast(&child, rollout_ticks);
                            if (halted && ticks > n_len && fb.len >= 5) || (!halted && !fb.is_homogeneous_quine()) {
                                let rec = evaluate_book_full(child, rollout_ticks);
                                if rec.dim_d >= 1.55 || rec.nested_dirs >= 1 || rec.k_star >= 8 || rec.kappa_f <= -2.2 {
                                    out.push(rec);
                                }
                            }
                        }
                    }
                    out
                }));
            }
            handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });

        let mut improved = false;
        for rec in &next_candidates {
            if rec.dim_d > best_d + 1e-4 { best_d = rec.dim_d; improved = true; }
            if rec.nested_dirs > best_nested { best_nested = rec.nested_dirs; improved = true; }
            if rec.k_star > best_k { best_k = rec.k_star; improved = true; }
            if rec.kappa_f < best_neg_curv - 1e-4 { best_neg_curv = rec.kappa_f; improved = true; }
        }

        println!(
            "    N={:>2} | D_max={:.3} | Nested_max={} | k*_max={:>2} | Min_kappa_F={:.3} | Frontier_Gain={}",
            n_len, best_d, best_nested, best_k, best_neg_curv, improved
        );
        beam_history.push(serde_json::json!({
            "seed_len": n_len,
            "d_max": best_d,
            "nested_max": best_nested,
            "k_star_max": best_k,
            "min_kappa_f": best_neg_curv,
            "frontier_improved": improved
        }));

        frontier_pool.extend(next_candidates.clone());

        let mut sorted = next_candidates;
        sorted.sort_by(|a, b| {
            let sa = a.dim_d + (a.nested_dirs as f64) * 0.5 + (a.k_star as f64) * 0.05;
            let sb = b.dim_d + (b.nested_dirs as f64) * 0.5 + (b.k_star as f64) * 0.05;
            sb.partial_cmp(&sa).unwrap()
        });
        if !sorted.is_empty() {
            beam = sorted.into_iter().take(256).map(|r| r.seed).collect();
        }

        if improved {
            zero_gain_streak = 0;
        } else {
            zero_gain_streak += 1;
            if zero_gain_streak >= 3 {
                saturation_n = n_len - 2;
                println!("  -> 1D Pareto Frontier Saturated at N*(1) = {} (3 consecutive zero-gain lengths).", saturation_n);
                break;
            }
        }
    }
    let mut all_candidates: Vec<BookRecord> = Vec::new();
    all_candidates.extend(n1_books.iter().filter(|b| b.regime != "Inert").cloned());
    all_candidates.extend(frontier_pool);
    all_candidates.extend(n2_unique_finite.values().cloned());

    let mut named_books = Vec::new();
    if let Some(b) = all_candidates.iter().max_by(|a, b| a.dim_d.partial_cmp(&b.dim_d).unwrap()) {
        named_books.push(record_to_json(b, "Book with Peak Dimension (Max D)"));
    }
    if let Some(b) = all_candidates.iter().max_by_key(|a| a.nested_dirs) {
        named_books.push(record_to_json(b, "Book with Peak Nested Hierarchy"));
    }
    if let Some(b) = all_candidates.iter().max_by_key(|a| a.k_star) {
        named_books.push(record_to_json(b, "Book with Peak Recursion Depth (Max k*)"));
    }
    if let Some(b) = all_candidates.iter().min_by(|a, b| a.kappa_f.partial_cmp(&b.kappa_f).unwrap()) {
        named_books.push(record_to_json(b, "Book with Peak Hyperbolic Curvature (Min kappa_F)"));
    }
    if let Some(b) = all_candidates.iter().filter(|a| a.halted && a.final_len > 3).max_by_key(|a| a.final_len) {
        named_books.push(record_to_json(b, "Book with Longest Finite Crystal"));
    }
    if let Some(b) = all_candidates.iter().max_by(|a, b| a.hotspot_ratio.partial_cmp(&b.hotspot_ratio).unwrap()) {
        named_books.push(record_to_json(b, "Book with Peak Reader Time-Dilation (tau_core/tau_vac)"));
    }

    let catalog_json: Vec<_> = all_candidates.iter().take(5000).map(|b| record_to_json(b, "")).collect();

    let library = serde_json::json!({
        "summary": {
            "alphabet_size": RULE_SPACE,
            "n1_finite_books": n1_finite,
            "n1_infinite_books": n1_infinite,
            "n2_total_finite_books": n2_total_halted,
            "n2_unique_nontrivial_books": n2_unique_finite.len(),
            "pareto_saturation_n_star": saturation_n,
            "indexed_catalog_entries": catalog_json.len(),
            "elapsed_ms": t0.elapsed().as_millis()
        },
        "pareto_frontier_progression": beam_history,
        "named_books": named_books,
        "catalog": catalog_json
    });

    fs::create_dir_all("results").ok();
    fs::write("results/library.json", serde_json::to_string_pretty(&library).unwrap()).unwrap();

    all_candidates.sort_by(|a, b| {
        let sa = a.dim_d * 1.5 + (a.nested_dirs as f64).ln_1p() * 0.8 + (a.k_star as f64) * 0.4 + a.kappa_f.abs() * 0.5;
        let sb = b.dim_d * 1.5 + (b.nested_dirs as f64).ln_1p() * 0.8 + (b.k_star as f64) * 0.4 + b.kappa_f.abs() * 0.5;
        sb.partial_cmp(&sa).unwrap()
    });

    let mut flat_idx = LibraryIndex::new();
    for b in &all_candidates {
        let take_len = if b.halted { b.terminal_glyphs.len() } else { horizon_bits };
        let bits: Vec<u8> = b.terminal_glyphs.iter().take(take_len).map(|&v| Glyph1D::decode(v).v & 1).collect();
        let (bit_len, behavior_words) = FlatBookEntry::pack_bits_var(&bits);
        let mut prefix = [0u64; 4];
        for (i, &g) in b.seed.iter().take(4).enumerate() {
            prefix[i] = g as u64;
        }
        flat_idx.push(FlatBookEntry {
            dimension: 1,
            regime: FlatBookEntry::regime_code(b.regime),
            halted: if b.halted { 1 } else { 0 },
            seed_len: b.seed.len().min(255) as u8,
            seed_n: b.seed.len() as u16,
            k_star: b.k_star.min(u16::MAX as usize) as u16,
            dirs: b.dirs.min(u16::MAX as usize) as u16,
            nested_dirs: b.nested_dirs.min(u16::MAX as usize) as u16,
            dim_d_x1000: (b.dim_d.clamp(0.0, 65.0) * 1000.0).round() as u16,
            kappa_f_x1000: (b.kappa_f.clamp(-32.0, 32.0) * 1000.0).round() as i16,
            final_cells: b.final_len as u32,
            ticks: b.ticks as u32,
            bit_len,
            behavior_words,
            seed_prefix: prefix,
        });
    }
    let mut seen_classes = HashSet::new();
    let mut curated = Vec::new();
    for b in all_candidates {
        let key = (
            b.regime,
            b.final_len,
            b.k_star,
            b.l_star,
            b.dirs,
            b.nested_dirs,
            (b.dim_d * 100.0).round() as i32,
            (b.kappa_f * 100.0).round() as i32,
        );
        if seen_classes.insert(key) {
            curated.push(b);
        }
    }

    let (sat_2d, distinct_2d) = wing_sweep::sweep_wing::<2>(16, 512, horizon_bits);
    let (sat_3d, distinct_3d) = wing_sweep::sweep_wing::<3>(12, 256, horizon_bits);

    for r in distinct_2d.iter().chain(distinct_3d.iter()) {
        let mut prefix = [0u64; 4];
        for (i, &g) in r.seed_cells.iter().take(4).enumerate() {
            prefix[i] = g;
        }
        flat_idx.push(FlatBookEntry {
            dimension: r.dimension as u8,
            regime: if r.halted { 1 } else { 3 },
            halted: if r.halted { 1 } else { 0 },
            seed_len: r.seed_cells.len().min(255) as u8,
            seed_n: r.seed_n as u16,
            k_star: r.k_star.min(u16::MAX as usize) as u16,
            dirs: r.dirs.min(u16::MAX as usize) as u16,
            nested_dirs: r.nested_dirs.min(u16::MAX as usize) as u16,
            dim_d_x1000: (r.dim_d.clamp(0.0, 65.0) * 1000.0).round() as u16,
            kappa_f_x1000: (r.kappa_f.clamp(-32.0, 32.0) * 1000.0).round() as i16,
            final_cells: r.final_cells.min(u32::MAX as usize) as u32,
            ticks: r.ticks as u32,
            bit_len: r.bit_len,
            behavior_words: r.behavior_words.clone(),
            seed_prefix: prefix,
        });
    }
    flat_idx.save("results/alexandria.idx").expect("Failed to write results/alexandria.idx");
    println!("Saved variable-horizon binary index: results/alexandria.idx ({} total Books).", flat_idx.len());

    library_gen::generate_full_markdown_library(
        &n1_books,
        &curated,
        saturation_n,
        n2_unique_finite.len(),
        sat_2d,
        &distinct_2d,
        sat_3d,
        &distinct_3d,
    );
    library_readme::update(false).expect("Failed to update the README library index");

    let export_hyper = |recs: &[wing_sweep::HyperBookRecord]| -> Vec<serde_json::Value> {
        recs.iter().map(|r| serde_json::json!({
            "dimension": r.dimension,
            "seed_n": r.seed_n,
            "seed_cells": r.seed_cells,
            "final_shape": r.final_shape,
            "final_cells": r.final_cells,
            "halted": r.halted,
            "ticks": r.ticks,
            "k_star": r.k_star,
            "l_star": r.l_star,
            "dim_d": r.dim_d,
            "kappa_f": r.kappa_f,
            "dirs": r.dirs,
            "nested_dirs": r.nested_dirs
        })).collect()
    };

    let wings_json = serde_json::json!({
        "wing_1d": { "alphabet": 3125, "saturation_n": saturation_n, "distinct_classes": curated.len() },
        "wing_2d": { "alphabet": 78125, "saturation_n": sat_2d, "distinct_classes": distinct_2d.len(), "top_books": export_hyper(&distinct_2d) },
        "wing_3d": { "alphabet": 1953125, "saturation_n": sat_3d, "distinct_classes": distinct_3d.len(), "top_books": export_hyper(&distinct_3d) }
    });
    fs::write("results/hyper_wings.json", serde_json::to_string_pretty(&wings_json).unwrap()).unwrap();
    println!(
        "\n=== Multi-Dimensional Scaling Summary ===\n  1D Scroll: N*(1)={} | {} distinct classes\n  2D Folio : N*(2)={} | {} distinct classes\n  3D Codex : N*(3)={} | {} distinct classes",
        saturation_n, curated.len(), sat_2d, distinct_2d.len(), sat_3d, distinct_3d.len()
    );
    println!("Completed full multi-dimensional build in {} ms.", t0.elapsed().as_millis());
}

fn cmd_query(args: &[String]) {
    let idx = LibraryIndex::load("results/alexandria.idx").expect("Run `cargo run --release -- build` first.");
    let mut q = BookQuery::new();
    let mut limit = 15usize;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dim" if i + 1 < args.len() => { q = q.dimension(args[i + 1].parse().unwrap_or(1)); i += 2; }
            "--regime" if i + 1 < args.len() => { q = q.regime(&args[i + 1]); i += 2; }
            "--min-nested" if i + 1 < args.len() => { q = q.min_nested(args[i + 1].parse().unwrap_or(0)); i += 2; }
            "--min-k" if i + 1 < args.len() => { q = q.min_k_star(args[i + 1].parse().unwrap_or(0)); i += 2; }
            "--min-d" if i + 1 < args.len() => { q = q.min_dim_d(args[i + 1].parse().unwrap_or(0.0)); i += 2; }
            "--max-kappa" if i + 1 < args.len() => { q = q.max_kappa_f(args[i + 1].parse().unwrap_or(0.0)); i += 2; }
            "--limit" if i + 1 < args.len() => { limit = args[i + 1].parse().unwrap_or(15); i += 2; }
            _ => { i += 1; }
        }
    }
    let matches = idx.query(&q);
    println!("Found {} matching Books across {} indexed entries (showing top {}):\n", matches.len(), idx.len(), limit);
    println!("{:<4} | {:<22} | {:>6} | {:>4} | {:>6} | {:>7} | {:>6} | Seed Prefix", "Dim", "Regime", "Cells", "k*", "Dim D", "kappa_F", "Nested");
    println!("{}", "-".repeat(95));
    for e in matches.iter().take(limit) {
        let len = (e.seed_len as usize).min(4);
        println!("{:>2}D  | {:<22} | {:>6} | {:>4} | {:>6.3} | {:>7.3} | {:>6} | {:?}",
            e.dimension, e.regime_name(), e.final_cells, e.k_star, e.dim_d(), e.kappa_f(), e.nested_dirs, &e.seed_prefix[..len]);
    }
}

fn cmd_inspect(args: &[String]) {
    let mut seed = Vec::new();
    let mut max_ticks = 1000usize;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--ticks" && i + 1 < args.len() { max_ticks = args[i + 1].parse().unwrap_or(1000); i += 2; }
        else if let Ok(v) = args[i].parse::<u16>() { if (v as usize) < RULE_SPACE { seed.push(v); } i += 1; }
        else { i += 1; }
    }
    if seed.is_empty() { eprintln!("Usage: cargo run --release -- inspect <glyphs...> [--ticks 1000]"); return; }
    let rec = evaluate_book_full(seed.clone(), max_ticks);
    let initial = Scroll::from_glyphs(seed);
    let mut rev = initial.clone();
    rev.run(max_ticks);
    rev.reverse_all();
    println!("=== Book Dossier: {:?} ===\n  Regime: {} | Halted={} | Ticks={} | Len={}\n  k*={}, L*={}, Dim D={:.3}, kappa_F={:.3}, Dirs={}, Nested={} | T^-1 Exact={}",
        rec.seed, rec.regime, rec.halted, rec.ticks, rec.final_len, rec.k_star, rec.l_star, rec.dim_d, rec.kappa_f, rec.dirs, rec.nested_dirs, rev == initial);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Alexandria CLI: build [--max-len 24] [--horizon 256] [--dim 2..8] | readme-index [--check] | query [...] | inspect <glyphs...>");
        return;
    }
    match args[1].as_str() {
        "build" => {
            let mut max_len = 24usize;
            let mut horizon = 256usize;
            let mut dim_override: Option<usize> = None;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--max-len" if i + 1 < args.len() => { max_len = args[i + 1].parse().unwrap_or(24); i += 2; }
                    "--horizon" if i + 1 < args.len() => { horizon = args[i + 1].parse().unwrap_or(256); i += 2; }
                    "--dim" if i + 1 < args.len() => { dim_override = Some(args[i + 1].parse().unwrap_or(4)); i += 2; }
                    _ => { i += 1; }
                }
            }
            if let Some(d) = dim_override {
                match d {
                    2 => { let (sat, dist) = wing_sweep::sweep_wing::<2>(16, 512, horizon); println!("2D N*(2)={} | {} classes", sat, dist.len()); }
                    3 => { let (sat, dist) = wing_sweep::sweep_wing::<3>(12, 256, horizon); println!("3D N*(3)={} | {} classes", sat, dist.len()); }
                    4 => { let (sat, dist) = wing_sweep::sweep_wing::<4>(6, 128, horizon); println!("4D Archive N*(4)={} | {} classes", sat, dist.len()); }
                    5 => { let (sat, dist) = wing_sweep::sweep_wing::<5>(4, 96, horizon); println!("5D Archive N*(5)={} | {} classes", sat, dist.len()); }
                    6 => { let (sat, dist) = wing_sweep::sweep_wing::<6>(3, 64, horizon); println!("6D Archive N*(6)={} | {} classes", sat, dist.len()); }
                    7 => { let (sat, dist) = wing_sweep::sweep_wing::<7>(2, 64, horizon); println!("7D Archive N*(7)={} | {} classes", sat, dist.len()); }
                    8 => { let (sat, dist) = wing_sweep::sweep_wing::<8>(2, 64, horizon); println!("8D Archive N*(8)={} | {} classes", sat, dist.len()); }
                    _ => eprintln!("Supported --dim values: 2..=8."),
                }
            } else {
                cmd_build(max_len, horizon);
            }
        }
        "readme-index" => {
            if args.len() > 3 || (args.len() == 3 && args[2] != "--check") {
                eprintln!("Usage: readme-index [--check]");
                std::process::exit(1);
            }
            if let Err(error) = library_readme::update(args.len() == 3) {
                eprintln!("README library index: {error}");
                std::process::exit(1);
            }
        }
        "query" => cmd_query(&args[2..]),
        "inspect" => cmd_inspect(&args[2..]),
        other => eprintln!("Unknown command '{}'. Use: build | readme-index | query | inspect", other),
    }
}
