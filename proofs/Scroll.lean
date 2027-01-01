import Init

namespace Alexandria

-- A pass adds no log entry. A splice records only its position, newest first.
inductive Splices {α : Type} (seed : List α) : List α → List Nat → Prop where
  | initial : Splices seed seed []
  | insert {xs log} (prev : Splices seed xs log) (i : Nat) (x : α) (h : i ≤ xs.length) :
      Splices seed (xs.insertIdx i x) (i :: log)

theorem rewind {α : Type} {seed xs : List α} {log : List Nat} (h : Splices seed xs log) :
    log.foldl List.eraseIdx xs = seed ∧ xs.length = seed.length + log.length := by
  induction h with
  | initial => simp
  | insert _ i x hi ih =>
    simp only [List.foldl_cons, List.eraseIdx_insertIdx_self,
      List.length_insertIdx_of_le_length hi, List.length_cons, ← Nat.add_assoc]
    exact ⟨ih.1, congrArg Nat.succ ih.2⟩

-- Any deterministic local rule over a finite alphabet: pass, or (offset, glyph).
abbrev Rule (q : Nat) := Fin q → Fin q → Fin q → Fin q → Option (Nat × Fin q)

structure Frontier (q : Nat) where
  back : Fin q
  passed : Fin q
  failed : Fin q
  unread : List (Fin q)

variable {q : Nat} (rule : Rule q)

def step (s : Frontier q) : Frontier q :=
  match s.unread with
  | [] => s
  | x :: xs =>
    match rule x s.back s.passed s.failed with
    | none => ⟨x, x, s.failed, xs⟩
    | some (offset, y) =>
      let row := (x :: xs).insertIdx (min offset (x :: xs).length) y
      ⟨row.headD x, s.passed, x, row.tail⟩

private theorem insert_after {α : Type} (past row : List α) (i : Nat) (y : α) :
    (past ++ row).insertIdx (past.length + i) y = past ++ row.insertIdx i y := by
  induction past with
  | nil => simp
  | cons _ _ ih => simp [Nat.succ_add, List.insertIdx_succ_cons, ih]

-- The next back glyph is the symbol committed to the immutable prefix.
theorem step_writes_once (past : List (Fin q)) (s : Frontier q) (live : s.unread ≠ []) :
    let next := step rule s
    let before := past ++ s.unread
    let after := past ++ next.back :: next.unread
    after = before ∨ ∃ i y, past.length ≤ i ∧ i ≤ before.length ∧ after = before.insertIdx i y := by
  cases s with
  | mk b p f unread =>
    cases unread with
    | nil => exact False.elim (live rfl)
    | cons x xs =>
      simp only [step]
      split
      · exact Or.inl rfl
      · rename_i offset y _
        let i := min offset (x :: xs).length
        refine Or.inr ⟨past.length + i, y, by omega, ?_, ?_⟩
        · rw [List.length_append]
          exact Nat.add_le_add_left (Nat.min_le_right _ _) _
        · rw [insert_after]
          have h := List.length_insertIdx_of_le_length (as := x :: xs)
            (Nat.min_le_right offset (x :: xs).length) y
          unfold i
          cases eq : (x :: xs).insertIdx (min offset (x :: xs).length) y with
          | nil => rw [eq] at h; simp at h
          | cons _ _ => rfl

theorem unread_le (s : Frontier q) : (step rule s).unread.length ≤ s.unread.length := by
  unfold step
  split
  · exact Nat.le_refl _
  · split
    · simp_all
    · simp_all [List.length_insertIdx, Nat.min_le_right]

def run (s : Frontier q) : Nat → Frontier q
  | 0 => s
  | t + 1 => step rule (run s t)

variable (s : Frontier q)

theorem unread_mono {i j : Nat} (h : i ≤ j) :
    (run rule s j).unread.length ≤ (run rule s i).unread.length := by
  induction h with
  | refl => exact Nat.le_refl _
  | step _ ih => exact Nat.le_trans (unread_le rule _) ih

