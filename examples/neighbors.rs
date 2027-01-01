use alexandria::hyper::{Book, HyperGlyph};
use std::collections::BTreeMap;

const TICKS: usize = 10_000;

struct Run {
    reads: usize,
    log: Vec<(usize, usize, usize)>,
    halted: bool,
    shape: Vec<usize>,
    splices: usize,
}

fn run<const D: usize>(seed: &[u64]) -> Run {
    let mut book = Book::<D>::from_nd_cube(2, seed.to_vec());
    let (reads, halted) = book.run(TICKS);
    let log: Vec<_> = book.deltas.iter().map(|d| (d.tick, d.axis, d.insert_idx)).collect();
    let splices = log.len();
    let shape = book.shape.to_vec();
    book.reverse_all();
    assert_eq!(book.shape, [2; D]);
    Run { reads, log, halted, shape, splices }
}

fn digit_name<const D: usize>(k: usize) -> String {
    match k {
        0 => "v".into(),
        k if k <= D => format!("g{}", k - 1),
        k if k == D + 1 => "a".into(),
        k if k <= 2 * D + 1 => format!("o{}", k - D - 2),
        _ => "ω".into(),
    }
}

/// Every one-digit neighbor of the seed, grouped by cell and by the mutated glyph's local representative.
fn table<const D: usize>(name: &str, seed: &[u64]) {
    let base = run::<D>(seed);
    println!("## {name}: `{seed:?}`\n");
    println!(
        "Seed run: {} reads, halted: {}, shape {:?}, {} splices.\n",
        base.reads, base.halted, base.shape, base.splices
    );
    println!("| Cell | Local rep | Digit | Old → new | Glyph | Halted | Reads | Final shape | Splices | First divergent splice |");
    println!("|---:|---:|---|---|---:|---|---:|---|---:|---:|");

    let mut groups: BTreeMap<(usize, u64), Vec<(usize, u64, u64, u64, Run)>> = BTreeMap::new();
    for (cell, &glyph) in seed.iter().enumerate() {
        for k in 0..2 * D + 3 {
            let place = 5u64.pow(k as u32);
            let old = glyph / place % 5;
            for new in (0..5).filter(|&d| d != old) {
                let mutated = glyph - old * place + new * place;
                let mut variant = seed.to_vec();
                variant[cell] = mutated;
                let rep = HyperGlyph::<D>::decode(mutated).canonical_id();
                groups.entry((cell, rep)).or_default().push((k, old, new, mutated, run::<D>(&variant)));
            }
        }
    }

    let (mut variants, mut neutral, mut same_log, mut split_groups) = (0, 0, 0, 0);
    for ((cell, rep), members) in &groups {
        let own_rep = *rep == HyperGlyph::<D>::decode(seed[*cell]).canonical_id();
        split_groups += usize::from(members.iter().any(|m| m.4.log != members[0].4.log));
        for (k, old, new, mutated, r) in members {
            variants += 1;
            neutral += usize::from(own_rep);
            same_log += usize::from(r.log == base.log && r.halted == base.halted);
            // Tick of the first splice that differs, or where one log stops while the other continues.
            let diverge = r
                .log
                .iter()
                .zip(&base.log)
                .find(|(a, b)| a != b)
                .map(|(a, b)| a.0.min(b.0))
                .or_else(|| r.log.get(base.log.len()).or(base.log.get(r.log.len())).map(|e| e.0))
                .or((r.halted != base.halted).then_some(r.reads.min(base.reads)))
                .map_or("—".to_string(), |t| t.to_string());
            let marker = if own_rep { " (seed's)" } else { "" };
            println!(
                "| {cell} | {rep}{marker} | {} | {old} → {new} | {mutated} | {} | {} | {:?} | {} | {diverge} |",
                digit_name::<D>(*k),
                if r.halted { "yes" } else { "no" },
                r.reads,
                r.shape,
                r.splices
            );
        }
    }
    println!(
        "\n{variants} variants in {} groups. {neutral} keep the seed glyph's local representative. \
         {same_log} reproduce the seed's splice log exactly through {TICKS} reads. \
         {split_groups} groups contain variants with different splice logs.\n",
        groups.len()
    );
}

fn main() {
    println!("# One-digit neighbors of the proven seeds\n");
    println!("Horizon: {TICKS} reads. Every variant is run once, then reversed to its seed shape.\n");
    table::<2>("Folio", &[34, 895, 6436, 34]);
    table::<3>("Codex", &[31_321, 802_934, 125_300, 0, 0, 0, 0, 0]);
}
