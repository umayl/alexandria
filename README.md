**Author:** Oladapo Oyelaja  
**Date:** 31 December 2026

# Alexandria

*"God does not play dice with the universe."* — Albert Einstein

Probabilistic models treat uncertainty as an irreducible feature of nature, yet every simulation of a probabilistic model is executed by deterministic arithmetic on deterministic hardware. When a computational model relies on stochastic sampling, randomness is rarely an explanation of how structure arises; it is an admission that the underlying micro-transitions were discarded or left unmodeled.

Conventional discrete systems—cellular automata, Turing tapes, mutable grids—update cells in place. Overwriting a cell erases its prior state, making it impossible to reconstruct the trajectory that produced a terminal volume without storing intermediate snapshots.

Alexandria removes both stochastic sampling and in-place mutation. When a directional neighbor gate fails, the engine splices a new $(D-1)$-dimensional hyperplane between existing coordinates and logs one `(axis, index)` delta. Because pre-existing coordinates are shifted rather than overwritten, any execution is unitarily reversible ($T^{-1}$) back to tick 0 from the delta log alone. The core engine (`Book<D>`) is const-generic over arbitrary dimension $D$ ($N^D$ volumes, exposed up to $8\text{D}$ in the CLI); the default prebuilt catalog indexes $1\text{D}$ (`Scroll`), $2\text{D}$ (`Folio`), and $3\text{D}$ (`Codex`) due to $5^{2D+3}$ alphabet scaling.

The core simulation library ([`src/lib.rs`](src/lib.rs), [`src/hyper.rs`](src/hyper.rs), [`src/query.rs`](src/query.rs), [`src/inverse.rs`](src/inverse.rs), [`src/wing_sweep.rs`](src/wing_sweep.rs)) uses only the Rust standard library. `serde` and `serde_json` are used in [`src/main.rs`](src/main.rs) solely for exporting [`results/library.json`](results/library.json) and `results/hyper_wings.json` (generated locally via `build`).

---

## Contents

