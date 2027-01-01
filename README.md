**Author:** Oladapo Oyelaja  
**Date:** 31 December 2026

# Alexandria

*God does not play dice with the universe.* — After [Albert Einstein, letter to Max Born, 4 December 1926](https://physicstoday.aip.org/letters/albert-einstein-to-max-born-1)

Determinism fixes what follows from an initial state. It does not imply that what follows must eventually repeat.

Alexandria is a deterministic rewriting system in which every symbol ever written survives. Each symbol, or *glyph*, encodes both a value and an instruction. When a comparison with a neighbor fails, the reader inserts new material without overwriting the old. The resulting record can grow without bound.

**How much of that record can still influence the future?**

In one dimension, the reader advances at least as fast as the tape grows. In two, a single insertion can change the width of every row, and therefore the meaning of the reader's next address. The distinction is visible in a single bit: the parity of the current glyph's value, recorded **before** its instruction runs.

- **One dimension.** Every finite seed either halts or produces an eventually periodic read stream. Halting is decidable by exact comparison of the states that can still affect the reader. [Argument](#iia-finite-frontier) · [Lean proof](proofs/Scroll.lean)
- **Two dimensions.** A $2\times2$ seed runs forever and produces a `1` precisely at ticks $4,9,16,25,\ldots$. The gaps grow without bound. No finite one-dimensional seed can produce this infinite stream. [Construction](#ivb-square-number-sequence) · [Lean proof](proofs/Folio.lean)
- **Three and higher dimensions.** The square sequence persists in every $D\ge2$. A fixed $2\times2\times2$ Codex also has a Lean-proven, indefinitely repeating three-axis insertion cycle, giving at least $(k+3)^3$ logical cells after $8+3k$ reads. No Codex with side lengths summing to $S$ can exceed $(S+t)^3/27$ cells after $t$ reads, so the cycle attains the optimal leading constant $t^3/27$. Separately, an extremal construction gives the exact maximum volume attainable from $N$ cells in the first $N$ ticks. [Embedding and 3D cycle](#ive-codex-and-higher-dimensional-embeddings) · [Volume bound](#ivf-extremal-volume-growth)

The [Rust census](#iii-exhaustive-1d-census) classifies all **9,768,750** one- and two-glyph Scrolls without a tick cutoff. The [sequence experiment](examples/folio_squares.rs) checks **1,000,000 reads each** in 2D and 3D. Neither result depends on the sampled library.

## Reproduction

From the repository root, with Rust and Cargo:

```powershell
cargo run --release -- inspect 270 1249 --ticks 23
cargo test --all-targets
cargo run --release --example scroll_census
cargo run --release --example folio_squares
cargo run --release --example codex_growth
cargo run --release --example hyper_growth
```

The first command inspects a longest-halting pair: 23 ticks, 23 glyphs, 21 insertions. The remaining commands run the regression tests, the exhaustive census, the square-number experiment, the fixed-seed 3D cycle, and the volume construction in 2D–8D. None needs a catalog.

With [Elan](https://github.com/leanprover/elan) installed, the [toolchain pin](lean-toolchain) selects Lean 4.37.1. All three proofs import only `Init`:

```powershell
lean .\proofs\Scroll.lean
lean .\proofs\Folio.lean
lean .\proofs\Codex.lean
```

The [Atlas](ATLAS.md), [Scroll alphabet](library/wing_1d_scroll/ALPHABET.md), [Folios](library/wing_2d_folio/TOP_FOLIOS.md), and [Codices](library/wing_3d_codex/TOP_CODICES.md) are available without a build. [Index construction](#vi-library-construction-and-indexing) is a separate, substantially larger workload.

---

## I. Transition model

### I.A. Glyph encoding and gate predicates

In one dimension, a glyph is an integer from 0 to 3,124. Read its five base-5 digits from least to most significant:

$$x = v + 5g + 25a + 125o + 625\omega.$$

The reader compares the current valence $v$ with the preceding valence $u$. At the left boundary the current glyph is its own neighbor. Both registers, `last_pass` and `last_fail`, start at the first glyph.

| Digit | Gate $g$: pass when… | Action $a$: on failure, insert… |
|---:|---|---|
| 0 | $v = u$ | The preceding glyph |
| 1 | $v \ge u$ | `last_fail` |
| 2 | $v \ne u$ | `last_pass` |
| 3 | $v$ and $u$ have the same parity | The current glyph $x$ |
| 4 | Both values are odd, or both are 2, or both are 4 | $(x + b + \omega + 1) \bmod 3125$, where $b$ is the preceding glyph |

On a **pass**, the reader saves $x$ in `last_pass`. On a **failure**, it computes the new glyph using the old registers, inserts it at $\min(r+o,L)$, logs that position, and saves $x$ in `last_fail`. Here $r$ is the reader index and $L$ the current length. In both cases the reader advances by one.

The distinction between a glyph and its valence matters. A gate sees only the low digit. An action can copy or add the entire instruction.

### I.B. Insertion and reversal

`110` decodes to $(v,g,a,o,\omega)=(0,2,4,0,0)$. Its contrast gate fails against itself. The synthesized glyph is $110+110+1=221$. Offset zero inserts it **before** `110`, so the reader encounters `110` again.

| State | Glyphs | Reader | Splice log | What happened |
|---|---|---:|---|---|
| Initial | `[110]` | 0 | `[]` | Both registers hold `110`. |
| After tick 0 | `[221, 110]` | 1 | `[0]` | Valences 0 and 0 failed contrast. |
| After tick 1 | `[221, 110]` | 2 | `[0]` | Valences 0 and 1 passed. The reader halted. |
| Rewind | `[110]` | 0 | `[]` | Position 0 was removed and the reader reset. |

```rust
use alexandria::Scroll;

fn main() {
    let initial = Scroll::from_glyphs(vec![110]);
    let mut scroll = initial.clone();
    assert_eq!(scroll.run(2), (2, true));
    assert_eq!(scroll.glyphs, [221, 110]);
    scroll.reverse_all();
    assert_eq!(scroll, initial);
}
```

The [Rust implementation](src/lib.rs) resets the reader, tick count, both registers, and visit counters. It needs the final tape **and** its splice log. The log alone contains no glyphs.

### I.C. Read stream, committed stream, and splice log

For the run above, the reader sees `110` twice. The final tape contains `110` only once.

| Record | Value | What it describes |
|---|---|---|
| Read stream | `[110, 110]` | The glyph under the reader before each decision. Its valence parity is `[0, 0]`. |
| Committed stream | `[221, 110]` | The glyph left behind at each advance. Its valence parity is `[1, 0]`. |
| Splice log | `[0]` | The position of the insertion. Passes leave no entry. |

In 1D, the committed stream is the processed prefix of the tape. At halt it is the entire tape. The log makes the seed recoverable from that tape, but neither the log nor the visit counts participate in a gate decision. **Recoverability and working memory are distinct properties.**

## II. One-dimensional dynamics

### II.A. Finite frontier

Let $U_t=L_t-r_t$ be the number of unread glyphs, including the current one. A pass increases $r$ by one and leaves $L$ alone. A failure increases both by one. After $t$ executed ticks, with $m$ splices and seed length $N$,

$$L_t=N+m,\qquad U_t=N+m-t=N-\text{passes}_t.$$

**A nonempty Scroll halts on its $N$th pass.** A run that exhausts a chosen tick budget might be one pass away from halting, or it might never pass again.

The reader needs only the last glyph of the processed prefix. The following information is sufficient to compute the next tick:

$$F_t=(b_t,\;\text{last_pass}_t,\;\text{last_fail}_t,\;\text{unread suffix}_t).$$

The offset is relative to the reader and clamped to the remaining length. Nothing consults the absolute tick, the older prefix, the visit counters, or the log. Even offset zero works: the inserted glyph becomes the next $b_t$.

For an alphabet of size $q$ there are at most $q^3\sum_{k=1}^{N}q^k$ nonempty frontiers. Compare them until the suffix empties or a frontier repeats. Equal frontiers have equal futures. A repeated live frontier cannot contain a pass between its two occurrences, since a pass would have shortened the suffix irreversibly.

From that point on, **every tick inserts one glyph**. The tape never repeats, but both the read stream and the committed stream repeat in finite blocks. The frontier bound gives a decision procedure; it grows exponentially with seed length.

### II.B. Exact period of the 120 orbit

Consider `[120]` followed by any finite suffix. Its gate is 4 and its valence is 0, so it fails against every neighbor. Its offset is zero. The reader keeps meeting the same `120`, while the preceding glyph changes on every tick:

$$b_0=120,\qquad b_{t+1}=(b_t+121)\bmod 3125.$$

Since $\gcd(121,3125)=1$, the output visits every glyph before returning to its starting value. The exact frontier period is **3,125**. The reader never consumes even the first glyph of the seed.

The read stream has period **one**. The committed stream has period **3,125**. A single period of the latter contains no repeated glyph, so the pair compressor finds no repeated pair. Yet one glyph generates the entire stream. The length of a generator and the length of a grammar inferred from its output can differ sharply.

### II.C. Formal guarantees

[Scroll.lean](proofs/Scroll.lean) models a deterministic local rule over a finite alphabet. It may pass or insert one glyph at any nonnegative offset clamped to the unread suffix. The generic theorems do not depend on Alexandria's five particular gates.

| Theorem | Guarantee |
|---|---|
| `rewind` | For any finite sequence of valid list insertions, deleting the logged positions newest first recovers the seed. Length increases by the log length. |
| `step_writes_once` | A live step leaves the tape unchanged or inserts once at or after the reader. The next backward neighbor is the glyph committed to the prefix. |
| `unread_mono`, `repeats` | Unread length never increases. The frontier eventually repeats, treating a halted state as stationary. |
| `cycle_never_halts`, `halt_or_periodic_frontier` | A live repeat precludes halting. Every run halts or has an eventually periodic frontier. |
| `periodic_read`, `halt_or_periodic_output` | On an infinite run, any fixed numeric observation of the current glyph is eventually periodic, as is the committed stream. |
| `orbit_120`, `return_120` | For the concrete 1D rule, the formula above holds at every tick, and the initial frontier returns exactly at multiples of 3,125. |

These are proofs of their mathematical models. They do not verify the Rust compiler, memory allocation, or the sparse storage implementation. The [tests](src/lib.rs), [census](examples/scroll_census.rs), and [Codex regression](examples/codex_growth.rs) exercise the implementation independently.

## III. Exhaustive 1D census

The census calls `Scroll::step` on the raw seeds. It compares all four frontier fields, including the complete unread suffix, not just a hash or a parity projection. It stops at the first repeat or halt, rewinds, and checks equality with a fresh `Scroll`.

| Seed length | Seeds | Halted | Live cycle | Latest halt | Longest frontier period |
|---:|---:|---:|---:|---|---|
| 1 | 3,125 | 2,507 | 618 | 6 ticks: `[362]` | 3,125: `[120]` |
| 2 | 9,765,625 | 7,415,881 | 2,349,744 | 23 ticks: `[270, 1249]` | 3,125: `[0, 120]` |
| **Total** | **9,768,750** | **7,418,388** | **2,350,362** | | |

The maxima are exact for these two seed lengths. They are not bounds for longer seeds. The [catalog summary](results/library.json) separately reports 3,931,506 distinct nontrivial terminal tapes from pairs. That is a count of outputs after deduplication, not a count of halting inputs.

## IV. Higher-dimensional dynamics

### IV.A. Hyperplane insertion and sparse representation

A $D$-dimensional Book has shape $(L_0,\ldots,L_{D-1})$. Its glyphs carry $2D+3$ base-5 digits: one valence, $D$ gates, one action, $D$ offsets, and one phase. The alphabet has size $5^{2D+3}$.

$$x=v+\sum_{d=0}^{D-1}g_d5^{d+1}+a5^{D+1}+\sum_{d=0}^{D-1}o_d5^{D+2+d}+\omega5^{2D+2}.$$

[Book\<D\>](src/hyper.rs) converts the flat address $t$ to a coordinate on each axis using the current shape:

$$r_d(t)=\left\lfloor\frac{t}{\prod_{j>d}L_j}\right\rfloor\bmod L_d.$$

Each gate compares the current valence with its neighbor one step back on that axis, or with itself at coordinate zero. The first failing axis $d$ determines the insertion position $\min(r_d+o_d,L_d)$. The reader advances by **one** regardless of the number of cells added.

| Model | Insertion along axis 0 | Cells added |
|---|---|---:|
| 1D Scroll | A glyph | $1$ |
| 2D Folio | A row | $L_1$ |
| 3D Codex | A plane | $L_1 L_2$ |
| $D$-dimensional Archive | A hyperplane | $\prod_{j=1}^{D-1}L_j$ |

For a splice on any axis $d$, the number of flat addresses remaining increases by $\prod_{j\ne d}L_j-1$. Unlike the 1D unread suffix, those addresses need not refer to cells the reader has never visited.

The sparse representation stores spans per axis, with birth ticks to resolve intersections, and point overrides for nondefault seed cells. Reversal removes slices in reverse order, shifting overrides back. The guarantee of interest is the original shape and cell values, not identical internal span boundaries.

The two Rust engines also differ in action 4. With $c=(x+b+\omega+1)\bmod3125$, `Scroll` inserts $c$, whereas `Book<D>` inserts $(x+c+1)\bmod 5^{2D+3}$. The 1D census uses `alexandria::Scroll`, not `hyper::Book<1>`. Both 1D rules satisfy the finite-frontier argument. The 2D construction below never uses action 4.

### IV.B. Square-number sequence

Growth alone is insufficient evidence of a difference in behavior. The Scroll beginning with `120` grows forever while reading a constant. A stronger test is to exhibit a sequence of reads that no Scroll can sustain.

Consider this Folio, with rows and columns numbered from zero:

```text
  34   895
6436    34
```

The names below describe the roles of three ordinary glyphs in this seed. They are not additional instructions. The digits are $(v,g_0,g_1,a,o_0,o_1,\omega)$, with the vertical gate first.

| Glyph | Digits | Effect in this run |
|---|---|---|
| `34` · blank | `(4,1,1,0,0,0,0)` | Both dominance gates pass. `last_pass` becomes `34`. |
| `895` · row trigger | `(0,4,0,2,1,0,0)` | Gate 4 always fails at valence 0. Insert a row of `last_pass` immediately below. |
| `6436` · marker | `(1,2,2,1,0,2,0)` | The blank above differs. At the left boundary the horizontal neighbor is the marker itself. Contrast fails; insert a column of `last_fail` at column 2. |

Only the marker has odd valence. Neither insertion creates a new kind of glyph: both copy a register **before** the failing glyph replaces `last_fail`.

At tick $t$ the flat address is $t$. With current width $w$, the reader is at $(\lfloor t/w\rfloor,t\bmod w)$. The width used at the next tick includes any column just inserted.

| Tick | Address as (row, column) | Read | Effect | Shape after |
|---:|---|---:|---|---|
| 0 | `(0,0)` | 34 | Pass | 2 × 2 |
| 1 | `(0,1)` | 895 | Insert a blank row at 1 | 3 × 2 |
| 2–3 | `(1,0)` through `(1,1)` | 34 | Pass | 3 × 2 |
| 4 | `(2,0)` | 6436 | Insert a column of `895` at 2 | 3 × 3 |
| 5 | `(1,2)` | 895 | Insert a blank row at 2 | 4 × 3 |
| 6–8 | `(2,0)` through `(2,2)` | 34 | Pass | 4 × 3 |
| 9 | `(3,0)` | 6436 | Insert a column of `895` at 2 | 4 × 4 |
| 10 | `(2,2)` | 895 | Insert a blank row at 3 | 5 × 4 |

The decisive transition is **4 to 5**. The flat address increases, but the reader moves from row 2 back to row 1. Without the width change, address 5 would have been `(2,1)`, a blank. Instead it lands on the newly inserted trigger. That trigger moves the original marker down one row.

### IV.C. Nontermination and aperiodicity

Immediately before tick $n^2$, for every $n\ge2$, the following conditions hold:

1. The shape is $(n+1)\times n$.
2. `last_pass` is `34` and `last_fail` is `895`.
3. Row $n-1$ is blank. The marker occupies $(n,0)$.

The first four reads establish these conditions for $n=2$. At address $n^2$, the reader encounters the marker and inserts column 2. The width is now $n+1$, so

$$n^2+1=(n-1)(n+1)+2.$$

The next read is therefore at $(n-1,2)$, precisely on the inserted `895`. Its blank row enters at row $n$, shifting the marker to $(n+1,0)$ and restoring the two registers. The reader crosses the remaining blanks of row $n-1$ and the new blank row. The next address is $(n+1)^2$. All three conditions recur with $n+1$ in place of $n$.

Thus for the glyph $x_t$ read before the gates run,

$$ (x_t\bmod 5)\bmod 2 = 1 \quad\Longleftrightarrow\quad t=n^2\text{ for some integer }n\ge2. $$

Suppose a positive period $p$ held from some point onward. Choose a square beyond that point with $2n+1>p$. Then $n^2+p$ falls strictly between consecutive squares, so its bit is `0` while the bit at $n^2$ is `1`. This contradicts periodicity.

**The separation concerns the same observation in both dimensions.** It does not compare the final contents of a tape with a time series from a grid. In 1D, `periodic_read` applies to any fixed function of the glyph, including valence parity. In 2D, the parity alone already rules out eventual repetition.

- **All ticks.** [Folio.lean](proofs/Folio.lean) models the three glyphs as tiles on a dense grid. It proves the invariant (`ready`), continued availability of a cell (`never_halts`), the exact marker times (`square_stream`), and `not_eventually_periodic`. The proof specializes the gates and copy actions to these tiles. It does not verify the Rust decoder or sparse storage.
- **First million ticks.** [The Rust experiment](examples/folio_squares.rs) runs the ordinary sparse Folio once. Its observer checks every glyph: `6436` at the specified squares, `895` at tick 1 and one tick after each marker, `34` otherwise. It counts **998 markers**, checks the final shape **1,001 × 1,000**, then reverses the run and checks all four seed cells.

### IV.D. Mechanisms of emergence

| Layer | Supplied by the model or experiment | Consequence in the Folio |
|---|---|---|
| Instruction | Base-5 decoding, five predicates, boundary convention, axis priority | The same contrast predicate passes vertically and fails horizontally at the marker. |
| Memory | Two registers and actions that copy their contents | A failure at tick 1 determines the contents of a column inserted at tick 4. |
| Geometry | Uniform row or column insertion, nonnegative offsets, clamping | The inserted column redirects the reader to a trigger, which moves the marker away. |
| Time | One increment per tick, interpreted in the current shape | Successive returns to the same marker are separated by 5, 7, 9, … ticks. |
| Observation | Valence parity sampled before each decision | The return times remain distinguishable using only one bit. |

The seed and the addressing convention are supplied. The schedule is derived. No gate tests for a square, and no transition consults the expected sequence. The changing width participates in the next decision; the observer, the grammar analyzer, and the catalog do not.

### IV.E. Codex and higher-dimensional embeddings

The 3D version begins with a $2\times2\times2$ cube. Its two planes, in order, are:

```text
   154   16975        154   154
157176     154        154   154
```

The first plane encodes the Folio with an additional leading equality gate and a zero offset on that axis. The raw IDs change because the action and offset digits move. The second plane is blank.

For general $D\ge2$, place the Folio on the last two axes of a side-two hypercube, with all leading coordinates zero. Give each extra axis an equality gate and zero offset. If the current Folio has height $h$ and width $w$, `never_halts` gives $t<hw$. The address formula therefore sets every leading coordinate to zero. Those gates pass against the glyph itself. The final two coordinates, gate decisions, and copied registers agree with the Folio, and each inserted hyperplane restricts to the corresponding row or column. This preserves the embedding by induction.

The [Rust example](examples/folio_squares.rs) reaches shape `[2, 1001, 1000]` in 3D after a million reads, with the same **998 markers** as in 2D. The regression also checks 4D–8D and 12D. The embedding is a mathematical corollary of the 2D invariant, not a separate Lean verification of `Book<D>`. It establishes persistence of the stream, not a strict increase in computational power at each dimension.

#### Fixed-seed three-axis growth

The separate seed `[31321, 802934, 125300, 0, 0, 0, 0, 0]` begins as a $2\times2\times2$ Codex. After eight reads, its next three ticks repeat forever: read `808312` and insert on axis 0 at index 3; read `125300` and insert on axis 2 at index 1; read `125300` and insert on axis 1 at index 5. At each cycle boundary, after $8+3k$ reads, the shape is exactly `[4+k, 6+k, 3+k]`.

[Codex.lean](proofs/Codex.lean) models the dense 3D transition rules, checks the warm-up from the seed, and proves this cycle by induction. Its `cycle_volume_lower_bound` theorem gives at least $(k+3)^3$ logical cells at every cycle boundary. `volume_upper_bound_from` shows that, because each read inserts at most one plane, any grid with side lengths summing to $S$ holds at most $(S+t)^3/27$ cells after $t$ reads; `cycle_volume_tight` pins this seed between $(t+1)^3/27$ and $(t+6)^3/27$ at $t=8+3k$, so no Codex grows faster to leading order. This is a cubic logical-volume growth result for one fixed 3D seed; against the $O(t^2)$ area ceiling for any fixed 2D seed, it establishes a volume-growth hierarchy, not a difference in computational universality.

The [Rust regression](examples/codex_growth.rs) independently checks every read, splice axis, and insertion index through 10,000 reads, then reverses the run. It reaches shape `[3335, 3336, 3334]`, or **37,092,617,040 logical cells**. This is not a claim about allocated memory: the Rust `Book` stores the large volume sparsely. The Lean proof covers its dense mathematical model, not the Rust implementation.

### IV.F. Extremal volume growth

The embedding leaves the extra axes fixed. A separate construction measures the effect of expanding them.

**Claim.** Fix the initial **cell count** $N\ge1$, not the side length. Allow any rectangular seed of that volume. For $D\ge2$ and $0\le t\le N$, write $t=q(D-1)+r$ with $0\le r<D-1$. The exact maximum number of cells after $t$ ticks is

$$V_D(N,t)=N(q+2)^r(q+1)^{D-1-r}.$$

In particular, $V_2=N(t+1)$ and $V_3=N(1+\lfloor t/2\rfloor)(1+\lceil t/2\rceil)$. The 1D maximum is $N+t$, attained by any seed beginning with `120`.

**Upper bound.** Let $s_i$ be the number of insertions along axis $i$. The final volume is $\prod_i(L_i+s_i)$, with $\prod_i L_i=N$ and $\sum_i s_i\le t$. For an upper bound, allow all $t$ increments to be allocated freely.

1. Choose an axis with the fewest increments $c$. If its initial length is $a$ and another axis has length $b$ and $d\ge c$ increments, concentrating both initial lengths on the first axis cannot reduce the product:

   $$(ab+c)(1+d)-(a+c)(b+d)=(b-1)(ad-c)\ge0.$$

   Repetition reduces the optimization to initial lengths $(N,1,\ldots,1)$.
2. Move all $c$ increments off the length-$N$ axis onto any other axis with $d$ increments. The product of those two lengths changes by $c(N-1-d)\ge0$ since $c+d\le t\le N$ when $c>0$.
3. Balance the remaining $D-1$ lengths. Moving one unit from length $u$ to length $v$ increases their product by $u-v-1$ whenever $u\ge v+2$. Thus the optimum has $r$ lengths of $q+2$ and the rest of $q+1$.

**Attainment.** Use shape $(1,\ldots,1,N)$. At position $k$, choose $d=k\bmod(D-1)$ and store the glyph

$$x_k=4\cdot5^{d+1}+5^{D+2+d}.$$

Its valence is zero. Only axis $d$ fails, and its offset is one. The new slice enters at coordinate 1, leaving the seed line at coordinate 0 untouched. The reader therefore reaches the next original glyph. The insertions cycle through the first $D-1$ axes, attaining the bound at **every** tick through $N$ with one seed.

| Dimension | Shape after 64 ticks from 64 cells | Logical cells |
|---:|---|---:|
| 2 | `[65, 64]` | 4,160 |
| 3 | `[33, 33, 64]` | 69,696 |
| 4 | `[23, 22, 22, 64]` | 712,448 |
| 8 | `[11, 10, 10, 10, 10, 10, 10, 64]` | 704,000,000 |

This is a finite-time volume bound, not a statement about an infinite trajectory, information density, or memory consumption. The [Rust construction](examples/hyper_growth.rs) checks the original read order, the volume formula, and recovery of the seed. The bound above is a direct argument, not a Lean theorem.

### IV.G. Local gate equivalence

The [wing sweep](src/wing_sweep.rs) and [generator search](src/query.rs) share `HyperGlyph::canonical_id`. For a fixed valence, a gate's five possible answers form a five-bit mask. The representative uses the lowest gate number with the same mask on each axis. It drops the phase unless action 4 reads it. If all gates always pass, it drops the action and offsets but **retains the passing gates**.

There are four distinct masks per valence. Of the $5\cdot4^D$ valence-and-mask combinations, exactly one passes everywhere. Each remaining combination has $5^D$ offset choices and nine action/phase choices. The number of representatives is therefore

$$1+(5\cdot4^D-1)\cdot9\cdot5^D.$$

| Dimension | Raw glyphs | Local representatives |
|---|---:|---:|
| 1 | 3,125 | 856 |
| 2 | 78,125 | 17,776 |
| 3 | 1,953,125 | 358,876 |
| 4 | 48,828,125 | 7,194,376 |

[Rust tests](src/hyper.rs) check all 2,034,375 raw glyphs in dimensions 1–3, including 30,093,750 axis/neighbor comparisons. They check idempotence and the action, offsets, and phase whenever relevant.

**Equal gates do not imply equal runs.** Glyphs `230` and `225` have the same gate mask at valence 0. But action 4 adds the raw ID. `[1, 230]` synthesizes `232` and halts at tick 3; `[1, 225]` synthesizes `227` and halts at tick 5. This reduction preserves local decisions, not trajectories. The exact census never uses it.

### IV.H. Row-only runs are pushdown runs

Whether 2D Alexandria is universal is open. One half of the question is closed: **a Folio run that never inserts a column cannot be universal.**

Until the first column insertion, the width is fixed. Every inserted row is uniform, since its birth tick beats every original column. It lands at $\min(r+o_0, H)$, at most four rows past the reader, and the reader never moves back. The run is therefore a pushdown machine:

- **Finite control:** the row above, the current row, the column, `last_pass`, and `last_fail`.
- **Stack:** the rows not yet reached. Each step changes only the top four entries.

[`RowOnlyFolio`](src/universal.rs) implements this machine. A test runs it beside `Book<2>` on 4,000 random seeds and requires the same glyph reads, the same halts and tick counts, and the same tick for the first column insertion. [`RowOnly.lean`](proofs/RowOnly.lean) proves `step_shallow`: one step rewrites at most the top four stack entries and pushes at most one. Pushdown reachability is decidable, so halting of row-only runs is decidable, and so is whether a run ever inserts a column.

Three things are **not** formalized. The Lean model mirrors the Rust model; it is not linked to the engine. The finiteness of the control is argued, not proven. The decidability of pushdown reachability is cited, not proven.

**Column insertions are where universality would have to live.** The reader's flat address equals the tick. A column inserted at $(r, c)$ adds one cell to every row above, so the reader falls back $r$ cells. [`Wrap.lean`](proofs/Wrap.lean) proves where it lands. In width $w+1$, it lands $q$ rows up, at column $c+1+q(w+1)-r$, for the unique $q$ that keeps that column in range. The two main cases behave very differently.

- **No wrap** ($c \ge r-1$, $r \ge 1$, insertion right of the cell). Suppose every splice since the reader entered row $r$ came from row $r$ and inserted no row at or above it. Then the reader re-reads cells that already passed with unchanged neighbors. The run never halts and never leaves columns $c+1-r..c$ of row $r$. A [test](src/universal.rs) checks this on 5,000 random seeds. It is not proven. Two weaker versions failed against the engine: one ignored vertical splices made earlier in the row, and the other ignored column insertions made from lower rows.
- **Wrap** ($c < r-1$). This case is productive. The marker `6436` in the [square seed](#ivb-square-number-sequence) uses $o_1=2$ at $(n, 0)$ with $n \ge 2$. So restricting column insertions to $o_1=0$ would exclude the one mechanism proven to produce unbounded structure.

**A one-row wrap compares the width to the row.** Suppose the reader lands one row up. It then reads the column it just inserted at $c+o_1$ again exactly when $w+2 \le r+o_1$ (`rereads_new_column`). The new column is the newest slice, so outside the seed cells it shows its fill in every row. So whether the fill is read again depends only on $w-r$. That difference rises by one with every column insertion and falls by one with every row inserted above the marker. It behaves like a counter with a threshold test. The square seed reads its marker at $w=r=n$ with $o_1=2$, exactly on the threshold, and keeps $w-r$ fixed; it never uses the difference as a counter.

**The threshold test is real, but the square family only crosses it one way.** Widen the square seed to $h \times w$: `34` everywhere, `895` at $(0,1)$, `6436` at $(h-1, 0)$. The first splice inserts a row at tick 1. After that, the marker sits at row $r=h$, so $w-r$ starts at $d=w-h$. A [test](src/universal.rs) checks every $2 \le h \le 7$, $2 \le w \le 9$ with $d \ge -2$ for 3,000 reads, then reverses each run to its seed.

- **$d \ge 1$:** every later splice is a column at index 2, fired from column 0. No row is ever inserted again. The loop is a pure pump.
- **$-2 \le d \le 0$:** column and row splices alternate. Every column fires from column 0 with $w-r=d$ exactly, so the difference is held fixed, as in the square seed.

So the family tests the threshold, but the $d \ge 1$ side is absorbing. Once across, it never comes back, so nothing here decrements a counter that has been incremented. Runs with $d \le -3$ wrap more than one row and depend on $w$ as well as $d$. They are not in the test.

**A second counter cannot live on one axis.** An insertion at index $k$ sends every seed-cell coordinate $x \ge k$ to $x+1$ and grows the axis by one. The engine clamps $k$ to the axis length. [`Universal.lean`](proofs/Universal.lean) proves the consequence for any sequence of insertions on one axis: every distance between seed cells on that axis never shrinks (`shifts_gap`). The distance from a seed cell to the far boundary never shrinks either (`below_grows`). So $h-r$, the rows below a marker, and the row spacing between two markers can only count up. A counter that can fall must compare quantities on different axes, as $w-r$ does. Two markers $X$ and $Y$ do give a second such difference. But each marker's landing test reads $w - r + c$, so $Y$'s test equals $X$'s plus (column gap − row gap). The second quantity is only ever tested added to the first, and both gaps can only grow. This is argued from the landing law, not proven.

This is one counter, not a machine. Any simulation would also have to keep the finite control intact across every wrap.

No construction of a counter machine, tag system, or two-stack machine exists here. Sweeping small seeds cannot settle the question. A $2\times2$ Folio restricted to $o_1=0$ already has about $6\times10^{16}$ seeds, and no finite run shows either universality or its absence.

The [`neighbors`](examples/neighbors.rs) example lists every one-digit mutation of the proven seeds and groups the mutants by local representative. It reverses every run to its seed and compares splice logs over 10,000 reads.

- **Folio:** 112 mutants. 73 reproduce the seed's splice log exactly. All five halting mutants change cell 2, the marker.
- **Codex:** 288 mutants. 220 reproduce the splice log exactly, and none halts. Four groups of mutants share a representative but differ in their runs. Changing $g_0$ from 4 to 3 in cell 0 gives the same representative as the seed glyph, yet axis 0 stops growing at 2.

## V. Empirical evaluation

The following results come from the **8,026,833-entry index** associated with the checked-in [Atlas](ATLAS.md). The indexed bits are valence parities of the resulting glyphs in 1D and of axis-span fills in higher dimensions. **They are not the pre-gate read stream used in the proofs.**

This snapshot predates the correction to always-passing representatives. The original reduction mapped `9` to `4`: `[0, 9]` passes unchanged, whereas `[0, 4]` splices. Rebuilding can change the sampled wings and their results. The 1D census and 2D construction are independent of this index.

### V.A. Window coverage and prefix controls

The [benchmark](examples/benchmarks.rs) found **4,096 of 4,096** possible 12-bit windows and **49,447 of 65,536** possible 16-bit windows anywhere in the recorded strings. A missing window is absent from this index; it has not been proved impossible.

For each of the 256 elementary cellular automata, start with one live cell and read the center column, including the initial `1`. Search only at the **start** of an indexed string. Many rules give the same trace, so count both rules and distinct traces. As a control, count every possible prefix of the same length beginning with `1`.

| Length | Rules matched | Distinct traces matched | Control prefixes matched |
|---:|---:|---:|---:|
| 12 | 256 / 256 | 35 / 35 (100%) | 1,955 / 2,048 (95.46%) |
| 16 | 237 / 256 | 25 / 35 (71.43%) | 7,508 / 32,768 (22.91%) |

At 16 bits, distinct center traces occurred as prefixes **3.12 times as often** as uniformly weighted control strings. This is a comparison of two finite sets. It does not show that a Book implements the corresponding automaton or predicts its next bit.

### V.B. Four-bit continuation prediction

For each visible prefix, every index record long enough to include four more bits casts one vote for its continuation. Repeated records carry repeated weight. A unique plurality supplies the prediction; a tie or missing prefix produces no answer. The vote table is built without the automaton traces.

The [benchmark](examples/benchmarks.rs) scores each distinct **complete** center trace once. All four withheld bits must match. The controls repeat the last four visible bits or extend the last visible bit four times.

| Visible bits | Scored traces | Index correct | Repeat last four | Extend last bit |
|---:|---|---:|---:|---:|
| 12 | All 35 | 21 | **22** | 10 |
| 12 | 32 answered | **21** | 20 | 10 |
| 16 | All 35 | **24** | **24** | 9 |
| 16 | 25 answered | **24** | 21 | 9 |

At 16 bits the index answers 25 of 35 cases and gets 24 right. Repetition gets 21 of those same 25 right, then recovers three more among the ten abstentions. **Across all targets, the index loses at 12 bits and ties at 16.** The enrichment in prefix coverage does not establish a general prediction advantage.

### V.C. Composition and inverse search

- **Composition.** `compose_pipeline` concatenates 1D seeds and runs one reader across the seams. The registers persist. A run may also get stuck before a seam, as the `120` family demonstrates.
- **Self-query.** `native_self_query` prepends `[0]` to the stored seed prefix of each halted 1D entry. Of 5,413,966 entries, 487,244 passed without insertion and 4,926,722 spliced. The index stores at most four seed glyphs.
- **Generator lookup.** `find_compressed_generator` first looks for a window in the index. The packed matcher compares at most 64 bits. A direct hit returns a seed prefix, not necessarily a replayable seed. The fallback runs two-glyph prefixes followed by two local representatives for up to 160 ticks.
- **Inverse search.** [The 1D solver](src/inverse.rs) searches for a prefix program fitting the requested output slice. Five constant-output tasks each fit both training pairs, and all ten runs rewound exactly. This is training fit, not held-out accuracy or a requirement that the program halt.

### V.D. Structure and expansion

The [1D analyzer](src/lib.rs) links each glyph to its first identical occurrence at least two positions ahead. In `[a, b, c, b, a]` with distinct glyphs, the link `(0,4)` strictly contains `(1,3)`. That counts as one nested pair of *directories*. The reader never follows these links. The dimension score uses mean link span; curvature averages $4-\deg(u)-\deg(v)$ over adjacent and directory edges.

The grammar analyzer greedily replaces the most frequent repeated nonoverlapping pair with a fresh symbol. It reports the number of substitution rules $k^*$ and the residual length $L^*$, stopping at 128 rules. These quantities describe this compressor, not the shortest possible program for the sequence.

The [higher-dimensional analyzer](src/hyper.rs) examines axis spans rather than the entire cell graph. A directory can start only at a span with action 3 or valence 0 or 4, and only matching fills 2 to 31 spans ahead qualify. These choices affect the score and therefore which seeds survive a search. They cannot affect the trajectory of a fixed seed.

The scores are search features, not measurements of physical dimension. The benchmark's four RNA examples likewise compare encoded strings by feature distance; they do not test folding or biological prediction.

The snapshot's largest halted expansion ratios were **11.50×** in 1D (2 glyphs to 23 cells) and **56.67×** in 2D (9 to 510). These are cell-count ratios. They do not account for the log, the rule interpreter, or the bytes required to store a seed.

## VI. Library construction and indexing

**`build` replaces the generated `library/` tree, the Atlas, and result files.** Run it in a clean checkout if you want to retain the snapshot. The binary index is not tracked.

```powershell
cargo run --release -- build
cargo run --release -- query --dim 2 --min-nested 100 --max-kappa -5.0 --limit 10
cargo run --release -- query --dim 3 --limit 3
cargo run --release --example benchmarks
```

The [builder](src/main.rs) enumerates raw singletons and ordered pairs in 1D, then samples longer seeds. In 2D and 3D it starts from active one-cell representatives and samples larger cubes. The beam holds up to 256 candidates. Search can stop after three sizes without improvement or at a size cap. The seed execution is deterministic; the search uses seeded proposals and depends on thread count.

| Wing | Snapshot result | What the reported size means |
|---|---:|---|
| 1D Scroll | 1,255 curated classes | First of three lengths without improvement: 6 |
| 2D Folio | 118,795 retained records | Side cap: 16 |
| 3D Codex | 67,519 retained records | Side cap: 12 |

`--max-len` limits the 1D search (default 24). `--horizon` limits stored bits for unfinished runs (default 256) and affects the 1D rollout budget. A budget-exhausted run is not a proof of nonhalting.

The [CLI](src/main.rs) exposes isolated sweeps through `build --dim D` for dimensions 2–8. They do not extend the index. The [sweep](src/wing_sweep.rs) enumerates the raw alphabet first: **48,828,125** glyphs in 4D and **19,073,486,328,125** in 8D. Running one constructed seed avoids that enumeration.

The mathematical model has no fixed dimension cap. The Rust implementation uses `u64` glyph IDs: $5^{27}$ fits at $D=12$, but $5^{29}$ exceeds the range at $D=13$. Shape products must also fit `usize`. These limits are separate from the CLI range and the three indexed dimensions.

The [binary index](src/query.rs) starts with `ALXIDX03` and a 64-bit record count. Each record costs 60 fixed bytes plus eight bytes per packed 64-bit word. The snapshot occupies 607,895,716 bytes.

## VII. Independent derivation and related work

Alexandria was developed independently from first principles, beginning with the constraint that no transition may overwrite an existing glyph. The parallels with the literature below were identified only after the model and the square-number construction were in place. These works are cited for comparison, not as sources of the design.

- **Insertion.** Kaoru Fujioka's [*A Two-Dimensional Extension of Insertion Systems*](https://doi.org/10.1007/978-3-319-13749-0_16) (2014) studies picture languages generated by row and column insertions, including insertions aligned across a picture. Here the object of study is the temporal trace of a single reader whose next location depends on the changed shape.
- **Square-number signals.** Naoki Kamikawa and Hiroshi Umeo's [*A Study on Sequence Generation Powers of Small Cellular Automata*](https://doi.org/10.9746/jcmsi.5.191) (2012, Theorem 8) gives a three-state cellular automaton generating squares in real time. The Scroll result is specific to this reader and insertion rule, not a limitation of one-dimensional automata in general.
- **Reversal.** Charles Bennett's [*Logical Reversibility of Computation*](https://doi.org/10.1147/rd.176.0525) (1973) established the role of retained history in reversible computation. Alexandria recovers a seed from the resulting volume and an ordered splice log. It does not claim that the volume alone uniquely determines its predecessor.

## Conclusion

The Scroll preserves every glyph, yet the portion of its past that can affect the future remains bounded for each finite seed. The Folio changes the relation between memory and address. At tick 5 it reads a cell that did not exist at tick 4, in a row it had already crossed. Repeated indefinitely, that displacement produces the squares. A fixed 3D Codex seed likewise sustains insertions on all three axes and grows its logical volume cubically.

These results establish stream and volume-growth behavior under a specified scanning convention. They establish neither randomness nor universal computation. Which other schedules can arise from finite seeds, and which survive a change in the scanning convention, remain open here.

## Acknowledgements

The proofs use Lean's core list and arithmetic libraries. The simulation uses the Rust standard library; the catalog exporter uses `serde_json`.
