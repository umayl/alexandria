//! Feasibility study for UNLOGGED-BOOK-PREIMAGE on `Book<2>`.
//!
//! Question: given only the visible glyph array `G` of a Folio (no splice log) and a tick count `T`,
//! is there a seed whose run reaches tick `T` with visible array `G`?
//!
//! Facts used (checked here, proved for a dense model in `proofs/OneWay.lean`):
//! * the reader's flat index equals the tick and must stay below the volume, so `T <= |G|`;
//! * the grid after `t` ticks is `G` restricted to the lines present at `t` (newest slice wins at
//!   every crossing, seed cells are overrides), so every seed is an order-preserving subgrid of `G`
//!   and every splice inserted a line that was uniform when it was born.
//!
//! The example (1) runs a dense model beside `Book<2>`, (2) counts preimages exhaustively over small,
//! explicitly stated seed spaces, (3) runs an exact backward peeling solver and checks it against
//! the exhaustive counts, and (4) measures the size of the peeling search on larger instances.
//!
//! Variants: EXACT(G, T) asks for a seed that reaches tick `T` (halting exactly at `T` counts) with
//! visible array `G`; HALT(G) is EXACT(G, |G|) with the reader at the volume; WITHIN(G, T) is the
//! union of EXACT(G, t) for `t <= T`. Since `T <= |G|`, all three are in NP with the seed (or the
//! line sets it occupies) as certificate and an `O(|G|^2)` dense replay as verifier.

use alexandria::hyper::{fast_gate_pass, splice_fill, Book, HyperGlyph};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

type G2 = HyperGlyph<2>;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Grid {
    h: usize,
    w: usize,
    c: Vec<u64>,
}

impl Grid {
    fn new(h: usize, w: usize, c: Vec<u64>) -> Self {
        assert_eq!(h * w, c.len());
        Self { h, w, c }
    }
    fn total(&self) -> usize {
        self.h * self.w
    }
    fn at(&self, r: usize, c: usize) -> u64 {
        self.c[r * self.w + c]
    }
    fn insert_row(&mut self, idx: usize, fill: u64) {
        let at = idx * self.w;
        self.c.splice(at..at, std::iter::repeat(fill).take(self.w));
        self.h += 1;
    }
    fn insert_col(&mut self, idx: usize, fill: u64) {
        let mut c = Vec::with_capacity(self.h * (self.w + 1));
        for r in 0..self.h {
            let row = &self.c[r * self.w..(r + 1) * self.w];
            c.extend_from_slice(&row[..idx]);
            c.push(fill);
            c.extend_from_slice(&row[idx..]);
        }
        self.c = c;
        self.w += 1;
    }
    fn without_row(&self, i: usize) -> Self {
        let mut c = self.c.clone();
        c.drain(i * self.w..(i + 1) * self.w);
        Self { h: self.h - 1, w: self.w, c }
    }
    fn without_col(&self, j: usize) -> Self {
        let c = (0..self.h)
            .flat_map(|r| (0..self.w).filter(move |&k| k != j).map(move |k| (r, k)))
            .map(|(r, k)| self.at(r, k))
            .collect();
        Self { h: self.h, w: self.w - 1, c }
    }
    fn row_uniform(&self, i: usize) -> Option<u64> {
        let f = self.at(i, 0);
        (0..self.w).all(|k| self.at(i, k) == f).then_some(f)
    }
    fn col_uniform(&self, j: usize) -> Option<u64> {
        let f = self.at(0, j);
        (0..self.h).all(|r| self.at(r, j) == f).then_some(f)
    }
    fn key(&self) -> u128 {
        let mut a = DefaultHasher::new();
        let mut b = DefaultHasher::new();
        0xA1u8.hash(&mut b);
        self.hash(&mut a);
        self.hash(&mut b);
        ((a.finish() as u128) << 64) | b.finish() as u128
    }
}

/// Gate outcome of the glyph at flat address `k`: `None` if it passes, else `(axis, back_id)`.
fn judge(g: &Grid, k: usize) -> (usize, usize, u64, Option<(usize, u64)>) {
    let (r, c) = (k / g.w, k % g.w);
    let x = g.at(r, c);
    let hg = G2::decode(x);
    let nbs = [g.at(r.saturating_sub(1), c), g.at(r, c.saturating_sub(1))];
    let fail = (0..2)
        .find(|&d| !fast_gate_pass(hg.gates[d], hg.v, G2::decode(nbs[d]).v))
        .map(|d| (d, nbs[d]));
    (r, c, x, fail)
}

#[derive(Clone, Debug)]
struct Dense {
    g: Grid,
    t: usize,
    lp: u64,
    lf: u64,
}

