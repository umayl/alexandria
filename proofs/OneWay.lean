import Init

namespace Alexandria.OneWay

/-!
Preimages of an unlogged Folio.

A dense model of `Book<2>`: glyph digits `(v, g0, g1, a, o0, o1, ω)` in base 5, gates compare the
valence with the neighbor one step back on each axis (or the glyph itself at coordinate zero), the
first failing axis inserts a uniform row or column at `min (coordinate + offset) side`, filled by
action `a`. The grid is a function `Nat → Nat → Nat` read on `h × w`; the reader is the tick.

Proved here:
* `reader_le_volume`: a run that reaches tick `T` ends with at least `T` cells, so a tick bound
  given in binary is never larger than the grid it must produce;
* `seed_embeds`: the seed survives as an order-preserving subgrid of every later grid, so a seed
  certificate is never larger than the target grid;
* `delRow_insRow`, `insRow_uniform` (and column versions): the newest line is uniform and deleting
  it restores the previous grid, which is what one backward peeling step relies on;
* `twin_at_two`, `twin_at_halt`, `family_eleven`: concrete grids with several distinct preimages,
  checked by `decide`.

Not proved: any statement about polynomial time, NP-hardness, or the exact preimage counts
reported by `examples/one_way.rs`. The model mirrors the Rust engine; it is not linked to it.
-/

def digit (x k : Nat) : Nat := x / 5 ^ k % 5

def evalGate (g x y : Nat) : Bool :=
  match g with
  | 0 => x == y
  | 1 => decide (y ≤ x)
  | 2 => x != y
  | 3 => x % 2 == y % 2
  | _ => (x == 1 && (y == 1 || y == 3)) || (x == 2 && y == 2) ||
         (x == 3 && (y == 1 || y == 3)) || (x == 4 && y == 4)

def synth (x b ω : Nat) : Nat := (x + (x % 3125 + b % 3125 + ω + 1) % 3125 + 1) % 78125

def fill (x back lp lf : Nat) : Nat :=
  match digit x 3 with
  | 0 => back
  | 1 => lf
  | 2 => lp
  | 3 => x
  | _ => synth x back (digit x 6)

/-- Index shift of an insertion at `i`: old line `r` becomes new line `sh i r`. -/
def sh (i r : Nat) : Nat := if r < i then r else r + 1

def insRow (g : Nat → Nat → Nat) (i f : Nat) : Nat → Nat → Nat :=
  fun r c => if r < i then g r c else if r = i then f else g (r - 1) c

def insCol (g : Nat → Nat → Nat) (i f : Nat) : Nat → Nat → Nat :=
  fun r c => if c < i then g r c else if c = i then f else g r (c - 1)

def delRow (g : Nat → Nat → Nat) (i : Nat) : Nat → Nat → Nat := fun r c => g (sh i r) c

def delCol (g : Nat → Nat → Nat) (i : Nat) : Nat → Nat → Nat := fun r c => g r (sh i c)

structure St where
  h : Nat
  w : Nat
  g : Nat → Nat → Nat
  rd : Nat
  lp : Nat
  lf : Nat

/-- One read at flat address `rd`, assumed inside the grid. -/
def act (s : St) : St :=
  let r := s.rd / s.w
  let c := s.rd % s.w
  let x := s.g r c
  let n0 := s.g (r - 1) c
  let n1 := s.g r (c - 1)
  if !evalGate (digit x 1) (digit x 0) (digit n0 0) then
    { s with h := s.h + 1, g := insRow s.g (min (r + digit x 4) s.h) (fill x n0 s.lp s.lf),
             rd := s.rd + 1, lf := x }
  else if !evalGate (digit x 2) (digit x 0) (digit n1 0) then
    { s with w := s.w + 1, g := insCol s.g (min (c + digit x 5) s.w) (fill x n1 s.lp s.lf),
             rd := s.rd + 1, lf := x }
  else
    { s with rd := s.rd + 1, lp := x }

def step (s : St) : St := if s.rd < s.h * s.w then act s else s

def run : Nat → St → St
  | 0, s => s
  | n + 1, s => run n (step s)

