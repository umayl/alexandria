//! Two readers on one `Book<2>`, with every rule taken from the engine (`run_observed` in
//! `src/hyper.rs`).
//!
//! - Each reader keeps a flat address that starts at 0 and advances by one per tick. As in the
//!   engine, insertions never move a flat address; the reader's row and column are recomputed
//!   from the current shape. So no coordinate is shifted by hand.
//! - Each reader has its own `(last_pass, last_fail)`, both starting at the glyph at the origin.
//! - Within a tick, reader 0 moves first, then reader 1. Sub-tick `s = tick * K + id`, and an
//!   inserted slice is born at `s + 1`, so later splices show over earlier ones as in the engine.
//!   With `K = 1` this is the engine exactly, which `one_reader_is_the_engine` checks.
//! - The log records `(tick, reader, axis, index)` and `rewind` removes slices newest first.
//!
//! Nothing here is supplied except `K = 2`. The consequences follow from the engine:
//! both readers always read the same flat address, and because gates never read registers,
//! reader 1 can only fail where reader 0 has just inserted a slice. `run` asserts this.
//! So reader 1's row at a firing is fixed by reader 0's state, and the pair cannot carry a
//! second independent `w - r`.
//!
//! Measured on the square seed and widened seeds (`main`): with one reader, `w - r` at column
//! insertions is constant or only rises. With two, it only falls, because reader 1 adds rows.
//! The second reader reverses the counter's direction; it does not make it two-way.
//!
//! `cargo run --release --example reader_models`

use alexandria::hyper::{fast_gate_pass, splice_fill, Folio, HyperGlyph};

const TICKS: usize = 3_000;
const SQUARE: [u64; 4] = [34, 895, 6436, 34];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Splice {
    tick: usize,
    reader: usize,
    axis: usize,
    index: usize,
}

struct Reader {
    flat: usize,
    last_pass: u64,
    last_fail: u64,
    live: bool,
}

struct Run {
    book: Folio,
    log: Vec<Splice>,
    #[cfg_attr(not(test), allow(dead_code))]
    ticks: usize,
    halted: bool,
    /// Ticks where reader 1 read a different cell from reader 0.
    moved: usize,
    /// `w - r` at each column insertion by reader 0, in the shape before the insertion.
    gaps: Vec<isize>,
}

fn coords(shape: [usize; 2], flat: usize) -> [usize; 2] {
    [flat / shape[1], flat % shape[1]]
}

/// One read by one reader. Returns whether it inserted a slice.
fn read(book: &mut Folio, r: &mut Reader, tick: usize, id: usize, k: usize, log: &mut Vec<Splice>) -> bool {
    let at = coords(book.shape, r.flat);
    let curr = book.get(&at);
    let hg = HyperGlyph::<2>::decode(curr);
    let mut failed = None;
    for axis in 0..2 {
        let mut nb = at;
        nb[axis] = nb[axis].saturating_sub(1);
        let nb_id = book.get(&nb);
        if failed.is_none() && !fast_gate_pass(hg.gates[axis], hg.v, HyperGlyph::<2>::decode(nb_id).v) {
            failed = Some((axis, nb_id));
        }
    }
    r.flat += 1;
    match failed {
        Some((axis, back)) => {
            let fill = splice_fill(&hg, back, r.last_pass, r.last_fail);
            r.last_fail = curr;
            let index = (at[axis] + hg.offsets[axis] as usize).min(book.shape[axis]);
            book.insert_hyperplane(axis, index, fill, tick * k + id + 1);
            log.push(Splice { tick, reader: id, axis, index });
            true
        }
        None => {
            r.last_pass = curr;
            false
        }
    }
}

