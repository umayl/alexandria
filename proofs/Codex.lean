import Init

namespace Alexandria.Codex

structure Coord where
  x : Nat
  y : Nat
  z : Nat
  deriving DecidableEq

structure Grid where
  lx : Nat
  ly : Nat
  lz : Nat
  cell : Nat → Nat → Nat → Nat
  passed : Nat
  failed : Nat

def digit (x place : Nat) : Nat := x / 5 ^ place % 5

def gate (g v u : Nat) : Bool :=
  match g with
  | 0 => decide (v = u)
  | 1 => decide (v ≥ u)
  | 2 => decide (v ≠ u)
  | 3 => decide (v % 2 = u % 2)
  | _ => decide (((v = 1 ∨ v = 3) ∧ (u = 1 ∨ u = 3)) ∨ (v = u ∧ (v = 2 ∨ v = 4)))

def synthesize (x back omega : Nat) : Nat :=
  (x + ((x % 3125 + back % 3125 + omega + 1) % 3125) + 1) % 1953125

def back (n : Nat) : Nat := n - 1

def coordinates (s : Grid) (t : Nat) : Coord :=
  ⟨t / (s.ly * s.lz) % s.lx, t / s.lz % s.ly, t % s.lz⟩

def read (s : Grid) (t : Nat) : Nat :=
  let c := coordinates s t
  s.cell c.x c.y c.z

def Grid.insertX (s : Grid) (pos fill trigger : Nat) : Grid :=
  { s with lx := s.lx + 1, failed := trigger
           cell := fun x y z => if x < pos then s.cell x y z
             else if x = pos then fill else s.cell (x - 1) y z }

def Grid.insertY (s : Grid) (pos fill trigger : Nat) : Grid :=
  { s with ly := s.ly + 1, failed := trigger
           cell := fun x y z => if y < pos then s.cell x y z
             else if y = pos then fill else s.cell x (y - 1) z }

def Grid.insertZ (s : Grid) (pos fill trigger : Nat) : Grid :=
  { s with lz := s.lz + 1, failed := trigger
           cell := fun x y z => if z < pos then s.cell x y z
             else if z = pos then fill else s.cell x y (z - 1) }

def failedGlyph (s : Grid) (x backGlyph : Nat) : Nat :=
  match digit x 4 with
  | 0 => backGlyph
  | 1 => s.failed
  | 2 => s.passed
  | 3 => x
  | _ => synthesize x backGlyph (digit x 8)

def step (s : Grid) (t : Nat) : Grid :=
  if t < s.lx * s.ly * s.lz then
    let c := coordinates s t
    let x := s.cell c.x c.y c.z
    let v := digit x 0
    let nx := s.cell (back c.x) c.y c.z
    let ny := s.cell c.x (back c.y) c.z
    let nz := s.cell c.x c.y (back c.z)
    if gate (digit x 1) v (digit nx 0) then
      if gate (digit x 2) v (digit ny 0) then
        if gate (digit x 3) v (digit nz 0) then
          { s with passed := x }
        else
          let inserted := failedGlyph s x nz
          s.insertZ (min (c.z + digit x 7) s.lz) inserted x
      else
        let inserted := failedGlyph s x ny
        s.insertY (min (c.y + digit x 6) s.ly) inserted x
    else
      let inserted := failedGlyph s x nx
      s.insertX (min (c.x + digit x 5) s.lx) inserted x
  else
    s

def run : Nat → Grid
  | 0 =>
      ⟨2, 2, 2,
        fun x y z =>
          if x = 0 ∧ y = 0 ∧ z = 0 then 31321
          else if x = 0 ∧ y = 0 ∧ z = 1 then 802934
          else if x = 0 ∧ y = 1 ∧ z = 0 then 125300
          else 0,
        31321, 31321⟩
  | t + 1 => step (run t) t

def Steady (k : Nat) (s : Grid) : Prop :=
  s.lx = 4 + k ∧ s.ly = 6 + k ∧ s.lz = 3 + k ∧
  s.cell 0 2 (k + 1) = 125300 ∧
  s.cell 0 2 (k + 2) = 808312 ∧
  s.cell 0 1 (k + 1) = 125300 ∧
  s.cell 0 2 0 = 808312 ∧
  s.cell 0 3 0 = 125300

