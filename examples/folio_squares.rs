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

#[test]
fn insertion_order_changes_read_and_action() {
    fn span_birth(book: &Book<2>, axis: usize, mut index: usize) -> usize {
        for span in &book.axis_spans[axis] {
            if index < span.len {
                return span.birth_tick;
            }
            index -= span.len;
        }
        panic!("coordinate outside axis")
    }

    let seed = vec![34, 895, 6436, 34];
    let mut before_column_read = Book::<2>::from_nd_cube(2, seed.clone());
    assert_eq!(before_column_read.run(5), (5, false));
    assert_eq!(before_column_read.shape, [3, 3]);
    assert_eq!(span_birth(&before_column_read, 0, 1), 2);
    assert_eq!(span_birth(&before_column_read, 1, 2), 5);
    assert_eq!(before_column_read.get(&[1, 2]), 895);

    let mut after_column_read = Book::<2>::from_nd_cube(2, seed.clone());
    assert_eq!(after_column_read.run(6), (6, false));
    assert_eq!(
        after_column_read
            .deltas
            .last()
            .map(|d| (d.tick, d.axis, d.insert_idx)),
        Some((5, 0, 2))
    );

    let mut before_row_read = Book::<2>::from_nd_cube(2, seed.clone());
    assert_eq!(before_row_read.run(8), (8, false));
    assert_eq!(before_row_read.shape, [4, 3]);
    assert_eq!(span_birth(&before_row_read, 0, 2), 6);
    assert_eq!(span_birth(&before_row_read, 1, 2), 5);
    assert_eq!(before_row_read.get(&[2, 2]), 34);

    let mut after_row_read = Book::<2>::from_nd_cube(2, seed);
    assert_eq!(after_row_read.run(9), (9, false));
    assert_eq!(after_row_read.deltas.len(), before_row_read.deltas.len());
}

#[test]
fn marker_offset_selects_between_older_and_newer_column() {
    for (marker, expected_birth, expected_glyph, expected_axis) in
        [(6436, 10, 895, Some(0)), (9561, 5, 0, None)]
    {
        let seed = vec![0, 895, marker, 0];
        let mut book = Book::<2>::from_nd_cube(2, seed.clone());
        assert_eq!(book.run(10), (10, false));
        assert_eq!(book.shape, [4, 4]);
        let mut column = 2;
        let span = book.axis_spans[1]
            .iter()
            .find(|span| {
                if column < span.len {
                    true
                } else {
                    column -= span.len;
                    false
                }
            })
            .unwrap();
        assert_eq!(span.birth_tick, expected_birth);
        assert_eq!(book.get(&[2, 2]), expected_glyph);

        let mut after = Book::<2>::from_nd_cube(2, seed);
        after.run(11);
        assert_eq!(
            after.deltas.get(book.deltas.len()).map(|d| d.axis),
            expected_axis
        );
    }
}

#[test]
fn copied_failure_becomes_column_trigger() {
    let mut book = Book::<2>::new([2, 4], vec![0, 6431, 270, 0, 0, 0, 0, 0]);
    let mut reads = Vec::new();
    assert_eq!(
        book.run_observed(5, |_, glyph| reads.push(glyph)),
        (5, false)
    );
    assert_eq!(reads, [0, 6431, 270, 6431, 270]);
    assert_eq!(
        book.deltas
            .iter()
            .map(|d| (d.tick, d.axis, d.insert_idx))
            .collect::<Vec<_>>(),
        [(2, 0, 0), (3, 1, 4), (4, 0, 0)]
    );
    assert!(book.axis_spans[1]
        .iter()
        .any(|span| span.birth_tick == 4 && span.fill_id == 270));
}

