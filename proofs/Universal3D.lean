import Init

namespace Alexandria.Universal3D

/-!
Where the reader lands after a Codex inserts a hyperplane.

A cell `(z, y, x)` of a `L0 × L1 × L2` Codex sits at flat address `(z * L1 + y) * L2 + x`, and the
reader's flat address equals the tick. An insertion at index `k` on axis `d` moves every seed cell
with coordinate `≥ k` on that axis up by one (`insert_hyperplane` in `src/hyper.rs`).

`ins2`, `ins1`, `ins0` give how far the cell moves in flat order, which is how many new cells now
precede it. The reader's next address is one past the old one, so it falls back by that much minus
one. `fall` is `Wrap.lean`'s landing law for any row length. Two instances matter:

- After an axis-2 splice from `(z, y, x)` the reader falls back `z * L1 + y` flattened rows' worth
  of cells, exactly as a Folio whose row index is `z * L1 + y` (`after_axis2`).
- After an axis-1 splice the reader stays in the same column and falls back `z` rows. It lands in
  row `y - z` of its plane, or wraps into an earlier plane when `y < z` (`after_axis1`). A Folio has
  no such test: its row insertions land the reader on the next cell.

So an axis-2 splice tests `B = L2 - z * L1 - y` and an axis-1 splice tests `A = y - z`.
`moves` lists how each insertion changes `(A, B)` for a seed cell. An axis-2 insertion changes `B`
alone and an axis-1 insertion above the cell raises `A`, so the two quantities can be moved
independently. This says nothing about whether any seed can use them as a 2-counter machine.

The pitched counters `L1 - y` and `L2 - x` are distances along one axis to the far boundary.
`Universal.lean` (`below_grows`) shows those never decrease, on any axis.
-/

def sh (k x : Nat) : Nat := if k ≤ x then x + 1 else x

def flat (L1 L2 z y x : Nat) : Nat := (z * L1 + y) * L2 + x

theorem ins2 (L1 L2 z y x k : Nat) :
    flat L1 (L2 + 1) z y (sh k x) = flat L1 L2 z y x + (z * L1 + y) + (if k ≤ x then 1 else 0) := by
  unfold flat sh
  rw [Nat.mul_succ]
  split <;> omega

theorem ins1 (L1 L2 z y x k : Nat) :
    flat (L1 + 1) L2 z (sh k y) x = flat L1 L2 z y x + z * L2 + (if k ≤ y then L2 else 0) := by
  unfold flat sh
  rw [Nat.mul_succ]
  split <;> simp only [Nat.add_mul] <;> omega

theorem ins0 (L1 L2 z y x k : Nat) :
    flat L1 L2 (sh k z) y x = flat L1 L2 z y x + (if k ≤ z then L1 * L2 else 0) := by
  unfold flat sh
  split <;> simp only [Nat.add_mul, Nat.one_mul] <;> omega

/-- `Wrap.lean`'s landing law for row length `m + 1`: address `b * m + a` lies `q` rows above `b`. -/
theorem fall {m b a q : Nat} (hq : q ≤ b)
    (lo : b ≤ a + q * (m + 1)) (hi : a + q * (m + 1) < b + (m + 1)) :
    (b * m + a) / (m + 1) = b - q ∧ (b * m + a) % (m + 1) = a + q * (m + 1) - b := by
  have split : (b - q) * (m + 1) + (a + q * (m + 1) - b) = b * m + a := by
    have hm : q * (m + 1) ≤ b * (m + 1) := Nat.mul_le_mul_right _ hq
    rw [Nat.sub_mul, Nat.mul_succ b m] at *
    omega
  have hlt : a + q * (m + 1) - b < m + 1 := by omega
  rw [← split, Nat.add_comm, Nat.add_mul_div_right _ _ (Nat.succ_pos m),
    Nat.div_eq_of_lt hlt, Nat.add_mul_mod_self_right, Nat.mod_eq_of_lt hlt]
  omega

/-- After an axis-2 splice from `(z, y, x)`, the next address in row length `L2 + 1` is the Folio
landing with row index `z * L1 + y`. -/
theorem after_axis2 {L1 L2 z y x q : Nat} (hq : q ≤ z * L1 + y)
    (lo : z * L1 + y ≤ x + 1 + q * (L2 + 1)) (hi : x + 1 + q * (L2 + 1) < z * L1 + y + (L2 + 1)) :
    (flat L1 L2 z y x + 1) / (L2 + 1) = z * L1 + y - q ∧
    (flat L1 L2 z y x + 1) % (L2 + 1) = x + 1 + q * (L2 + 1) - (z * L1 + y) := by
  unfold flat
  rw [Nat.add_assoc]
  exact fall hq lo hi

