use alexandria::hyper::Codex;

const SEED: [u64; 8] = [31_321, 802_934, 125_300, 0, 0, 0, 0, 0];
const TICKS: usize = 10_000;

fn check_cycle(ticks: usize) {
    assert!(ticks >= 5);
    let mut codex = Codex::from_nd_cube(2, SEED.to_vec());
    let mut reads = Vec::with_capacity(ticks);
    let result = codex.run_observed(ticks, |_, glyph| reads.push(glyph));
    assert_eq!(result, (ticks, false));

    let mut event_index = 0;
    for tick in 0..ticks {
        let expected = if tick < 3 {
            Some((1, [2, 1, 2][tick]))
        } else if tick == 3 {
            assert_eq!(reads[tick], 805_681);
            None
        } else if tick == 4 {
            assert_eq!(reads[tick], 808_312);
            Some((0, 2))
        } else {
            let (axis, index, glyph) = match (tick - 5) % 3 {
                0 => (0, 3, 808_312),
                1 => (2, 1, 125_300),
                _ => (1, 5, 125_300),
            };
            assert_eq!(reads[tick], glyph, "read at tick {tick}");
            Some((axis, index))
        };
        if let Some((axis, insert_idx)) = expected {
            let delta = codex.deltas[event_index];
            assert_eq!(delta.tick, tick);
            assert_eq!((delta.axis, delta.insert_idx), (axis, insert_idx));
            event_index += 1;
        }
    }
    assert_eq!(event_index, codex.deltas.len());

    let cycles = (ticks - 5) / 3;
    let remainder = (ticks - 5) % 3;
    let expected_shape = [
        3 + cycles + usize::from(remainder >= 1),
        5 + cycles + usize::from(remainder >= 3),
        2 + cycles + usize::from(remainder >= 2),
    ];
    assert_eq!(codex.shape, expected_shape);
    println!(
        "3D: seed {SEED:?}; {ticks} reads; shape {:?}; {} logical cells",
        codex.shape,
        codex.total_cells()
    );

    codex.reverse_all();
    assert_eq!(codex.shape, [2; 3]);
    for (flat, glyph) in SEED.into_iter().enumerate() {
        let coords = [flat / 4, flat / 2 % 2, flat % 2];
        assert_eq!(codex.get(&coords), glyph);
    }
}

fn main() {
    check_cycle(TICKS);
}

#[test]
fn seed_sustains_a_periodic_three_axis_splice_cycle() {
    check_cycle(10_000);
}