#[test]
fn copied_glyphs_alternate_rows_and_columns() {
    for data in [270, 295] {
        let seed = vec![0, 0, 0, 0, 0, 0, 181, data, 0, 0];
        let mut book = Book::<2>::new([2, 5], seed.clone());
        let mut reads = Vec::new();
        assert_eq!(
            book.run_observed(200, |_, glyph| reads.push(glyph)),
            (200, false)
        );
        assert_eq!(&reads[..7], &[0, 0, 0, 0, 0, 0, 181]);
        for (tick, glyph) in reads.iter().enumerate().skip(7) {
            assert_eq!(*glyph, if tick % 2 == 1 { data } else { 181 });
        }
        assert_eq!(book.deltas.len(), 193);
        for (i, splice) in book.deltas.iter().enumerate() {
            let tick = i + 7;
            let (axis, index) = if tick % 2 == 1 {
                (0, 1)
            } else {
                (1, 3 + (tick - 8) / 2)
            };
            assert_eq!(
                (splice.tick, splice.axis, splice.insert_idx),
                (tick, axis, index)
            );
        }
        assert_eq!(book.shape, [99, 101]);
        assert!(book.axis_spans[0]
            .iter()
            .filter(|s| s.birth_tick > 0)
            .all(|s| s.fill_id == 181));
        assert!(book.axis_spans[1]
            .iter()
            .filter(|s| s.birth_tick > 0)
            .all(|s| s.fill_id == data));
        book.reverse_all();
        assert_eq!(book.shape, [2, 5]);
        for (i, glyph) in seed.into_iter().enumerate() {
            assert_eq!(book.get(&[i / 5, i % 5]), glyph);
        }
    }
}

#[test]
fn valence_selects_the_first_failing_axis() {
    for (data, axis, index) in [(250, 1, 2), (254, 0, 1)] {
        let seed = vec![0, 0, 0, 0, 0, 0, 181, data, 0, 0];
        let mut book = Book::<2>::new([2, 5], seed);
        let mut reads = Vec::new();
        assert_eq!(
            book.run_observed(8, |_, glyph| reads.push(glyph)),
            (8, false)
        );
        assert_eq!(reads[7], data);
        assert_eq!(book.deltas.len(), 1);
        assert_eq!(
            (
                book.deltas[0].tick,
                book.deltas[0].axis,
                book.deltas[0].insert_idx
            ),
            (7, axis, index)
        );
    }
}

#[test]
fn copied_neighbor_changes_synthesis_and_insertion() {
    for (data, synthesized, later, index) in [(375, 1429, 2483, 5), (400, 1454, 2508, 6)] {
        let seed = vec![31, data, 526, 895, 0, 0, 0, 0];
        let mut before = Book::<2>::new([2, 4], seed.clone());
        assert_eq!(before.run(6), (6, false));
        assert_eq!(before.shape, [3, 5]);
        assert_eq!(before.get(&[1, 1]), 526);
        assert_eq!(before.get(&[0, 1]), data);
        assert!(before.axis_spans[1]
            .iter()
            .any(|s| s.birth_tick == 2 && s.fill_id == data));

        let mut book = Book::<2>::new([2, 4], seed.clone());
        let mut reads = Vec::new();
        assert_eq!(
            book.run_observed(12, |_, glyph| reads.push(glyph)),
            (12, false)
        );
        assert_eq!(
            reads,
            [
                31,
                data,
                data,
                526,
                895,
                526,
                526,
                synthesized,
                synthesized,
                synthesized,
                526,
                later
            ]
        );
        assert!(book.axis_spans[0]
            .iter()
            .any(|s| s.birth_tick == 7 && s.fill_id == synthesized));
        let last = book.deltas.last().unwrap();
        assert_eq!((last.tick, last.axis, last.insert_idx), (11, 0, index));
        book.reverse_all();
        assert_eq!(book.shape, [2, 4]);
        for (i, glyph) in seed.into_iter().enumerate() {
            assert_eq!(book.get(&[i / 4, i % 4]), glyph);
        }
    }
}

#[test]
fn copied_data_flows_through_multiple_syntheses() {
    for (data, outputs) in [(375, [1429, 2483, 3537]), (400, [1454, 2508, 3562])] {
        let seed = vec![31, data, 526, 895, 0, 0, 0, 0];
        let checkpoints = [(6, [1, 1]), (10, [2, 0]), (15, [3, 0])];
        for (i, (tick, pos)) in checkpoints.into_iter().enumerate() {
            let mut before = Book::<2>::new([2, 4], seed.clone());
            assert_eq!(before.run(tick).0, tick);
            assert_eq!([tick / before.shape[1], tick % before.shape[1]], pos);
            assert_eq!(before.get(&pos), 526);
            assert_eq!(
                before.get(&[pos[0] - 1, pos[1]]),
                if i == 0 { data } else { outputs[i - 1] }
            );

            let mut after = Book::<2>::new([2, 4], seed.clone());
            assert_eq!(after.run(tick + 1).0, tick + 1);
            assert_eq!(
                after.deltas.last().map(|d| (d.tick, d.axis)),
                Some((tick, 0))
            );
            assert!(after.axis_spans[0]
                .iter()
                .any(|s| s.birth_tick == tick + 1 && s.fill_id == outputs[i]));
        }
    }
}

