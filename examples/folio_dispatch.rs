//! Three queues of destinations, each ending in a reusable transition.
//! The Book runs once. The queue model only checks the resulting trace.
use alexandria::hyper::Book;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    A = 1,
    B,
    C,
}

use State::*;

impl State {
    // Identical gates and valence. Only omega distinguishes the three destinations.
    fn letter(self) -> u64 {
        539 + 15625 * (1 + self as u64)
    }

    fn selector(self) -> u64 {
        match self {
            A => 32871,
            B => 48497,
            C => 64123,
        }
    }
}

struct Program<'a> {
    queues: [&'a [State]; 3],
    tails: [State; 3],
}

impl Program<'_> {
    fn word(&self) -> Vec<u64> {
        let mut word = Vec::new();
        for (i, state) in [A, B, C].into_iter().enumerate() {
            let v = state as u64;
            for &dest in self.queues[i] {
                // When selected, the spacer fails vertically, preserving last_pass.
                // Inserting the letter breaks horizontal equality at the one-shot writer.
                word.extend([dest.letter(), 1560 + v, 1550 + v]);
            }
            // The tail tests >= instead: every new letter still has valence four.
            word.extend([self.tails[i].letter(), 1525 + v]);
        }
        word
    }

    fn check(&self, start: State, rounds: usize) -> Vec<State> {
        let mut word = self.word();
        let k = word.len();
        let mut seed = vec![start as u64; k * k];
        seed.extend_from_slice(&word);
        let mut book = Book::new([k + 1, k], seed.clone());
        let mut events = Vec::new();
        let ticks = (k + rounds).pow(2);
        let result = book.run_traced(ticks, |e| {
            if let Some(w) = e.splice {
                if w.axis == 1 || w.insert_idx == e.coords[0] {
                    events.push((e, w));
                } else {
                    // Inactive gates can add rows, but only below the program.
                    assert_eq!(w.insert_idx, (e.coords[0] + 2).min(e.shape[0]));
                }
            }
        });
        assert_eq!(result, (ticks, false));
        assert_eq!(events.len(), rounds * 2);

        let mut queues = self.queues;
        let mut state = start;
        let mut path = vec![start];
        for (round, pair) in events.chunks_exact(2).enumerate() {
            let n = k + round;
            let i = state as usize - 1;
            let consumed = self.queues[i].len() - queues[i].len();
            let (dest, writer, occurrence) = match queues[i].split_first() {
                Some((&head, rest)) => {
                    queues[i] = rest;
                    (head, 1550 + state as u64, consumed)
                }
                None => (self.tails[i], 1525 + state as u64, 0),
            };
            let c = word
                .iter()
                .enumerate()
                .filter_map(|(j, &x)| (x == writer).then_some(j))
                .nth(occurrence)
                .expect("missing transition");
            let (fire, column) = pair[0];
            assert_eq!(
                (fire.tick, fire.coords, fire.shape[1]),
                (n * n + c, [n, c], n)
            );
            assert_eq!((fire.glyph, fire.last_pass), (writer, dest.letter()));
            assert_eq!((column.axis, column.insert_idx), (1, c));
            assert_eq!(
                (column.back_id, column.fill_id),
                (word[c - 1], dest.letter())
            );
            word.insert(c, dest.letter());

            let (decode, row) = pair[1];
            assert_eq!(decode.tick, fire.tick + n);
            assert_eq!((decode.coords, decode.shape[1]), ([n, c], n + 1));
            assert_eq!((decode.glyph, row.back_id), (dest.letter(), dest.letter()));
            assert_eq!(
                (row.axis, row.insert_idx, row.fill_id),
                (0, n, dest.selector())
            );
            state = dest;
            path.push(state);
        }
        let n = k + rounds;
        assert_eq!(book.shape[1], n);
        let control = if rounds == 0 {
            start as u64
        } else {
            state.selector()
        };
        for (c, &glyph) in word.iter().enumerate() {
            assert_eq!(book.get(&[n, c]), glyph);
            assert_eq!(book.get(&[n - 1, c]), control);
        }
        book.reverse_all();
        assert_eq!(book.shape, [k + 1, k]);
        for (i, glyph) in seed.into_iter().enumerate() {
            assert_eq!(book.get(&[i / k, i % k]), glyph);
        }
        path
    }
}

fn example() -> Program<'static> {
    Program {
        queues: [&[C, A, B], &[C, B], &[A, B, A]],
        tails: [B, C, A],
    }
}

fn main() {
    println!("{:?}", example().check(A, 18));
}

#[test]
fn all_three_state_transition_tables() {
    for a in [A, B, C] {
        for b in [A, B, C] {
            for c in [A, B, C] {
                let program = Program {
                    queues: [&[]; 3],
                    tails: [a, b, c],
                };
                for start in [A, B, C] {
                    program.check(start, 12);
                }
            }
        }
    }
}

#[test]
fn interleaved_queues_resume_where_they_left_off() {
    assert_eq!(
        example().check(A, 12),
        [A, C, A, A, B, C, B, B, C, A, B, C, A]
    );
}

#[test]
fn a_freshly_inserted_writer_fires_and_rearms_its_producer() {
    let (writer, producer, left) = (1211, 8129, 889);
    let (select, spent) = (3635, 3313);
    let mut seed = vec![4; 9];
    seed.extend([writer, producer, left]);
    let mut book = Book::new([4, 3], seed.clone());
    let end = 3 + 2 * 16;
    let mut n = 3;
    let result = book.run_traced(end * end, |e| {
        if e.tick < 9 {
            assert_eq!((e.glyph, e.splice), (4, None));
            return;
        }
        let t = e.tick - n * n;
        let push = n % 2 == 1;
        let width = n + usize::from(t > if push { 1 } else { 3 });
        assert_eq!(e.shape[1], width);
        assert_eq!(e.coords, [e.tick / width, e.tick % width]);
        let below = (e.coords[0] + 3).min(e.shape[0]);
        // Each tuple is (axis, index, back neighbor, fill). The two phases
        // reach the new column by different routes: wrap and rescan.
        let (glyph, write) = if push {
            match t {
                0 => (writer, None),
                1 => (producer, Some((1, 3, writer, writer))),
                2 => (writer, Some((0, n, writer, select))),
                _ if t < n => {
                    let back = if t == 3 { spent } else { select };
                    (producer, Some((0, below, back, back)))
                }
                _ => (select, None),
            }
        } else {
            match e.coords {
                [r, _] if r < n => (select, None),
                [_, 0] => (writer, None),
                [_, 2] => (left, None),
                [_, 3] if t == 3 => (writer, Some((1, 3, left, spent))),
                [_, 3] => {
                    assert_eq!(e.last_fail, producer);
                    (spent, Some((0, n, spent, producer)))
                }
                _ => (producer, Some((0, below, select, select))),
            }
        };
        assert_eq!(e.glyph, glyph, "tick {}", e.tick);
        assert_eq!(
            e.splice
                .map(|w| (w.axis, w.insert_idx, w.back_id, w.fill_id)),
            write,
            "tick {}",
            e.tick
        );
        if t == 2 * n {
            n += 1;
        }
    });
    assert_eq!(result, (end * end, false));
    assert_eq!((n, book.shape[1]), (end, end));
    for c in 3..end {
        assert_eq!(book.get(&[end, c]), if c % 2 == 1 { spent } else { writer });
    }
    book.reverse_all();
    assert_eq!(book.shape, [4, 3]);
    for (i, glyph) in seed.into_iter().enumerate() {
        assert_eq!(book.get(&[i / 3, i % 3]), glyph);
    }
}
