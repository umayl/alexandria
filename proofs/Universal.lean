import Init

namespace Alexandria.Universal

/-!
Which distances in a Folio can shrink.

Inserting a hyperplane at index `k` on an axis moves every seed cell at coordinate `x ≥ k` to
`x + 1` (`insert_hyperplane` in `src/hyper.rs`) and grows that axis by one. So along one axis, every
distance between seed cells, and from a seed cell to the far boundary, can only grow. A counter built
from one axis alone can be incremented but never decremented. A quantity that can move both ways,
such as `w - r` in `Wrap.lean`, must compare distances on different axes.
-/

/-- Where a coordinate goes when a hyperplane is inserted at `k`. -/
def shift (k x : Nat) : Nat := if k ≤ x then x + 1 else x

/-- Where a coordinate goes after a sequence of insertions on its axis, oldest first. -/
def shifts (ks : List Nat) (x : Nat) : Nat := ks.foldl (fun x k => shift k x) x

theorem shift_mono {k x y : Nat} (h : x ≤ y) : shift k x ≤ shift k y := by
  unfold shift; split <;> split <;> omega

theorem shift_gap {k x y : Nat} (h : x ≤ y) : y - x ≤ shift k y - shift k x := by
  unfold shift; split <;> split <;> omega

theorem shifts_mono (ks : List Nat) {x y : Nat} (h : x ≤ y) : shifts ks x ≤ shifts ks y := by
  induction ks generalizing x y with
  | nil => exact h
  | cons k ks ih => exact ih (shift_mono h)

/-- The distance between two seed cells on one axis never shrinks. -/
theorem shifts_gap (ks : List Nat) {x y : Nat} (h : x ≤ y) :
    y - x ≤ shifts ks y - shifts ks x := by
  induction ks generalizing x y with
  | nil => exact Nat.le_refl _
  | cons k ks ih =>
    exact Nat.le_trans (shift_gap h) (ih (shift_mono h))

/-- The axis length after a sequence of insertions. -/
def grown (ks : List Nat) (len : Nat) : Nat := len + ks.length

/-- The engine clamps every insertion index to the current length, so the far boundary always moves. -/
theorem shift_boundary {k len : Nat} (h : k ≤ len) : shift k len = len + 1 := by
  simp [shift, h]

/-- Insertion indices that respect the clamp at each step. -/
def Clamped : List Nat → Nat → Prop
  | [], _ => True
  | k :: ks, len => k ≤ len ∧ Clamped ks (len + 1)

theorem shifts_boundary (ks : List Nat) {len : Nat} (h : Clamped ks len) :
    shifts ks len = grown ks len := by
  induction ks generalizing len with
  | nil => rfl
  | cons k ks ih =>
    show shifts ks (shift k len) = len + (ks.length + 1)
    rw [shift_boundary h.1, ih h.2]
    simp only [grown]; omega

/-- Rows below a seed cell, `h - r`, never decrease: it cannot serve as a decrementable counter. -/
theorem below_grows (ks : List Nat) {r len : Nat} (hr : r ≤ len) (h : Clamped ks len) :
    len - r ≤ grown ks len - shifts ks r := by
  have := shifts_gap ks hr
  rwa [shifts_boundary ks h] at this

end Alexandria.Universal
