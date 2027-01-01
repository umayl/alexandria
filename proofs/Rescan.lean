import OneWay

namespace Alexandria.Rescan
open OneWay

/-!
At width `k ≥ 2` the bottom row starts with `k - 1` bits and ends with the writer.
The writer extends the word by repeating its last bit. The new column initially
meets itself vertically; that failure inserts the row that makes the next lap possible.
All steps below use the dense Folio semantics, including its registers and halt test.
-/

def tape (k : Nat) (bits : Nat → Bool) (c : Nat) : Nat :=
  if bits (min c (k - 2)) then 3337 else 3335

def start (k : Nat) (bits : Nat → Bool) : St :=
  init (k + 1) k fun r c =>
    if r < k then 34 else if c < k - 1 then tape k bits c else 3124

private theorem run_add (m n : Nat) (s : St) : run (m + n) s = run n (run m s) := by
  induction m generalizing s with
  | zero => simp [run]
  | succ m ih => rw [Nat.succ_add, run, ih]; rfl

private theorem coords {r c w : Nat} (h : c < w) :
    (r * w + c) / w = r ∧ (r * w + c) % w = c := by
  rw [Nat.add_comm, Nat.add_mul_div_right _ _ (by omega), Nat.div_eq_of_lt h,
    Nat.add_mul_mod_self_right, Nat.mod_eq_of_lt h, Nat.zero_add]
  exact ⟨rfl, rfl⟩

private def passes (g : Nat → Nat → Nat) (r c : Nat) : Prop :=
  let x := g r c
  evalGate (digit x 1) (digit x 0) (digit (g (r - 1) c) 0) = true ∧
  evalGate (digit x 2) (digit x 0) (digit (g r (c - 1)) 0) = true

private theorem walk (s : St) (d : Nat) (live : s.rd + d ≤ s.h * s.w)
    (ok : ∀ i, i < d → passes s.g ((s.rd + i) / s.w) ((s.rd + i) % s.w)) :
    ∃ p, run d s = { s with rd := s.rd + d, lp := p } := by
  induction d with
  | zero => exact ⟨s.lp, rfl⟩
  | succ d ih =>
    obtain ⟨p, hp⟩ := ih (by omega) (fun i hi => ok i (by omega))
    obtain ⟨v, h⟩ := ok d (by omega)
    rw [run_add, hp, run, run]
    refine ⟨s.g ((s.rd + d) / s.w) ((s.rd + d) % s.w), ?_⟩
    simp only [step, act, ite_eq_left (show s.rd + d < s.h * s.w by omega), v, h]
    rfl

variable {k n : Nat} {bits : Nat → Bool} {s : St}

structure Prefix (s : St) (k : Nat) (bits : Nat → Bool) (n : Nat) : Prop where
  size : 2 ≤ k ∧ k ≤ n
  height : s.h = n + 1
  width : n ≤ s.w
  reader : s.rd = n * s.w
  above : ∀ c, c < n - 1 → digit (s.g (n - 1) c) 0 = 4
  word : ∀ c, c < n - 1 → s.g n c = tape k bits c

structure Ready (s : St) (k : Nat) (bits : Nat → Bool) (n : Nat) : Prop
    extends Prefix s k bits n where
  exactWidth : s.w = n
  corner : digit (s.g (n - 1) (n - 1)) 0 = 4
  writer : s.g n (n - 1) = 3124

theorem first (hk : 2 ≤ k) : Ready (run (k * k) (start k bits)) k bits k := by
  have blank : ∀ i, i < k * k →
      passes (start k bits).g (i / k) (i % k) := by
    intro i hi
    have hr := (Nat.div_lt_iff_lt_mul (show 0 < k by omega)).mpr hi
    simp only [passes, start, init, ite_eq_left hr, ite_eq_left (show i / k - 1 < k by omega)]
    decide
  obtain ⟨p, hp⟩ := walk (start k bits) (k * k)
    (by simp [start, init, Nat.succ_mul]) (by simpa [start, init] using blank)
  rw [hp]
  refine ⟨⟨⟨hk, Nat.le_refl _⟩, rfl, Nat.le_refl _, Nat.zero_add _, ?_, ?_⟩, rfl, ?_, ?_⟩
  · intro c _
    simp only [start, init, ite_eq_left (show k - 1 < k by omega)]
    rfl
  · intro c hc; simp [start, init, hc]
  · simp only [start, init, ite_eq_left (show k - 1 < k by omega)]
    rfl
  · simp [start, init]

