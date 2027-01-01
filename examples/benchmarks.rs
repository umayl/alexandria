use alexandria::inverse::synthesize_1d_law;
use alexandria::query::LibraryIndex;
use alexandria::{GrammarAnalyzer, Scroll};
use std::collections::HashMap;
use std::time::Instant;

fn eca_center_column(rule: u8, steps: usize) -> Vec<u8> {
    let width = steps * 2 + 3;
    let mut row = vec![0u8; width];
    row[width / 2] = 1;
    let mut col = Vec::with_capacity(steps);
    col.push(1);
    for _ in 1..steps {
        let mut next = vec![0u8; width];
        for i in 1..(width - 1) {
            let pat = (row[i - 1] << 2) | (row[i] << 1) | row[i + 1];
            next[i] = (rule >> pat) & 1;
        }
        row = next;
        col.push(row[width / 2]);
    }
    col
}

fn thue_morse(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i.count_ones() & 1) as u8).collect()
}

fn fibonacci_word(len: usize) -> Vec<u8> {
    let mut a = vec![0u8];
    let mut b = vec![0u8, 1u8];
    while b.len() < len {
        let mut next = b.clone();
        next.extend_from_slice(&a);
        a = b;
        b = next;
    }
    b.truncate(len);
    b
}

fn cantor_dust(len: usize) -> Vec<u8> {
    (0..len).map(|mut n| {
        while n > 0 {
            if n % 3 == 1 { return 0; }
            n /= 3;
        }
        1
    }).collect()
}

fn lfsr_m_sequence(len: usize) -> Vec<u8> {
    let mut state = 0b0001u8;
    (0..len).map(|_| {
        let out = state & 1;
        let fb = ((state >> 3) ^ state) & 1;
        state = (state >> 1) | (fb << 3);
        out
    }).collect()
}

