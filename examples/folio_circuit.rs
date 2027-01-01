//! Straight-line Boolean circuits on the single-reader Folio.
//! Each instruction is a seed glyph, not a callback into the running Book.
use alexandria::hyper::Book;

const BLANK: u64 = 34;
const EMPTY: u64 = 4;
// Contrast with zero, but insert to the right so a false result re-arms the test.
const OUTPUT: u64 = 5 * 3 + 25 * 2 + 3125;

// Even valences pass vertically. Horizontal contrast fails on equality,
// inserting last_fail immediately before this instruction (action 1).
fn exchange(value: u64) -> u64 {
    value + 5 * 3 + 25 * 2 + 125
}

#[derive(Default)]
struct Circuit {
    bits: Vec<bool>,
    program: Vec<(usize, u64)>,
}

// Consumed wires cannot be reused without an explicit fan-out.
struct Wire(usize);

impl Circuit {
    fn input(&mut self, bit: bool) -> Wire {
        self.bits.push(bit);
        Wire(self.bits.len() - 1)
    }

    fn fork(&mut self, Wire(a): Wire) -> (Wire, Wire) {
        let Wire(b) = self.input(false);
        let Wire(c) = self.input(true);
        self.program
            .extend([(a, 2), (b, 0), (b, EMPTY), (c, 2), (a, EMPTY), (c, EMPTY)]);
        (Wire(a), Wire(b))
    }

    fn nand(&mut self, Wire(a): Wire, Wire(b): Wire) -> Wire {
        let Wire(c) = self.input(false);
        let Wire(d) = self.input(true);
        self.program.extend([
            (a, 0),
            (b, 2),
            (a, EMPTY),
            (c, 0),
            (c, EMPTY),
            (d, 2),
            (b, EMPTY),
            (d, EMPTY),
        ]);
        Wire(d)
    }

    fn run(&self, Wire(out): Wire) -> bool {
        // A row-r column splice backs up r-1 columns. Keep it on its row.
        let pad = self.program.len();
        let height = self.program.len() + 3;
        let width = pad + 4 * self.bits.len();
        let mut seed = vec![BLANK; height * width];
        for (i, &bit) in self.bits.iter().enumerate() {
            let value = 2 * u64::from(bit);
            let base = pad + 4 * i;
            // Load a bit into last_fail, then deposit it in the slot.
            seed[width + base..width + base + 4].copy_from_slice(&[
                90 + value,
                exchange(value),
                90 + EMPTY,
                exchange(EMPTY),
            ]);
            for row in 2..height {
                seed[row * width + base] = 90;
                seed[row * width + base + 2] = 90 + EMPTY;
            }
        }
        for (step, &(slot, value)) in self.program.iter().enumerate() {
            seed[(step + 2) * width + pad + 4 * slot + 3] = exchange(value);
        }
        seed[(height - 1) * width + pad + 4 * out + 3] = OUTPUT;

        let mut book = Book::new([height, width], seed.clone());
        let max_width = width + 2 * self.bits.len() + self.program.len();
        let mut output = None;
        let mut visits = 0;
        let row = height - 1;
        let (ticks, halted) = book.run_traced(height * max_width + row, |e| {
            if e.glyph == OUTPUT {
                assert_eq!(e.coords[0], row);
                assert_eq!(
                    e.last_fail,
                    if visits == 0 { exchange(EMPTY) } else { OUTPUT }
                );
                let first = *output.get_or_insert(e);
                assert_eq!(e.coords, first.coords);
                assert_eq!(e.tick, first.tick + visits * row);
                assert_eq!(e.last_pass, first.last_pass);
                visits += 1;
                if let Some(write) = e.splice {
                    assert_eq!((write.axis, write.insert_idx), (1, e.coords[1] + 1));
                }
                return;
            }
            if let Some(write) = e.splice {
                assert_eq!((write.axis, write.insert_idx), (1, e.coords[1]));
                assert_ne!(write.fill_id % 5, e.glyph % 5);
            }
        });
        let first = output.expect("reader did not reach the output");
        assert_eq!(first.last_pass, exchange(2 * u64::from(halted)));
        if halted {
            assert_eq!(ticks, book.total_cells());
            assert_eq!(visits, 1);
        } else {
            assert!(visits >= 2);
        }
        book.reverse_all();
        assert_eq!(book.shape, [height, width]);
        for (i, glyph) in seed.into_iter().enumerate() {
            assert_eq!(book.get(&[i / width, i % width]), glyph);
        }
        halted
    }
}

fn xor(x: bool, y: bool) -> bool {
    let mut circuit = Circuit::default();
    let x = circuit.input(x);
    let y = circuit.input(y);
    let (a, b) = circuit.fork(x);
    let (c, d) = circuit.fork(y);
    let t = circuit.nand(a, c);
    let (e, f) = circuit.fork(t);
    let left = circuit.nand(b, e);
    let right = circuit.nand(d, f);
    let out = circuit.nand(left, right);
    circuit.run(out)
}

fn main() {
    for x in [false, true] {
        for y in [false, true] {
            let result = xor(x, y);
            assert_eq!(result, x ^ y);
            println!("{x} XOR {y} = {result}");
        }
    }
}

#[test]
fn nand_truth_table() {
    for x in [false, true] {
        for y in [false, true] {
            let mut circuit = Circuit::default();
            let a = circuit.input(x);
            let b = circuit.input(y);
            let out = circuit.nand(a, b);
            assert_eq!(circuit.run(out), !(x && y));
        }
    }
}

#[test]
fn composed_fan_out_and_nand() {
    for x in [false, true] {
        for y in [false, true] {
            assert_eq!(xor(x, y), x ^ y);
        }
    }
}