/-- At every offset of either scan the same bottom-row word is still in place. -/
theorem scan (a : Prefix s k bits n) {d : Nat} (hd : d ≤ n - 1) :
    ∃ p, run d s = { s with rd := n * s.w + d, lp := p } := by
  rw [← a.reader]
  apply walk
  · rw [a.height, a.reader, Nat.succ_mul]
    have := a.width
    omega
  intro i hi
  have := a.width
  obtain ⟨div, rem⟩ := coords (r := n) (w := s.w) (c := i) (by omega)
  rw [a.reader, div, rem]
  simp only [passes, a.word i (by omega), a.word (i - 1) (by omega), a.above i (by omega)]
  unfold tape
  split <;> split <;> decide

def widen (s : St) (k : Nat) (bits : Nat → Bool) (n : Nat) (p : Nat) : St :=
  { s with w := n + 1, g := insCol s.g (n - 1) (tape k bits (n - 1)),
           rd := n * (n + 1), lp := p, lf := 3124 }

theorem append (a : Ready s k bits n) :
    ∃ p, run n s = widen s k bits n p := by
  have ⟨hk, hn⟩ := a.size
  obtain ⟨p, hp⟩ := scan a.toPrefix (d := n - 1) (Nat.le_refl _)
  refine ⟨p, ?_⟩
  have live : n * n + (n - 1) < (n + 1) * n := by rw [Nat.succ_mul]; omega
  have rd : n * n + (n - 1) + 1 = n * (n + 1) := by rw [Nat.mul_succ]; omega
  have same : tape k bits (n - 1 - 1) = tape k bits (n - 1) := by
    simp [tape, Nat.min_eq_right (show k - 2 ≤ n - 1 - 1 by omega),
      Nat.min_eq_right (show k - 2 ≤ n - 1 by omega)]
  obtain ⟨div, rem⟩ := coords (r := n) (w := n) (c := n - 1) (by omega)
  conv => lhs; arg 1; rw [← Nat.sub_add_cancel (show 1 ≤ n by omega)]
  rw [run_add, hp, run, run]
  simp only [step, act, a.height, a.exactWidth, ite_eq_left live, div, rem, a.writer, a.corner,
    a.word (n - 1 - 1) (by omega), same, rd, widen, show digit 3124 5 = 0 by decide,
    Nat.add_zero, Nat.min_eq_left (Nat.sub_le n 1)]
  unfold tape
  cases bits (min (n - 1) (k - 2)) <;> rfl

theorem replay (a : Ready s k bits n) (p : Nat) : Prefix (widen s k bits n p) k bits n := by
  refine ⟨a.size, a.height, Nat.le_succ _, rfl, ?_, ?_⟩
  · intro c hc; simpa [widen, insCol, hc] using a.above c hc
  · intro c hc; simp [widen, insCol, hc, a.word c hc]

def grow (s : St) (k : Nat) (bits : Nat → Bool) (n : Nat) : St :=
  ⟨n + 2, n + 1, insRow (insCol s.g (n - 1) (tape k bits (n - 1))) n 3124,
   (n + 1) * (n + 1), 3124, tape k bits (n - 1)⟩