-- Enumerate all words of length at most n; the proof never runs this enumeration.
private def words (q : Nat) : Nat → List (List (Fin q))
  | 0 => [[]]
  | n + 1 => [] :: (List.finRange q).flatMap fun x => (words q n).map (x :: ·)

private theorem mem_words (xs : List (Fin q)) {n : Nat} (h : xs.length ≤ n) :
    xs ∈ words q n := by
  induction n generalizing xs with
  | zero => simp_all [words]
  | succ n ih =>
    cases xs with
    | nil => exact List.mem_cons_self
    | cons x xs =>
      exact List.mem_cons_of_mem _ (List.mem_flatMap_of_mem (List.mem_finRange x)
        (List.mem_map_of_mem (ih xs (Nat.le_of_succ_le_succ h))))

private def key (f : Frontier q) := f.back :: f.passed :: f.failed :: f.unread

private theorem key_injective {a b : Frontier q} (h : key a = key b) : a = b := by
  cases a; cases b
  simp_all [key]

-- Empty frontiers stutter, so this covers both halting and nonhalting runs.
theorem repeats : ∃ i j : Nat, i < j ∧ run rule s i = run rule s j := by
  let pool := words q (s.unread.length + 3)
  let trace := (List.range (pool.length + 1)).map fun t => key (run rule s t)
  apply Classical.byContradiction
  intro h
  have unique : trace.Nodup := by
    rw [List.nodup_iff_pairwise_ne, List.pairwise_iff_getElem]
    intro i j hi hj hij
    simp only [trace, List.getElem_map, List.getElem_range]
    intro eq
    apply h
    exact ⟨i, j, hij, key_injective eq⟩
  have sub : trace ⊆ pool := by
    intro w hw
    obtain ⟨t, _, rfl⟩ := List.mem_map.mp hw
    have bound := unread_mono rule s (Nat.zero_le t)
    apply mem_words
    simpa [run, key] using bound
  have impossible := unique.length_le_of_subset sub
  simp [trace] at impossible
  omega

theorem periodic {i j : Nat} (eq : run rule s i = run rule s j) (k : Nat) :
    run rule s (i + k) = run rule s (j + k) := by
  induction k with
  | zero => exact eq
  | succ k ih => exact congrArg (step rule) ih

theorem cycle_never_halts {i j : Nat} (lt : i < j) (eq : run rule s i = run rule s j)
    (live : (run rule s i).unread ≠ []) (t : Nat) : (run rule s t).unread ≠ [] := by
  have later : ∃ k, t ≤ i + k ∧ run rule s (i + k) = run rule s i := by
    induction t with
    | zero => exact ⟨0, Nat.zero_le _, rfl⟩
    | succ t ih =>
      obtain ⟨k, hk, same⟩ := ih
      refine ⟨(j - i) + k, by omega, ?_⟩
      rw [← Nat.add_assoc, Nat.add_sub_of_le (Nat.le_of_lt lt), ← periodic rule s eq, same]
  obtain ⟨k, hk, same⟩ := later
  have bound := unread_mono rule s hk
  rw [same] at bound
  exact List.length_pos_iff.mp (Nat.lt_of_lt_of_le (List.length_pos_iff.mpr live) bound)

theorem halt_or_periodic_frontier :
    (∃ t, (run rule s t).unread = []) ∨
    ∃ i p : Nat, 0 < p ∧ (∀ t, (run rule s t).unread ≠ []) ∧
      ∀ k, run rule s (i + k) = run rule s (i + p + k) := by
  obtain ⟨i, j, lt, eq⟩ := repeats rule s
  by_cases stopped : (run rule s i).unread = []
  · exact Or.inl ⟨i, stopped⟩
  refine Or.inr ⟨i, j - i, by omega, cycle_never_halts rule s lt eq stopped, ?_⟩
  intro k
  rw [Nat.add_sub_of_le (Nat.le_of_lt lt)]
  exact periodic rule s eq k