#[test]
fn instruction_digit_selects_distinct_growth_trajectories() {
    for (
        data,
        copies_at_first_splice,
        expected_shape,
        expected_splices,
        branch_glyph,
        branch_axis,
    ) in [
        (375, true, [1178, 400], 1572, 3537, None),
        (400, true, [1335, 667], 1996, 3562, Some(1)),
        (425, false, [1987, 4], 1985, 526, Some(0)),
        (450, true, [1983, 5], 1982, 3612, None),
        (475, true, [2, 2003], 1999, 475, Some(1)),
    ] {
        let seed = vec![31, data, 526, 895, 0, 0, 0, 0];
        let mut book = Book::<2>::new([2, 4], seed.clone());
        let mut reads = Vec::new();
        assert_eq!(
            book.run_observed(2000, |_, glyph| reads.push(glyph)),
            (2000, false)
        );
        assert_eq!(
            book.deltas
                .iter()
                .find(|d| d.tick == 1)
                .map(|d| (d.axis, d.insert_idx)),
            copies_at_first_splice.then_some((1, 1))
        );
        assert_eq!(
            book.axis_spans
                .iter()
                .flat_map(|axis| axis.iter())
                .any(|span| span.birth_tick == 2 && span.fill_id == data),
            copies_at_first_splice
        );
        assert_eq!(reads[16], branch_glyph);
        assert_eq!(
            book.deltas.iter().find(|d| d.tick == 16).map(|d| d.axis),
            branch_axis
        );
        assert_eq!(book.shape, expected_shape);
        assert_eq!(book.deltas.len(), expected_splices);
        let mut axes = vec![None; 2000];
        for delta in &book.deltas {
            axes[delta.tick] = Some(delta.axis);
        }
        for tick in 300..2000 {
            let expected_axis = match data {
                375 => match tick % 5 {
                    1 => Some(1),
                    2 | 3 | 4 => Some(0),
                    _ => None,
                },
                400 => Some(if tick % 3 == 0 { 1 } else { 0 }),
                425 | 450 => Some(0),
                475 => Some(1),
                _ => unreachable!(),
            };
            assert_eq!(axes[tick], expected_axis, "data {data}, tick {tick}");
        }
        book.reverse_all();
        assert_eq!(book.shape, [2, 4]);
        for (i, glyph) in seed.into_iter().enumerate() {
            assert_eq!(book.get(&[i / 4, i % 4]), glyph);
        }
    }
}

#[test]
fn wrapped_copy_gate_selects_row_or_column_growth() {
    for (copied, expected_shape, expected_splices, row_mode) in
        [(1085, [187, 5], 184, true), (1090, [4, 67], 63, false)]
    {
        let mut seed = vec![34u64; 16];
        seed[11] = copied;
        seed[12] = 9686;
        let mut book = Book::<2>::new([4, 4], seed.clone());
        let mut reads = Vec::new();
        assert_eq!(
            book.run_observed(200, |_, glyph| reads.push(glyph)),
            (200, false)
        );

        assert_eq!(reads[11], copied);
        assert_eq!(reads[12], 9686);
        assert_eq!(reads[13], copied);
        assert_eq!(
            book.deltas
                .iter()
                .find(|d| d.tick == 12)
                .map(|d| (d.axis, d.insert_idx)),
            Some((1, 3))
        );
        assert!(book.axis_spans[1]
            .iter()
            .any(|span| span.birth_tick == 13 && span.fill_id == copied));
        assert_eq!(
            book.deltas.iter().find(|d| d.tick == 13).map(|d| d.axis),
            row_mode.then_some(0)
        );
        assert_eq!(book.shape, expected_shape);
        assert_eq!(book.deltas.len(), expected_splices);

        for tick in 100..200 {
            let axis = book.deltas.iter().find(|d| d.tick == tick).map(|d| d.axis);
            assert_eq!(
                axis,
                if row_mode {
                    Some(0)
                } else if tick % 3 == 0 {
                    Some(1)
                } else {
                    None
                }
            );
        }

        book.reverse_all();
        assert_eq!(book.shape, [4, 4]);
        for (index, glyph) in seed.into_iter().enumerate() {
            assert_eq!(book.get(&[index / 4, index % 4]), glyph);
        }
    }
}