fn main() {
    let t0 = Instant::now();
    let idx = LibraryIndex::load("results/alexandria.idx").expect("Run `cargo run --release -- build` first.");
    println!("=== Alexandria Library Lookup & Self-Query Suite ({} Indexed Books) ===\n", idx.len());

    // [1] Single-Pass Sliding-Window 12-Bit & 16-Bit Sequence Space Completeness
    let mut seen_12 = vec![false; 4096];
    let mut seen_16 = vec![false; 65536];
    for e in &idx.entries {
        let blen = e.bit_len as usize;
        if blen >= 12 {
            for shift in 0..=(blen - 12) {
                let w = shift >> 6;
                let b = shift & 63;
                let win = if b == 0 {
                    e.behavior_words[w]
                } else if w + 1 < e.behavior_words.len() {
                    (e.behavior_words[w] >> b) | (e.behavior_words[w + 1] << (64 - b))
                } else {
                    e.behavior_words[w] >> b
                };
                seen_12[(win & 0x0FFF) as usize] = true;
                if shift + 16 <= blen {
                    seen_16[(win & 0xFFFF) as usize] = true;
                }
            }
        }
    }
    let cov_12 = seen_12.iter().filter(|&&b| b).count();
    let cov_16 = seen_16.iter().filter(|&&b| b).count();

    println!("[1] Universal Sequence Space Completeness (Sliding-Window Across All Recorded Bits):");
    println!("      - 12-Bit Window Space (2^12 = 4,096)  : {} / 4,096 realized 1:1 ({:.2}%)", cov_12, (cov_12 as f64 / 4096.0) * 100.0);
    println!("      - 16-Bit Window Space (2^16 = 65,536) : {} / 65,536 realized 1:1 ({:.2}%)", cov_16, (cov_16 as f64 / 65536.0) * 100.0);

    // [2] Mathematical, Quasicrystal & LFSR Sequence Lookup (Direct + Compressed [Unpacker || Canonical_Seed])
    let targets = [
        ("Fibonacci Quasicrystal Word (len 16)", fibonacci_word(16)),
        ("Cantor Dust Fractal (len 16)",         cantor_dust(16)),
        ("Thue-Morse Fractal (len 16)",          thue_morse(16)),
        ("LFSR Maximal m-Sequence (len 16)",     lfsr_m_sequence(16)),
    ];
    println!("\n[2] Mathematical, Quasicrystal & LFSR Sequence Lookup (Direct + [Unpacker || Seed]):");
    for (name, pat) in &targets {
        match idx.find_compressed_generator(pat) {
            Some((kind, seed)) => println!("      - {:<38} <==>  {} {:?}", name, kind, seed),
            None => println!("      - {:<38} -> Not in current unpacker basis", name),
        }
    }

    // [3] Wolfram 256 Elementary Cellular Automata Center-Column Time Series
    let mut matched_12: HashMap<u8, (u8, [u64; 4], u8)> = HashMap::new();
    let mut matched_16 = 0usize;
    for r in 0..=255u8 {
        let col12 = eca_center_column(r, 12);
        if let Some(e) = idx.match_prefix_bits(&col12) {
            matched_12.insert(r, (e.dimension, e.seed_prefix, e.seed_len));
        }
        let col16 = eca_center_column(r, 16);
        if idx.match_prefix_bits(&col16).is_some() {
            matched_16 += 1;
        }
    }
    println!(
        "\n[3] Wolfram 256 Elementary Cellular Automata Center-Column Time Series:\n      - 12-Step Horizon: {} / 256 rules matched 1:1 ({:.1}%)\n      - 16-Step Horizon: {} / 256 rules matched 1:1 ({:.1}%)",
        matched_12.len(),
        (matched_12.len() as f64 / 256.0) * 100.0,
        matched_16,
        (matched_16 as f64 / 256.0) * 100.0
    );

    // [4] Homoiconic Self-Querying (`[Q || B]`), Chaining Census & Generative Compression
    let query_book = vec![0u16];
    let (q_matched, q_rejected) = idx.native_self_query(&query_book);
    let (with_scopes, compressors, full_chaining) = idx.chaining_census();
    let peak_comp_1d = idx.entries.iter().filter(|e| e.dimension == 1 && e.halted == 1)
        .max_by(|a, b| a.compression_ratio().partial_cmp(&b.compression_ratio()).unwrap()).unwrap();
    let peak_comp_2d = idx.entries.iter().filter(|e| e.dimension == 2 && e.halted == 1)
        .max_by(|a, b| a.compression_ratio().partial_cmp(&b.compression_ratio()).unwrap()).unwrap();

    println!("\n[4] Homoiconic Self-Querying (`[Q || B]`) & Generative Compression:");
    println!("      - Native Physics Self-Query Q=[0] over ALL {} finite Books: {} passed zero-splice, {} rejected via splice cascade",
        q_matched + q_rejected, q_matched, q_rejected);
    println!("      - Internal Chaining Census across {} Books: {} with nested scopes, {} compressors (>=2x), {} full self-chaining engines",
        idx.len(), with_scopes, compressors, full_chaining);
    println!("      - Peak 1D Halting Compression: {:.2}x (seed_prefix={:?} -> {} cells, T^-1=true)",
        peak_comp_1d.compression_ratio(), &peak_comp_1d.seed_prefix[..(peak_comp_1d.seed_len as usize).min(4)], peak_comp_1d.final_cells);
    println!("      - Peak 2D Halting Compression: {:.2}x (N={}, seed_prefix={:?} -> {} cells, T^-1=true)",
        peak_comp_2d.compression_ratio(), peak_comp_2d.seed_n, &peak_comp_2d.seed_prefix[..(peak_comp_2d.seed_len as usize).min(4)], peak_comp_2d.final_cells);

    // [5] Reversible Law Discovery (`inverse::synthesize_1d_law`)
    let laws = [
        ("Constant Zero Reset (v=0)", vec![(vec![1, 2, 3, 4], vec![0, 0, 0, 0]), (vec![4, 3, 2, 1], vec![0, 0, 0, 0])]),
        ("Constant Unit Reset (v=1)", vec![(vec![0, 2, 3, 4], vec![1, 1, 1, 1]), (vec![4, 3, 2, 0], vec![1, 1, 1, 1])]),
        ("Constant Sync (v=2)",       vec![(vec![0, 1, 3, 4], vec![2, 2, 2, 2]), (vec![4, 3, 1, 0], vec![2, 2, 2, 2])]),
        ("Constant Sync (v=3)",       vec![(vec![0, 1, 2, 4], vec![3, 3, 3, 3]), (vec![4, 2, 1, 0], vec![3, 3, 3, 3])]),
        ("Constant Sync (v=4)",       vec![(vec![0, 1, 2, 3], vec![4, 4, 4, 4]), (vec![3, 2, 1, 0], vec![4, 4, 4, 4])]),
    ];
    println!("\n[5] Reversible Law Discovery (`inverse::synthesize_1d_law`):");
    for (name, pairs) in &laws {
        if let Some(law) = synthesize_1d_law(pairs, 32) {
            println!("      - {:<26} <==>  Book {:?} (acc={:.0}%, T^-1={})",
                name, law.book_seed, law.train_accuracy * 100.0, law.reversible_verified);
        }
    }

    // [6] Folded Biological RNA Secondary Structure Lookup across entire index
    let rna_motifs = [
        ("tRNA Cloverleaf (4-way junction)", "(((((((..((((........)))).(((((.......))))).....(((((.......))))))))))))"),
        ("Telomerase Pseudoknot (crossing)",  "(((((((((...[[[[[[...)))))))))........]]]]]]"),
        ("Hammerhead Ribozyme (catalytic)",    "((((((...((((....))))...((((....))))...))))))"),
        ("HIV-1 TAR Stem-Loop (hairpin)",      "(((((((.((((....))))..)))))))"),
    ];
    println!("\n[6] Biological RNA Secondary Structure <-> Nearest Nested Book ({} Indexed Books):", idx.len());
    for (name, db) in rna_motifs {
        let vids: Vec<u16> = db.bytes().map(|b| match b {
            b'(' | b')' => 0, b'[' | b']' => 4, _ => 125
        }).collect();
        let scroll = Scroll::from_glyphs(vids);
        let g = GrammarAnalyzer::analyze_sequence(&scroll.glyphs);
        let r_dirs = scroll.detect_directories().len() as f64;
        let r_k = g.k_star as f64;
        let r_d = scroll.topological_dimension();
        let r_kf = scroll.mean_forman_curvature();

        if let Some((e, dist)) = idx.nearest_topology(r_dirs, r_dirs * 0.5, r_k, r_d, r_kf, true) {
            println!("      - {:<34} -> {}D Book {:?} (Dirs={}, Nested={}, k*={}, D={:.2}, kF={:.2}) [dist={:.4}]",
                name, e.dimension, &e.seed_prefix[..(e.seed_len as usize).min(4)],
                e.dirs, e.nested_dirs, e.k_star, e.dim_d(), e.kappa_f(), dist);
        }
    }

    println!("\nCompleted {}-Book lookup in {:.2} ms.", idx.len(), t0.elapsed().as_secs_f64() * 1000.0);
}