def init (h w : Nat) (g : Nat → Nat → Nat) : St := ⟨h, w, g, 0, g 0 0, g 0 0⟩

def ofList (w : Nat) (l : List Nat) : Nat → Nat → Nat := fun r c => l.getD (r * w + c) 0

def seed (h w : Nat) (l : List Nat) : St := init h w (ofList w l)

def view (s : St) : List (List Nat) :=
  (List.range s.h).map fun r => (List.range s.w).map fun c => s.g r c

/-! ### Peeling one splice -/

theorem insRow_uniform (g : Nat → Nat → Nat) (i f c : Nat) : insRow g i f i c = f := by
  simp [insRow]

theorem insCol_uniform (g : Nat → Nat → Nat) (i f r : Nat) : insCol g i f r i = f := by
  simp [insCol]

theorem insRow_sh (g : Nat → Nat → Nat) (i f r c : Nat) : insRow g i f (sh i r) c = g r c := by
  unfold insRow sh
  by_cases h : r < i
  · simp [h]
  · have h1 : ¬ r + 1 < i := by omega
    have h2 : ¬ r + 1 = i := by omega
    simp [h, h1, h2]

theorem insCol_sh (g : Nat → Nat → Nat) (i f r c : Nat) : insCol g i f r (sh i c) = g r c := by
  unfold insCol sh
  by_cases h : c < i
  · simp [h]
  · have h1 : ¬ c + 1 < i := by omega
    have h2 : ¬ c + 1 = i := by omega
    simp [h, h1, h2]

/-- Deleting the newest row undoes its insertion exactly. -/
theorem delRow_insRow (g : Nat → Nat → Nat) (i f : Nat) : delRow (insRow g i f) i = g := by
  funext r c
  exact insRow_sh g i f r c

theorem delCol_insCol (g : Nat → Nat → Nat) (i f : Nat) : delCol (insCol g i f) i = g := by
  funext r c
  exact insCol_sh g i f r c

theorem sh_lt {i r h : Nat} (hr : r < h) : sh i r < h + 1 := by
  unfold sh; split <;> omega

theorem sh_mono {i a b : Nat} (hab : a < b) : sh i a < sh i b := by
  unfold sh; split <;> split <;> omega

/-! ### Every step either passes, inserts a row, or inserts a column -/

theorem act_cases (s : St) :
    (act s).rd = s.rd + 1 ∧
    (((act s).h = s.h ∧ (act s).w = s.w ∧ (act s).g = s.g) ∨
     (∃ i f, (act s).h = s.h + 1 ∧ (act s).w = s.w ∧ (act s).g = insRow s.g i f) ∨
     (∃ i f, (act s).h = s.h ∧ (act s).w = s.w + 1 ∧ (act s).g = insCol s.g i f)) := by
  simp only [act]
  split
  · exact ⟨rfl, Or.inr (Or.inl ⟨_, _, rfl, rfl, rfl⟩)⟩
  · split
    · exact ⟨rfl, Or.inr (Or.inr ⟨_, _, rfl, rfl, rfl⟩)⟩
    · exact ⟨rfl, Or.inl ⟨rfl, rfl, rfl⟩⟩

theorem step_cases (s : St) :
    (step s).rd ≤ s.rd + 1 ∧ (s.rd < s.h * s.w → (step s).rd = s.rd + 1) ∧
    (((step s).h = s.h ∧ (step s).w = s.w ∧ (step s).g = s.g) ∨
     (∃ i f, (step s).h = s.h + 1 ∧ (step s).w = s.w ∧ (step s).g = insRow s.g i f) ∨
     (∃ i f, (step s).h = s.h ∧ (step s).w = s.w + 1 ∧ (step s).g = insCol s.g i f)) := by
  unfold step
  by_cases hin : s.rd < s.h * s.w
  · rw [ite_eq_left hin]
    obtain ⟨hrd, hshape⟩ := act_cases s
    exact ⟨by omega, fun _ => hrd, hshape⟩
  · rw [ite_eq_right hin]
    exact ⟨Nat.le_succ _, fun h => absurd h hin, Or.inl ⟨rfl, rfl, rfl⟩⟩