impl Dense {
    fn new(g: Grid) -> Self {
        let x = g.c[0];
        Self { g, t: 0, lp: x, lf: x }
    }
    fn step(&mut self) -> bool {
        if self.t >= self.g.total() {
            return false;
        }
        let (r, c, x, fail) = judge(&self.g, self.t);
        let hg = G2::decode(x);
        match fail {
            None => self.lp = x,
            Some((axis, back)) => {
                let fill = splice_fill(&hg, back, self.lp, self.lf);
                self.lf = x;
                if axis == 0 {
                    let idx = (r + hg.offsets[0] as usize).min(self.g.h);
                    self.g.insert_row(idx, fill);
                } else {
                    let idx = (c + hg.offsets[1] as usize).min(self.g.w);
                    self.g.insert_col(idx, fill);
                }
            }
        }
        self.t += 1;
        true
    }
    /// Run up to `max` ticks; `Some(grid)` iff tick `max` is reached (halting exactly at `max` counts).
    fn reach(mut self, max: usize) -> Option<Grid> {
        while self.t < max {
            if !self.step() {
                return None;
            }
        }
        Some(self.g)
    }
    fn halt(mut self, cap: usize) -> Option<(Grid, usize)> {
        while self.t < cap && self.step() {}
        (self.t >= self.g.total()).then_some((self.g, self.t))
    }
}

fn book_visible(b: &Book<2>) -> Grid {
    let [h, w] = b.shape;
    Grid::new(h, w, (0..h * w).map(|i| b.get(&[i / w, i % w])).collect())
}

/// Exact backward peeling: every seed whose run reaches tick `t` with visible array `g`.
/// `pp` / `pf` are pending requirements on `last_pass` / `last_fail` imposed by later ticks.
type PeelState = (u128, usize, Option<u64>, Option<u64>);

struct Peel {
    nodes: usize,
    cap: usize,
    out: Vec<Grid>,
    memo: Option<HashSet<PeelState>>,
}

impl Peel {
    fn solve(g: &Grid, t: usize, cap: usize) -> (Vec<Grid>, usize, bool) {
        Self::run(g, t, cap, false)
    }

    /// With `memo`, identical states `(grid, t, pp, pf)` are expanded once; `nodes` counts states.
    fn run(g: &Grid, t: usize, cap: usize, memo: bool) -> (Vec<Grid>, usize, bool) {
        let memo = memo.then(HashSet::new);
        let mut p = Peel { nodes: 0, cap, out: Vec::new(), memo };
        p.go(g.clone(), t, None, None);
        let complete = p.nodes <= p.cap;
        (p.out, p.nodes, complete)
    }

    fn go(&mut self, g: Grid, t: usize, pp: Option<u64>, pf: Option<u64>) {
        if let Some(m) = &mut self.memo {
            if !m.insert((g.key(), t, pp, pf)) {
                return;
            }
        }
        self.nodes += 1;
        if self.nodes > self.cap {
            return;
        }
        let ok = |req: Option<u64>, x: u64| req.map_or(true, |p| p == x);
        if t == 0 {
            let x = g.c[0];
            if ok(pp, x) && ok(pf, x) {
                self.out.push(g);
            }
            return;
        }
        let k = t - 1;
        if k < g.total() {
            let (_, _, x, fail) = judge(&g, k);
            if fail.is_none() && ok(pp, x) {
                self.go(g.clone(), k, None, pf);
            }
        }
        let mut cands = Vec::new();
        if g.h >= 2 {
            for i in 0..g.h {
                if let Some(f) = g.row_uniform(i) {
                    cands.push((0usize, i, f, g.without_row(i)));
                }
            }
        }
        if g.w >= 2 {
            for j in 0..g.w {
                if let Some(f) = g.col_uniform(j) {
                    cands.push((1usize, j, f, g.without_col(j)));
                }
            }
        }
        for (axis, idx, f, pre) in cands {
            if k >= pre.total() {
                continue;
            }
            let (r, c, x, fail) = judge(&pre, k);
            let Some((fa, back)) = fail else { continue };
            let hg = G2::decode(x);
            let want = if axis == 0 {
                (r + hg.offsets[0] as usize).min(pre.h)
            } else {
                (c + hg.offsets[1] as usize).min(pre.w)
            };
            if fa != axis || want != idx || !ok(pf, x) {
                continue;
            }
            let (npp, npf) = match hg.a {
                0 if back == f => (pp, None),
                3 if x == f => (pp, None),
                4 if splice_fill(&hg, back, 0, 0) == f => (pp, None),
                1 => (pp, Some(f)),
                2 if ok(pp, f) => (Some(f), None),
                _ => continue,
            };
            self.go(pre, k, npp, npf);
        }
    }
}