fn run(shape: [usize; 2], cells: &[u64], k: usize, ticks: usize) -> Run {
    let mut book = Folio::new(shape, cells.to_vec());
    let origin = book.get(&[0, 0]);
    let mut readers: Vec<Reader> =
        (0..k).map(|_| Reader { flat: 0, last_pass: origin, last_fail: origin, live: true }).collect();
    let mut log = Vec::new();
    let mut moved = 0;
    let mut gaps = Vec::new();
    let mut tick = 0;
    while tick < ticks {
        let total = book.total_cells();
        for r in readers.iter_mut() {
            r.live &= r.flat < total;
        }
        if !readers.iter().any(|r| r.live) {
            break;
        }
        let mut first: Option<([usize; 2], bool)> = None;
        for (id, r) in readers.iter_mut().enumerate() {
            if !r.live || r.flat >= book.total_cells() {
                r.live = false;
                continue;
            }
            let at = coords(book.shape, r.flat);
            let width = book.shape[1];
            let spliced = read(&mut book, r, tick, id, k, &mut log);
            if id == 0 && spliced && log.last().is_some_and(|s| s.axis == 1) {
                gaps.push(width as isize - at[0] as isize);
            }
            match first {
                None => first = Some((at, spliced)),
                Some((at0, spliced0)) => {
                    // Gates ignore registers: same cell in an unchanged grid gives the same verdict.
                    assert!(spliced0 || !spliced, "reader {id} failed where reader 0 passed at tick {tick}");
                    if at != at0 {
                        moved += 1;
                    }
                }
            }
        }
        tick += 1;
    }
    let addresses: Vec<usize> = readers.iter().map(|r| r.flat).collect();
    assert!(addresses.windows(2).all(|w| w[0] == w[1]), "readers separated: {addresses:?}");
    let halted = readers.iter().all(|r| r.flat >= book.total_cells());
    Run { book, log, ticks: tick, halted, moved, gaps }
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

fn range(g: &[isize]) -> String {
    match (g.iter().min(), g.iter().max()) {
        (Some(a), Some(b)) => format!("{a}..{b}"),
        _ => "-".into(),
    }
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

fn main() {
    println!("K = 2 against K = 1, {TICKS} ticks. 'moved' = ticks where reader 1 read another cell.\n");
    println!("| seed | K=1 splices | K=1 shape | K=1 w-r | K=2 splices (reader 1) | K=2 shape | K=2 w-r | w-r rises, falls | moved | rewinds |");
    println!("|---|---:|---|---|---:|---|---|---|---:|---|");
    let mut cases: Vec<(String, [usize; 2], Vec<u64>)> = vec![("square 2x2".into(), [2, 2], SQUARE.to_vec())];
    for (h, w) in [(3, 3), (3, 5), (4, 3), (5, 3), (3, 4), (4, 6)] {
        cases.push((format!("widened {h}x{w}"), [h, w], widened(h, w)));
    }
    for (name, shape, cells) in &cases {
        let one = run(*shape, cells, 1, TICKS);
        let mut two = run(*shape, cells, 2, TICKS);
        let second = two.log.iter().filter(|s| s.reader == 1).count();
        let (shape2, splices2, moved) = (two.book.shape, two.log.len(), two.moved);
        let steps = |g: &[isize]| {
            let up = g.windows(2).filter(|p| p[1] > p[0]).count();
            let down = g.windows(2).filter(|p| p[1] < p[0]).count();
            (up, down)
        };
        let (up, down) = steps(&two.gaps);
        rewind(&mut two);
        println!(
            "| {name} | {} | {:?} | {} | {splices2} ({second}) | {shape2:?} | {} | {up}, {down} | {moved} | {} |",
            one.log.len(),
            one.book.shape,
            range(&one.gaps),
            range(&two.gaps),
            restored(&two, *shape, cells)
        );
    }

    let (mut halts, mut halts2, mut differ, mut second_total, mut all_rewind) = (0, 0, 0, 0, true);
    let ms = mutants(&SQUARE);
    for m in &ms {
        let one = run([2, 2], m, 1, TICKS);
        let mut two = run([2, 2], m, 2, TICKS);
        halts += one.halted as usize;
        halts2 += two.halted as usize;
        second_total += two.log.iter().filter(|s| s.reader == 1).count();
        let own: Vec<(usize, usize, usize)> =
            two.log.iter().filter(|s| s.reader == 0).map(|s| (s.tick, s.axis, s.index)).collect();
        let base: Vec<(usize, usize, usize)> = one.log.iter().map(|s| (s.tick, s.axis, s.index)).collect();
        differ += (own != base) as usize;
        rewind(&mut two);
        all_rewind &= restored(&two, [2, 2], m);
    }
    println!(
        "\n{} one-digit mutants of the square seed: halting K=1 {halts}, K=2 {halts2}; \
         reader-0 log differs from K=1 in {differ}; reader-1 splices {second_total}; all rewind: {all_rewind}",
        ms.len()
    );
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
    fn one_reader_is_the_engine() {
        for (shape, cells) in seeds() {
            let ours = run(shape, &cells, 1, 1_000);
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

    #[test]
    fn two_readers_rewind_to_the_seed() {
        for (shape, cells) in seeds() {
            let mut two = run(shape, &cells, 2, 1_000);
            rewind(&mut two);
            assert!(restored(&two, shape, &cells), "{cells:?}");
        }
    }
}