/-! ### The tick never exceeds the volume -/

theorem step_inv (s : St) (hs : s.rd ≤ s.h * s.w) : (step s).rd ≤ (step s).h * (step s).w := by
  obtain ⟨_, hact, hshape⟩ := step_cases s
  by_cases hin : s.rd < s.h * s.w
  · rw [hact hin]
    rcases hshape with ⟨hh, hw, _⟩ | ⟨_, _, hh, hw, _⟩ | ⟨_, _, hh, hw, _⟩ <;> rw [hh, hw]
    · omega
    · have : s.h * s.w ≤ (s.h + 1) * s.w := Nat.mul_le_mul_right _ (Nat.le_succ _)
      omega
    · have : s.h * s.w ≤ s.h * (s.w + 1) := Nat.mul_le_mul_left _ (Nat.le_succ _)
      omega
  · have hst : step s = s := by unfold step; simp [hin]
    rw [hst]; exact hs

theorem run_inv (n : Nat) (s : St) (hs : s.rd ≤ s.h * s.w) :
    (run n s).rd ≤ (run n s).h * (run n s).w := by
  induction n generalizing s with
  | zero => exact hs
  | succ n ih => exact ih _ (step_inv s hs)

/-- If a run from a seed reaches tick `T`, the grid it produced has at least `T` cells. -/
theorem reader_le_volume (T h w : Nat) (g : Nat → Nat → Nat) (hT : (run T (init h w g)).rd = T) :
    T ≤ (run T (init h w g)).h * (run T (init h w g)).w := by
  have := run_inv T (init h w g) (Nat.zero_le _)
  omega

/-! ### The seed is an order-preserving subgrid of every later grid -/

/-- `t` contains `s₀` on rows `er` and columns `ec`, both strictly increasing. -/
def Embeds (s₀ t : St) : Prop :=
  ∃ er ec : Nat → Nat,
    (∀ a b, a < b → er a < er b) ∧ (∀ a b, a < b → ec a < ec b) ∧
    (∀ r, r < s₀.h → er r < t.h) ∧ (∀ c, c < s₀.w → ec c < t.w) ∧
    ∀ r c, r < s₀.h → c < s₀.w → t.g (er r) (ec c) = s₀.g r c

theorem embeds_step {s₀ t : St} (e : Embeds s₀ t) : Embeds s₀ (step t) := by
  obtain ⟨er, ec, mr, mc, br, bc, hv⟩ := e
  obtain ⟨_, _, hshape⟩ := step_cases t
  rcases hshape with ⟨hh, hw, hg⟩ | ⟨i, f, hh, hw, hg⟩ | ⟨i, f, hh, hw, hg⟩
  · refine ⟨er, ec, mr, mc, ?_, ?_, ?_⟩
    · intro r hr; rw [hh]; exact br r hr
    · intro c hc; rw [hw]; exact bc c hc
    · intro r c hr hc; rw [hg]; exact hv r c hr hc
  · refine ⟨fun r => sh i (er r), ec, fun a b hab => sh_mono (mr a b hab), mc, ?_, ?_, ?_⟩
    · intro r hr; rw [hh]; exact sh_lt (br r hr)
    · intro c hc; rw [hw]; exact bc c hc
    · intro r c hr hc; rw [hg, insRow_sh]; exact hv r c hr hc
  · refine ⟨er, fun c => sh i (ec c), mr, fun a b hab => sh_mono (mc a b hab), ?_, ?_, ?_⟩
    · intro r hr; rw [hh]; exact br r hr
    · intro c hc; rw [hw]; exact sh_lt (bc c hc)
    · intro r c hr hc; rw [hg, insCol_sh]; exact hv r c hr hc

theorem seed_embeds (n : Nat) (s₀ : St) : Embeds s₀ (run n s₀) := by
  suffices ∀ t, Embeds s₀ t → Embeds s₀ (run n t) from
    this s₀ ⟨id, id, fun _ _ h => h, fun _ _ h => h, fun _ h => h, fun _ h => h, fun _ _ _ _ => rfl⟩
  induction n with
  | zero => exact fun _ e => e
  | succ n ih => exact fun t e => ih _ (embeds_step e)