fn glyph(d: [u64; 7]) -> u64 {
    d.iter().rev().fold(0, |acc, &x| acc * 5 + x)
}

/// Alphabet given by the allowed digit values `(v, g0, g1, a, o0, o1, omega)`.
fn alphabet(spec: [&[u64]; 7]) -> Vec<u64> {
    let mut out = vec![[0u64; 7]];
    for (i, vals) in spec.iter().enumerate() {
        out = out
            .into_iter()
            .flat_map(|d| {
                vals.iter().map(move |&x| {
                    let mut e = d;
                    e[i] = x;
                    e
                })
            })
            .collect();
    }
    out.into_iter().map(glyph).collect()
}

fn shapes(max_vol: usize) -> Vec<(usize, usize)> {
    (1..=max_vol)
        .flat_map(|h| (1..=max_vol / h).map(move |w| (h, w)))
        .collect()
}

/// All seeds of the listed shapes over `alpha`, enumerated lazily by index.
struct Space {
    alpha: Vec<u64>,
    shapes: Vec<(usize, usize)>,
    offsets: Vec<usize>,
}

impl Space {
    fn new(alpha: Vec<u64>, max_vol: usize) -> Self {
        let shapes = shapes(max_vol);
        let mut offsets = vec![0];
        for &(h, w) in &shapes {
            let n = alpha.len().pow((h * w) as u32);
            offsets.push(offsets.last().unwrap() + n);
        }
        Self { alpha, shapes, offsets }
    }
    fn len(&self) -> usize {
        *self.offsets.last().unwrap()
    }
    fn seed(&self, i: usize) -> Grid {
        let s = self.offsets.partition_point(|&o| o <= i) - 1;
        let (h, w) = self.shapes[s];
        let mut rem = i - self.offsets[s];
        let n = self.alpha.len();
        let c = (0..h * w)
            .map(|_| {
                let x = self.alpha[rem % n];
                rem /= n;
                x
            })
            .collect();
        Grid::new(h, w, c)
    }
}

#[derive(Default, Debug)]
struct Fibers {
    seeds: usize,
    grids: usize,
    ambiguous_grids: usize,
    seeds_in_ambiguous: usize,
    max_fiber: usize,
    checked: usize,
    peel_max_nodes: usize,
}

