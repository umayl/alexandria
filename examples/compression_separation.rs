//! Compression of the Folio square stream against the constant Scroll stream.
//!
//! Bit at tick t is the valence parity (`glyph % 5 % 2`) of the glyph read at tick t.
//! Each seed is run once for the largest requested T; smaller T use the prefix of that run,
//! which is the same stream a shorter run would produce.
//!
//! `GrammarAnalyzer` in `src/lib.rs` stops after 128 rules, so this example carries its own
//! uncapped Re-Pair: repeatedly replace the most frequent adjacent pair (non-overlapping
//! count, ties broken by the smaller pair) until no pair occurs twice.
//!
//! Usage: `cargo run --release --example compression_separation [max_T] [scroll_max_T]`.
//! The Scroll `[120]` engine run is quadratic (its reads walk a span list that grows by one
//! per tick), so `scroll_max_T` can stop it early; rows beyond it print `not run`.

use alexandria::hyper::{Folio, Scroll};
use std::collections::HashMap;
use std::time::Instant;

fn stream<const D: usize>(
    mut book: alexandria::hyper::Book<D>,
    ticks: usize,
) -> (Vec<u8>, f64) {
    let start = Instant::now();
    let mut bits = Vec::with_capacity(ticks);
    book.run_observed(ticks, |_, glyph| bits.push((glyph % 5 % 2) as u8));
    (bits, start.elapsed().as_secs_f64())
}

fn is_square_marker(t: usize) -> bool {
    let k = (t as f64).sqrt() as usize;
    (k.saturating_sub(1)..=k + 1).any(|k| k >= 2 && k * k == t)
}

/// Non-self-referential LZ77: each factor is the longest prefix of the remainder that is a
/// substring of the text before the factor; a zero-length match is one literal.
fn lz77_factors(s: &[u8]) -> usize {
    let mut sam = Sam::new(s.len());
    let (mut i, mut factors) = (0, 0);
    while i < s.len() {
        let (mut state, mut len) = (0usize, 0usize);
        while i + len < s.len() {
            match sam.next[state][s[i + len] as usize] {
                u32::MAX => break,
                n => {
                    state = n as usize;
                    len += 1;
                }
            }
        }
        for &c in &s[i..i + len.max(1)] {
            sam.extend(c);
        }
        i += len.max(1);
        factors += 1;
    }
    factors
}

struct Sam {
    next: Vec<[u32; 2]>,
    link: Vec<u32>,
    len: Vec<usize>,
    last: usize,
}

impl Sam {
    fn new(n: usize) -> Self {
        let mut sam = Sam {
            next: Vec::with_capacity(2 * n + 1),
            link: Vec::with_capacity(2 * n + 1),
            len: Vec::with_capacity(2 * n + 1),
            last: 0,
        };
        sam.push(0, u32::MAX, [u32::MAX; 2]);
        sam
    }

    fn push(&mut self, len: usize, link: u32, next: [u32; 2]) -> usize {
        self.next.push(next);
        self.link.push(link);
        self.len.push(len);
        self.next.len() - 1
    }

    fn extend(&mut self, c: u8) {
        let c = c as usize;
        let cur = self.push(self.len[self.last] + 1, 0, [u32::MAX; 2]);
        let mut p = self.last as u32;
        while p != u32::MAX && self.next[p as usize][c] == u32::MAX {
            self.next[p as usize][c] = cur as u32;
            p = self.link[p as usize];
        }
        if p != u32::MAX {
            let q = self.next[p as usize][c] as usize;
            if self.len[p as usize] + 1 == self.len[q] {
                self.link[cur] = q as u32;
            } else {
                let clone = self.push(self.len[p as usize] + 1, self.link[q], self.next[q]);
                while p != u32::MAX && self.next[p as usize][c] == q as u32 {
                    self.next[p as usize][c] = clone as u32;
                    p = self.link[p as usize];
                }
                self.link[q] = clone as u32;
                self.link[cur] = clone as u32;
            }
        }
        self.last = cur;
    }
}

/// LZ78 phrase count; a trailing phrase already in the dictionary still counts as one.
fn lz78_phrases(s: &[u8]) -> usize {
    let mut trie: Vec<[u32; 2]> = vec![[u32::MAX; 2]];
    let (mut node, mut phrases) = (0usize, 0usize);
    for &c in s {
        match trie[node][c as usize] {
            u32::MAX => {
                trie[node][c as usize] = trie.len() as u32;
                trie.push([u32::MAX; 2]);
                phrases += 1;
                node = 0;
            }
            n => node = n as usize,
        }
    }
    phrases + usize::from(node != 0)
}