/-- Shape of the seed is bounded by the shape of any grid it grows into. -/
theorem seed_shape_le (n : Nat) (s₀ : St) : s₀.h ≤ (run n s₀).h ∧ s₀.w ≤ (run n s₀).w := by
  obtain ⟨er, ec, mr, mc, br, bc, _⟩ := seed_embeds n s₀
  have grow : ∀ (e : Nat → Nat), (∀ a b, a < b → e a < e b) → ∀ k, k ≤ e k := by
    intro e m k
    induction k with
    | zero => exact Nat.zero_le _
    | succ k ih => have := m k (k + 1) (Nat.lt_succ_self k); omega
  constructor
  · cases hh : s₀.h with
    | zero => exact Nat.zero_le _
    | succ k => have := br k (by omega); have := grow er mr k; omega
  · cases hw : s₀.w with
    | zero => exact Nat.zero_le _
    | succ k => have := bc k (by omega); have := grow ec mc k; omega

/-! ### Concrete ambiguity -/

/-- Reached tick `T` with visible grid `v`. -/
def Produces (s : St) (T : Nat) (v : List (List Nat)) : Prop :=
  (run T s).rd = T ∧ view (run T s) = v

instance (s : St) (T : Nat) (v : List (List Nat)) : Decidable (Produces s T v) :=
  inferInstanceAs (Decidable (_ ∧ _))

/-- A `1 × 2` and a `2 × 1` seed give the same `2 × 2` grid after exactly two ticks. -/
theorem twin_at_two :
    Produces (seed 1 2 [1, 3810]) 2 [[1, 3810], [3810, 3810]] ∧
    Produces (seed 2 1 [1, 3810]) 2 [[1, 3810], [3810, 3810]] := by
  decide

/-- Both seeds halt at tick 4 (reader = volume) on the same grid, so the halting variant is ambiguous too. -/
theorem twin_at_halt :
    Produces (seed 1 2 [1, 185]) 4 [[1, 1], [1, 185]] ∧
    Produces (seed 2 1 [1, 185]) 4 [[1, 1], [1, 185]] ∧
    (run 4 (seed 1 2 [1, 185])).h * (run 4 (seed 1 2 [1, 185])).w = 4 ∧
    (run 4 (seed 2 1 [1, 185])).h * (run 4 (seed 2 1 [1, 185])).w = 4 := by
  decide

def A : List Nat := [9887, 9887]
def B : List Nat := [10913, 10913]
def base : List Nat := [22007, 9887, 54219, 31116, 35572, 50486, 65473, 41229]

/-- Eleven distinct seeds `(height, width, cells)`: a stack of uniform rows over the same base. -/
def familySeeds : List (Nat × Nat × List Nat) :=
  [(9, 2, A ++ B ++ A ++ B ++ A ++ base), (8, 2, A ++ A ++ B ++ A ++ base),
   (8, 2, A ++ B ++ A ++ A ++ base), (7, 2, A ++ A ++ A ++ base),
   (8, 2, A ++ B ++ A ++ B ++ base), (7, 2, A ++ A ++ B ++ base),
   (7, 2, A ++ B ++ A ++ base), (6, 2, A ++ A ++ base), (6, 2, A ++ B ++ base),
   (5, 2, A ++ base), (4, 2, base)]

def familyGrid : List (List Nat) :=
  [B, A, B, A, B, A, B, A, [22007, 9887], [54219, 31116], [35572, 50486], [65473, 41229]]

/-- Eleven distinct seeds reach tick 16 with the same `12 × 2` grid (`examples/one_way.rs` finds
exactly eleven, and `3 · 4^(k-1) - 1` at tick `8k`; only the lower bound at `k = 2` is checked here). -/
theorem family_eleven :
    familySeeds.Nodup ∧ ∀ p ∈ familySeeds, Produces (seed p.1 p.2.1 p.2.2) 16 familyGrid := by
  decide

end Alexandria.OneWay