#[test]
fn last_pass_bit_controls_a_wrapped_branch() {
    let mut traces = Vec::new();
    for (bit, expected_axis, expected_landing, next_branch) in [
        (190, Some(1), [3, 2], ([3, 4], 0, 3, 90)),
        (192, None, [4, 0], ([4, 2], 1, 4, 192)),
    ] {
        let mut seed = vec![34u64; 20];
        seed[11] = 90;
        seed[15] = 90;
        seed[17] = bit;
        seed[18] = 6586;
        let mut book = Book::<2>::new([5, 4], seed.clone());
        let mut events = Vec::new();
        assert_eq!(book.run_traced(23, |event| events.push(event)), (23, false));

        assert_eq!((events[17].coords, events[17].glyph), ([4, 1], bit));
        assert_eq!(
            (events[18].coords, events[18].glyph, events[18].last_pass),
            ([4, 2], 6586, bit)
        );
        assert_eq!(
            events[18]
                .splice
                .map(|write| (write.axis, write.insert_idx, write.fill_id)),
            Some((1, 4, bit))
        );
        assert_eq!(events[19].coords, [3, 4]);
        assert_eq!(events[19].glyph, bit);
        assert_eq!(
            events[19]
                .splice
                .map(|write| (write.axis, write.insert_idx, write.fill_id)),
            expected_axis.map(|axis| (axis, 4, 6586))
        );
        assert_eq!(events[20].coords, expected_landing);
        assert_eq!(events[20].glyph, 34);
        assert_eq!(
            (
                events[22].coords,
                events[22].glyph,
                events[22]
                    .splice
                    .map(|write| (write.axis, write.insert_idx, write.fill_id))
            ),
            (
                next_branch.0,
                6586,
                Some((next_branch.1, next_branch.2, next_branch.3))
            )
        );
        traces.push(events);

        book.reverse_all();
        assert_eq!(book.shape, [5, 4]);
        for (index, glyph) in seed.into_iter().enumerate() {
            assert_eq!(book.get(&[index / 4, index % 4]), glyph);
        }
    }
    assert_eq!(traces[0][..17], traces[1][..17]);
}

#[test]
fn embedded_query_copies_the_matching_payload() {
    // The two candidates compare against the request at their shared corner.
    let right_candidate = 6300;
    let lower_candidate = 707;
    let extractor = 184;
    let blank = 34;

    for (request, payload, extract_tick, ticks) in [
        (90, right_candidate, 6, 10),
        (92, 92, 5, 8),
        (94, lower_candidate, 5, 12),
    ] {
        let seed = vec![
            request,
            right_candidate,
            blank,
            lower_candidate,
            blank,
            extractor,
        ];
        let mut book = Book::<2>::new([2, 3], seed.clone());
        let mut reads = Vec::new();
        assert_eq!(
            book.run_observed(ticks, |_, glyph| reads.push(glyph)),
            (ticks, true)
        );

        assert_eq!(
            &reads[extract_tick - 1..extract_tick + 3],
            &[blank, extractor, payload, extractor],
            "request {request}"
        );
        assert_eq!(
            book.deltas
                .last()
                .map(|splice| (splice.tick, splice.axis, splice.insert_idx)),
            Some((extract_tick, 1, 2))
        );
        assert_eq!(book.get(&[1, 2]), payload);

        book.reverse_all();
        assert_eq!(book.shape, [2, 3]);
        for (index, glyph) in seed.into_iter().enumerate() {
            assert_eq!(book.get(&[index / 3, index % 3]), glyph);
        }
    }
}

