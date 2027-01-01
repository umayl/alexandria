use crate::{eval_gate, synthesize_glyph, GrammarAnalyzer};

/// Compile-time 5-bit truth-mask LUT: bit `nb_v` is 1 iff `eval_gate(g, v, nb_v)` is true.
const fn build_gate_mask_lut() -> [[u8; 5]; 5] {
    let mut lut = [[0u8; 5]; 5];
    let mut g = 0usize;
    while g < 5 {
        let mut x = 0usize;
        while x < 5 {
            let mut mask = 0u8;
            let mut y = 0usize;
            while y < 5 {
                if eval_gate(g as u8, x as u8, y as u8) {
                    mask |= 1 << y;
                }
                y += 1;
            }
            lut[g][x] = mask;
            x += 1;
        }
        g += 1;
    }
    lut
}

pub static GATE_MASK_LUT: [[u8; 5]; 5] = build_gate_mask_lut();

#[inline(always)]
pub fn fast_gate_pass(g: u8, v: u8, nb_v: u8) -> bool {
    ((GATE_MASK_LUT[g as usize][v as usize] >> nb_v) & 1) != 0
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HyperGlyph<const D: usize> {
    pub raw_id: u64,
    pub v: u8,
    pub gates: [u8; D],
    pub a: u8,
    pub offsets: [u8; D],
    pub omega: u8,
}

impl<const D: usize> HyperGlyph<D> {
    pub const fn alphabet_size() -> u64 {
        5u64.pow((2 * D + 3) as u32)
    }

    #[inline(always)]
    pub fn decode(mut id: u64) -> Self {
        let raw_id = id;
        let v = (id % 5) as u8;
        id /= 5;
        let mut gates = [0u8; D];
        for g in &mut gates {
            *g = (id % 5) as u8;
            id /= 5;
        }
        let a = (id % 5) as u8;
        id /= 5;
        let mut offsets = [0u8; D];
        for o in &mut offsets {
            *o = (id % 5) as u8;
            id /= 5;
        }
        let omega = (id % 5) as u8;
        Self { raw_id, v, gates, a, offsets, omega }
    }

    /// Preserves local gate decisions, not arithmetic on raw glyph IDs.
    pub fn canonical_id(mut self) -> u64 {
        let mut always_passes = true;
        for gate in &mut self.gates {
            let mask = GATE_MASK_LUT[*gate as usize][self.v as usize];
            always_passes &= mask == 0b11111;
            for candidate in 0..*gate {
                if GATE_MASK_LUT[candidate as usize][self.v as usize] == mask {
                    *gate = candidate;
                    break;
                }
            }
        }
        if always_passes {
            self.a = 0;
            self.offsets.fill(0);
        }
        let mut id = if self.a == 4 { self.omega as u64 } else { 0 };
        for offset in self.offsets.iter().rev() {
            id = id * 5 + *offset as u64;
        }
        id = id * 5 + self.a as u64;
        for gate in self.gates.iter().rev() {
            id = id * 5 + *gate as u64;
        }
        id * 5 + self.v as u64
    }
}

/// Fill of the hyperplane a failing glyph inserts; `back_id` is its neighbor on the failing axis.
#[inline(always)]
pub fn splice_fill<const D: usize>(hg: &HyperGlyph<D>, back_id: u64, last_pass: u64, last_fail: u64) -> u64 {
    let curr_id = hg.raw_id;
    match hg.a {
        0 => back_id,
        1 => last_fail,
        2 => last_pass,
        3 => curr_id,
        _ => {
            let base = synthesize_glyph((curr_id % 3125) as u16, (back_id % 3125) as u16, hg.omega) as u64;
            (curr_id.wrapping_add(base).wrapping_add(1)) % HyperGlyph::<D>::alphabet_size()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HyperplaneSpan {
    pub len: usize,
    pub fill_id: u64,
    pub birth_tick: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpliceDelta {
    pub tick: usize,
    pub axis: usize,
    pub insert_idx: usize,
}

/// One reader decision, with coordinates and registers from before the step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadEvent<const D: usize> {
    pub tick: usize,
    pub shape: [usize; D],
    pub coords: [usize; D],
    pub glyph: u64,
    pub last_pass: u64,
    pub last_fail: u64,
    pub splice: Option<Write>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Write {
    pub axis: usize,
    pub insert_idx: usize,
    pub back_id: u64,
    pub fill_id: u64,
}

/// Sparse, Cache-Optimized d-Dimensional Book (`Scroll`, `Folio`, `Codex`, `Archive<D>`).
#[derive(Debug, Clone)]
pub struct Book<const D: usize> {
    pub shape: [usize; D],
    pub axis_spans: [Vec<HyperplaneSpan>; D],
    pub overrides: Vec<([usize; D], u64)>,
    pub deltas: Vec<SpliceDelta>,
}

pub type Scroll = Book<1>;
pub type Folio = Book<2>;
pub type Codex = Book<3>;
pub type Archive<const D: usize> = Book<D>;

#[derive(Debug, Clone)]
pub struct HyperMetrics {
    pub k_star: usize,
    pub l_star: usize,
    pub sophistication_c: f64,
    pub dim_d: f64,
    pub kappa_f: f64,
    pub dirs: usize,
    pub nested_dirs: usize,
}
impl<const D: usize> Book<D> {
    pub fn from_nd_cube(n: usize, cells: Vec<u64>) -> Self {
        let shape = [n; D];
        let expected: usize = shape.iter().product();
        assert_eq!(cells.len(), expected, "N^D seed must have exact length n^D");
        Self::new(shape, cells)
    }

    pub fn new(shape: [usize; D], cells: Vec<u64>) -> Self {
        let expected: usize = shape.iter().product();
        assert_eq!(cells.len(), expected, "Cell count must match shape product");
        let default_id = cells.first().copied().unwrap_or(0);
        let axis_spans = std::array::from_fn(|d| {
            vec![HyperplaneSpan { len: shape[d], fill_id: default_id, birth_tick: 0 }]
        });
        let mut overrides = Vec::new();
        for (flat, &val) in cells.iter().enumerate() {
            if val != default_id {
                let mut coords = [0usize; D];
                let mut rem = flat;
                for d in (0..D).rev() {
                    coords[d] = rem % shape[d];
                    rem /= shape[d];
                }
                overrides.push((coords, val));
            }
        }
        Self { shape, axis_spans, overrides, deltas: Vec::new() }
    }

    #[inline(always)]
    pub fn total_cells(&self) -> usize {
        self.shape.iter().product()
    }

    #[inline(always)]
    fn coords_from_flat(&self, mut idx: usize) -> [usize; D] {
        let mut coords = [0usize; D];
        for d in (0..D).rev() {
            coords[d] = idx % self.shape[d];
            idx /= self.shape[d];
        }
        coords
    }

    #[inline(always)]
    pub fn get(&self, coords: &[usize; D]) -> u64 {
        for (c, val) in &self.overrides {
            if c == coords {
                return *val;
            }
        }
        let mut best_tick = 0usize;
        let mut best_id = self.axis_spans[0].first().map(|s| s.fill_id).unwrap_or(0);
        for d in 0..D {
            let mut cursor = 0usize;
            for span in &self.axis_spans[d] {
                if coords[d] < cursor + span.len {
                    if span.birth_tick >= best_tick {
                        best_tick = span.birth_tick;
                        best_id = span.fill_id;
                    }
                    break;
                }
                cursor += span.len;
            }
        }
        best_id
    }

    pub fn insert_hyperplane(&mut self, axis: usize, insert_idx: usize, fill_id: u64, tick: usize) {
        self.shape[axis] += 1;
        let mut new_spans = Vec::with_capacity(self.axis_spans[axis].len() + 2);
        let mut cursor = 0usize;
        let mut inserted = false;

        for span in &self.axis_spans[axis] {
            if !inserted && insert_idx <= cursor + span.len {
                let left_len = insert_idx - cursor;
                let right_len = span.len - left_len;
                if left_len > 0 {
                    new_spans.push(HyperplaneSpan { len: left_len, fill_id: span.fill_id, birth_tick: span.birth_tick });
                }
                new_spans.push(HyperplaneSpan { len: 1, fill_id, birth_tick: tick });
                if right_len > 0 {
                    new_spans.push(HyperplaneSpan { len: right_len, fill_id: span.fill_id, birth_tick: span.birth_tick });
                }
                inserted = true;
            } else {
                new_spans.push(*span);
            }
            cursor += span.len;
        }
        if !inserted {
            new_spans.push(HyperplaneSpan { len: 1, fill_id, birth_tick: tick });
        }
        self.axis_spans[axis] = new_spans;

        for (c, _) in &mut self.overrides {
            if c[axis] >= insert_idx {
                c[axis] += 1;
            }
        }
    }

    pub fn remove_hyperplane(&mut self, axis: usize, insert_idx: usize) {
        self.shape[axis] -= 1;
        let mut new_spans = Vec::with_capacity(self.axis_spans[axis].len());
        let mut cursor = 0usize;
        let mut removed = false;

        for span in &self.axis_spans[axis] {
            if !removed && insert_idx >= cursor && insert_idx < cursor + span.len {
                if span.len > 1 {
                    new_spans.push(HyperplaneSpan { len: span.len - 1, fill_id: span.fill_id, birth_tick: span.birth_tick });
                }
                removed = true;
            } else {
                new_spans.push(*span);
            }
            cursor += span.len;
        }
        self.axis_spans[axis] = new_spans;

        for (c, _) in &mut self.overrides {
            if c[axis] > insert_idx {
                c[axis] -= 1;
            }
        }
    }

    pub fn run(&mut self, max_ticks: usize) -> (usize, bool) {
        self.run_observed(max_ticks, |_, _| {})
    }

    /// Observe the zero-based tick and current glyph before each gate evaluation.
    pub fn run_observed(
        &mut self,
        max_ticks: usize,
        observe: impl FnMut(usize, u64),
    ) -> (usize, bool) {
        self.run_with(max_ticks, observe, |_| {})
    }

    /// Observe both passes and writes without changing how the reader advances.
    pub fn run_traced(
        &mut self,
        max_ticks: usize,
        trace: impl FnMut(ReadEvent<D>),
    ) -> (usize, bool) {
        self.run_with(max_ticks, |_, _| {}, trace)
    }

    fn run_with(
        &mut self,
        max_ticks: usize,
        mut observe: impl FnMut(usize, u64),
        mut trace: impl FnMut(ReadEvent<D>),
    ) -> (usize, bool) {
        let total_init = self.total_cells();
        if total_init == 0 {
            return (0, true);
        }
        let mut reader = 0usize;
        let mut ticks = 0usize;
        let zero_coords = [0usize; D];
        let mut last_pass = self.get(&zero_coords);
        let mut last_fail = last_pass;

        while reader < self.total_cells() && ticks < max_ticks {
            let coords = self.coords_from_flat(reader);
            let curr_id = self.get(&coords);
            observe(ticks, curr_id);
            let hg = HyperGlyph::<D>::decode(curr_id);

            let mut failed_axis: Option<(usize, u64)> = None;
            for axis in 0..D {
                let mut nb_coords = coords;
                nb_coords[axis] = nb_coords[axis].saturating_sub(1);
                let nb_id = self.get(&nb_coords);
                let nb_v = HyperGlyph::<D>::decode(nb_id).v;
                if !fast_gate_pass(hg.gates[axis], hg.v, nb_v) && failed_axis.is_none() {
                    failed_axis = Some((axis, nb_id));
                }
            }

            let splice = failed_axis.map(|(axis, back_id)| {
                let fill_id = splice_fill(&hg, back_id, last_pass, last_fail);
                let insert_idx = (coords[axis] + hg.offsets[axis] as usize).min(self.shape[axis]);
                Write { axis, insert_idx, back_id, fill_id }
            });
            trace(ReadEvent {
                tick: ticks, shape: self.shape, coords, glyph: curr_id, last_pass, last_fail, splice,
            });
            if let Some(Write { axis, insert_idx, fill_id, .. }) = splice {
                last_fail = curr_id;
                self.insert_hyperplane(axis, insert_idx, fill_id, ticks + 1);
                self.deltas.push(SpliceDelta { tick: ticks, axis, insert_idx });
            } else {
                last_pass = curr_id;
            }

            reader += 1;
            ticks += 1;
        }

        let halted = reader >= self.total_cells();
        (ticks, halted)
    }

    pub fn reverse_all(&mut self) {
        while let Some(d) = self.deltas.pop() {
            self.remove_hyperplane(d.axis, d.insert_idx);
        }
    }

    pub fn evaluate_metrics(&self) -> HyperMetrics {
        let total = self.total_cells();
        if total < 2 {
            return HyperMetrics { k_star: 0, l_star: total, sophistication_c: 0.0, dim_d: D as f64, kappa_f: 0.0, dirs: 0, nested_dirs: 0 };
        }

        let mut spine_vids = Vec::new();
        for d in 0..D {
            for span in &self.axis_spans[d] {
                spine_vids.push((span.fill_id % 3125) as u16);
                if spine_vids.len() >= 256 {
                    break;
                }
            }
        }
        let grammar = GrammarAnalyzer::analyze_sequence(&spine_vids);

        let mut dirs = 0usize;
        let mut nested_dirs = 0usize;
        let mut max_span_jump = 1usize;
        for d in 0..D {
            let spans = &self.axis_spans[d];
            let mut axis_dirs = Vec::new();
            for i in 0..spans.len() {
                let hgi = HyperGlyph::<D>::decode(spans[i].fill_id);
                if hgi.a == 3 || hgi.v == 0 || hgi.v == 4 {
                    for j in (i + 2)..spans.len().min(i + 32) {
                        if spans[j].fill_id == spans[i].fill_id {
                            axis_dirs.push((i, j));
                            max_span_jump = max_span_jump.max(j - i);
                            break;
                        }
                    }
                }
            }
            dirs += axis_dirs.len();
            for i in 0..axis_dirs.len() {
                let (u1, v1) = axis_dirs[i];
                for j in (i + 1)..axis_dirs.len() {
                    let (u2, v2) = axis_dirs[j];
                    if u2 >= v1 { break; }
                    if u1 < u2 && v2 < v1 { nested_dirs += 1; }
                }
            }
        }

        let avg_deg = (2 * D) as f64 + (dirs as f64) / (spine_vids.len().max(1) as f64);
        let kappa_f = 4.0 - 2.0 * avg_deg;
        let eff_diam = ((total as f64).powf(1.0 / (D as f64)) / (max_span_jump as f64).sqrt()).max(1.5);
        let dim_d = ((total as f64).ln() / eff_diam.ln()).max(D as f64 * 0.5);

        HyperMetrics {
            k_star: grammar.k_star,
            l_star: grammar.l_star,
            sophistication_c: grammar.sophistication,
            dim_d,
            kappa_f,
            dirs,
            nested_dirs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_representatives<const D: usize>() {
        let mut distinct = 0;
        for id in 0..HyperGlyph::<D>::alphabet_size() {
            let glyph = HyperGlyph::<D>::decode(id);
            let rep = HyperGlyph::<D>::decode(glyph.clone().canonical_id());
            distinct += usize::from(rep.raw_id == id);
            assert_eq!(rep.clone().canonical_id(), rep.raw_id);
            assert_eq!(glyph.v, rep.v);
            let mut can_fail = false;
            for d in 0..D {
                for neighbor in 0..5 {
                    let passes = eval_gate(glyph.gates[d], glyph.v, neighbor);
                    assert_eq!(fast_gate_pass(rep.gates[d], rep.v, neighbor), passes);
                    can_fail |= !passes;
                }
            }
            if can_fail {
                assert_eq!(glyph.a, rep.a);
                assert_eq!(glyph.offsets, rep.offsets);
                if glyph.a == 4 {
                    assert_eq!(glyph.omega, rep.omega);
                }
            }
        }
        let masks = 5 * 4usize.pow(D as u32);
        assert_eq!(distinct, (masks - 1) * 9 * 5usize.pow(D as u32) + 1);
    }

    #[test]
    fn local_representatives_preserve_every_gate_in_catalog_dimensions() {
        check_representatives::<1>();
        check_representatives::<2>();
        check_representatives::<3>();
    }

    #[test]
    fn local_equivalence_does_not_imply_equal_runs() {
        let rep = HyperGlyph::<1>::decode(230).canonical_id();
        let mut raw = crate::Scroll::from_glyphs(vec![1, 230]);
        let mut reduced = crate::Scroll::from_glyphs(vec![1, rep as u16]);
        assert_eq!(raw.run(3), (3, true));
        assert_eq!(reduced.run(3), (3, false));
    }

    #[test]
    fn rewind_restores_seed_overrides_after_splices_on_both_axes() {
        let cells = vec![0, 376, 377, 3];
        let mut book = Folio::from_nd_cube(2, cells.clone());
        book.run(4);
        assert!(book.shape.iter().all(|&side| side > 2));
        book.reverse_all();
        assert_eq!(book.shape, [2, 2]);
        for (i, glyph) in cells.into_iter().enumerate() {
            assert_eq!(book.get(&[i / 2, i % 2]), glyph);
        }
    }
}
