//! Readers on one `Book<2>`, built from configurable parts.
//!
//! **Taken from the engine** (`run_observed` in `src/hyper.rs`):
//! - A reader keeps a flat address starting at 0. Insertions never move it; its row and column
//!   are recomputed from the current shape, so `Wrap.lean`'s landing law holds for every reader.
//! - Gates, fills, insertion indices and register updates are the engine's.
//! - Within a tick, readers move in order `0..K`. Sub-tick `s = tick * K + id`; an inserted slice
//!   is born at `s + 1`, so later splices show over earlier ones. One default reader is the
//!   engine exactly (`one_default_reader_is_the_engine`).
//! - The log records `(tick, reader, axis, index)`; `rewind` removes slices newest first.
//!
//! **Supplied here, not derived.** Every knob below is a new rule of motion. A result that
//! depends on one is about the modified machine, not about `Book<2>`.
//! - `ValenceFilter`: a reader whose filter rejects the cell's `v` moves on by one without
//!   reading. The skip uses up that reader's tick and leaves its registers alone.
//! - `AxisLock`: only the allowed axis's gate is evaluated; the other counts as passing.
//! - `StrideMode::PhaseStride`: after a pass the address advances by `1 + omega`. `omega` is a
//!   digit the glyph already carries, but the engine uses it only when `a = 4`.
//! - Register seed: a reader may start with both registers set to a given glyph instead of the
//!   origin glyph. `120` is a 1D glyph read as a 2D one.
//! - The ensembles in `ensembles()` are hand-picked.
//!
//! **Measured per reader** at each column insertion it makes: `w - r` with `w` the width before
//! the insertion, and the side of `w + 2 <= r + o` (`rereads_new_column`). A reader is *two-way*
//! if its `w - r` both rises and falls within the run. That is necessary for a decrementable
//! counter, not sufficient, and no finite run shows two counters are independent.
//!
//! **Result at 1,000 ticks** over 18 single readers and 4 ensembles, on the square seed, its 48
//! widened seeds and its 112 one-digit mutants (3,542 runs, all rewound to their seeds): no run
//! has two two-way readers, and no reader crosses `w + 2 <= r + o` in both directions. Ten runs
//! have one two-way reader, and in each its `w - r` falls exactly once, early, then only rises.
//! `PhaseStride` splits one `canonical_id` group, as expected: it reads `omega`, which
//! `canonical_id` drops when `a != 4`.
//!
//! `cargo run --release --example reader_models`

use alexandria::hyper::{fast_gate_pass, splice_fill, Folio, HyperGlyph};
use std::collections::BTreeMap;