- **[I. The primitive](#i-the-primitive)**: state space $\Sigma_D$, base-5 decoding, directional gates, synthesis actions, and minimal execution ([`I.A`](#ia-state-space-and-base-5-decoding)–[`I.C`](#ic-minimal-execution-and-exact-rewind))
- **[II. Multi-dimensional geometry & memory](#ii-multi-dimensional-geometry--memory)**: sparse run-length hyperplanes (`Book<D>`), reader registers, regimes, and structural readouts ([`II.A`](#iia-sparse-run-length-hyperplanes-bookd)–[`II.C`](#iic-structural-and-topological-readouts))
- **[III. Algebraic quotient reduction](#iii-algebraic-quotient-reduction)**: truth-mask equivalence, dead phase elimination, and exact reduction factors ([`III.A`](#iiia-equivalence-classes-over-sigma_d)–[`III.B`](#iiib-exact-compression-across-dimensions))
- **[IV. Reflexive composition & inverse synthesis](#iv-reflexive-composition--inverse-synthesis)**: horizontal chaining, endogenous self-querying, and two-stage law synthesis ([`IV.A`](#iva-horizontal-and-recursive-pipeline-chaining-compose_pipeline)–[`IV.C`](#ivc-two-stage-sequence-synthesis--reversible-law-discovery))
- **[V. Formal proofs](#v-formal-proofs)**: $T^{-1}$ bijectivity, quotient behavioral invariance, scope containment, and linear halting capacity ([`V.A`](#va-exact-unitary-reversibility-t-1-bijection)–[`V.D`](#vd-linear-space-and-halting-capacity-bound))
- **[VI. Empirical measurements & controls](#vi-empirical-measurements--controls)**: multi-dimensional scaling, `8,026,833`-Book sequence completeness, Wolfram 256 ECA coverage, and biological RNA topology controls ([`VI.A`](#via-multi-dimensional-frontier-scaling-1d3d-default-index-nd-supported)–[`VI.D`](#vid-biological-rna-secondary-structure-controls))
- **[VII. Memory footprint & speed](#vii-memory-footprint--speed)**: binary index layout (`ALXIDX03`) and release throughput ([`VII.A`](#viia-binary-index-layout-alxidx03)–[`VII.B`](#viib-throughput-measurements-intel-core-i5-6-cores--6-threads))
- **[VIII. Known limitations, CLI & glossary](#viii-known-limitations-cli--glossary)**: empirical bounds, selected-probe caveats, reproduction commands, and terminology ([`VIII.A`](#viiia-known-limitations)–[`VIII.B`](#viiib-cli-and-catalog-reference))

---

## I. The primitive

### I.A. State space and base-5 decoding

A $D$-dimensional **Book** $B \in \mathcal{B}_D$ is a finite tensor of shape $\mathbf{L} = (L_0, L_1, \dots, L_{D-1}) \in \mathbb{N}_+^D$ over the integer glyph alphabet $\Sigma_D = \{0, 1, \dots, 5^{2D+3} - 1\}$. Each glyph $x \in \Sigma_D$ decodes bijectively into a $(2D+3)$-tuple (`Glyph1D::decode` in `src/lib.rs`, `HyperGlyph::<D>::decode` in `src/hyper.rs`):

$$x \;\longleftrightarrow\; \bigl(v,\; g_0, \dots, g_{D-1},\; a,\; o_0, \dots, o_{D-1},\; \omega\bigr) \in \{0,1,2,3,4\}^{2D+3}$$

$$x = v + \sum_{d=0}^{D-1} g_d \cdot 5^{d+1} + a \cdot 5^{D+1} + \sum_{d=0}^{D-1} o_d \cdot 5^{D+2+d} + \omega \cdot 5^{2D+2}$$

| Parameter | Domain | Arity | Role in transition $T$ |
|---|---|---|---|
| $v$ | $\{0..4\}$ | $1$ | Local state valence exposed to adjacent neighbor gates. |
| $g_d$ | $\{0..4\}$ | $D$ | Directional neighbor gate comparing $v$ against backward neighbor valence $u_d$ along axis $d$. |
| $a$ | $\{0..4\}$ | $1$ | Deterministic synthesis operator invoked when at least one directional gate $g_d$ fails. |
| $o_d$ | $\{0..4\}$ | $D$ | Relative hyperplane insertion offset along axis $d$ on gate failure. |
| $\omega$ | $\{0..4\}$ | $1$ | Modular phase constant evaluated if and only if $a = 4$. |

### I.B. Directional gates and synthesis actions

Along each axis $d \in \{0..D-1\}$, let $v$ be the current cell's valence and $u_d$ be the backward neighbor's valence along axis $d$ (clamping to the cell itself when $r_d = 0$). Each gate $g_d \in \{0..4\}$ defines a boolean predicate $G(g_d, v, u_d) \to \{\text{true}, \text{false}\}$ (`eval_gate` in `src/lib.rs`, `fast_gate_pass` in `src/hyper.rs`):

| Gate $g_d$ | Name | Exact Predicate $G(g_d, v, u_d)$ | Structural Effect |
|---|---|---|---|
| `0` | Equality | $v = u_d$ | Passes on uniform runs; triggers splicing at domain boundaries. |
| `1` | Dominance | $v \ge u_d$ | Passes on non-decreasing gradients; triggers on drops. |
| `2` | Contrast | $v \neq u_d$ | Triggers on adjacent duplicates; enforces alternation. |
| `3` | Even Parity | $((v \oplus u_d) \bmod 2) = 0$ | Preserves parity equivalence classes $\{0,2,4\}$ and $\{1,3\}$. |
| `4` | $\mathbb{Z}_5^\times$ Resonance | $((v+1)(u_d+1) \bmod 5) \in \{1, 4\}$ | Multiplicative inverse / unit pairing over $\mathbb{Z}_5^\times$. |

When any axis gate fails, action $a \in \{0..4\}$ computes $x_{\text{synth}} \in \Sigma_D$ from $x$, backward neighbor $x_{\text{back}(d)}$, and the Reader's causal registers (`last_pass`, `last_fail`):

| Action $a$ | Synthesis Formula $S(a, x, x_{\text{back}}, \text{last\_fail}, \text{last\_pass}, \omega)$ | Causal Dependency |
|---|---|---|
| `0` | $x_{\text{back}}$ | Propagates backward neighbor state forward. |
| `1` | $\text{last\_fail}$ | Echoes the most recent failed glyph across space. |
| `2` | $\text{last\_pass}$ | Injects the most recent stable glyph into unstable boundaries. |
| `3` | $x$ | Self-replicates the active glyph. |
| `4` | $(x + x_{\text{back}} + \omega + 1) \bmod 5^{2D+3}$ | Affine modular synthesis across $\Sigma_D$. |

### I.C. Minimal execution and exact rewind

```rust
use alexandria::{GrammarAnalyzer, Scroll};

fn main() {
    let seed = vec![2595];
    let mut scroll = Scroll::from_glyphs(seed.clone());
    let (ticks, halted) = scroll.run(256);
    let stats = GrammarAnalyzer::analyze_sequence(&scroll.glyphs);

    scroll.reverse_all();
    assert_eq!(scroll.glyphs, seed);
    println!("ticks={ticks}, halted={halted}, k*={}, L*={}", stats.k_star, stats.l_star);
}
```
---

## II. Multi-dimensional geometry & memory

### II.A. Sparse run-length hyperplanes (`Book<D>`)

In $D \ge 2$ dimensions (`src/hyper.rs`), allocating a dense tensor of shape $(L_0, \dots, L_{D-1})$ requires $O(\prod_{d=0}^{D-1} L_d)$ memory. Because a failed gate along axis $d$ inserts an entire uniform $(D-1)$-dimensional hyperplane of $x_{\text{synth}}$, `Book<D>` represents volumes as $D$ run-length span vectors (`axis_spans: [Vec<HyperSpan>; D]`) plus sparse point overrides (`overrides`) for initial seed cells. Inserting a hyperplane splits or inserts a `HyperSpan` in `axis_spans[d]` and shifts override coordinates with $r_d \ge p_d$ by $+1$ without duplicating existing cell payloads.

### II.B. Causal Reader registers and regimes

The Reader steps monotonically through coordinates `0..L_d` while maintaining `last_pass` and `last_fail` (both initialized to $x_{\mathbf{0}}$), a coordinate delta stack `deltas: Vec<(usize, usize)>`, and per-coordinate dwell counts `visit_counts`. Every Book partitions deterministically into one of four regimes: **Inert** (`halted`, zero splices), **Self-Halting** (`halted`, finite crystal growth), **Homogeneous-Quine** (unbounded uniform expansion), or **Heterogeneous-Expander** (unbounded structured growth).

### II.C. Structural and topological readouts

1. **Directory pockets (`detect_directories`).** Pairs $(u, v)$ with $v \ge u + 2$ and identical hub glyphs $x_u = x_v$ enclosing an interior payload `[hub, payload, hub]`. Nested pockets satisfy $u_1 < u_2 < v_2 < v_1$.
2. **Grammar depth ($k^*$, $L^*$, `GrammarAnalyzer`).** Greedy Re-Pair compression iteratively replaces the most frequent non-overlapping adjacent pair with a fresh symbol; $k^*$ is rule count and $L^*$ is irreducible skeleton length.
3. **Emergent topological dimension ($\dim_D$).** Derived from mean directory span $\bar{\ell}$: $\dim_D = 1.0 + \min(2.5, 1.0 + 0.45 \ln(1 + \bar{\ell}))$ in $1\text{D}$, and $D + \text{skip\_excess}$ in $d\text{-D}$.
4. **Forman-Ricci curvature ($\kappa_F$).** Mean edge curvature $\kappa_F(e) = 4 - \deg(u) - \deg(v)$ over the backbone plus directory skip-links. Negative $\kappa_F$ indicates hyperbolic cross-linked skip graphs.
5. **Causal hotspot ratio ($\tau_{\text{core}} / \tau_{\text{vac}}$).** Ratio of maximum to mean Reader dwell count across coordinates.

---

## III. Algebraic quotient reduction

### III.A. Equivalence classes over $\Sigma_D$

Before simulation, `canonicalize_glyph<D>` (`src/wing_sweep.rs`) maps raw glyphs $x \in \Sigma_D$ to canonical representatives $\pi_D(x) \in \Sigma_D$ via three exact reductions:
1. **Global inert collapse.** Let $M(g, v) = \sum_{u=0}^4 \mathbf{1}[G(g, v, u) = \text{true}] \cdot 2^u$. If $M(g_d, v) = 31$ (`0b11111`) for all $d$, no neighbor can fail a gate; $x$ maps to $v \in \{0..4\}$.
2. **Dead phase elimination.** Because $\omega$ is read only when $a = 4$, any glyph with $a \neq 4$ maps to $\omega = 0$.
3. **Gate truth-mask deduplication.** Each $g_d$ maps to the smallest $g'_d \le g_d$ satisfying $M(g'_d, v) = M(g_d, v)$.

### III.B. Exact compression across dimensions

| Wing & Type | Dimension $D$ | Raw Alphabet ($5^{2D+3}$) | Canonical Atoms $|\pi_D(\Sigma_D)|$ | Reduction Factor | Behavioral Loss |
|---|---:|---:|---:|---:|---:|
| **Wing I: `Scroll`** | $1$ | `3,125` | `755` | $4.14\times$ | `0.00%` (Exact) |
| **Wing II: `Folio`** | $2$ | `78,125` | `17,775` | $4.40\times$ | `0.00%` (Exact) |
| **Wing III: `Codex`** | $3$ | `1,953,125` | `358,875` | $5.44\times$ | `0.00%` (Exact) |
| **Wing IV: `Archive<4>`** | $4$ | `48,828,125` | `6,885,375` | $7.09\times$ | `0.00%` (Exact) |

---

## IV. Reflexive composition & inverse synthesis

### IV.A. Horizontal and recursive pipeline chaining (`compose_pipeline`)

Because programs, compressed seeds, directory frames, and queries all inhabit $\Sigma_D^*$, any ordered tuple of Books $(B_1, \dots, B_k)$ composes horizontally via concatenation $B_{\text{pipe}} = B_1 \mathbin{\Vert} \dots \mathbin{\Vert} B_k$ (`LibraryIndex::compose_pipeline` in `src/query.rs`). As the Reader crosses seams, `last_pass`, `last_fail`, and tail-synthesized boundary glyphs propagate directly into downstream Books, while `reverse_all()` rewinds the entire composite pipeline back to $B_1 \mathbin{\Vert} \dots \mathbin{\Vert} B_k$.

### IV.B. Endogenous physics self-querying (`native_self_query`)

`LibraryIndex::native_self_query` (`src/query.rs`) filters candidate Books without external predicate code by prepending a Query Book $Q$ onto each halting candidate $B$ and running $Q \mathbin{\Vert} B$ under the unmodified transition rule: compatible candidates glide through with zero splices (`ticks == |Q| + |B|`, `final_len == |Q| + |B|`), while incompatible candidates trigger hyperplane cascades (`final_len > |Q| + |B|`).

### IV.C. Two-stage sequence synthesis & reversible law discovery

- **`find_compressed_generator` (`src/query.rs`).** Stage 1 scans all indexed trajectories via 64-bit sliding-window XOR (`match_subsequence_bits`). Stage 2 pairs self-chaining $1\text{D}$ unpackers ($U = [u_0, u_1]$ with `nested_dirs >= 1`, $k^* \ge 2$) with canonical atoms ($S = [s_0, s_1] \in \pi_1(\Sigma_1)^2$) under $U \mathbin{\Vert} S$ to extract 4-glyph compressed generators ($T^{-1} = \text{true}$).
- **`inverse::synthesize_1d_law` (`src/inverse.rs`).** Searches over $\Sigma_1$ / $\Sigma_1^2$ for prefix programs $P$ satisfying $T^*(P \mathbin{\Vert} \text{encode}(X_i)) \mapsto Y_i$ and exact $T^{-1}$ reversal across all training pairs.

---

## V. Formal proofs

These results hold for the exact transition model of `Scroll` (`src/lib.rs`) and `Book<D>` (`src/hyper.rs`) under finite tick budgets without integer overflow.

### V.A. Exact unitary reversibility ($T^{-1}$ bijection)

**Claim.** *Let $(B_K, \Delta)$ be the terminal state and coordinate delta log $\Delta = (\delta_0, \dots, \delta_{K-1})$ produced by $T^K(B_0)$ for any $B_0 \in \mathcal{B}_D$ and $K \ge 0$. Then $T^{-1}(B_K, \Delta) = B_0$.*

**Proof.** By induction on $K$. For $K = 0$, $\Delta = ()$ and $T^{-1}(B_0, ()) = B_0$. For step $t = K - 1$ transitioning $B_{K-1} \to B_K$: if $\delta_{K-1} = \varnothing$, all gates passed and $B_K = B_{K-1}$; if $\delta_{K-1} = (d, p_d)$, a single uniform hyperplane was inserted at index $p_d$ along axis $d$, shifting pre-existing coordinates $r_d \ge p_d$ to $r_d + 1$ without mutating cell values. Removing slice $p_d$ along axis $d$ decrements $L_d^{(K)}$ to $L_d^{(K-1)}$ and shifts $r_d \ge p_d + 1$ back to $r_d - 1$, recovering $B_{K-1}$. Applying $(\delta_{K-2}, \dots, \delta_0)$ in reverse recovers $B_0$. $\blacksquare$

### V.B. Quotient behavioral invariance

**Claim.** *For every $x \in \Sigma_D$, $x$ and $\pi_D(x)$ induce identical gate outcomes, synthesis outputs, and insertion coordinates on every volume $B \in \mathcal{B}_D$.*

**Proof.** By construction of `canonicalize_glyph<D>`, $\pi_D(x)$ preserves $v$, $a$, and $o_d$, preserves $\omega$ whenever $a = 4$ (the sole branch reading $\omega$), and selects $g'_d$ with identical 5-bit truth mask $M(g'_d, v) = M(g_d, v)$ so $G(g'_d, v, u) = G(g_d, v, u)$ for all $u \in \{0..4\}$. $\blacksquare$

### V.C. Directory scope containment

**Claim.** *For nested directory pockets $u_1 < u_2 < v_2 < v_1$ in a $1\text{D}$ `Scroll` with $x_{u_1} = x_{v_1} = h_1$, any splice at $p \in (u_1, v_1]$ preserves $u'_1 < u'_2 < v'_2 < v'_1$ and $x'_{u'_1} = x'_{v'_1} = h_1$.*

**Proof.** Inserting at $p$ applies the strictly order-preserving index map $f_p(i) = i + \mathbf{1}[i \ge p]$ without overwriting values. Since $u_1 < p \le v_1$, $u'_1 = u_1$ and $v'_1 = v_1 + 1$, preserving boundary hubs and strict inequality of interior indices. $\blacksquare$

### V.D. Linear space and halting capacity bound

**Claim.** *From a $1\text{D}$ seed of length $N_0$, after $K$ ticks the scroll length $N_K$ and delta log satisfy $|\Delta| = N_K - N_0 \in [0, K]$.*

**Proof.** Each tick of `Scroll::step` inserts at most one glyph and pushes onto `deltas` if and only if length increments by $1$. $\blacksquare$
---

## VI. Empirical measurements & controls

Measured on Windows (`x86_64-pc-windows-msvc`, `rustc --release`, 6 cores / 6 threads, Intel Core i5) directly from `cargo run --release -- build` and `cargo run --release --example benchmarks` against `results/alexandria.idx` (`8,026,833` Books).

### VI.A. Multi-dimensional frontier scaling ($1\text{D}$–$3\text{D}$ default index; $N^D$ supported)

While `Book<D>` (`src/hyper.rs`) supports arbitrary dimension $D$ (with CLI sweeps `--dim 2..=8`), the default catalog indexes $1\text{D}$ through $3\text{D}$, sweeping $N=1..2$ exhaustively in $1\text{D}$ and $1^D$ canonical atoms in $2\text{D}$/$3\text{D}$, followed by Pareto beam search (`256`-beam width, `12,288` $N^D$ cubes per side) until three consecutive side lengths yield zero gain:

| Wing & Dimension | Exhaustive Base | Saturation $N^*(D)$ | Distinct Classes / Books | Peak $\dim_D$ | Peak Nested Scopes | Peak Grammar $k^*$ | Min Curvature $\kappa_F$ |
|---|---|---:|---:|---:|---:|---:|---:|
| **Wing I: 1D `Scroll`** (`Book<1>`) | $N \le 2$ (`9,768,750` seeds) | `6` | **`1,255`** *(classes)* | `3.500` | `758` | `28` | `-4.296` |
| **Wing II: 2D `Folio`** (`Book<2>`) | $1^2$ (`17,775` atoms) | `16` | **`118,795`** | `7.260` | `1,452` | `125` | `-8.078` |
| **Wing III: 3D `Codex`** (`Book<3>`) | $1^3$ (`358,875` atoms) | `12` | **`67,519`** | `15.390` | `599` | `124` | `-10.047` |

In $1\text{D}$ pairwise enumeration ($N=2$), `7,415,881 / 9,765,625` (`75.94%`) self-halted into `3,931,506` unique non-trivial terminal scrolls.

### VI.B. Universal sequence space & Wolfram 256 Elementary CA

- **12-bit sliding-window space ($2^{12} = 4,096$):** **`4,096 / 4,096` (`100.00%`)** realized 1:1 across recorded trajectories.
- **16-bit sliding-window space ($2^{16} = 65,536$):** **`49,447 / 65,536` (`75.45%`)** realized 1:1.
- **Wolfram 256 Elementary CA (`0..255`):** **`256 / 256` (`100.0%`)** matched 1:1 on 12-step center-column impulses (`237 / 256 = 92.6%` at 16 steps).
- **Deterministic sequence controls (`len 16`, direct 1:1 match):** Fibonacci Quasicrystal (`2D` `N=9`), Cantor Dust (`1D` `N=2`), Thue-Morse (`2D` `N=8`), and LFSR Maximal $m$-Sequence (`3D` `N=9`).

### VI.C. Reflexive self-querying, chaining census & law synthesis

- **Endogenous self-query (`Q = [0]`):** Across all `5,413,966` finite $1\text{D}$ Books, **`487,244`** passed with zero splices and **`4,926,722`** were rejected via splice cascade.
- **Reflexive chaining census (`8,026,833` Books):** **`267,232`** with nested scopes (`nested_dirs >= 1`), **`6,046,643`** compressors ($\ge 2.0\text{x}$), and **`257,403`** full reflexive engines (`nested_dirs >= 1`, $k^* \ge 2$, compression $\ge 2.0\text{x}$).
- **Peak halting compression ($T^{-1} = \text{true}$):** **`11.50x`** in $1\text{D}$ (`[2270, 1249]` $\to$ `23` cells) and **`56.67x`** in $2\text{D}$ ($3 \times 3$ seed $\to$ `510` cells).
- **Reversible law discovery (`inverse::synthesize_1d_law`):** **`5 / 5` (`100%` accuracy, $T^{-1} = \text{true}$)** for constant reset laws $v \in \{0..4\}$ (`Book [0]`..`Book [4]`).

### VI.D. Biological RNA secondary structure controls

| Biological RNA Motif | Nearest Nested Book | Dirs | Nested | $k^*$ | $\dim_D$ | $\kappa_F$ | Normalized Distance |
|---|---|---:|---:|---:|---:|---:|---:|
| **tRNA Cloverleaf** (4-way junction) | `2D` `[48635, 14011, 8689, 13437]` | `65` | `24` | `8` | `2.87` | `-4.51` | `0.4574` |
| **Telomerase Pseudoknot** (crossing) | `2D` `[7343, 34945, 9588, 53008]` | `32` | `16` | `9` | `2.74` | `-4.25` | `0.3411` |
| **Hammerhead Ribozyme** (catalytic) | `2D` `[29890, 34945, 9588, 11279]` | `29` | `16` | `8` | `2.72` | `-4.23` | `0.3107` |
| **HIV-1 TAR Stem-Loop** (hairpin) | `2D` `[7252, 5439, 49302, 49257]` | `19` | `12` | `6` | `2.62` | `-4.15` | `0.4841` |

---

## VII. Memory footprint & speed

### VII.A. Binary index layout (`ALXIDX03`)

`results/alexandria.idx` (`src/query.rs`) stores an 8-byte header (`ALXIDX03`), an 8-byte `u64` count, and variable-length `FlatBookEntry` records (`56` bytes fixed metadata + `8 * ceil(bit_len / 64)` bytes bit-packed trajectory). Self-halting Books record `100%` of their unfolded bits; non-halting expanders record up to `--horizon` bits (`256` by default).

### VII.B. Throughput measurements (Intel Core i5, 6 cores / 6 threads)

| Workload | Books Evaluated | Wall Time | Throughput |
|---|---:|---:|---:|
| Full multi-dimensional build (`1D` $N \le 2$ + $1\text{D}/2\text{D}/3\text{D}$ frontier + index) | `8,026,833` | `120.70 s` | `66,502 Books/s` |
| Complete benchmark suite (`12`/`16`-bit windows, `256` ECA rules, `5.41M` self-queries, RNA) | `8,026,833` | `15.19 s` | `528,428 Books/s` |

---

## VIII. Known limitations, CLI & glossary

### VIII.A. Known limitations

- **Dimensional indexing cutoff.** Although `Book<D>` is const-generic over arbitrary $N^D$ tensors (and the CLI exposes `--dim 2..=8`), the prebuilt binary index covers $1\text{D}$–$3\text{D}$ because raw alphabet size grows as $5^{2D+3}$ (`48.8M` in $4\text{D}$, `1.22B` in $5\text{D}$).
- **Empirical frontier bounds.** Saturation lengths $N^*(1)=6$, $N^*(2)=16$, and $N^*(3)=12$ reflect Pareto frontier stagnation under finite rollout horizons (`256`–`512` ticks) and beam budgets (`256` width, `12,288` cubes per side), not analytical upper bounds on arbitrary seeds.
- **Expander horizon truncation.** Non-halting expanders grow linearly with tick count; `results/alexandria.idx` caps recorded expander bits at `--horizon` (`256` by default), whereas self-halting Books are stored in full.
- **16-bit sequence gap (`24.55%` unrepresented).** While `100.00%` of 12-bit windows appear, `16,089 / 65,536` (`24.55%`) of 16-bit binary strings do not appear in the `8.02M`-Book index because deterministic gate predicates suppress incompressible bit patterns and short halting crystals terminate below 16 bits.
- **Selected benchmark probes.** The targets in Section VI (binary windows, Wolfram Elementary CA center columns, four sequence controls, `Q = [0]` self-queries, and four RNA secondary structures) are a fixed set of probe queries rather than an exhaustive taxonomy of the `8,026,833` indexed Books. What other computational primitives, encodings, or domain mappings exist within the unqueried interior of the catalog remains open.
- **Domain scope.** Sequence coverage and topological proximity to biological RNA secondary structures measure structural expressiveness in discrete graph space; they do not constitute a physical model of quantum mechanics or molecular folding energetics.

### VIII.B. CLI and catalog reference

- **Generated catalogs:** [`ATLAS.md`](ATLAS.md) (cross-dimensional summary), [`library/wing_1d_scroll/ALPHABET.md`](library/wing_1d_scroll/ALPHABET.md) (`3,125`-glyph table + 8 shelves), [`library/wing_2d_folio/TOP_FOLIOS.md`](library/wing_2d_folio/TOP_FOLIOS.md), and [`library/wing_3d_codex/TOP_CODICES.md`](library/wing_3d_codex/TOP_CODICES.md).

```powershell
cargo run --release -- build
cargo run --release -- query --dim 2 --min-nested 100 --max-kappa -5.0 --limit 10
cargo run --release -- inspect 2595
cargo run --release --example benchmarks
cargo run --release -- build --dim 4
```

### Glossary

| Term | Definition | Defined in |
|---|---|---|
| **Book ($B \in \mathcal{B}_D$)** | A finite $D$-dimensional tensor ($N^D$) over $\Sigma_D$ evolving by deterministic hyperplane splicing. | `I.A` |
| **Glyph ($x \in \Sigma_D$)** | Integer in $\{0..5^{2D+3}-1\}$ encoding valence, $D$ gates, action, $D$ offsets, and phase. | `I.A` |
| **Hyperplane splice** | Insertion of a uniform $(D-1)$-dimensional slice at $p_d = \min(r_d + o_d, L_d)$ without overwriting cells. | `II.A` |
| **Delta log ($\Delta$)** | Chronological stack of `(axis, index)` insertion coordinates enabling $O(K)$ $T^{-1}$ reversal. | `II.B`, `V.A` |
| **Canonical atom ($\pi_D(x)$)** | Minimal representative of an equivalence class under gate truth-mask and dead-phase quotienting. | `III.A`, `V.B` |
| **Directory pocket** | Self-delimiting span `[hub, payload, hub]` ($x_u = x_v$, $v \ge u + 2$) enclosing interior structure. | `II.C`, `V.C` |
| **Reflexive composition** | Chaining or nesting Books ($B_1 \mathbin{\Vert} \dots \mathbin{\Vert} B_k$) so one Book unpacks, queries, or filters another under $T$. | `IV.A`, `IV.B` |

---

## Conclusion

When state erasure is prohibited, every transition remains accountable to its history. Non-destructive hyperplane splicing turns local gate failures into constructive geometry: volumes expand without losing their initial coordinates, coordinate deltas provide exact unitary reversal ($T^{-1}$), and identical glyph representations allow queries, compressed seeds, and extractors to compose under a single transition rule.