-- Use the same observable as in Folio: a bit of the glyph before the gates run.
theorem periodic_read (live : ∀ t, (run rule s t).unread ≠ []) (observe : Fin q → Nat) :
    let output := fun t => ((run rule s t).unread.head?.map observe).getD 0
    ∃ start period : Nat, 0 < period ∧ ∀ t ≥ start, output t = output (t + period) := by
  rcases halt_or_periodic_frontier rule s with ⟨t, halt⟩ | ⟨i, p, hp, _, same⟩
  · exact False.elim (live t halt)
  refine ⟨i, p, hp, ?_⟩
  intro t ht
  obtain ⟨k, rfl⟩ := Nat.exists_eq_add_of_le ht
  rw [show i + k + p = i + p + k by omega]
  exact congrArg (fun f : Frontier q => (f.unread.head?.map observe).getD 0) (same k)

theorem halt_or_periodic_output :
    (∃ t, (run rule s t).unread = []) ∨
    ∃ i p : Nat, 0 < p ∧ (∀ t, (run rule s t).unread ≠ []) ∧
      ∀ k, (run rule s (i + k + 1)).back = (run rule s (i + p + k + 1)).back := by
  rcases halt_or_periodic_frontier rule s with halt | ⟨i, p, hp, live, same⟩
  · exact Or.inl halt
  · exact Or.inr ⟨i, p, hp, live, fun k => congrArg Frontier.back (same (k + 1))⟩

-- Specialize the finite-frontier result to the five-digit 1D encoding.
abbrev Glyph := Fin 3125

def scrollRule : Rule 3125 := fun x b passed failed =>
  let v := x.val % 5
  let u := b.val % 5
  let passes := match x.val / 5 % 5 with
    | 0 => v == u
    | 1 => decide (v ≥ u)
    | 2 => v != u
    | 3 => v % 2 == u % 2
    | _ => ((v == 1 || v == 3) && (u == 1 || u == 3)) ||
           ((v == 2 || v == 4) && v == u)
  if passes then none else
    let y := match x.val / 25 % 5 with
      | 0 => b
      | 1 => failed
      | 2 => passed
      | 3 => x
      | _ => ⟨(b.val + (x.val + x.val / 625 + 1)) % 3125, Nat.mod_lt _ (by decide)⟩
    some (x.val / 125 % 5, y)

def start (seed : List Glyph) : Frontier 3125 :=
  let x := seed.headD 0
  ⟨x, x, x, seed⟩

-- The current glyph never moves out of the unread suffix. Its output travels
-- around the entire alphabet, independently of everything that follows it.
theorem orbit_120 (xs : List Glyph) (t : Nat) :
    run scrollRule (start (120 :: xs)) t =
      ⟨⟨(120 + 121 * t) % 3125, Nat.mod_lt _ (by decide)⟩, 120, 120, 120 :: xs⟩ := by
  induction t with
  | zero => rfl
  | succ t ih =>
    rw [run, ih]
    change Frontier.mk
      ⟨((120 + 121 * t) % 3125 + 121) % 3125, _⟩ 120 120 (120 :: xs) = _
    simp only [Frontier.mk.injEq, and_true, Fin.ext_iff]
    rw [Nat.mul_succ, ← Nat.add_assoc, Nat.mod_add_mod]

theorem return_120 (xs : List Glyph) (t : Nat) :
    run scrollRule (start (120 :: xs)) t = start (120 :: xs) ↔ t % 3125 = 0 := by
  rw [orbit_120]
  change Frontier.mk _ _ _ _ = Frontier.mk 120 120 120 (120 :: xs) ↔ _
  simp only [Frontier.mk.injEq, and_true, Fin.ext_iff]
  change (120 + 121 * t) % 3125 = 120 ↔ _
  constructor
  · intro h
    have eq := congrArg (fun x => x * 2531 % 3125) h
    simp only [Nat.mod_mul_mod] at eq
    omega
  · intro h
    rw [Nat.add_mod, Nat.mul_mod, h]

end Alexandria
