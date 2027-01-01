import Init

namespace Alexandria.Folio

-- The three glyphs are closed under both register-copy actions. All cells
-- outside the finite rectangle are irrelevant to the reader.
inductive Tile where
  | blank  -- 34:   valence 4, both gates >=
  | row    -- 895:  valence 0, gate 4 fails vertically, copy last pass
  | col    -- 6436: valence 1, both gates !=, copy last failure
  deriving DecidableEq

open Tile

structure Grid where
  height : Nat
  width : Nat
  cell : Nat → Nat → Tile
  passed : Tile
  failed : Tile

def seed : Grid :=
  ⟨2, 2, fun i j => if i = 0 ∧ j = 1 then row else
    if i = 1 ∧ j = 0 then col else blank, blank, blank⟩

def Grid.insertRow (s : Grid) (atRow : Nat) (fill trigger : Tile) : Grid :=
  { s with height := s.height + 1, failed := trigger
           cell := fun i j => if i < atRow then s.cell i j else
             if i = atRow then fill else s.cell (i - 1) j }

def Grid.insertCol (s : Grid) (atCol : Nat) : Grid :=
  { s with width := s.width + 1, failed := col
           cell := fun i j => if j < atCol then s.cell i j else
             if j = atCol then s.failed else s.cell i (j - 1) }

def read (s : Grid) (t : Nat) := s.cell (t / s.width) (t % s.width)

-- Row-major flat address t is reinterpreted in the current width each tick.
def step (s : Grid) (t : Nat) : Grid :=
  if t < s.height * s.width then
    let i := t / s.width
    let j := t % s.width
    match read s t with
    | blank => { s with passed := blank }
    | row => s.insertRow (i + 1) s.passed row
    | col =>
      if s.cell (i - 1) j = col then s.insertRow i s.failed col
      else if s.cell i (j - 1) = col then s.insertCol (min (j + 2) s.width)
      else { s with passed := col }
  else s

def run : Nat → Grid
  | 0 => seed
  | t + 1 => step (run t) t

-- Only the last two rows and the registers are needed at a square.
structure Ready (s : Grid) (n : Nat) : Prop where
  size : 2 ≤ n
  height : s.height = n + 1
  width : s.width = n
  pass : s.passed = blank
  fail : s.failed = row
  clear : ∀ j, s.cell (n - 1) j = blank
  marker : s.cell n 0 = col

variable {s : Grid} {n : Nat}

theorem first : Ready (run (2 * 2)) 2 := by
  constructor <;> first | decide | rfl | intro j; rfl

theorem square (h : Ready s n) :
    read s (n * n) = col ∧ step s (n * n) = s.insertCol 2 := by
  have hn := h.size
  have live : n * n < s.height * s.width := by
    rw [h.height, h.width, Nat.succ_mul]; omega
  have div : n * n / s.width = n := by
    rw [h.width, Nat.mul_div_cancel _ (by omega)]
  have rem : n * n % s.width = 0 := by rw [h.width, Nat.mul_mod_right]
  have hit : read s (n * n) = col := by rw [read, div, rem, h.marker]
  refine ⟨hit, ?_⟩
  simp only [step, ite_eq_left live, hit, div, rem, h.clear, h.marker]
  simp [h.width, Nat.min_eq_left hn]

def grow (s : Grid) (n : Nat) := (s.insertCol 2).insertRow n blank row