theorem phase0_coordinates (k : Nat) (s : Grid)
    (hx : s.lx = 4 + k) (hy : s.ly = 6 + k) (hz : s.lz = 3 + k) :
    coordinates s (8 + 3 * k) = ⟨0, 2, k + 2⟩ := by
  unfold coordinates
  rw [hx, hy, hz]
  have hfactor : 4 ≤ 6 + k := by omega
  have hprod : 4 * (3 + k) ≤ (6 + k) * (3 + k) :=
    Nat.mul_le_mul_right _ hfactor
  have hdiv : (8 + 3 * k) / ((6 + k) * (3 + k)) = 0 := by
    apply Nat.div_eq_of_lt_le <;> omega
  have hdivz : (8 + 3 * k) / (3 + k) = 2 := by
    apply Nat.div_eq_of_lt_le <;> omega
  have hmodz : (8 + 3 * k) % (3 + k) = k + 2 := by
    rw [Nat.mod_eq_sub_mul_div, hdivz]
    omega
  have hyMod : 2 % (6 + k) = 2 := Nat.mod_eq_of_lt (by omega)
  simp [hdiv, hdivz, hmodz, hyMod]

theorem phase1_coordinates (k : Nat) (s : Grid)
    (hx : s.lx = 5 + k) (hy : s.ly = 6 + k) (hz : s.lz = 3 + k) :
    coordinates s (9 + 3 * k) = ⟨0, 3, 0⟩ := by
  unfold coordinates
  rw [hx, hy, hz]
  have hfactor : 4 ≤ 6 + k := by omega
  have hprod : 4 * (3 + k) ≤ (6 + k) * (3 + k) :=
    Nat.mul_le_mul_right _ hfactor
  have hdiv : (9 + 3 * k) / ((6 + k) * (3 + k)) = 0 := by
    apply Nat.div_eq_of_lt_le <;> omega
  have hdivz : (9 + 3 * k) / (3 + k) = 3 := by
    apply Nat.div_eq_of_lt_le <;> omega
  have hmodz : (9 + 3 * k) % (3 + k) = 0 := by
    rw [Nat.mod_eq_sub_mul_div, hdivz]
    omega
  have hyMod : 3 % (6 + k) = 3 := Nat.mod_eq_of_lt (by omega)
  simp [hdiv, hdivz, hmodz, hyMod]

theorem phase2_coordinates (k : Nat) (s : Grid)
    (hx : s.lx = 5 + k) (hy : s.ly = 6 + k) (hz : s.lz = 4 + k) :
    coordinates s (10 + 3 * k) = ⟨0, 2, k + 2⟩ := by
  unfold coordinates
  rw [hx, hy, hz]
  have hfactor : 4 ≤ 6 + k := by omega
  have hprod : 4 * (4 + k) ≤ (6 + k) * (4 + k) :=
    Nat.mul_le_mul_right _ hfactor
  have hdiv : (10 + 3 * k) / ((6 + k) * (4 + k)) = 0 := by
    apply Nat.div_eq_of_lt_le <;> omega
  have hdivz : (10 + 3 * k) / (4 + k) = 2 := by
    apply Nat.div_eq_of_lt_le <;> omega
  have hmodz : (10 + 3 * k) % (4 + k) = k + 2 := by
    rw [Nat.mod_eq_sub_mul_div, hdivz]
    omega
  have hyMod : 2 % (6 + k) = 2 := Nat.mod_eq_of_lt (by omega)
  simp [hdiv, hdivz, hmodz, hyMod]

theorem phase0_live (k : Nat) (s : Grid)
    (hx : s.lx = 4 + k) (hy : s.ly = 6 + k) (hz : s.lz = 3 + k) :
    8 + 3 * k < s.lx * s.ly * s.lz := by
  have hfactor : 4 ≤ 6 + k := by omega
  have hplane : 4 * (3 + k) ≤ (6 + k) * (3 + k) :=
    Nat.mul_le_mul_right _ hfactor
  have hside : 1 ≤ 4 + k := by omega
  have hvolume := Nat.mul_le_mul hside hplane
  rw [hx, hy, hz]
  calc
    8 + 3 * k < 4 * (3 + k) := by omega
    _ = 1 * (4 * (3 + k)) := by simp
    _ ≤ (4 + k) * ((6 + k) * (3 + k)) := by simpa using hvolume
    _ = (4 + k) * (6 + k) * (3 + k) := by simp [Nat.mul_assoc]