/// Uncapped Re-Pair; returns (rules, final sequence length).
fn re_pair(s: &[u8]) -> (usize, usize) {
    let mut seq: Vec<u32> = s.iter().map(|&b| b as u32).collect();
    let mut next_sym = 2u32;
    let mut rules = 0;
    loop {
        let mut counts: HashMap<(u32, u32), usize> = HashMap::new();
        let mut last_counted = usize::MAX;
        for i in 0..seq.len().saturating_sub(1) {
            let pair = (seq[i], seq[i + 1]);
            if pair.0 == pair.1 && i > 0 && last_counted == i - 1 && seq[i - 1] == pair.0 {
                continue;
            }
            *counts.entry(pair).or_insert(0) += 1;
            last_counted = i;
        }
        let best = counts
            .into_iter()
            .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)));
        let Some((pair, count)) = best else { break };
        if count < 2 {
            break;
        }
        let mut out = Vec::with_capacity(seq.len());
        let mut i = 0;
        while i < seq.len() {
            if i + 1 < seq.len() && (seq[i], seq[i + 1]) == pair {
                out.push(next_sym);
                i += 2;
            } else {
                out.push(seq[i]);
                i += 1;
            }
        }
        seq = out;
        next_sym += 1;
        rules += 1;
    }
    (rules, seq.len())
}

fn square_blocks(s: &[u8]) -> usize {
    s.iter().filter(|&&b| b == 1).count().saturating_sub(1)
}

fn main() {
    let max_t: usize = std::env::args()
        .nth(1)
        .map(|a| a.parse().expect("max_T must be an integer"))
        .unwrap_or(1_000_000);
    let sizes: Vec<usize> = [1_000, 10_000, 100_000, 1_000_000]
        .into_iter()
        .filter(|&t| t <= max_t)
        .collect();
    let top = *sizes.last().expect("max_T must be at least 1000");
    let scroll_top = std::env::args()
        .nth(2)
        .map(|a| a.parse::<usize>().expect("scroll_max_T must be an integer"))
        .map_or(top, |s| s.min(top));

    let folio = Folio::from_nd_cube(2, vec![34, 895, 6436, 34]);
    let (folio_bits, folio_secs) = stream(folio, top);
    assert_eq!(folio_bits.len(), top, "Folio halted early");
    for (t, &b) in folio_bits.iter().enumerate() {
        assert_eq!(b == 1, is_square_marker(t), "Folio bit at tick {t}");
    }
    eprintln!("Folio [34, 895, 6436, 34]: {top} ticks in {folio_secs:.2}s");

    let scroll = Scroll::new([1], vec![120]);
    let (scroll_bits, scroll_secs) = stream(scroll, scroll_top);
    assert_eq!(scroll_bits.len(), scroll_top, "Scroll halted early");
    assert!(scroll_bits.iter().all(|&b| b == 0), "Scroll stream is not constant");
    eprintln!("Scroll [120]: {scroll_top} ticks in {scroll_secs:.2}s");

    println!("| seed | seed glyphs | T | sqrt(T) | log2(T) | Re-Pair rules | Re-Pair final length | LZ77 factors | LZ78 phrases | square blocks |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    for &t in &sizes {
        for (name, glyphs, bits) in [
            ("Folio [34, 895, 6436, 34]", 4, &folio_bits),
            ("Scroll [120]", 1, &scroll_bits),
        ] {
            if t > bits.len() {
                println!("| {name} | {glyphs} | {t} | {:.1} | {:.1} | not run | not run | not run | not run | - |", (t as f64).sqrt(), (t as f64).log2());
                continue;
            }
            let prefix = &bits[..t];
            let (rules, final_len) = re_pair(prefix);
            let blocks = if glyphs == 4 {
                square_blocks(prefix).to_string()
            } else {
                "-".to_string()
            };
            println!(
                "| {name} | {glyphs} | {t} | {:.1} | {:.1} | {rules} | {final_len} | {} | {} | {blocks} |",
                (t as f64).sqrt(),
                (t as f64).log2(),
                lz77_factors(prefix),
                lz78_phrases(prefix),
            );
        }
    }
}

#[test]
fn compressors_on_hand_checked_strings() {
    let bits = |s: &str| s.bytes().map(|b| b - b'0').collect::<Vec<u8>>();
    // 0|1|01|0101|01: a factor may not overlap itself.
    assert_eq!(lz77_factors(&bits("0101010101")), 5);
    // 0|0|00|000
    assert_eq!(lz77_factors(&bits("0000000")), 4);
    assert_eq!(lz77_factors(&bits("")), 0);
    // 0|1|01|010|11
    assert_eq!(lz78_phrases(&bits("010101011")), 5);
    // 0|00|000|0
    assert_eq!(lz78_phrases(&bits("0000000")), 4);
    // 00000000 -> AAAA -> BB; BB occurs once.
    assert_eq!(re_pair(&bits("00000000")), (2, 2));
    // 000 has one non-overlapping 00: no rule.
    assert_eq!(re_pair(&bits("000")), (0, 3));
    // 0101 -> AA; AA occurs once.
    assert_eq!(re_pair(&bits("0101")), (1, 2));
    assert_eq!(square_blocks(&bits("00001000010000000100")), 2);
    assert!(is_square_marker(4) && is_square_marker(9) && !is_square_marker(1) && !is_square_marker(0));
}