theorem reset (a : Ready s k bits n) (p : Nat) :
    run (n + 1) (widen s k bits n p) = grow s k bits n := by
  have ⟨hk, hn⟩ := a.size
  let g := insCol s.g (n - 1) (tape k bits (n - 1))
  obtain ⟨q, hq⟩ := scan (replay a p) (d := n - 1) (Nat.le_refl _)
  let u : St := ⟨n + 1, n + 1, g, n * (n + 1) + (n - 1), q, 3124⟩
  have hu : run (n - 1) (widen s k bits n p) = u := by
    rw [hq]; simp only [widen, a.height]; rfl
  let v : St := ⟨n + 2, n + 1, insRow g n 3124, n * (n + 1) + n, q, tape k bits (n - 1)⟩
  have hv : step u = v := by
    have live : n * (n + 1) + (n - 1) < (n + 1) * (n + 1) := by rw [Nat.succ_mul]; omega
    obtain ⟨div, rem⟩ := coords (r := n) (w := n + 1) (c := n - 1) (by omega)
    have off : digit (tape k bits (n - 1)) 4 = 0 := by unfold tape; split <;> decide
    simp only [u, v, step, act, ite_eq_left live, div, rem, g, insCol_uniform, off,
      Nat.add_zero, Nat.min_eq_left (Nat.le_succ n), Nat.add_assoc,
      Nat.sub_add_cancel (show 1 ≤ n by omega)]
    unfold tape
    cases bits (min (n - 1) (k - 2)) <;> rfl
  have last : step v = grow s k bits n := by
    have live : n * (n + 1) + n < (n + 2) * (n + 1) := by
      rw [Nat.succ_mul, Nat.succ_mul]; omega
    have up : digit (insRow g n 3124 (n - 1) n) 0 = 4 := by
      simp [insRow, g, insCol, show n - 1 < n by omega, show ¬n < n - 1 by omega,
        show n ≠ n - 1 by omega, a.corner]
    obtain ⟨div, rem⟩ := coords (r := n) (w := n + 1) (c := n) (by omega)
    simp only [v, step, act, ite_eq_left live, div, rem, insRow_uniform, up, grow,
      show n * (n + 1) + n + 1 = (n + 1) * (n + 1) by rw [Nat.succ_mul]; omega]
    rfl
  rw [show n + 1 = n - 1 + 2 by omega, run_add, hu, run, hv, run, last, run]

theorem grown (a : Ready s k bits n) : Ready (grow s k bits n) k bits (n + 1) := by
  have ⟨hk, hn⟩ := a.size
  refine ⟨⟨⟨hk, by omega⟩, rfl, Nat.le_refl _, rfl, ?_, ?_⟩, rfl, ?_, ?_⟩
  · intro c _; simp only [grow, Nat.add_sub_cancel, insRow_uniform]; rfl
  · intro c hc
    simp only [grow, insRow, Nat.not_succ_lt_self, Nat.succ_ne_self, Nat.add_sub_cancel,
      ↓reduceIte]
    by_cases h : c < n - 1
    · simp [insCol, h, a.word c h]
    · rw [show c = n - 1 by omega, insCol_uniform]
  · simp only [grow, Nat.add_sub_cancel, insRow_uniform]; rfl
  · simp [grow, insRow, insCol, Nat.not_succ_lt_self, show ¬n < n - 1 by omega,
      show n ≠ n - 1 by omega, a.writer]

/-- Every square from the end of the padding starts a new, longer scan. -/
theorem ready (hk : 2 ≤ k) (hn : k ≤ n) :
    Ready (run (n * n) (start k bits)) k bits n := by
  induction hn with
  | refl => exact first hk
  | @step n _ ih =>
    obtain ⟨p, hp⟩ := append ih
    rw [Nat.succ_mul, Nat.mul_succ n n, run_add, run_add, hp, reset ih]
    exact grown ih

/-- Both visits actually read the specified glyph, including every earlier append. -/
theorem read_twice (hk : 2 ≤ k) (hn : k ≤ n) {c : Nat} (hc : c < n - 1) :
    let book := start k bits
    let reads := fun (u : St) => u.rd < u.h * u.w ∧ u.rd / u.w = n ∧ u.rd % u.w = c ∧
      u.g n c = tape k bits c
    reads (run (n * n + c) book) ∧ reads (run (n * n + n + c) book) := by
  have at_c : ∀ t, Prefix t k bits n →
      let u := run c t
      u.rd < u.h * u.w ∧ u.rd / u.w = n ∧ u.rd % u.w = c ∧ u.g n c = tape k bits c := by
    intro t a
    have := a.width
    obtain ⟨p, hp⟩ := scan a (Nat.le_of_lt hc)
    dsimp only
    rw [hp]
    obtain ⟨div, rem⟩ := coords (r := n) (w := t.w) (c := c) (by omega)
    exact ⟨by simp only [a.height, Nat.succ_mul]; omega, div, rem, a.word c hc⟩
  have a := ready (bits := bits) hk hn
  obtain ⟨p, hp⟩ := append a
  dsimp only
  rw [run_add, run_add (n * n + n), run_add (n * n) n, hp]
  exact ⟨at_c _ a.toPrefix, at_c _ (replay a p)⟩

end Alexandria.Rescan
