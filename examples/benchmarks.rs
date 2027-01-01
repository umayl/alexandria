use alexandria::inverse::synthesize_1d_law;
use alexandria::query::{FlatBookEntry, LibraryIndex};
use alexandria::{GrammarAnalyzer, Scroll};
use std::collections::{HashMap, HashSet};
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

// One vote per record with enough bits. No target trace enters this table.
fn continuations(
    records: impl Iterator<Item = (u16, u64)>,
    visible: usize,
) -> HashMap<u64, [usize; 16]> {
    assert!((4..=60).contains(&visible));
    let mask = (1u64 << visible) - 1;
    let mut votes = HashMap::new();
    for (len, word) in records {
        if (len as usize) < visible + 4 {
            continue;
        }
        let suffix = ((word >> visible) & 15) as usize;
        votes.entry(word & mask).or_insert([0; 16])[suffix] += 1;
    }
    votes
}

fn forecast(votes: &HashMap<u64, [usize; 16]>, prefix: &[u8]) -> Option<usize> {
    let (_, words) = FlatBookEntry::pack_bits_var(prefix);
    let counts = votes.get(&words[0])?;
    let max = counts.iter().max()?;
    let mut winners = counts.iter().enumerate().filter(|(_, n)| *n == max);
    let (winner, _) = winners.next()?;
    winners.next().is_none().then_some(winner)
}

fn continuation_benchmark(idx: &LibraryIndex, visible: usize) {
    let records = idx.entries.iter().filter_map(|e| {
        e.behavior_words.first().map(|&word| (e.bit_len, word))
    });
    let votes = continuations(records, visible);
    let mut predictions = HashMap::new();
    for rule in 0..=255u8 {
        let prefix = eca_center_column(rule, visible);
        predictions
            .entry(prefix)
            .or_insert_with_key(|p| forecast(&votes, p));
    }

    // Score each distinct trace once, even when many rules generate it.
    let traces: HashSet<_> = (0..=255u8)
        .map(|rule| eca_center_column(rule, visible + 4))
        .collect();
    let (mut answered, mut correct) = (0, 0);
    let (mut repeat, mut repeat_answered, mut persist, mut persist_answered) = (0, 0, 0, 0);
    for trace in &traces {
        let (prefix, suffix) = trace.split_at(visible);
        let copy = usize::from(suffix == &prefix[visible - 4..]);
        let constant = usize::from(suffix == [prefix[visible - 1]; 4]);
        repeat += copy;
        persist += constant;
        if let Some(prediction) = predictions[prefix] {
            answered += 1;
            let (_, actual) = FlatBookEntry::pack_bits_var(suffix);
            correct += usize::from(prediction == actual[0] as usize);
            repeat_answered += copy;
            persist_answered += constant;
        }
    }
    let total = traces.len();
    println!("      - {visible} visible, next 4 exact: index {correct}/{total}, repeat last 4 {repeat}/{total}, persist last bit {persist}/{total}");
    println!("        Answered {answered}/{total}: index {correct}, repeat last 4 {repeat_answered}, persist last bit {persist_answered}");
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

    // [1] Sliding-window coverage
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

    println!("[1] Distinct sliding windows across recorded bits:");
    println!("      - 12 bits: {} / 4,096 ({:.2}%)", cov_12, (cov_12 as f64 / 4096.0) * 100.0);
    println!("      - 16 bits: {} / 65,536 ({:.2}%)", cov_16, (cov_16 as f64 / 65536.0) * 100.0);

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
    println!("\n[3] Elementary cellular automata: center-column prefix matches");
    for steps in [12, 16] {
        let mut traces = HashMap::new();
        for rule in 0..=255u8 {
            *traces.entry(eca_center_column(rule, steps)).or_insert(0usize) += 1;
        }
        let mut rules = 0;
        let mut distinct = 0;
        for (trace, count) in &traces {
            if idx.match_prefix_bits(trace).is_some() {
                rules += count;
                distinct += 1;
            }
        }

        // Every impulse trace starts with 1. Compare to all prefixes with that same first bit.
        let mut control = vec![false; 1 << (steps - 1)];
        let mask = control.len() - 1;
        for e in &idx.entries {
            if e.bit_len as usize >= steps && e.behavior_words[0] & 1 == 1 {
                control[(e.behavior_words[0] >> 1) as usize & mask] = true;
            }
        }
        let covered = control.iter().filter(|&&hit| hit).count();
        println!("      - {steps} bits: {rules}/256 rules, {distinct}/{} distinct traces, {covered}/{} control prefixes",
            traces.len(), control.len());
    }
    println!("\n      Continuation on distinct center traces (ties and missing prefixes abstain):");
    for visible in [12, 16] {
        continuation_benchmark(&idx, visible);
    }

    // [4] Homoiconic Self-Querying (`[Q || B]`), Chaining Census & Generative Compression
    let query_book = vec![0u16];
    let (q_matched, q_rejected) = idx.native_self_query(&query_book);
    let (with_scopes, compressors, full_chaining) = idx.chaining_census();
    let peak_comp_1d = idx.entries.iter().filter(|e| e.dimension == 1 && e.halted == 1)
        .max_by(|a, b| a.compression_ratio().partial_cmp(&b.compression_ratio()).unwrap()).unwrap();
    let peak_comp_2d = idx.entries.iter().filter(|e| e.dimension == 2 && e.halted == 1)
        .max_by(|a, b| a.compression_ratio().partial_cmp(&b.compression_ratio()).unwrap()).unwrap();

    println!("\n[4] Self-querying (`[Q || B]`) and recorded expansion:");
    println!("      - Q=[0] over {} halted 1D seed prefixes: {} passed zero-splice, {} spliced",
        q_matched + q_rejected, q_matched, q_rejected);
    println!("      - Across {} records: {} with nested scopes, {} with >=2x recorded expansion, {} with both and k* >= 2",
        idx.len(), with_scopes, compressors, full_chaining);
    println!("      - Peak 1D halting expansion: {:.2}x (seed_prefix={:?} -> {} cells)",
        peak_comp_1d.compression_ratio(), &peak_comp_1d.seed_prefix[..(peak_comp_1d.seed_len as usize).min(4)], peak_comp_1d.final_cells);
    println!("      - Peak 2D halting expansion: {:.2}x (N={}, seed_prefix={:?} -> {} cells)",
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
        let law = synthesize_1d_law(pairs, 32).unwrap_or_else(|| panic!("No fit for {name}"));
        assert!(law.reversible_verified, "Rewind failed for {name}");
        println!("      - {:<26} <==>  Book {:?} (training={:.0}%, all rewound={})",
            name, law.book_seed, law.train_accuracy * 100.0, law.reversible_verified);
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

#[test]
fn forecast_uses_complete_records_and_abstains_on_ties_or_missing_prefixes() {
    let records = [(8, 0b0101_0001), (8, 0b1010_0001), (7, 0b0101_0001)];
    let prefix = [1, 0, 0, 0];
    let tied = continuations(records.into_iter(), 4);
    assert_eq!(forecast(&tied, &prefix), None);
    let votes = continuations(records.into_iter().chain([records[0]]), 4);
    assert_eq!(forecast(&votes, &prefix), Some(5));
    assert_eq!(forecast(&votes, &[0, 1, 0, 0]), None);
}