theorem phase1_live (k : Nat) (s : Grid)
    (hx : s.lx = 5 + k) (hy : s.ly = 6 + k) (hz : s.lz = 3 + k) :
    9 + 3 * k < s.lx * s.ly * s.lz := by
  have hfactor : 4 ≤ 6 + k := by omega
  have hplane : 4 * (3 + k) ≤ (6 + k) * (3 + k) :=
    Nat.mul_le_mul_right _ hfactor
  have hside : 1 ≤ 5 + k := by omega
  have hvolume := Nat.mul_le_mul hside hplane
  rw [hx, hy, hz]
  calc
    9 + 3 * k < 4 * (3 + k) := by omega
    _ = 1 * (4 * (3 + k)) := by simp
    _ ≤ (5 + k) * ((6 + k) * (3 + k)) := by simpa using hvolume
    _ = (5 + k) * (6 + k) * (3 + k) := by simp [Nat.mul_assoc]

theorem phase2_live (k : Nat) (s : Grid)
    (hx : s.lx = 5 + k) (hy : s.ly = 6 + k) (hz : s.lz = 4 + k) :
    10 + 3 * k < s.lx * s.ly * s.lz := by
  have hfactor : 4 ≤ 6 + k := by omega
  have hplane : 4 * (4 + k) ≤ (6 + k) * (4 + k) :=
    Nat.mul_le_mul_right _ hfactor
  have hside : 1 ≤ 5 + k := by omega
  have hvolume := Nat.mul_le_mul hside hplane
  rw [hx, hy, hz]
  calc
    10 + 3 * k < 4 * (4 + k) := by omega
    _ = 1 * (4 * (4 + k)) := by simp
    _ ≤ (5 + k) * ((6 + k) * (4 + k)) := by simpa using hvolume
    _ = (5 + k) * (6 + k) * (4 + k) := by simp [Nat.mul_assoc]

theorem first_splice (k : Nat) (s : Grid) (h : Steady k s) :
    step s (8 + 3 * k) = s.insertX 3 808312 808312 := by
  rcases h with ⟨hx, hy, hz, h21, h22, h11, h20, h30⟩
  have hc := phase0_coordinates k s hx hy hz
  have hlive := phase0_live k s hx hy hz
  have hpos : 3 ≤ s.lx := by rw [hx]; omega
  simp [step, hc, hlive, digit, gate, back, failedGlyph, h22,
    Grid.insertX, Nat.min_eq_left hpos]

theorem second_splice (k : Nat) (s : Grid) (h : Steady k s) :
    let s1 := s.insertX 3 808312 808312
    step s1 (9 + 3 * k) = s1.insertZ 1 125300 125300 := by
  rcases h with ⟨hx, hy, hz, h21, h22, h11, h20, h30⟩
  let s1 := s.insertX 3 808312 808312
  change step s1 (9 + 3 * k) = s1.insertZ 1 125300 125300
  have h1x : s1.lx = 5 + k := by simp [s1, Grid.insertX, hx]; omega
  have h1y : s1.ly = 6 + k := by simp [s1, Grid.insertX, hy]
  have h1z : s1.lz = 3 + k := by simp [s1, Grid.insertX, hz]
  have hc := phase1_coordinates k s1 h1x h1y h1z
  have hlive := phase1_live k s1 h1x h1y h1z
  have hpos : 1 ≤ s1.lz := by rw [h1z]; omega
  have h1cell20 : s1.cell 0 2 0 = 808312 := by
    simp [s1, Grid.insertX, h20]
  have h1cell30 : s1.cell 0 3 0 = 125300 := by
    simp [s1, Grid.insertX, h30]
  unfold step
  rw [ite_eq_left hlive]
  simp only [hc]
  simp [digit, gate, back, failedGlyph, Grid.insertZ,
    Nat.min_eq_left hpos, h1cell20, h1cell30]