theorem following (h : Ready s n) :
    read (s.insertCol 2) (n * n + 1) = row ∧
    step (s.insertCol 2) (n * n + 1) = grow s n := by
  have hn := h.size
  have live : n * n + 1 < (s.insertCol 2).height * (s.insertCol 2).width := by
    simp only [Grid.insertCol, h.height, h.width, Nat.succ_mul, Nat.mul_succ]; omega
  have div : (n * n + 1) / (s.insertCol 2).width = n - 1 := by
    simp only [Grid.insertCol, h.width]
    apply Nat.div_eq_of_lt_le
    · rw [Nat.sub_mul, Nat.one_mul, Nat.mul_succ]; omega
    · rw [Nat.sub_add_cancel (by omega), Nat.mul_succ]; omega
  have rem : (n * n + 1) % (s.insertCol 2).width = 2 := by
    have pos := Nat.mul_pos (show 0 < n by omega) (show 0 < n by omega)
    rw [Nat.mod_eq_sub_mul_div, div, Nat.mul_sub, Nat.mul_one]
    simp only [Grid.insertCol, h.width, Nat.succ_mul]; omega
  have hit : read (s.insertCol 2) (n * n + 1) = row := by
    rw [read, div, rem]
    simp [Grid.insertCol, h.fail]
  refine ⟨hit, ?_⟩
  simp only [step, ite_eq_left live, hit, div, Nat.sub_add_cancel (show 1 ≤ n by omega)]
  simp only [grow, Grid.insertCol, h.pass]

theorem grown (h : Ready s n) : Ready (grow s n) (n + 1) := by
  have hn := h.size
  constructor
  · omega
  · simp [grow, Grid.insertRow, Grid.insertCol, h.height]
  · simp [grow, Grid.insertRow, Grid.insertCol, h.width]
  · exact h.pass
  · rfl
  · intro j; simp [grow, Grid.insertRow]
  · simp [grow, Grid.insertRow, Grid.insertCol, h.marker, show ¬ n + 1 < n by omega]

theorem gap (h : Ready s n) {t : Nat} (lo : n * n + 2 ≤ t) (hi : t < (n + 1) * (n + 1)) :
    read (grow s n) t = blank ∧ step (grow s n) t = grow s n := by
  have hn := h.size
  have g := grown h
  have live : t < (grow s n).height * (grow s n).width := by
    rw [g.height, g.width, Nat.succ_mul]; omega
  have low : n - 1 ≤ t / (n + 1) := by
    apply (Nat.le_div_iff_mul_le (by omega)).mpr
    rw [Nat.sub_mul, Nat.one_mul, Nat.mul_succ]; omega
  have high := (Nat.div_lt_iff_lt_mul (by omega)).mpr hi
  have hit : read (grow s n) t = blank := by
    rw [read, g.width]
    by_cases last : t / (n + 1) = n
    · rw [last]; simpa using g.clear (t % (n + 1))
    have prev : t / (n + 1) = n - 1 := by omega
    have rest : 2 < t % (n + 1) := by
      have pos := Nat.mul_pos (show 0 < n by omega) (show 0 < n by omega)
      rw [Nat.mod_eq_sub_mul_div, prev, Nat.mul_sub, Nat.mul_one, Nat.succ_mul]; omega
    rw [prev]
    simp [grow, Grid.insertRow, Grid.insertCol, show n - 1 < n by omega,
      show ¬ t % (n + 1) < 2 by omega, show t % (n + 1) ≠ 2 by omega, h.clear]
  refine ⟨hit, ?_⟩
  simp only [step, ite_eq_left live, hit]
  rw [← g.pass]

theorem between (h : Ready (run (n * n)) n) {t : Nat}
    (lo : n * n + 2 ≤ t) (hi : t ≤ (n + 1) * (n + 1)) :
    run t = grow (run (n * n)) n := by
  induction lo with
  | refl => rw [run, run, (square h).2, (following h).2]
  | step _ ih =>
    rw [run, ih (by omega), (gap h (by omega) (by omega)).2]

private theorem next_square (k : Nat) :
    (k + 1) * (k + 1) = k * k + k + (k + 1) := by
  rw [Nat.succ_mul, Nat.mul_succ]

theorem ready (hn : 2 ≤ n) : Ready (run (n * n)) n := by
  induction hn with
  | refl => exact first
  | @step m hm ih =>
    have room : m * m + 2 ≤ (m + 1) * (m + 1) := by
      rw [next_square m]
      exact Nat.le_trans (Nat.add_le_add_left hm _) (Nat.le_add_right _ _)
    rw [between ih room (Nat.le_refl _)]
    exact grown ih

