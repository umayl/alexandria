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
}