theorem third_splice (k : Nat) (s : Grid) (h : Steady k s) :
    let s1 := s.insertX 3 808312 808312
    let s2 := s1.insertZ 1 125300 125300
    step s2 (10 + 3 * k) = s2.insertY 5 125300 125300 := by
  rcases h with ⟨hx, hy, hz, h21, h22, h11, h20, h30⟩
  let s1 := s.insertX 3 808312 808312
  let s2 := s1.insertZ 1 125300 125300
  change step s2 (10 + 3 * k) = s2.insertY 5 125300 125300
  have h1x : s1.lx = 5 + k := by simp [s1, Grid.insertX, hx]; omega
  have h1y : s1.ly = 6 + k := by simp [s1, Grid.insertX, hy]
  have h1z : s1.lz = 3 + k := by simp [s1, Grid.insertX, hz]
  have h2x : s2.lx = 5 + k := by simp [s2, Grid.insertZ, h1x]
  have h2y : s2.ly = 6 + k := by simp [s2, Grid.insertZ, h1y]
  have h2z : s2.lz = 4 + k := by simp [s2, Grid.insertZ, h1z]; omega
  have h1cell21 : s1.cell 0 2 (k + 1) = 125300 := by
    simp [s1, Grid.insertX, h21]
  have h1cell11 : s1.cell 0 1 (k + 1) = 125300 := by
    simp [s1, Grid.insertX, h11]
  have h2cell21 : s2.cell 0 2 (k + 2) = 125300 := by
    simp [s2, Grid.insertZ, h1cell21]
  have h2cell11 : s2.cell 0 1 (k + 2) = 125300 := by
    simp [s2, Grid.insertZ, h1cell11]
  have hc := phase2_coordinates k s2 h2x h2y h2z
  have hlive := phase2_live k s2 h2x h2y h2z
  have hpos : 5 ≤ s2.ly := by rw [h2y]; omega
  unfold step
  rw [ite_eq_left hlive]
  simp only [hc]
  simp [digit, gate, back, failedGlyph, Grid.insertY,
    Nat.min_eq_left hpos, h2cell21, h2cell11]

theorem steady_next (k : Nat) (s : Grid) (h : Steady k s) :
    Steady (k + 1) (step (step (step s (8 + 3 * k)) (9 + 3 * k)) (10 + 3 * k)) := by
  rcases h with ⟨hx, hy, hz, h21, h22, h11, h20, h30⟩
  let s1 := s.insertX 3 808312 808312
  let s2 := s1.insertZ 1 125300 125300
  let s3 := s2.insertY 5 125300 125300
  have hfirst : step s (8 + 3 * k) = s1 := by
    simpa [s1] using first_splice k s ⟨hx, hy, hz, h21, h22, h11, h20, h30⟩
  have hsecond : step s1 (9 + 3 * k) = s2 := by
    simpa [s1, s2] using second_splice k s ⟨hx, hy, hz, h21, h22, h11, h20, h30⟩
  have hthird : step s2 (10 + 3 * k) = s3 := by
    simpa [s1, s2, s3] using third_splice k s ⟨hx, hy, hz, h21, h22, h11, h20, h30⟩
  rw [hfirst, hsecond, hthird]
  simp [Steady, s3, s2, s1, Grid.insertY, Grid.insertZ, Grid.insertX,
    h21, h22, h11, h20, h30] <;> omega

theorem initial_steady_state : Steady 0 (run 8) := by
  simp [Steady, run, step, coordinates, digit, gate, back, failedGlyph,
    synthesize, Grid.insertX, Grid.insertY, Grid.insertZ]

theorem run_add_three (t : Nat) :
    run (t + 3) = step (step (step (run t) t) (t + 1)) (t + 2) := by
  simp [run]

theorem steady_run_cycle (k : Nat) : Steady k (run (8 + 3 * k)) := by
  induction k with
  | zero => simpa using initial_steady_state
  | succ k ih =>
      have htime : 8 + 3 * (k + 1) = (8 + 3 * k) + 3 := by omega
      rw [htime, run_add_three]
      have ht1 : (8 + 3 * k) + 1 = 9 + 3 * k := by omega
      have ht2 : (8 + 3 * k) + 2 = 10 + 3 * k := by omega
      rw [ht1, ht2]
      exact steady_next k (run (8 + 3 * k)) ih

theorem cycle_volume_lower_bound (k : Nat) :
    (run (8 + 3 * k)).lx * (run (8 + 3 * k)).ly * (run (8 + 3 * k)).lz ≥
      (3 + k) * (3 + k) * (3 + k) := by
  rcases steady_run_cycle k with ⟨hx, hy, hz, h21, h22, h11, h20, h30⟩
  rw [hx, hy, hz]
  have hxy : (3 + k) * (3 + k) ≤ (4 + k) * (6 + k) :=
    Nat.mul_le_mul (by omega) (by omega)
  calc
    (3 + k) * (3 + k) * (3 + k) ≤ (4 + k) * (6 + k) * (3 + k) :=
      Nat.mul_le_mul_right _ hxy