/-- After an axis-1 splice from `(z, y, x)` with `x + 1 < L2`, the next read is in column `x + 1`
of flattened row `z * L1 + y`, which in planes of `L1 + 1` rows is plane `z - q`, row
`y + q * (L1 + 1) - z`. -/
theorem after_axis1 {L1 L2 z y x q : Nat} (hx : x + 1 < L2) (hq : q ≤ z)
    (lo : z ≤ y + q * (L1 + 1)) (hi : y + q * (L1 + 1) < z + (L1 + 1)) :
    (flat L1 L2 z y x + 1) % L2 = x + 1 ∧
    (flat L1 L2 z y x + 1) / L2 / (L1 + 1) = z - q ∧
    (flat L1 L2 z y x + 1) / L2 % (L1 + 1) = y + q * (L1 + 1) - z := by
  have hpos : 0 < L2 := by omega
  have row : (flat L1 L2 z y x + 1) / L2 = z * L1 + y := by
    unfold flat
    rw [Nat.add_assoc, Nat.mul_comm, Nat.mul_add_div hpos, Nat.div_eq_of_lt hx, Nat.add_zero]
  have col : (flat L1 L2 z y x + 1) % L2 = x + 1 := by
    unfold flat
    rw [Nat.add_assoc, Nat.mul_comm, Nat.mul_add_mod, Nat.mod_eq_of_lt hx]
  rw [row]
  exact ⟨col, fall hq lo hi⟩

/-- No wrap after an axis-1 splice: the reader falls back `z` rows within its plane. -/
theorem axis1_stay {L1 L2 z y x : Nat} (hx : x + 1 < L2) (hy : y < L1 + 1) (h : z ≤ y) :
    (flat L1 L2 z y x + 1) / L2 / (L1 + 1) = z ∧
    (flat L1 L2 z y x + 1) / L2 % (L1 + 1) = y - z := by
  have := after_axis1 (L1 := L1) (L2 := L2) (z := z) (y := y) (x := x) (q := 0) hx
    (Nat.zero_le z) (by omega) (by omega)
  simpa using this.2

/-- A one-plane wrap after an axis-1 splice: it happens exactly when `y < z`. -/
theorem axis1_wrap {L1 L2 z y x : Nat} (hx : x + 1 < L2) (h : y < z) (hz : z ≤ y + L1 + 1) :
    (flat L1 L2 z y x + 1) / L2 / (L1 + 1) = z - 1 ∧
    (flat L1 L2 z y x + 1) / L2 % (L1 + 1) = y + (L1 + 1) - z := by
  have := after_axis1 (L1 := L1) (L2 := L2) (z := z) (y := y) (x := x) (q := 1) hx
    (by omega) (by omega) (by omega)
  simpa using this.2

/-! ### Which insertions give a cell a new neighbor

A cell's gate reads only its own valence and its neighbors one step back on each axis. An insertion
on another axis shifts a cell and its neighbor alike, since they share that coordinate. On the same
axis they stay adjacent unless the insertion index is the cell's own coordinate, which puts the new
hyperplane between them. So a seed cell's decisions can change only after an insertion exactly at
its coordinate on some axis. Cells that start doing something new are either such cells or
inserted fill cells. -/

theorem neighbor_kept {k c : Nat} (h : k ≠ c + 1) : sh k (c + 1) = sh k c + 1 := by
  unfold sh
  split <;> split <;> omega

theorem neighbor_split {c : Nat} : sh (c + 1) (c + 1) = sh (c + 1) c + 2 := by
  unfold sh
  split <;> split <;> omega

/-! ### How insertions move the two tested quantities -/

def A (z y : Nat) : Int := (y : Int) - z

def B (L1 L2 z y : Nat) : Int := (L2 : Int) - z * L1 - y

theorem moves (L1 L2 z y k : Nat) :
    -- axis 2: the cell's `z`, `y` stay, `L2` grows
    (A z y = A z y ∧ B L1 (L2 + 1) z y = B L1 L2 z y + 1) ∧
    -- axis 1 at `k`: `L1` grows, `y` shifts if `k ≤ y`
    (A z (sh k y) = A z y + (if k ≤ y then 1 else 0) ∧
      B (L1 + 1) L2 z (sh k y) = B L1 L2 z y - z - (if k ≤ y then 1 else 0)) ∧
    -- axis 0 at `k`: `z` shifts if `k ≤ z`
    (A (sh k z) y = A z y - (if k ≤ z then 1 else 0) ∧
      B L1 L2 (sh k z) y = B L1 L2 z y - (if k ≤ z then (L1 : Int) else 0)) := by
  unfold A B sh
  refine ⟨⟨rfl, by push_cast; omega⟩, ?_, ?_⟩ <;>
    constructor <;> split <;> push_cast <;> (try simp only [Int.add_mul, Int.mul_add, Int.one_mul, Int.mul_one]) <;> omega

end Alexandria.Universal3D
