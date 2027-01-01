use alexandria::hyper::Book;

fn check_growth<const D: usize>(n: usize, ticks: usize) {
    assert!(D >= 2 && n > 0 && ticks <= n);
    let mut shape = [1; D];
    shape[D - 1] = n;
    let seed: Vec<_> = (0..n)
        .map(|t| {
            let axis = t % (D - 1);
            // Gate 4 at valence zero, offset one on the same axis; all other digits zero.
            4 * 5u64.pow((axis + 1) as u32) + 5u64.pow((D + 2 + axis) as u32)
        })
        .collect();
    let mut book = Book::<D>::new(shape, seed.clone());
    let result = book.run_observed(ticks, |t, glyph| assert_eq!(glyph, seed[t]));
    assert_eq!(result, (ticks, false));
    assert_eq!(book.deltas.len(), ticks);

    let (q, r) = (ticks / (D - 1), ticks % (D - 1));
    let maximum = n * (q + 2).pow(r as u32) * (q + 1).pow((D - 1 - r) as u32);
    assert_eq!(book.total_cells(), maximum);
    let grown = book.shape;
    book.reverse_all();
    assert_eq!(book.shape, shape);
    for (i, glyph) in seed.into_iter().enumerate() {
        let mut coords = [0; D];
        coords[D - 1] = i;
        assert_eq!(book.get(&coords), glyph);
    }
    println!("{D}D: {n} cells, {ticks} ticks -> {grown:?} = {maximum} cells");
}

fn main() {
    check_growth::<2>(64, 64);
    check_growth::<3>(64, 64);
    check_growth::<4>(64, 64);
    check_growth::<5>(64, 64);
    check_growth::<6>(64, 64);
    check_growth::<7>(64, 64);
    check_growth::<8>(64, 64);
}

#[test]
fn extremal_growth_and_reversal() {
    for ticks in 0..=16 {
        check_growth::<2>(16, ticks);
        check_growth::<3>(16, ticks);
        check_growth::<8>(16, ticks);
        check_growth::<12>(16, ticks);
    }
}
