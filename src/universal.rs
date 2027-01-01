//! Universality investigation for `Folio`.
//!
//! Approach 1 (row insertions only) is closed here by an obstruction. Until a column is
//! inserted, the width is fixed and every inserted row is uniform, because its birth tick beats
//! every original column. A row lands at `min(r + o0, H)`, at most four rows past the reader, and
//! the reader never moves back. So the rows still ahead form a stack that is only touched in its
//! top four entries. The rest of the state is finite: the row above, the current row, the column,
//! and both registers. `RowOnlyFolio` is that pushdown machine. Reachability is decidable for
//! pushdown systems, so a run that never inserts a column cannot be universal. The same argument
//! also decides whether a run ever inserts its first column.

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
}