def size (s : Grid) : Nat := s.lx + s.ly + s.lz

theorem step_size (s : Grid) (t : Nat) : size (step s t) ≤ size s + 1 := by
  unfold step
  split
  · dsimp only
    split
    · split
      · split
        · simp [size]
        · simp [size, Grid.insertZ]; omega
      · simp [size, Grid.insertY]; omega
    · simp [size, Grid.insertX]; omega
  · simp [size]

theorem run_size (t : Nat) : size (run t) ≤ 6 + t := by
  induction t with
  | zero => simp [size, run]
  | succ t ih => exact Nat.le_trans (step_size _ _) (by omega)

-- The same rule started from any grid, with ticks counted from zero.
def runFrom (s : Grid) : Nat → Grid
  | 0 => s
  | t + 1 => step (runFrom s t) t

theorem runFrom_size (s : Grid) (t : Nat) : size (runFrom s t) ≤ size s + t := by
  induction t with
  | zero => exact Nat.le_refl _
  | succ t ih => exact Nat.le_trans (step_size _ _) (by omega)

private theorem sq_nonneg' (x : Int) : 0 ≤ x * x := by
  rcases Int.le_total 0 x with h | h
  · exact Int.mul_nonneg h h
  · have := Int.mul_nonneg (Int.neg_nonneg_of_nonpos h) (Int.neg_nonneg_of_nonpos h)
    simpa [Int.neg_mul_neg] using this

theorem amgm3 (a b c : Nat) : 27 * (a * b * c) ≤ (a + b + c) ^ 3 := by
  have ha := Int.natCast_nonneg a
  have hb := Int.natCast_nonneg b
  have hc := Int.natCast_nonneg c
  have s1 := Int.mul_nonneg hb (sq_nonneg' ((a : Int) - c))
  have s2 := Int.mul_nonneg ha (sq_nonneg' ((b : Int) - c))
  have s3 := Int.mul_nonneg hc (sq_nonneg' ((a : Int) - b))
  have hs : (0 : Int) ≤ a + b + c := by omega
  have q := Int.mul_nonneg hs (Int.add_nonneg (Int.add_nonneg
    (sq_nonneg' ((a : Int) - b)) (sq_nonneg' ((b : Int) - c))) (sq_nonneg' ((c : Int) - a)))
  have h : (27 : Int) * (a * b * c) ≤ (a + b + c) ^ 3 := by grind
  exact_mod_cast h

-- Each read inserts at most one plane, so side lengths grow by at most t in total.
theorem volume_upper_bound_from (s : Grid) (t : Nat) :
    27 * ((runFrom s t).lx * (runFrom s t).ly * (runFrom s t).lz) ≤ (size s + t) ^ 3 :=
  Nat.le_trans (amgm3 _ _ _) (Nat.pow_le_pow_left (runFrom_size s t) 3)

theorem volume_upper_bound (t : Nat) :
    27 * ((run t).lx * (run t).ly * (run t).lz) ≤ (6 + t) ^ 3 :=
  Nat.le_trans (amgm3 _ _ _) (Nat.pow_le_pow_left (run_size t) 3)

-- With t = 8 + 3k, 27V lies between (t + 1)^3 and (t + 6)^3: the cycle attains the 1/27 constant.
theorem cycle_volume_tight (k : Nat) :
    (9 + 3 * k) ^ 3 ≤ 27 * ((run (8 + 3 * k)).lx * (run (8 + 3 * k)).ly * (run (8 + 3 * k)).lz) ∧
    27 * ((run (8 + 3 * k)).lx * (run (8 + 3 * k)).ly * (run (8 + 3 * k)).lz) ≤ (14 + 3 * k) ^ 3 := by
  have up := volume_upper_bound (8 + 3 * k)
  rw [show 6 + (8 + 3 * k) = 14 + 3 * k by omega] at up
  refine ⟨?_, up⟩
  have low := cycle_volume_lower_bound k
  have e : (9 + 3 * k) ^ 3 = 27 * ((3 + k) * (3 + k) * (3 + k)) := by
    rw [show 9 + 3 * k = 3 * (3 + k) by omega, Nat.mul_pow]
    simp [Nat.pow_succ, Nat.mul_assoc]
  rw [e]
  exact Nat.mul_le_mul_left 27 low

end Alexandria.Codex
