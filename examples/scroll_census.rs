use alexandria::{Scroll, RULE_SPACE};
use std::collections::hash_map::{Entry, HashMap};

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Halt { ticks: usize },
    Cycle { start: usize, period: usize },
}

fn classify(scroll: &mut Scroll) -> Outcome {
    let mut seen = HashMap::new();
    while scroll.reader < scroll.glyphs.len() {
        // A splice at offset zero makes the inserted glyph the next backward neighbor.
        let back = scroll.glyphs[scroll.reader.saturating_sub(1)];
        let unread = scroll.glyphs[scroll.reader..].to_vec();
        match seen.entry((back, scroll.last_pass, scroll.last_fail, unread)) {
            Entry::Occupied(entry) => {
                let start = *entry.get();
                return Outcome::Cycle {
                    start,
                    period: scroll.ticks - start,
                };
            }
            Entry::Vacant(entry) => entry.insert(scroll.ticks),
        };
        scroll.step();
    }
    Outcome::Halt {
        ticks: scroll.ticks,
    }
}

fn census(n: usize, seeds: impl Iterator<Item = Vec<u16>>) {
    let (mut halted, mut cycling) = (0usize, 0usize);
    let mut longest_halt = (0, Vec::new());
    let mut longest_cycle = (0, Vec::new());
    for seed in seeds {
        let initial = Scroll::from_glyphs(seed);
        let mut scroll = initial.clone();
        match classify(&mut scroll) {
            Outcome::Halt { ticks } => {
                halted += 1;
                if ticks > longest_halt.0 {
                    longest_halt = (ticks, initial.glyphs.clone());
                }
            }
            Outcome::Cycle { period, .. } => {
                cycling += 1;
                if period > longest_cycle.0 {
                    longest_cycle = (period, initial.glyphs.clone());
                }
            }
        }
        scroll.reverse_all();
        assert_eq!(scroll, initial);
    }
    assert_eq!(halted + cycling, RULE_SPACE.pow(n as u32));
    println!(
        "N={n}: halted={halted}, cycling={cycling}, rewound={}",
        halted + cycling
    );
    println!("  longest halt (ticks, seed): {longest_halt:?}");
    println!("  longest frontier cycle (period, seed): {longest_cycle:?}");
}

fn main() {
    let alphabet = 0..RULE_SPACE as u16;
    census(1, alphabet.clone().map(|a| vec![a]));
    census(
        2,
        alphabet
            .clone()
            .flat_map(|a| alphabet.clone().map(move |b| vec![a, b])),
    );
}

#[test]
fn distinguishes_insertions_at_the_reader_from_a_repeated_frontier() {
    let mut halting = Scroll::from_glyphs(vec![110]);
    assert_eq!(classify(&mut halting), Outcome::Halt { ticks: 2 });
    assert_eq!(halting.glyphs, [221, 110]);

    let mut cycling = Scroll::from_glyphs(vec![10]);
    assert_eq!(
        classify(&mut cycling),
        Outcome::Cycle {
            start: 0,
            period: 1
        }
    );
}

#[test]
fn orbit_120_visits_every_glyph_without_consuming_the_suffix() {
    let seed = [120, 110, 9];
    let mut scroll = Scroll::from_glyphs(seed.to_vec());
    assert_eq!(scroll.run(RULE_SPACE), (RULE_SPACE, false));
    assert_eq!(&scroll.glyphs[scroll.reader..], seed);
    for t in 1..=RULE_SPACE {
        assert_eq!(scroll.glyphs[t - 1] as usize, (120 + 121 * t) % RULE_SPACE);
    }
    let mut fresh = Scroll::from_glyphs(seed.to_vec());
    assert_eq!(
        classify(&mut fresh),
        Outcome::Cycle {
            start: 0,
            period: RULE_SPACE
        }
    );
}
