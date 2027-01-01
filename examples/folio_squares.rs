use alexandria::hyper::Book;

fn check_until_square<const D: usize>(side: usize) {
    let end = side * side;
    // Preserve the Folio on the last two axes. Leading gates are equality at coordinate zero.
    let vertical = 5u64.pow((D - 1) as u32);
    let horizontal = 5 * vertical;
    let action = 5 * horizontal;
    let row_offset = 5u64.pow((2 * D) as u32);
    let blank = 4 + vertical + horizontal;
    let row = 4 * vertical + 2 * action + row_offset;
    let marker = 1 + 2 * vertical + 2 * horizontal + action + 2 * 5 * row_offset;
    let mut seed = vec![blank; 1 << D];
    seed[1] = row;
    seed[2] = marker;
    let mut book = Book::<D>::from_nd_cube(2, seed.clone());
    let mut n = 2;
    let mut observed = 0;
    let result = book.run_observed(end, |tick, glyph| {
        assert_eq!(tick, observed);
        let expected = if tick == n * n {
            n += 1;
            marker
        } else if tick == 1 || (n > 2 && tick == (n - 1) * (n - 1) + 1) {
            row
        } else {
            blank
        };
        assert_eq!(glyph, expected, "tick {tick}");
        observed += 1;
    });
    assert_eq!(result, (end, false));
    assert_eq!(observed, end);
    assert_eq!(n, side);
    let mut expected_shape = [2; D];
    expected_shape[D - 2] = side + 1;
    expected_shape[D - 1] = side;
    assert_eq!(book.shape, expected_shape);
    book.reverse_all();
    assert_eq!(book.shape, [2; D]);
    for (i, glyph) in seed.into_iter().enumerate() {
        let coords = std::array::from_fn(|axis| (i >> (D - 1 - axis)) & 1);
        assert_eq!(book.get(&coords), glyph);
    }
    println!(
        "{D}D: {observed} reads checked; {} square markers; final shape {:?}",
        n - 2,
        expected_shape
    );
}

fn main() {
    check_until_square::<2>(1_000);
    check_until_square::<3>(1_000);
}

#[test]
fn square_markers_and_intervening_reads() {
    check_until_square::<2>(32);
    check_until_square::<3>(32);
    check_until_square::<4>(32);
    check_until_square::<5>(32);
    check_until_square::<6>(32);
    check_until_square::<7>(32);
    check_until_square::<8>(32);
    check_until_square::<12>(32);
}
