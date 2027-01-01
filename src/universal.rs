//! Universality investigation for `Folio`.
//!
//! Approach 1 (row insertions only) is closed here by an obstruction. Until a column is
//! inserted, the width is fixed and every inserted row is uniform, because its birth tick beats
//! every original column. A row lands at `min(r + o0, H)`, at most four rows past the reader, and
//! the reader never moves back. So the rows still ahead form a stack that is only touched in its
//! top four entries. The rest of the state is finite: the row above, the current row, the column,
//! and both registers. `RowOnlyFolio` is that pushdown machine. Reachability is decidable for
//! pushdown systems, so a run that never inserts a column cannot be universal. The same argument
//! also decides whether a run ever inserts its first column. `proofs/RowOnly.lean` proves the
//! stack bound for a model of one step.
//!
//! Approach 2 (column insertions) stays open. The reader's flat address equals the tick, so a
//! column inserted at (r, c) sends the next read to column c + 1 - r of the same row, or into the
//! tail of earlier rows when c + 1 < r. Without the wrap, a right-side insertion made under
//! stable conditions traps the reader forever (tested below, not proven). With the wrap it is
//! productive: the proven square seed relies on it.

use crate::hyper::{fast_gate_pass, splice_fill, HyperGlyph};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Seed(usize),
    Uniform(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowOnlyEnd {
    Halted(usize),
    /// Tick whose glyph fails on axis 1; the run leaves the pushdown regime there.
    ColumnInsertion(usize),
    Budget(usize),
}

/// Rows not yet reached, top last. Inserts never go deeper than offset digit 4 allows.
#[derive(Clone, Debug, Default)]
struct Ahead(Vec<Row>);

impl Ahead {
    fn pop(&mut self) -> Option<Row> {
        self.0.pop()
    }

    /// Depth 0 becomes the next row; depths past the bottom clamp to the bottom, matching `min(r + o0, H)`.
    fn insert(&mut self, depth: usize, row: Row) {
        debug_assert!(depth < 4);
        let idx = self.0.len() - depth.min(self.0.len());
        self.0.insert(idx, row);
    }
}

pub struct RowOnlyFolio<'a> {
    seed: &'a [u64],
    width: usize,
    above: Option<Row>,
    current: Row,
    column: usize,
    ahead: Ahead,
    last_pass: u64,
    last_fail: u64,
}

impl<'a> RowOnlyFolio<'a> {
    pub fn new(shape: [usize; 2], seed: &'a [u64]) -> Self {
        assert_eq!(seed.len(), shape[0] * shape[1]);
        assert!(!seed.is_empty());
        Self {
            seed,
            width: shape[1],
            above: None,
            current: Row::Seed(0),
            column: 0,
            ahead: Ahead((1..shape[0]).rev().map(Row::Seed).collect()),
            last_pass: seed[0],
            last_fail: seed[0],
        }
    }

    fn cell(&self, row: Row, column: usize) -> u64 {
        match row {
            Row::Seed(i) => self.seed[i * self.width + column],
            Row::Uniform(id) => id,
        }
    }