const TICKS: usize = 1_000;
const SQUARE: [u64; 4] = [34, 895, 6436, 34];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ValenceFilter {
    Any,
    EvenOnly,
    OddOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AxisLock {
    Natural,
    RowOnly,
    ColOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StrideMode {
    FixedOne,
    PhaseStride,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Config {
    filter: ValenceFilter,
    lock: AxisLock,
    stride: StrideMode,
    register: Option<u64>,
}

const DEFAULT: Config =
    Config { filter: ValenceFilter::Any, lock: AxisLock::Natural, stride: StrideMode::FixedOne, register: None };

impl ValenceFilter {
    fn admits(self, v: u8) -> bool {
        match self {
            Self::Any => true,
            Self::EvenOnly => v % 2 == 0,
            Self::OddOnly => v % 2 == 1,
        }
    }
}

impl AxisLock {
    fn allows(self, axis: usize) -> bool {
        match self {
            Self::Natural => true,
            Self::RowOnly => axis == 0,
            Self::ColOnly => axis == 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Splice {
    tick: usize,
    reader: usize,
    axis: usize,
    index: usize,
}

struct Reader {
    cfg: Config,
    flat: usize,
    last_pass: u64,
    last_fail: u64,
    /// `w - r` at each of this reader's column insertions.
    gaps: Vec<isize>,
    /// Whether `w + 2 <= r + o` held at each of them.
    sides: Vec<bool>,
}

impl Reader {
    fn two_way(&self) -> bool {
        let rise = self.gaps.windows(2).any(|p| p[1] > p[0]);
        let fall = self.gaps.windows(2).any(|p| p[1] < p[0]);
        rise && fall
    }

    fn crosses_both_ways(&self) -> bool {
        let up = self.sides.windows(2).any(|p| !p[0] && p[1]);
        let down = self.sides.windows(2).any(|p| p[0] && !p[1]);
        up && down
    }
}

struct Run {
    book: Folio,
    readers: Vec<Reader>,
    log: Vec<Splice>,
    #[cfg_attr(not(test), allow(dead_code))]
    ticks: usize,
    halted: bool,
}

fn coords(shape: [usize; 2], flat: usize) -> [usize; 2] {
    [flat / shape[1], flat % shape[1]]
}

fn read(book: &mut Folio, r: &mut Reader, tick: usize, id: usize, k: usize, log: &mut Vec<Splice>) {
    let at = coords(book.shape, r.flat);
    let curr = book.get(&at);
    let hg = HyperGlyph::<2>::decode(curr);
    if !r.cfg.filter.admits(hg.v) {
        r.flat += 1;
        return;
    }
    let mut failed = None;
    for axis in (0..2).filter(|&a| r.cfg.lock.allows(a)) {
        let mut nb = at;
        nb[axis] = nb[axis].saturating_sub(1);
        let nb_id = book.get(&nb);
        if failed.is_none() && !fast_gate_pass(hg.gates[axis], hg.v, HyperGlyph::<2>::decode(nb_id).v) {
            failed = Some((axis, nb_id));
        }
    }
    match failed {
        Some((axis, back)) => {
            let fill = splice_fill(&hg, back, r.last_pass, r.last_fail);
            r.last_fail = curr;
            let index = (at[axis] + hg.offsets[axis] as usize).min(book.shape[axis]);
            if axis == 1 {
                let (w, row, o) = (book.shape[1], at[0], hg.offsets[1] as usize);
                r.gaps.push(w as isize - row as isize);
                r.sides.push(w + 2 <= row + o);
            }
            book.insert_hyperplane(axis, index, fill, tick * k + id + 1);
            log.push(Splice { tick, reader: id, axis, index });
            r.flat += 1;
        }
        None => {
            r.last_pass = curr;
            r.flat += 1 + match r.cfg.stride {
                StrideMode::FixedOne => 0,
                StrideMode::PhaseStride => hg.omega as usize,
            };
        }
    }
}

fn run(shape: [usize; 2], cells: &[u64], configs: &[Config], ticks: usize) -> Run {
    let mut book = Folio::new(shape, cells.to_vec());
    let origin = book.get(&[0, 0]);
    let k = configs.len();
    let mut readers: Vec<Reader> = configs
        .iter()
        .map(|&cfg| {
            let reg = cfg.register.unwrap_or(origin);
            Reader { cfg, flat: 0, last_pass: reg, last_fail: reg, gaps: Vec::new(), sides: Vec::new() }
        })
        .collect();
    let mut log = Vec::new();
    let mut tick = 0;
    while tick < ticks && readers.iter().any(|r| r.flat < book.total_cells()) {
        for (id, r) in readers.iter_mut().enumerate() {
            if r.flat < book.total_cells() {
                read(&mut book, r, tick, id, k, &mut log);
            }
        }
        tick += 1;
    }
    let halted = readers.iter().all(|r| r.flat >= book.total_cells());
    Run { book, readers, log, ticks: tick, halted }
}

fn rewind(run: &mut Run) {
    while let Some(s) = run.log.pop() {
        run.book.remove_hyperplane(s.axis, s.index);
    }
}

fn restored(run: &Run, shape: [usize; 2], cells: &[u64]) -> bool {
    run.book.shape == shape
        && cells.iter().enumerate().all(|(i, &g)| run.book.get(&[i / shape[1], i % shape[1]]) == g)
}

fn widened(h: usize, w: usize) -> Vec<u64> {
    let mut cells = vec![34u64; h * w];
    cells[1] = 895;
    cells[(h - 1) * w] = 6436;
    cells
}

/// Every seed that differs from `seed` in one base-5 digit of one glyph.
fn mutants(seed: &[u64]) -> Vec<Vec<u64>> {
    let digits = 2 * 2 + 3;
    let mut out = Vec::new();
    for cell in 0..seed.len() {
        for d in 0..digits {
            let place = 5u64.pow(d as u32);
            let digit = seed[cell] / place % 5;
            for new in (0..5).filter(|&x| x != digit) {
                let mut m = seed.to_vec();
                m[cell] = seed[cell] - digit * place + new * place;
                out.push(m);
            }
        }
    }
    out
}

fn singles() -> Vec<(String, Vec<Config>)> {
    let mut out = Vec::new();
    for filter in [ValenceFilter::Any, ValenceFilter::EvenOnly, ValenceFilter::OddOnly] {
        for lock in [AxisLock::Natural, AxisLock::RowOnly, AxisLock::ColOnly] {
            for stride in [StrideMode::FixedOne, StrideMode::PhaseStride] {
                let cfg = Config { filter, lock, stride, register: None };
                out.push((format!("{filter:?}/{lock:?}/{stride:?}"), vec![cfg]));
            }
        }
    }
    out
}

fn ensembles() -> Vec<(String, Vec<Config>)> {
    let lock = |lock| Config { lock, ..DEFAULT };
    let parity_axis = |filter, lock| Config { filter, lock, ..DEFAULT };
    vec![
        ("K2 twins".into(), vec![DEFAULT; 2]),
        ("K2 Row+Col".into(), vec![lock(AxisLock::RowOnly), lock(AxisLock::ColOnly)]),
        (
            "K4 parity x axis".into(),
            vec![
                parity_axis(ValenceFilter::EvenOnly, AxisLock::RowOnly),
                parity_axis(ValenceFilter::EvenOnly, AxisLock::ColOnly),
                parity_axis(ValenceFilter::OddOnly, AxisLock::RowOnly),
                parity_axis(ValenceFilter::OddOnly, AxisLock::ColOnly),
            ],
        ),
        (
            "K4 registers 34/895/6436/120".into(),
            [34, 895, 6436, 120].iter().map(|&g| Config { register: Some(g), ..DEFAULT }).collect(),
        ),
    ]
}

#[derive(Default)]
struct Tally {
    runs: usize,
    halted: usize,
    max_ratio: f64,
    two_way: usize,
    two_counters: usize,
    crossing: usize,
    rewound: usize,
}

impl Tally {
    /// Runs, records, rewinds and checks one seed; returns `(halted, final shape)`.
    fn add(&mut self, shape: [usize; 2], cells: &[u64], configs: &[Config]) -> (bool, [usize; 2]) {
        let mut r = run(shape, cells, configs, TICKS);
        let ways = r.readers.iter().filter(|x| x.two_way()).count();
        self.runs += 1;
        self.halted += r.halted as usize;
        let ratio = r.book.total_cells() as f64 / (shape[0] * shape[1]) as f64;
        self.max_ratio = self.max_ratio.max(ratio);
        self.two_way += (ways >= 1) as usize;
        self.two_counters += (ways >= 2) as usize;
        self.crossing += r.readers.iter().any(|x| x.crosses_both_ways()) as usize;
        let out = (r.halted, r.book.shape);
        rewind(&mut r);
        self.rewound += restored(&r, shape, cells) as usize;
        out
    }

    fn cells(&self) -> String {
        format!(
            "{}/{} | {:.1} | {} | {} | {} | {}/{}",
            self.halted, self.runs, self.max_ratio, self.two_way, self.two_counters, self.crossing, self.rewound, self.runs
        )
    }
}

fn main() {
    let family: Vec<([usize; 2], Vec<u64>)> =
        (2..=7).flat_map(|h| (2..=9).map(move |w| ([h, w], widened(h, w)))).collect();
    let ms = mutants(&SQUARE);
    let mut groups: BTreeMap<Vec<u64>, Vec<usize>> = BTreeMap::new();
    for (i, m) in ms.iter().enumerate() {
        let key = m.iter().map(|&g| HyperGlyph::<2>::decode(g).canonical_id()).collect();
        groups.entry(key).or_default().push(i);
    }

    println!("{TICKS} ticks. Each seed set: halted | max cells/seed cells | runs with a two-way reader |");
    println!("runs with two two-way readers | runs crossing w+2<=r+o both ways | rewound.");
    println!(
        "Mutants: {} in {} canonical_id groups; split = groups whose members differ in halting or final shape.\n",
        ms.len(),
        groups.len()
    );
    let head = "halted | ratio | 2-way | two 2-way | crossing | rewound";
    println!("| readers | square shape | {head} | {head} | {head} | split |");
    println!("|---|---|{}---:|", "---|".repeat(18));
    for (name, configs) in singles().into_iter().chain(ensembles()) {
        let mut sq = Tally::default();
        let (_, square) = sq.add([2, 2], &SQUARE, &configs);
        let mut fam = Tally::default();
        for (shape, cells) in &family {
            fam.add(*shape, cells, &configs);
        }
        let mut mt = Tally::default();
        let outcomes: Vec<(bool, [usize; 2])> = ms.iter().map(|m| mt.add([2, 2], m, &configs)).collect();
        let split = groups.values().filter(|g| g.iter().any(|&i| outcomes[i] != outcomes[g[0]])).count();
        println!("| {name} | {square:?} | {} | {} | {} | {split} |", sq.cells(), fam.cells(), mt.cells());
    }

    println!("\nMutants with a two-way reader: per reader, column insertions, rises, falls, w-r range.");
    for (name, configs) in singles().into_iter().chain(ensembles()) {
        for m in &ms {
            let r = run([2, 2], m, &configs, TICKS);
            if !r.readers.iter().any(|x| x.two_way()) {
                continue;
            }
            let cell = (0..4).find(|&i| m[i] != SQUARE[i]).unwrap();
            let per: Vec<String> = r
                .readers
                .iter()
                .map(|x| {
                    let rises = x.gaps.windows(2).filter(|p| p[1] > p[0]).count();
                    let falls = x.gaps.windows(2).filter(|p| p[1] < p[0]).count();
                    let lo = x.gaps.iter().min().copied().unwrap_or(0);
                    let hi = x.gaps.iter().max().copied().unwrap_or(0);
                    format!("{} {rises} {falls} {lo}..{hi}", x.gaps.len())
                })
                .collect();
            println!("- {name}, cell {cell} {} -> {}: {}", SQUARE[cell], m[cell], per.join(" | "));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seeds() -> Vec<([usize; 2], Vec<u64>)> {
        let mut s = vec![([2, 2], SQUARE.to_vec())];
        for h in 2..=4 {
            for w in 2..=6 {
                s.push(([h, w], widened(h, w)));
            }
        }
        s.extend(mutants(&SQUARE).into_iter().map(|m| ([2, 2], m)));
        s
    }

    #[test]
    fn one_default_reader_is_the_engine() {
        for (shape, cells) in seeds() {
            let ours = run(shape, &cells, &[DEFAULT], 1_000);
            let mut engine = Folio::new(shape, cells.clone());
            let (ticks, halted) = engine.run(1_000);
            assert_eq!((ours.ticks, ours.halted), (ticks, halted), "{cells:?}");
            let log: Vec<_> = ours.log.iter().map(|s| (s.tick, s.axis, s.index)).collect();
            let want: Vec<_> = engine.deltas.iter().map(|d| (d.tick, d.axis, d.insert_idx)).collect();
            assert_eq!(log, want, "{cells:?}");
            assert_eq!(ours.book.axis_spans, engine.axis_spans, "{cells:?}");
            assert_eq!(ours.book.overrides, engine.overrides, "{cells:?}");
        }
    }

    /// Gates ignore registers, so a twin fails only where the reader before it just spliced.
    #[test]
    fn a_twin_fails_only_after_the_other_splices() {
        for (shape, cells) in seeds() {
            let r = run(shape, &cells, &[DEFAULT; 2], 1_000);
            for s in r.log.iter().filter(|s| s.reader == 1) {
                assert!(r.log.iter().any(|t| t.reader == 0 && t.tick == s.tick), "{cells:?}");
            }
        }
    }

    #[test]
    fn every_configuration_rewinds_to_the_seed() {
        for (_, configs) in singles().into_iter().chain(ensembles()) {
            for (shape, cells) in seeds() {
                let mut r = run(shape, &cells, &configs, 300);
                rewind(&mut r);
                assert!(restored(&r, shape, &cells), "{configs:?} {cells:?}");
            }
        }
    }
}