/// Fiber sizes of `seed -> grid after exactly t ticks` (or `seed -> halted grid` if `t` is None).
fn fibers(space: &Space, t: Option<usize>, halt_cap: usize, verify: usize) -> Fibers {
    let mut map: HashMap<u128, (u32, u32)> = HashMap::new();
    let mut f = Fibers::default();
    for i in 0..space.len() {
        let seed = space.seed(i);
        let out = match t {
            Some(t) => Dense::new(seed).reach(t),
            None => Dense::new(seed).halt(halt_cap).map(|(g, _)| g),
        };
        if let Some(g) = out {
            f.seeds += 1;
            map.entry(g.key()).or_insert((0, i as u32)).0 += 1;
        }
    }
    f.grids = map.len();
    let max_vol = space.shapes.iter().map(|&(h, w)| h * w).max().unwrap();
    let in_space: HashSet<u64> = space.alpha.iter().copied().collect();
    let mut verified = 0usize;
    for &(n, rep) in map.values() {
        let n = n as usize;
        f.max_fiber = f.max_fiber.max(n);
        if n > 1 {
            f.ambiguous_grids += 1;
            f.seeds_in_ambiguous += n;
        }
        // Cross-check the backward solver on every ambiguous grid and on a prefix of the rest.
        if n > 1 || verified < verify {
            verified += 1;
            let seed = space.seed(rep as usize);
            let (g, tt) = match t {
                Some(t) => (Dense::new(seed).reach(t).unwrap(), t),
                None => Dense::new(seed).halt(halt_cap).unwrap(),
            };
            let (pre, nodes, complete) = Peel::solve(&g, tt, 1 << 22);
            assert!(complete);
            f.peel_max_nodes = f.peel_max_nodes.max(nodes);
            let mut hits = 0;
            for s in &pre {
                let regrown = Dense::new(s.clone()).reach(tt).expect("peeled seed must reach T");
                assert_eq!(regrown, g, "peeled seed must regrow G");
                if s.total() <= max_vol && s.c.iter().all(|x| in_space.contains(x)) {
                    hits += 1;
                }
            }
            assert_eq!(hits, n, "backward solver disagrees with exhaustive count");
            f.checked += 1;
        }
    }
    f
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn check_dense_matches_book(space: &Space, ticks: usize, stride: usize) -> usize {
    let mut n = 0;
    for i in (0..space.len()).step_by(stride) {
        let seed = space.seed(i);
        let mut dense = Dense::new(seed.clone());
        for k in 1..=ticks {
            // `Book::run` restarts its reader, so replay from the seed for each horizon.
            let mut book = Book::<2>::new([seed.h, seed.w], seed.c.clone());
            let (bt, halted) = book.run(k);
            dense.step();
            assert_eq!(bt, dense.t);
            assert_eq!(halted, dense.t >= dense.g.total());
            assert_eq!(book_visible(&book), dense.g);
        }
        n += 1;
    }
    n
}

/// Random instances: seed shape up to `side x side`, glyphs from `alpha` (or the full alphabet).
fn random_peel(label: &str, alpha: Option<&[u64]>, side: u64, runs: usize, max_t: u64, seed: u64) {
    let mut rng = Rng(seed);
    let (mut solved, mut unique, mut max_pre, mut max_nodes, mut capped) = (0, 0, 0, 0, 0);
    let mut max_cells = 0;
    let mut hist: HashMap<usize, usize> = HashMap::new();
    for _ in 0..runs {
        let (h, w) = (1 + rng.below(side) as usize, 1 + rng.below(side) as usize);
        let c = (0..h * w)
            .map(|_| match alpha {
                Some(a) => a[rng.below(a.len() as u64) as usize],
                None => rng.below(G2::alphabet_size()),
            })
            .collect();
        let seed = Grid::new(h, w, c);
        let t = rng.below(max_t + 1) as usize;
        let Some(g) = Dense::new(seed.clone()).reach(t) else { continue };
        let (pre, nodes, complete) = Peel::solve(&g, t, 2_000_000);
        if !complete {
            capped += 1;
            continue;
        }
        assert!(pre.contains(&seed));
        solved += 1;
        unique += usize::from(pre.len() == 1);
        max_pre = max_pre.max(pre.len());
        max_nodes = max_nodes.max(nodes);
        max_cells = max_cells.max(g.total());
        *hist.entry(pre.len()).or_default() += 1;
    }
    let mut hist: Vec<_> = hist.into_iter().collect();
    hist.sort();
    println!(
        "{label:<28} solved {solved:>5}  unique {unique:>5}  max preimages {max_pre:>3}  \
         max peel nodes {max_nodes:>7}  max |G| {max_cells:>4}  capped {capped}  hist {hist:?}"
    );
}

fn square_seed_peel(t: usize) {
    let seed = Grid::new(2, 2, vec![34, 895, 6436, 34]);
    let g = Dense::new(seed.clone()).reach(t).unwrap();
    let (pre, nodes, complete) = Peel::solve(&g, t, 5_000_000);
    assert!(complete && pre.contains(&seed));
    println!(
        "square seed T={t:>4}: G is {}x{}, {} preimage(s), {nodes} peel nodes",
        g.h,
        g.w,
        pre.len()
    );
}

fn a128() -> Vec<u64> {
    alphabet([&[0, 1], &[0, 2], &[0, 2], &[0, 1, 2, 3], &[0, 1], &[0, 1], &[0]])
}
fn a32() -> Vec<u64> {
    alphabet([&[0, 1], &[0, 2], &[0, 2], &[0, 2], &[0, 1], &[1], &[0]])
}
fn a4() -> Vec<u64> {
    alphabet([&[0, 1], &[2], &[0, 2], &[0], &[1], &[1], &[0]])
}

fn study(label: &str, space: &Space, ts: &[usize], halt_cap: usize, verify: usize) {
    println!("\n{label}: {} seeds, shapes {:?}", space.len(), space.shapes);
    println!(
        "{:>6} {:>9} {:>9} {:>10} {:>12} {:>6} {:>8} {:>10}",
        "T", "seeds", "grids", "ambiguous", "seeds-in-amb", "max", "checked", "peelnodes"
    );
    let rows = ts.iter().map(|&t| Some(t)).chain(std::iter::once(None));
    for t in rows {
        let f = fibers(space, t, halt_cap, verify);
        let name = t.map_or(format!("halt<={halt_cap}"), |t| t.to_string());
        println!(
            "{name:>6} {:>9} {:>9} {:>10} {:>12} {:>6} {:>8} {:>10}",
            f.seeds, f.grids, f.ambiguous_grids, f.seeds_in_ambiguous, f.max_fiber, f.checked, f.peel_max_nodes
        );
    }
}

/// Seed found by `random_peel`; its grids after `T = 8k` ticks have exponentially many preimages.
fn family_seed() -> Grid {
    Grid::new(4, 2, vec![22007, 9887, 54219, 31116, 35572, 50486, 65473, 41229])
}

fn exponential_family(max_k: usize) {
    println!("\nexponential ambiguity (seed {:?}):", family_seed().c);
    println!("{:>4} {:>6} {:>10} {:>11} {:>15}", "T", "G", "preimages", "peel states", "NO-inst states");
    for k in 0..=max_k {
        let t = 8 * k;
        let g = Dense::new(family_seed()).reach(t).unwrap();
        let (pre, states, complete) = Peel::run(&g, t, 50_000_000, true);
        assert!(complete && pre.contains(&family_seed()));
        if k >= 1 {
            assert_eq!(pre.len(), 3 * 4usize.pow(k as u32 - 1) - 1);
        }
        // A NO-instance: the same grid with cell (0,0) replaced.
        let mut bad = g.clone();
        bad.c[0] = 1;
        let (none, no_states, complete) = Peel::run(&bad, t, 50_000_000, true);
        assert!(complete && (k == 0 || none.is_empty()));
        println!("{t:>4} {:>6} {:>10} {states:>11} {no_states:>15}", format!("{}x{}", g.h, g.w), pre.len());
    }
}

/// First pair of distinct seeds in `space` with the same grid after exactly `t` ticks / at halt.
fn twins(space: &Space, t: Option<usize>) -> Option<(Grid, Grid, Grid, usize)> {
    let mut seen: HashMap<Grid, usize> = HashMap::new();
    for i in 0..space.len() {
        let out = match t {
            Some(t) => Dense::new(space.seed(i)).reach(t).map(|g| (g, t)),
            None => Dense::new(space.seed(i)).halt(24),
        };
        if let Some((g, tt)) = out {
            if let Some(&j) = seen.get(&g) {
                return Some((space.seed(j), space.seed(i), g, tt));
            }
            seen.insert(g, i);
        }
    }
    None
}

fn main() {
    let s1 = Space::new(a128(), 2);
    let s2 = Space::new(a32(), 4);
    let s3 = Space::new(a4(), 9);
    println!("dense model == Book<2> on {} seeds x 12 ticks", check_dense_matches_book(&s1, 12, 1));
    println!("dense model == Book<2> on {} seeds x 12 ticks", check_dense_matches_book(&s2, 12, 97));

    study("S1: A128, volume <= 2", &s1, &[1, 2, 3, 4, 6, 8], 24, usize::MAX);
    study("S2: A32, volume <= 4", &s2, &[1, 2, 3, 4, 6, 8], 24, 2000);
    study("S3: A4, volume <= 9", &s3, &[1, 2, 4, 8, 12, 16], 40, usize::MAX);

    println!("\nbackward peeling on random instances (exactly-T variant):");
    let (b128, b32, b4) = (a128(), a32(), a4());
    random_peel("full alphabet, <=4x4, T<=40", None, 4, 20_000, 40, 0x9E37_79B9);
    random_peel("A128, <=4x4, T<=40", Some(&b128), 4, 20_000, 40, 0x1234_5678);
    random_peel("A32, <=5x5, T<=60", Some(&b32), 5, 20_000, 60, 0xDEAD_BEEF);
    random_peel("A4, <=5x5, T<=60", Some(&b4), 5, 20_000, 60, 0xC0FF_EE11);
    random_peel("2 glyphs, <=6x6, T<=80", Some(&b4[..2]), 6, 5_000, 80, 0x5151_5151);
    println!();
    for t in [50, 200, 1000] {
        square_seed_peel(t);
    }
    exponential_family(6);
    println!();
    for t in [Some(2), None] {
        if let Some((a, b, g, tt)) = twins(&s1, t) {
            println!("S1 twins at T={tt}: {a:?} and {b:?} -> {g:?}");
        }
    }
}

#[test]
fn backward_solver_agrees_with_exhaustive_counts() {
    let s = Space::new(a32(), 2);
    assert_eq!(check_dense_matches_book(&s, 10, 1), s.len());
    for t in [1, 2, 3, 5] {
        fibers(&s, Some(t), 16, usize::MAX);
    }
    fibers(&s, None, 16, usize::MAX);
    let s = Space::new(a4(), 4);
    for t in [2, 4, 8] {
        fibers(&s, Some(t), 16, usize::MAX);
    }
}

#[test]
fn square_seed_peels_to_itself() {
    square_seed_peel(60);
}

#[test]
fn preimage_counts_grow_exponentially() {
    exponential_family(3);
}