#[test]
fn synthesis_updates_the_same_right_edge_slot() {
    let writer = 624;
    let seed = vec![0, 34, 0, writer];
    let mut book = Book::<2>::new([2, 2], seed.clone());
    let cycle = [1250, 2500, 625, 1875, 3125];
    let laps = 3 * cycle.len();
    let ticks = 2 + 2 * laps + 1;
    let mut reads = Vec::new();
    assert_eq!(
        book.run_observed(ticks, |_, glyph| reads.push(glyph)),
        (ticks, false)
    );

    assert_eq!(&reads[..3], &[0, 34, 0]);
    assert_eq!(book.deltas.len(), laps);
    for (lap, splice) in book.deltas.iter().enumerate() {
        let width = lap + 2;
        let tick = 2 * width - 1;
        let emitted = cycle[lap % cycle.len()];
        assert_eq!(
            (splice.tick, splice.axis, splice.insert_idx),
            (tick, 1, width - 1)
        );
        assert_eq!(&reads[tick..=tick + 1], &[writer, emitted]);
        assert_eq!(book.get(&[1, width - 1]), emitted);
    }
    assert_eq!(book.shape, [2, 2 + laps]);

    book.reverse_all();
    assert_eq!(book.shape, [2, 2]);
    for (index, glyph) in seed.into_iter().enumerate() {
        assert_eq!(book.get(&[index / 2, index % 2]), glyph);
    }
}

#[test]
fn right_edge_loop_exits_and_a_later_row_reads_its_writes() {
    let writer = 63000;
    for (input, output) in [
        (41, &[63547, 64553, 65559, 63440][..]),
        (43, &[63549, 64555][..]),
    ] {
        for left in [10, 33] {
            let seed = vec![1, 50, input, writer, left, 34];
            let mut book = Book::new([3, 2], seed.clone());
            let width = 2 + output.len();
            let mut events = Vec::new();
            let result = book.run_traced(3 * width, |e| events.push(e));

            for (i, &glyph) in output.iter().enumerate() {
                let tick = 3 + 2 * i;
                let e = events[tick];
                assert_eq!((e.coords, e.glyph), ([1, i + 1], writer));
                let write = e.splice.unwrap();
                assert_eq!(
                    (write.axis, write.insert_idx, write.fill_id),
                    (1, i + 1, glyph)
                );
                assert_eq!(write.back_id, events[tick - 1].glyph);
                assert_eq!(events[tick + 1].coords, e.coords);
                assert_eq!(events[tick + 1].glyph, glyph);
                assert!(events[tick + 1].splice.is_none());
            }
            let exit = events[2 * width - 1];
            assert_eq!(
                (exit.glyph, exit.last_pass, exit.splice),
                (writer, *output.last().unwrap(), None)
            );

            let downstream = &events[2 * width..];
            if input == 41 && left == 33 {
                // The first output fails against 33, returning to the start of row two.
                assert_eq!(result, (3 * width, false));
                for pair in downstream.chunks_exact(2) {
                    assert_eq!((pair[0].coords, pair[0].glyph), ([2, 0], left));
                    assert_eq!((pair[1].coords, pair[1].glyph), ([2, 1], output[0]));
                    let write = pair[1].splice.unwrap();
                    assert_eq!(
                        (write.axis, write.insert_idx, write.fill_id),
                        (1, 1, output[0])
                    );
                }
            } else {
                assert_eq!(result, (3 * width, true));
                assert!(downstream.iter().all(|e| e.splice.is_none()));
                assert!(downstream
                    .iter()
                    .map(|e| e.glyph)
                    .eq([left].into_iter().chain(output.iter().copied()).chain([34])));
            }
            book.reverse_all();
            assert_eq!(book.shape, [3, 2]);
            for (i, glyph) in seed.into_iter().enumerate() {
                assert_eq!(book.get(&[i / 2, i % 2]), glyph);
            }
        }
    }
}