    pub fn run_observed(&mut self, max_ticks: usize, mut observe: impl FnMut(usize, u64)) -> RowOnlyEnd {
        let mut ticks = 0;
        while ticks < max_ticks {
            let curr_id = self.cell(self.current, self.column);
            observe(ticks, curr_id);
            let hg = HyperGlyph::<2>::decode(curr_id);
            let up = self.above.map_or(curr_id, |row| self.cell(row, self.column));
            let left = if self.column == 0 { curr_id } else { self.cell(self.current, self.column - 1) };

            if !fast_gate_pass(hg.gates[0], hg.v, HyperGlyph::<2>::decode(up).v) {
                let row = Row::Uniform(splice_fill(&hg, up, self.last_pass, self.last_fail));
                self.last_fail = curr_id;
                match hg.offsets[0] {
                    0 => self.ahead.insert(0, std::mem::replace(&mut self.current, row)),
                    o => self.ahead.insert(o as usize - 1, row),
                }
            } else if !fast_gate_pass(hg.gates[1], hg.v, HyperGlyph::<2>::decode(left).v) {
                return RowOnlyEnd::ColumnInsertion(ticks);
            } else {
                self.last_pass = curr_id;
            }

            ticks += 1;
            self.column += 1;
            if self.column == self.width {
                self.above = Some(self.current);
                match self.ahead.pop() {
                    Some(row) => self.current = row,
                    None => return RowOnlyEnd::Halted(ticks),
                }
                self.column = 0;
            }
        }
        RowOnlyEnd::Budget(ticks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hyper::Folio;

    #[test]
    fn synthesis_arithmetic_and_two_axis_rewind() {
        let alphabet = HyperGlyph::<2>::alphabet_size();
        for start in [0, 560, 78_000, alphabet - 1] {
            let mut glyph = start;
            for step in 0..24 {
                let back = [0, 1, 3124, 78_124][step % 4];
                let mut decoded = HyperGlyph::<2>::decode(glyph);
                // Probe synthesis as an operator, not necessarily a runnable lineage.
                decoded.a = 4;
                let next = splice_fill(&decoded, back, 0, 0);
                let delta = (next + alphabet - glyph) % alphabet;
                assert!((1..=3125).contains(&delta));
                assert_ne!(next, start);
                glyph = next;
            }
        }

        // The first two failures exercise synthesis on different axes.
        let mut book = Folio::new([1, 1], vec![560]);
        assert_eq!(book.run(2), (2, false));
        assert_eq!(book.deltas.iter().map(|d| d.axis).collect::<Vec<_>>(), [0, 1]);
        assert_eq!(book.get(&[1, 0]), 1682);
        assert_eq!(book.get(&[1, 1]), 560);
        book.reverse_all();
        assert_eq!(book.shape, [1, 1]);
        assert_eq!(book.get(&[0, 0]), 560);
    }

    struct XorShift(u64);

    impl XorShift {
        fn below(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }
    }

    /// Rows of one valence with axis-1 gates that pass on equal valences delay the first column insertion.
    fn seed(rng: &mut XorShift, shape: [usize; 2]) -> Vec<u64> {
        let alpha = HyperGlyph::<2>::alphabet_size();
        let mut cells = Vec::with_capacity(shape[0] * shape[1]);
        for _ in 0..shape[0] {
            let v = rng.below(5);
            for _ in 0..shape[1] {
                if rng.below(4) == 0 {
                    cells.push(rng.below(alpha));
                } else {
                    let g1 = [0, 1, 3][rng.below(3) as usize];
                    cells.push(v + 5 * (rng.below(5) + 5 * (g1 + 5 * rng.below(5 * 25 * 5))));
                }
            }
        }
        cells
    }

    #[test]
    fn row_only_folio_runs_are_pushdown_runs() {
        let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
        let (mut rows_inserted, mut halted, mut left_regime) = (0, 0, 0);
        for _ in 0..4000 {
            let shape = [1 + rng.below(4) as usize, 1 + rng.below(4) as usize];
            let cells = seed(&mut rng, shape);
            let budget = 300;

            let mut book = Folio::new(shape, cells.clone());
            let mut engine_trace = Vec::new();
            let (ticks, book_halted) = book.run_observed(budget, |_, id| engine_trace.push(id));
            let first_column = book.deltas.iter().find(|d| d.axis == 1).map(|d| d.tick);

            let mut model_trace = Vec::new();
            let end = RowOnlyFolio::new(shape, &cells).run_observed(budget, |_, id| model_trace.push(id));

            match first_column {
                Some(tick) => {
                    assert_eq!(end, RowOnlyEnd::ColumnInsertion(tick), "{shape:?} {cells:?}");
                    assert_eq!(model_trace, engine_trace[..=tick]);
                    rows_inserted += book.deltas.iter().take_while(|d| d.axis == 0).count();
                    left_regime += 1;
                }
                None => {
                    let expected = if book_halted { RowOnlyEnd::Halted(ticks) } else { RowOnlyEnd::Budget(ticks) };
                    assert_eq!(end, expected, "{shape:?} {cells:?}");
                    assert_eq!(model_trace, engine_trace);
                    rows_inserted += book.deltas.len();
                    halted += usize::from(book_halted);
                }
            }
        }
        assert!(rows_inserted > 1000 && halted > 100 && left_regime > 100, "{rows_inserted} {halted} {left_regime}");
    }

    /// Reader coordinates per tick, rebuilt from the splice log: the flat address equals the tick.
    fn reader_path(shape: [usize; 2], book: &Folio, ticks: usize) -> Vec<(usize, usize)> {
        let mut width = shape[1];
        let mut log = book.deltas.iter().peekable();
        (0..ticks)
            .map(|t| {
                while let Some(d) = log.next_if(|d| d.tick < t) {
                    width += usize::from(d.axis == 1);
                }
                (t / width, t % width)
            })
            .collect()
    }

    /// A cell at (r, c), r >= 1, c + 1 >= r, that fails horizontally and inserts right of itself
    /// moves the reader back to column c + 1 - r of the same row. If every splice since the reader
    /// entered row r came from row r and kept it in place, those cells already passed with the
    /// same neighbors, so the cell fails again forever.
    #[test]
    fn right_column_insertion_without_wrap_traps_the_reader() {
        let mut rng = XorShift(0x2545_F491_4F6C_DD1D);
        let alpha = HyperGlyph::<2>::alphabet_size();
        let mut trapped = 0;
        for _ in 0..5_000 {
            let shape = [1 + rng.below(4) as usize, 1 + rng.below(4) as usize];
            let cells: Vec<u64> = (0..shape[0] * shape[1]).map(|_| rng.below(alpha)).collect();
            let mut book = Folio::new(shape, cells.clone());
            let (ticks, halted) = book.run(400);
            let path = reader_path(shape, &book, ticks);
            let Some(d) = book.deltas.iter().find(|d| d.axis == 1 && d.insert_idx > path[d.tick].1 && path[d.tick].0 >= 1) else {
                continue;
            };
            let (r, c) = path[d.tick];
            if c + 1 < r {
                continue;
            }
            let entered = (0..=d.tick).rev().find(|&t| path[t] == (r, 0)).unwrap();
            let mut since = book.deltas.iter().filter(|e| (entered..d.tick).contains(&e.tick));
            if since.any(|e| path[e.tick].0 != r || (e.axis == 0 && e.insert_idx <= r)) {
                continue;
            }
            assert!(!halted, "{shape:?} {cells:?}");
            assert!(path[d.tick + 1..].iter().all(|&(i, j)| i == r && j + r > c && j <= c), "{shape:?} {cells:?}");
            trapped += 1;
        }
        assert!(trapped > 500, "{trapped}");
    }

    /// The square seed widened to h x w: blanks, a row trigger at (0, 1), the marker at (h - 1, 0).
    /// `Wrap.lean` predicts the split at the marker's first firing, where w - r = w - h. At or below
    /// zero the wrap re-reads the new trigger, a row follows every column and w - r never moves. Above
    /// zero the wrap lands past the trigger and the marker pumps columns forever.
    #[test]
    fn widened_square_seeds_split_at_the_wrap_threshold() {
        for h in 2..=7usize {
            for w in 2..=9usize {
                let d = w as isize - h as isize;
                if d < -2 {
                    continue;
                }
                let mut cells = vec![34u64; h * w];
                cells[1] = 895;
                cells[(h - 1) * w] = 6436;
                let mut book = Folio::new([h, w], cells.clone());
                let (ticks, halted) = book.run(3000);
                assert!(!halted, "{h}x{w}");
                let path = reader_path([h, w], &book, ticks);
                let (first, rest) = book.deltas.split_first().unwrap();
                assert_eq!((first.tick, first.axis, first.insert_idx), (1, 0, 1), "{h}x{w}");
                let mut width = w;
                for (i, s) in rest.iter().enumerate() {
                    let (r, c) = path[s.tick];
                    let column = d > 0 || i % 2 == 0;
                    assert_eq!(s.axis, usize::from(column), "{h}x{w} splice {i}");
                    if column {
                        assert_eq!((c, s.insert_idx), (0, 2), "{h}x{w} splice {i}");
                        if d <= 0 {
                            assert_eq!(width as isize - r as isize, d, "{h}x{w} splice {i}");
                        }
                        width += 1;
                    }
                }
                assert!(rest.len() > 20, "{h}x{w}");
                book.reverse_all();
                assert_eq!(book.shape, [h, w]);
                for (i, &glyph) in cells.iter().enumerate() {
                    assert_eq!(book.get(&[i / w, i % w]), glyph, "{h}x{w}");
                }
            }
        }
    }
}
