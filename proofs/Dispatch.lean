import OneWay

namespace Alexandria.Dispatch
open OneWay

/- Local gate certificates for examples/folio_dispatch.rs. The timing lemma
   assumes that the intervening steps do not change the width. These are not
   a whole-run simulation theorem for arbitrary queues. -/

inductive State where
  | A | B | C
  deriving DecidableEq

def val : State → Nat
  | .A => 1
  | .B => 2
  | .C => 3

def letter (s : State) := 539 + 15625 * (1 + val s)
def selector (s : State) := 32871 + 15626 * (val s - 1)
def spacer (s : State) := 1560 + val s
def once (s : State) := 1550 + val s
def tail (s : State) := 1525 + val s

def vertical (x top : Nat) := evalGate (digit x 1) (digit x 0) top
def horizontal (x left : Nat) := evalGate (digit x 2) (digit x 0) left

/-- A letter passes under any selector. The new column instead places it
    under itself, so it synthesizes the next selector at the current row. -/
theorem decode (d s : State) (lp lf : Nat) :
    digit (letter d) 0 = 4 ∧
    vertical (letter d) (val s) = true ∧
    (∀ left, left < 5 → horizontal (letter d) left = true) ∧
    vertical (letter d) 4 = false ∧ digit (letter d) 4 = 0 ∧
    fill (letter d) (letter d) lp lf = selector d ∧ digit (selector d) 0 = val d ∧
    horizontal (selector d) (val d) = true ∧ digit (selector d) 4 = 2 := by
  have h : ∀ left, left < 5 → horizontal (letter d) left = true := by
    intro left hl
    cases d <;> change decide (left ≤ 4) = true <;> exact decide_eq_true (by omega)
  refine ⟨?_, ?_, h, ?_, ?_, ?_, ?_, ?_, ?_⟩ <;> cases d <;> cases s <;> rfl

/-- A selected spacer preserves the preceding letter in `last_pass`.
    The same writer passes horizontally once that letter separates the pair. -/
theorem queue (s t : State) (lp lf : Nat) :
    vertical (spacer s) (val t) = decide (s ≠ t) ∧
    horizontal (spacer s) 4 = true ∧ digit (spacer s) 4 = 2 ∧
    vertical (once s) (val t) = decide (s = t) ∧ digit (once s) 4 = 2 ∧
    horizontal (once s) (digit (spacer s) 0) = false ∧
    horizontal (once s) 4 = true ∧ digit (once s) 5 = 0 ∧
    fill (once s) (spacer s) lp lf = lp := by
  cases s <;> cases t <;> exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

/-- The reusable end of a queue instead keeps failing against the new letter. -/
theorem reusable (s t : State) (back lp lf : Nat) :
    vertical (tail s) (val t) = decide (s = t) ∧ digit (tail s) 4 = 2 ∧
    horizontal (tail s) 4 = false ∧ digit (tail s) 5 = 0 ∧
    fill (tail s) back lp lf = lp := by
  cases s <;> cases t <;> exact ⟨rfl, rfl, rfl, rfl, rfl⟩

/-- Fire at column `c` of the square's program row. In the new width the
    same coordinate comes up exactly `n` ticks later, even from an interior site. -/
theorem revisit {n c : Nat} (hc : c < n) :
    (n * n + c + n) / (n + 1) = n ∧ (n * n + c + n) % (n + 1) = c := by
  rw [show n * n + c + n = c + n * (n + 1) by rw [Nat.mul_succ]; omega,
    Nat.add_mul_div_right _ _ (Nat.succ_pos _), Nat.div_eq_of_lt (by omega),
    Nat.zero_add, Nat.add_mul_mod_self_right, Nat.mod_eq_of_lt (by omega)]
  exact ⟨rfl, rfl⟩

end Alexandria.Dispatch