def glyph : Tile → Nat
  | blank => 34
  | row => 895
  | col => 6436

def bit (t : Nat) : Nat := glyph (read (run t) t) % 5 % 2

private theorem bracket {t : Nat} (h : 4 ≤ t) :
    ∃ k, 2 ≤ k ∧ k * k ≤ t ∧ t < (k + 1) * (k + 1) := by
  induction h with
  | refl => exact ⟨2, by decide, by decide, by decide⟩
  | @step u _ ih =>
    obtain ⟨k, hk, lo, hi⟩ := ih
    by_cases eq : u + 1 = (k + 1) * (k + 1)
    · refine ⟨k + 1, by omega, by omega, ?_⟩
      exact Nat.lt_of_le_of_lt (Nat.le_of_eq eq) (Nat.mul_self_lt_mul_self (Nat.lt_succ_self _))
    · exact ⟨k, hk, by omega, by omega⟩

theorem never_halts (t : Nat) : t < (run t).height * (run t).width := by
  by_cases early : t < 4
  · have : t = 0 ∨ t = 1 ∨ t = 2 ∨ t = 3 := by omega
    rcases this with rfl | rfl | rfl | rfl <;> decide
  obtain ⟨k, hk, lo, hi⟩ := bracket (Nat.le_of_not_lt early)
  have h := ready hk
  by_cases firstTick : t = k * k
  · rw [firstTick, h.height, h.width, Nat.succ_mul]; omega
  by_cases secondTick : t = k * k + 1
  · rw [secondTick, run, (square h).2]
    simp only [Grid.insertCol, h.height, h.width]; omega
  have g := grown h
  rw [between h (by omega) (Nat.le_of_lt hi), g.height, g.width,
      Nat.succ_mul (k + 1) (k + 1)]
  omega

theorem square_bit (hn : 2 ≤ n) : bit (n * n) = 1 := by
  rw [bit, (square (ready hn)).1]; decide

theorem gap_bit (hn : 2 ≤ n) {t : Nat} (lo : n * n < t) (hi : t < (n + 1) * (n + 1)) :
    bit t = 0 := by
  have h := ready hn
  unfold bit
  by_cases next : t = n * n + 1
  · rw [next, run, (square h).2, (following h).1]; decide
  · have low : n * n + 2 ≤ t := by omega
    rw [between h low (Nat.le_of_lt hi), (gap h low hi).1]; decide

theorem square_stream (t : Nat) : bit t = 1 ↔ ∃ k, 2 ≤ k ∧ t = k * k := by
  constructor
  · intro hit
    by_cases early : t < 4
    · have : t = 0 ∨ t = 1 ∨ t = 2 ∨ t = 3 := by omega
      rcases this with rfl | rfl | rfl | rfl <;> exact absurd hit (by decide)
    obtain ⟨k, hk, lo, hi⟩ := bracket (Nat.le_of_not_lt early)
    rcases Nat.eq_or_lt_of_le lo with eq | lt
    · exact ⟨k, hk, eq.symm⟩
    · rw [gap_bit hk lt hi] at hit; contradiction
  · rintro ⟨k, hk, rfl⟩
    exact square_bit hk

theorem not_eventually_periodic :
    ¬ ∃ start period : Nat, 0 < period ∧ ∀ t ≥ start, bit t = bit (t + period) := by
  rintro ⟨start, p, hp, same⟩
  let k := start + p + 2
  have hk : 2 ≤ k := by omega
  have large : start ≤ k * k := by
    have := Nat.le_mul_of_pos_left k (show 0 < k by omega)
    omega
  have short : k * k + p < (k + 1) * (k + 1) := by
    rw [next_square k]; omega
  have eq := same _ large
  rw [square_bit hk, gap_bit hk (by omega) short] at eq
  contradiction

end Alexandria.Folio
