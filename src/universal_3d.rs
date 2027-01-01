//! Landing after a Codex splice, checked against `proofs/Universal3D.lean`.

#[cfg(test)]
mod tests {
    use crate::hyper::Codex;

    fn flat(l1: usize, l2: usize, c: [usize; 3]) -> usize {
        (c[0] * l1 + c[1]) * l2 + c[2]
    }

    fn coords(shape: [usize; 3], mut f: usize) -> [usize; 3] {
        let x = f % shape[2];
        f /= shape[2];
        let y = f % shape[1];
        [f / shape[1], y, x]
    }

    /// Folio landing (`Wrap.lean`) for row `r`, next column `c1`, row length `w`: stays in row
    /// `r` when `r <= c1`, else falls one row.
    fn folio_landing(r: usize, c1: usize, w: usize) -> (usize, usize) {
        if r <= c1 { (r, c1 - r) } else { (r - 1, c1 + w - r) }
    }

    #[test]
    fn splices_move_cells_and_land_the_reader_as_proved() {
        let mut checked = 0;
        for l0 in 1..=4 {
            for l1 in 1..=4 {
                for l2 in 1..=4 {
                    let shape = [l0, l1, l2];
                    for f in 0..l0 * l1 * l2 {
                        let [z, y, x] = coords(shape, f);
                        for axis in 0..3 {
                            for k in 0..=shape[axis] {
                                let mut book = Codex::new(shape, vec![7; l0 * l1 * l2]);
                                book.overrides.push(([z, y, x], 9));
                                book.insert_hyperplane(axis, k, 3, 1);
                                book.deltas.push(crate::hyper::SpliceDelta { tick: 0, axis, insert_idx: k });
                                let ns = book.shape;
                                let moved = book.overrides[0].0;
                                let shifted = |c: usize| if k <= c { 1 } else { 0 };

                                // ins2 / ins1 / ins0
                                let expect = match axis {
                                    2 => f + (z * l1 + y) + shifted(x),
                                    1 => f + z * l2 + shifted(y) * l2,
                                    _ => f + shifted(z) * l1 * l2,
                                };
                                assert_eq!(flat(ns[1], ns[2], moved), expect);

                                let next = coords(ns, f + 1);
                                if axis == 2 && z * l1 + y <= x + 1 + l2 + 1 {
                                    // after_axis2: Folio landing with row index z*L1 + y
                                    let (r, c) = folio_landing(z * l1 + y, x + 1, l2 + 1);
                                    assert_eq!(next, [r / l1, r % l1, c]);
                                    checked += 1;
                                }
                                if axis == 1 && x + 1 < l2 && z <= y + l1 + 1 {
                                    // axis1_stay / axis1_wrap: test is y - z
                                    let want = if z <= y { [z, y - z, x + 1] } else { [z - 1, y + l1 + 1 - z, x + 1] };
                                    assert_eq!(next, want);
                                    checked += 1;
                                }

                                book.reverse_all();
                                assert_eq!(book.shape, shape);
                                assert_eq!(book.overrides[0].0, [z, y, x]);
                                assert_eq!(book.get(&[z, y, x]), 9);
                            }
                        }
                    }
                }
            }
        }
        assert!(checked > 1000);
    }

    fn glyph(v: u64, gates: [u64; 3], a: u64) -> u64 {
        v + 5 * (gates[0] + 5 * (gates[1] + 5 * (gates[2] + 5 * a)))
    }

    /// Each splice with the splicing cell's coordinates, plus the marker's coordinates before it.
    fn splices(shape: [usize; 3], cells: Vec<u64>, marker: [usize; 3], ticks: usize) -> Vec<([usize; 3], usize, usize, [usize; 3])> {
        let mut book = Codex::new(shape, cells.clone());
        let (_, halted) = book.run(ticks);
        assert!(!halted);
        let (mut s, mut m) = (shape, marker);
        let mut out = Vec::new();
        for d in &book.deltas {
            out.push((coords(s, d.tick), d.axis, d.insert_idx, m));
            if m[d.axis] >= d.insert_idx {
                m[d.axis] += 1;
            }
            s[d.axis] += 1;
        }
        book.reverse_all();
        assert_eq!(book.shape, shape);
        for (f, &id) in cells.iter().enumerate() {
            assert_eq!(book.get(&coords(shape, f)), id);
        }
        out
    }

    // P passes everything. H passes every even valence. M fails axis 1 unless valence 0 is above,
    // and fills with last_pass. E fails axis 0 on valence 4 below, and fills with last_fail.
    const P: [u64; 5] = [4, 1, 1, 1, 0];
    const H: [u64; 5] = [0, 3, 3, 3, 0];
    const M: [u64; 5] = [0, 3, 0, 3, 2];
    const E: [u64; 5] = [4, 2, 1, 1, 1];

    fn id(g: [u64; 5]) -> u64 {
        glyph(g[0], [g[1], g[2], g[3]], g[4])
    }

    /// The marker's row fill is the disarmed E before it, giving an armed E row, whose first cell
    /// fires once on axis 0 and is disarmed by the M plane it inserts. A = y - z goes +1, -1 every
    /// round, and the marker always splices at A = 0: on the threshold, never across it.
    #[test]
    fn marker_and_fill_row_hold_a_on_the_threshold() {
        let mut s = vec![id(P); 16];
        s[5] = id(H);
        s[13] = id(E);
        s[14] = id(M);
        let log = splices([2, 2, 4], s, [1, 1, 2], 400);
        assert_eq!(log.len(), 17);
        for (i, &(at, axis, k, m)) in log.iter().enumerate() {
            if i % 2 == 0 {
                assert_eq!((at, axis), (m, 1));
                assert_eq!(m[1], m[0]);
            } else {
                assert_eq!((axis, k, at[2]), (0, m[0], 0));
                assert_eq!(m[1], m[0] + 1);
            }
        }
    }

    /// Started one below the threshold, the marker wraps twice; re-reading the previous plane
    /// fires an extra row that lifts A, and from then on every axis-1 splice stays.
    #[test]
    fn wrapping_lifts_a_to_the_threshold() {
        let mut s = vec![id(P); 24];
        s[13] = id(H);
        s[21] = id(E);
        s[22] = id(M);
        let log = splices([3, 2, 4], s, [2, 1, 2], 3000);
        let wraps: Vec<bool> = log.iter().filter(|e| e.1 == 1).map(|e| e.0[1] < e.0[0]).collect();
        assert!(wraps.len() > 20);
        assert_eq!(&wraps[..2], &[true, true]);
        assert!(wraps[2..].iter().all(|&w| !w));
    }
}