#[test]
fn binary_word_is_rescanned_twice_between_squares() {
    use alexandria::hyper::Write;

    let end = 32;
    let writer = 3124;
    for k in 2..=6 {
        for bits in 0..1 << (k - 1) {
            let word: Vec<_> = (0..k - 1)
                .map(|c| if bits & (1 << c) == 0 { 3335 } else { 3337 })
                .collect();
            let tail = word[k - 2];
            let mut seed = vec![34; k * k];
            seed.extend_from_slice(&word);
            seed.push(writer);
            let mut book = Book::new([k + 1, k], seed.clone());
            let mut n = k;
            let result = book.run_traced(end * end, |e| {
                if e.tick < k * k {
                    assert_eq!(e.shape, [k + 1, k]);
                    assert_eq!(e.coords, [e.tick / k, e.tick % k]);
                    assert_eq!((e.glyph, e.splice), (34, None));
                    return;
                }
                let phase = e.tick - n * n;
                let widened = phase >= n;
                let c = if widened { phase - n } else { phase };
                let reset = phase == 2 * n;
                assert_eq!(
                    e.shape,
                    [n + 1 + usize::from(reset), n + usize::from(widened)]
                );
                assert_eq!(e.coords, [n, c]);
                if c < n - 1 {
                    assert_eq!(e.glyph, word[c.min(k - 2)]);
                    assert_eq!(e.splice, None);
                } else if reset {
                    assert_eq!((e.glyph, e.splice), (writer, None));
                    n += 1;
                } else {
                    assert_eq!(e.glyph, if widened { tail } else { writer });
                    assert_eq!(
                        e.splice,
                        Some(Write {
                            axis: usize::from(!widened),
                            insert_idx: if widened { n } else { n - 1 },
                            back_id: tail,
                            fill_id: if widened { writer } else { tail },
                        })
                    );
                }
            });
            assert_eq!(result, (end * end, false));
            assert_eq!((n, book.shape), (end, [end + 1, end]));
            for c in 0..end - 1 {
                assert_eq!(book.get(&[end, c]), word[c.min(k - 2)]);
            }
            assert_eq!(book.get(&[end, end - 1]), writer);
            book.reverse_all();
            assert_eq!(book.shape, [k + 1, k]);
            for (i, glyph) in seed.into_iter().enumerate() {
                assert_eq!(book.get(&[i / k, i % k]), glyph);
            }
        }
    }
}

#[test]
fn earlier_bit_can_change_a_later_write_but_disrupt_the_rescan() {
    for (bit, first_branch, expected_writes) in [
        (
            3335,
            Some((1, 1, 3335, 2696)),
            vec![(29, 3335), (41, 3335), (130, 5821)],
        ),
        (3337, None, vec![(19, 3335), (29, 3335), (41, 3335)]),
    ] {
        let mut seed = vec![34; 16];
        seed.extend([bit, 1242, 3335, 3124]);
        let mut book = Book::new([5, 4], seed.clone());
        let mut branch = None;
        let mut writes = Vec::new();
        let result = book.run_traced(256, |e| {
            if e.tick == 17 {
                assert_eq!((e.coords, e.glyph, e.last_pass), ([4, 1], 1242, bit));
                branch = Some(
                    e.splice
                        .map(|w| (w.axis, w.insert_idx, w.back_id, w.fill_id)),
                );
            }
            if e.glyph == 3124 {
                if let Some(w) = e.splice {
                    if w.axis == 1 {
                        writes.push((e.tick, w.fill_id));
                    }
                }
            }
        });
        assert_eq!(result, (256, false));
        assert_eq!(branch, Some(first_branch));
        assert_eq!(&writes[..3], expected_writes);
        if bit == 3337 {
            assert!(writes.iter().all(|&(_, fill)| fill == 3335));
        }
        book.reverse_all();
        assert_eq!(book.shape, [5, 4]);
        for (i, glyph) in seed.into_iter().enumerate() {
            assert_eq!(book.get(&[i / 4, i % 4]), glyph);
        }
    }
}

#[test]
fn synthesized_glyph_can_be_copied_and_trigger_growth() {
    let mut seed = vec![34u64; 16];
    seed[11] = 1126;
    seed[12] = 9686;
    let mut book = Book::<2>::new([4, 4], seed.clone());
    let mut reads = Vec::new();
    assert_eq!(
        book.run_observed(60, |_, glyph| reads.push(glyph)),
        (60, false)
    );

    assert_eq!(
        &reads[11..19],
        &[1126, 2288, 2288, 2288, 2288, 9686, 2288, 2288]
    );
    assert_eq!(
        book.deltas
            .iter()
            .filter(|delta| delta.tick <= 18)
            .map(|delta| (delta.tick, delta.axis, delta.insert_idx))
            .collect::<Vec<_>>(),
        [(11, 0, 3), (16, 1, 3), (18, 0, 5)]
    );
    assert!(book.axis_spans[0]
        .iter()
        .any(|span| span.birth_tick == 12 && span.fill_id == 2288));
    assert!(book.axis_spans[1]
        .iter()
        .any(|span| span.birth_tick == 17 && span.fill_id == 2288));

    book.reverse_all();
    assert_eq!(book.shape, [4, 4]);
    for (index, glyph) in seed.into_iter().enumerate() {
        assert_eq!(book.get(&[index / 4, index % 4]), glyph);
    }
}
