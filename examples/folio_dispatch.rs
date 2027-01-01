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
