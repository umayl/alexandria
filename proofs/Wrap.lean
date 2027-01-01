import Init

namespace Alexandria.Wrap

/-!
Where the reader lands after a Folio inserts a column.

The reader's flat address equals the tick. A glyph read at row `r`, column `c` of a grid of width
`w` sits at address `r * w + c`. If it inserts a column, the next address `r * w + c + 1` is read in
width `w + 1`. Every row above the reader received one new cell, so the reader falls back by `r`
cells: it lands `q` rows higher, for the unique `q` that puts the column inside the new row.
-/

/-- The landing row and column after a column insertion from `(r, c)` in width `w`. -/
theorem landing {w r c q : Nat} (hq : q ≤ r)
    (lo : r ≤ c + 1 + q * (w + 1)) (hi : c + 1 + q * (w + 1) < r + (w + 1)) :
    (r * w + c + 1) / (w + 1) = r - q ∧
    (r * w + c + 1) % (w + 1) = c + 1 + q * (w + 1) - r := by
  have split : (r - q) * (w + 1) + (c + 1 + q * (w + 1) - r) = r * w + c + 1 := by
    have hm : q * (w + 1) ≤ r * (w + 1) := Nat.mul_le_mul_right _ hq
    rw [Nat.sub_mul, Nat.mul_succ r w] at *
    omega
  have hlt : c + 1 + q * (w + 1) - r < w + 1 := by omega
  rw [← split, Nat.add_comm, Nat.add_mul_div_right _ _ (Nat.succ_pos w),
    Nat.div_eq_of_lt hlt, Nat.add_mul_mod_self_right, Nat.mod_eq_of_lt hlt]
  omega

/-- Without a wrap the reader stays in its row and re-reads the `r` cells before the new column. -/
theorem stay {w r c : Nat} (hc : c < w) (h : r ≤ c + 1) :
    (r * w + c + 1) / (w + 1) = r ∧ (r * w + c + 1) % (w + 1) = c + 1 - r := by
  have := landing (w := w) (r := r) (c := c) (q := 0) (Nat.zero_le r) (by omega) (by omega)
  simpa using this

/-- With a one-row wrap the reader lands in row `r - 1`, at column `c + 2 + (w - r)`. -/
theorem wrap {w r c : Nat} (h : c + 1 < r) (hr : r ≤ c + w + 2) :
    (r * w + c + 1) / (w + 1) = r - 1 ∧ (r * w + c + 1) % (w + 1) = c + 2 + w - r := by
  have := landing (w := w) (r := r) (c := c) (q := 1) (by omega) (by omega) (by omega)
  rw [Nat.one_mul] at this
  exact ⟨this.1, by rw [this.2]; omega⟩

/-- After a one-row wrap, the column just inserted at `c + o` is read again in row `r - 1`
exactly when `w - r ≤ o - 2`: the landing compares the width to the row index. -/
theorem rereads_new_column {w r c o : Nat} (h : c + 1 < r) (hr : r ≤ c + w + 2) :
    (r * w + c + 1) % (w + 1) ≤ c + o ↔ w + 2 ≤ r + o := by
  rw [(wrap h hr).2]
  omega

end Alexandria.Wrap
