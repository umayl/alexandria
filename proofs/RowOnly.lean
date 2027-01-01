import Init

namespace Alexandria.RowOnly

-- A Folio run before its first column insertion. Inserted rows are uniform because
-- their birth tick beats every original column; seed rows keep their cells.
inductive Row where
  | seed (i : Nat)
  | uniform (glyph : Nat)
  deriving DecidableEq

structure Seed where
  width : Nat
  cell : Nat → Nat → Nat

def digit (x k : Nat) : Nat := x / 5 ^ k % 5

def gate (g x y : Nat) : Bool :=
  match g with
  | 0 => x == y
  | 1 => y ≤ x
  | 2 => x != y
  | 3 => (x + y) % 2 == 0
  | _ => (x == 1 && (y == 1 || y == 3)) || (x == 2 && y == 2) ||
         (x == 3 && (y == 1 || y == 3)) || (x == 4 && y == 4)

-- Digits are (v, g0, g1, a, o0, o1, ω); `back` is the neighbor on the failing axis.
def fill (x back passed failed : Nat) : Nat :=
  match digit x 3 with
  | 0 => back
  | 1 => failed
  | 2 => passed
  | 3 => x
  | _ => (x + (x % 3125 + back % 3125 + digit x 6 + 1) % 3125 + 1) % 78125

def Row.cell (σ : Seed) : Row → Nat → Nat
  | .seed i, j => σ.cell i j
  | .uniform g, _ => g

-- `ahead` lists the unread rows, next row first.
structure State where
  above : Option Row
  current : Row
  column : Nat
  ahead : List Row
  passed : Nat
  failed : Nat

inductive Outcome where
  | next (s : State)
  | halted
  | column

-- Offset o lands min(r + o, H): depth o - 1 among the unread rows, clamped at the bottom.
def insertAt (d : Nat) (r : Row) (l : List Row) : List Row := l.take d ++ r :: l.drop d

def advance (σ : Seed) (s : State) : Outcome :=
  if s.column + 1 < σ.width then .next { s with column := s.column + 1 }
  else match s.ahead with
    | [] => .halted
    | r :: rest => .next { s with above := some s.current, current := r, column := 0, ahead := rest }

def step (σ : Seed) (s : State) : Outcome :=
  let x := s.current.cell σ s.column
  let up := match s.above with
    | none => x
    | some r => r.cell σ s.column
  let left := if s.column = 0 then x else s.current.cell σ (s.column - 1)
  if !gate (digit x 1) (digit x 0) (digit up 0) then
    let r := Row.uniform (fill x up s.passed s.failed)
    if digit x 4 = 0 then
      advance σ { s with current := r, ahead := s.current :: s.ahead, failed := x }
    else
      advance σ { s with ahead := insertAt (digit x 4 - 1) r s.ahead, failed := x }
  else if !gate (digit x 2) (digit x 0) (digit left 0) then .column
  else advance σ { s with passed := x }

-- The unread rows below depth four are never read or written by a step.
def Shallow (before after : List Row) : Prop :=
  ∃ top, top.length ≤ 5 ∧ after = top ++ before.drop 4

theorem pred_digit_le (x : Nat) : digit x 4 - 1 ≤ 3 := by
  have : digit x 4 < 5 := Nat.mod_lt _ (by decide)
  omega

theorem advance_ahead (σ : Seed) (s s' : State) (h : advance σ s = .next s') :
    s'.ahead = s.ahead ∨ s'.ahead = s.ahead.tail := by
  unfold advance at h
  split at h
  · cases h; exact Or.inl rfl
  · split at h
    · cases h
    · rename_i r rest heq
      cases h
      exact Or.inr (by simp [heq])

-- Both the stack after the decision and the stack after a possible row change.
def Both (l m : List Row) : Prop := Shallow l m ∧ Shallow l m.tail

theorem both_of_top (l top : List Row) (hne : top ≠ []) (hlen : top.length ≤ 5) :
    Both l (top ++ l.drop 4) := by
  refine ⟨⟨top, hlen, rfl⟩, ?_⟩
  cases top with
  | nil => contradiction
  | cons _ t => exact ⟨t, by simp at hlen; omega, rfl⟩

theorem both_same (l : List Row) : Both l l := by
  refine ⟨⟨l.take 4, by simp; omega, (List.take_append_drop 4 l).symm⟩, ?_⟩
  cases l with
  | nil => exact ⟨[], by simp, by simp⟩
  | cons _ l => exact ⟨l.take 3, by simp; omega, by simp⟩

theorem both_cons (l : List Row) (r : Row) : Both l (r :: l) := by
  have h := both_of_top l (r :: l.take 4) (by simp) (by simp; omega)
  simpa using h

theorem both_insert (l : List Row) (r : Row) (d : Nat) (hd : d ≤ 3) : Both l (insertAt d r l) := by
  have h := both_of_top l (l.take d ++ r :: (l.drop d).take (4 - d)) (by simp) (by simp; omega)
  have split : l.drop d = (l.drop d).take (4 - d) ++ l.drop 4 := by
    conv => lhs; rw [← List.take_append_drop (4 - d) (l.drop d)]
    rw [List.drop_drop]
    congr 2
    omega
  unfold insertAt
  rw [split]
  simpa using h

theorem finish (σ : Seed) (l m : List Row) (hb : Both l m) (s₀ s' : State) (h : advance σ s₀ = .next s')
    (hm : s₀.ahead = m) : Shallow l s'.ahead := by
  rcases advance_ahead σ s₀ s' h with e | e <;> rw [e, hm]
  · exact hb.1
  · exact hb.2

/-- One tick changes only the top four unread rows: it removes at most four and adds at most five. -/
theorem step_shallow (σ : Seed) (s s' : State) (h : step σ s = .next s') :
    Shallow s.ahead s'.ahead := by
  unfold step at h
  dsimp only at h
  repeat' split at h
  all_goals first
    | (cases h; done)
    | exact finish σ _ _ (both_cons _ _) _ s' h rfl
    | exact finish σ _ _ (both_insert _ _ _ (pred_digit_le _)) _ s' h rfl
    | exact finish σ _ _ (both_same _) _ s' h rfl

-- A fixed seed has finitely many original IDs, even when they exceed the
-- synthesized alphabet. B bounds both those IDs and synthesized values.
def RowBound (height B : Nat) : Row → Prop
  | .seed i => i < height
  | .uniform x => x < B

def Bounded (σ : Seed) (height B : Nat) (s : State) : Prop :=
  0 < σ.width ∧ s.column < σ.width ∧
  (∀ r ∈ s.above, RowBound height B r) ∧ RowBound height B s.current ∧
  (∀ r ∈ s.ahead, RowBound height B r) ∧ s.passed < B ∧ s.failed < B

theorem fill_bound {B x back passed failed : Nat} (hB : 78125 ≤ B)
    (hx : x < B) (hb : back < B) (hp : passed < B) (hf : failed < B) :
    fill x back passed failed < B := by
  unfold fill
  split <;> first | exact hb | exact hf | exact hp | exact hx |
    exact Nat.lt_of_lt_of_le (Nat.mod_lt _ (by decide)) hB

theorem row_cell_bound (σ : Seed) {height B : Nat}
    (hseed : ∀ i, i < height → ∀ j, σ.cell i j < B)
    {r : Row} (hr : RowBound height B r) (j : Nat) : r.cell σ j < B := by
  cases r with
  | seed i => exact hseed i hr j
  | uniform x => exact hr

theorem insertAt_bound {height B d : Nat} {r : Row} {l : List Row}
    (hr : RowBound height B r) (hl : ∀ x ∈ l, RowBound height B x) :
    ∀ x ∈ insertAt d r l, RowBound height B x := by
  intro x hx
  simp only [insertAt, List.mem_append, List.mem_cons] at hx
  rcases hx with h | h | h
  · exact hl x (List.mem_of_mem_take h)
  · exact h ▸ hr
  · exact hl x (List.mem_of_mem_drop h)

theorem advance_bound (σ : Seed) {height B : Nat} {s s' : State}
    (hs : Bounded σ height B s) (h : advance σ s = .next s') :
    Bounded σ height B s' := by
  rcases hs with ⟨hw, hc, ha, hr, hl, hp, hf⟩
  unfold advance at h
  split at h
  · rename_i hcol
    cases h
    exact ⟨hw, hcol, ha, hr, hl, hp, hf⟩
  · split at h
    · cases h
    · rename_i r rest heq
      cases h
      refine ⟨hw, hw, ?_, ?_, ?_, hp, hf⟩
      · simpa using hr
      · apply hl r
        simp [heq]
      · intro x hx
        apply hl x
        simp [heq, hx]

theorem step_bound (σ : Seed) {height B : Nat}
    (hB : 78125 ≤ B) (hseed : ∀ i, i < height → ∀ j, σ.cell i j < B)
    {s s' : State} (hs : Bounded σ height B s) (h : step σ s = .next s') :
    Bounded σ height B s' := by
  have hx := row_cell_bound σ hseed hs.2.2.2.1 s.column
  have hu : (match s.above with
      | none => s.current.cell σ s.column
      | some r => r.cell σ s.column) < B := by
    cases hopt : s.above with
    | none => exact hx
    | some r =>
      apply row_cell_bound σ hseed
      exact hs.2.2.1 r (by simp [hopt])
  have hfill := fill_bound hB hx hu hs.2.2.2.2.2.1 hs.2.2.2.2.2.2
  unfold step at h
  dsimp only at h
  cases habove : s.above <;> simp only [habove] at h hfill
  all_goals simp only [Bounded, habove] at hs
  all_goals repeat' split at h
  all_goals first
    | solve | cases h
    | solve
      | apply advance_bound σ _ h
        rcases hs with ⟨hw, hc, ha, hr, hl, hp, hf⟩
        refine ⟨hw, hc, ha, hfill, ?_, hp, hx⟩
        intro x hx'
        simp only [List.mem_cons] at hx'
        rcases hx' with h | h
        · exact h ▸ hr
        · exact hl x h
    | solve
      | apply advance_bound σ _ h
        rcases hs with ⟨hw, hc, ha, hr, hl, hp, hf⟩
        exact ⟨hw, hc, ha, hr, insertAt_bound hfill hl, hp, hx⟩
    | solve
      | apply advance_bound σ _ h
        rcases hs with ⟨hw, hc, ha, hr, hl, hp, hf⟩
        exact ⟨hw, hc, ha, hr, hl, hx, hf⟩

def rowAlphabet (height B : Nat) : List Row :=
  (List.range height).map Row.seed ++ (List.range B).map Row.uniform

theorem row_mem_alphabet {height B : Nat} (r : Row) :
    r ∈ rowAlphabet height B ↔ RowBound height B r := by
  cases r <;> simp [rowAlphabet, RowBound]

def initial (σ : Seed) (height : Nat) : State :=
  { above := none, current := .seed 0, column := 0,
    ahead := ((List.range height).drop 1).map Row.seed,
    passed := σ.cell 0 0, failed := σ.cell 0 0 }

theorem initial_bound (σ : Seed) {height B : Nat} (hw : 0 < σ.width)
    (hh : 0 < height) (hseed : ∀ i, i < height → ∀ j, σ.cell i j < B) :
    Bounded σ height B (initial σ height) := by
  refine ⟨hw, hw, ?_, hh, ?_, hseed 0 hh 0, hseed 0 hh 0⟩
  · intro r hr
    simp [initial] at hr
  · intro r hr
    simp only [initial, List.mem_map] at hr
    obtain ⟨i, hi, rfl⟩ := hr
    exact List.mem_range.mp (List.mem_of_mem_drop hi)

inductive Reaches (σ : Seed) : State → State → Prop where
  | refl (s : State) : Reaches σ s s
  | next {s t u : State} : Reaches σ s t → step σ t = .next u → Reaches σ s u

/-- Every continuing run stays over a finite row alphabet and bounded control.
    Halting and first-column reachability are not decided by this theorem. -/
theorem reaches_bound (σ : Seed) {height B : Nat}
    (hB : 78125 ≤ B) (hseed : ∀ i, i < height → ∀ j, σ.cell i j < B)
    {s t : State} (hs : Bounded σ height B s) (h : Reaches σ s t) :
    Bounded σ height B t := by
  induction h with
  | refl => exact hs
  | next _ hstep ih => exact step_bound σ hB hseed ih hstep

theorem reachable_stack_alphabet (σ : Seed) {height B : Nat}
    (hB : 78125 ≤ B) (hseed : ∀ i, i < height → ∀ j, σ.cell i j < B)
    {s t : State} (hs : Bounded σ height B s) (h : Reaches σ s t) :
    ∀ r ∈ t.ahead, r ∈ rowAlphabet height B := by
  intro r hr
  exact (row_mem_alphabet r).2 ((reaches_bound σ hB hseed hs h).2.2.2.2.1 r hr)

def frameState (s : State) (suffix : List Row) : State :=
  { s with ahead := s.ahead ++ suffix }

def frameOutcome (out : Outcome) (suffix : List Row) : Outcome :=
  match out with
  | .next s => .next (frameState s suffix)
  | .halted => .halted
  | .column => .column

theorem insertAt_frame {d : Nat} {r : Row} {top suffix : List Row}
    (h : d ≤ top.length) :
    insertAt d r (top ++ suffix) = insertAt d r top ++ suffix := by
  unfold insertAt
  rw [List.take_append_of_le_length h, List.drop_append_of_le_length h]
  simp [List.append_assoc]

/-- A nonempty known stack prefix determines the result of advancing;
    any deeper suffix stays untouched. -/
theorem advance_frame (σ : Seed) (s : State) (suffix : List Row)
    (hne : s.ahead ≠ []) :
    advance σ (frameState s suffix) = frameOutcome (advance σ s) suffix := by
  cases heq : s.ahead with
  | nil => exact False.elim (hne heq)
  | cons r rest =>
    simp only [advance, frameState, heq, List.cons_append]
    split <;> rfl

/-- Once four unread rows are known, one tick cannot inspect the deeper suffix. -/
theorem step_frame (σ : Seed) (s : State) (suffix : List Row)
    (hlen : s.ahead.length = 4) :
    step σ (frameState s suffix) = frameOutcome (step σ s) suffix := by
  have hne : s.ahead ≠ [] := by
    intro h
    simp [h] at hlen
  have hdepth : digit (s.current.cell σ s.column) 4 - 1 ≤ s.ahead.length := by
    have h := pred_digit_le (s.current.cell σ s.column)
    omega
  let x := s.current.cell σ s.column
  let up := match s.above with
    | none => x
    | some r => r.cell σ s.column
  let left := if s.column = 0 then x else s.current.cell σ (s.column - 1)
  by_cases hv : gate (digit x 1) (digit x 0) (digit up 0)
  · by_cases hh : gate (digit x 2) (digit x 0) (digit left 0)
    · have h := advance_frame σ { s with passed := x } suffix hne
      by_cases hc : s.column = 0 <;>
        simp only [x, up, left, hc, ↓reduceIte] at hv hh <;>
        simpa [step, frameState, x, up, left, hc, hv, hh] using h
    · by_cases hc : s.column = 0 <;>
        simp_all [step, frameState, x, up, left, frameOutcome]
  · by_cases ho : digit x 4 = 0
    · have h := advance_frame σ { s with current := .uniform (fill x up s.passed s.failed), ahead := s.current :: s.ahead, failed := x } suffix (by simp)
      simpa [step, frameState, x, up, left, hv, ho] using h
    · have h := advance_frame σ { s with ahead := insertAt (digit x 4 - 1) (.uniform (fill x up s.passed s.failed)) s.ahead, failed := x } suffix (by simp [insertAt])
      simpa [step, frameState, x, up, left, hv, ho, insertAt_frame hdepth] using h

def windowState (s : State) : State :=
  { s with ahead := s.ahead.take 4 }

/-- The complete step, including its control and terminal outcomes, is computed
    by the first four rows when at least four exist; the remainder is a frame. -/
theorem step_window (σ : Seed) (s : State) (hlen : 4 ≤ s.ahead.length) :
    step σ s = frameOutcome (step σ (windowState s)) (s.ahead.drop 4) := by
  have h := step_frame σ (windowState s) (s.ahead.drop 4) (by
    simp [windowState, Nat.min_eq_left hlen])
  have heq : frameState (windowState s) (s.ahead.drop 4) = s := by
    cases s
    simp [frameState, windowState, List.take_append_drop]
  rwa [heq] at h

structure Control where
  above : Option Row
  current : Row
  column : Nat
  passed : Nat
  failed : Nat
  deriving DecidableEq

def State.control (s : State) : Control :=
  ⟨s.above, s.current, s.column, s.passed, s.failed⟩

def controlAlphabet (height B width : Nat) : List Control :=
  (none :: (rowAlphabet height B).map some).flatMap fun above =>
    (rowAlphabet height B).flatMap fun current =>
      (List.range width).flatMap fun column =>
        (List.range B).flatMap fun passed =>
          (List.range B).map fun failed => ⟨above, current, column, passed, failed⟩

/-- Every bounded state's control is in an explicitly enumerable finite list. -/
theorem bounded_control_mem (σ : Seed) {height B : Nat} {s : State}
    (h : Bounded σ height B s) :
    s.control ∈ controlAlphabet height B σ.width := by
  rcases h with ⟨_, hc, ha, hr, _, hp, hf⟩
  have habove : s.above ∈ none :: (rowAlphabet height B).map some := by
    cases heq : s.above with
    | none => simp
    | some r =>
      have hrow := ha r (by simp [heq])
      simp [row_mem_alphabet, hrow]
  unfold controlAlphabet State.control
  exact List.mem_flatMap_of_mem habove
    (List.mem_flatMap_of_mem ((row_mem_alphabet s.current).2 hr)
      (List.mem_flatMap_of_mem (List.mem_range.mpr hc)
        (List.mem_flatMap_of_mem (List.mem_range.mpr hp)
          (List.mem_map_of_mem (List.mem_range.mpr hf)))))

def finiteIndex {α : Type} [DecidableEq α] (xs : List α) (x : α) (h : x ∈ xs) :
    Fin xs.length :=
  ⟨xs.idxOf x, List.idxOf_lt_length_iff.mpr h⟩

theorem finiteIndex_get {α : Type} [DecidableEq α] (xs : List α) (x : α) (h : x ∈ xs) :
    xs.get (finiteIndex xs x h) = x := by
  exact List.getElem_idxOf _

theorem finiteIndex_injective {α : Type} [DecidableEq α] (xs : List α)
    {x y : α} (hx : x ∈ xs) (hy : y ∈ xs)
    (h : finiteIndex xs x hx = finiteIndex xs y hy) : x = y := by
  have heq := congrArg xs.get h
  simpa only [finiteIndex_get] using heq

def boundedControlIndex (σ : Seed) {height B : Nat} (s : State)
    (h : Bounded σ height B s) : Fin (controlAlphabet height B σ.width).length :=
  finiteIndex _ s.control (bounded_control_mem σ h)

theorem boundedControlIndex_get (σ : Seed) {height B : Nat} (s : State)
    (h : Bounded σ height B s) :
    (controlAlphabet height B σ.width).get (boundedControlIndex σ s h) = s.control :=
  finiteIndex_get _ _ _

def boundedRowIndex {height B : Nat} (r : Row) (h : RowBound height B r) :
    Fin (rowAlphabet height B).length :=
  finiteIndex _ r ((row_mem_alphabet r).2 h)

theorem boundedRowIndex_get {height B : Nat} (r : Row) (h : RowBound height B r) :
    (rowAlphabet height B).get (boundedRowIndex r h) = r :=
  finiteIndex_get _ _ _

def Control.state (c : Control) (ahead : List Row) : State :=
  ⟨c.above, c.current, c.column, ahead, c.passed, c.failed⟩

theorem control_state_window (s : State) :
    s.control.state (s.ahead.take 4) = windowState s := by
  cases s
  rfl

theorem frameOutcome_nil (out : Outcome) : frameOutcome out [] = out := by
  cases out with
  | next s => cases s; simp [frameOutcome, frameState]
  | halted => rfl
  | column => rfl

theorem step_window_all (σ : Seed) (s : State) :
    step σ s = frameOutcome (step σ (s.control.state (s.ahead.take 4))) (s.ahead.drop 4) := by
  rw [control_state_window]
  by_cases h : 4 ≤ s.ahead.length
  · exact step_window σ s h
  · have hlen : s.ahead.length ≤ 4 := by omega
    rw [List.drop_eq_nil_of_le hlen, frameOutcome_nil]
    have heq : windowState s = s := by
      cases s
      simp_all [windowState, List.take_of_length_le]
    rw [heq]

def words (alphabet : List Row) : Nat → List (List Row)
  | 0 => [[]]
  | n + 1 => [] :: alphabet.flatMap fun r => (words alphabet n).map (r :: ·)

theorem words_mem {alphabet : List Row} (xs : List Row) {n : Nat}
    (hlen : xs.length ≤ n) (hs : ∀ r ∈ xs, r ∈ alphabet) : xs ∈ words alphabet n := by
  induction n generalizing xs with
  | zero =>
    have : xs = [] := List.length_eq_zero_iff.mp (by omega)
    simp [this, words]
  | succ n ih =>
    cases xs with
    | nil => simp [words]
    | cons r rest =>
      apply List.mem_cons_of_mem
      apply List.mem_flatMap_of_mem (hs r (by simp))
      apply List.mem_map_of_mem
      apply ih rest (by simp at hlen; omega)
      intro x hx
      exact hs x (by simp [hx])

structure WindowRule where
  control : Control
  top : List Row
  result : Outcome

def windowRules (σ : Seed) (height B : Nat) : List WindowRule :=
  (controlAlphabet height B σ.width).flatMap fun c =>
    (words (rowAlphabet height B) 4).map fun top =>
      ⟨c, top, step σ (c.state top)⟩

/-- Every step of a bounded state uses a rule from the finite generated table.
    A short window also records the bottom of the stack, via its length. -/
theorem bounded_window_rule (σ : Seed) {height B : Nat} {s : State}
    (hs : Bounded σ height B s) :
    let rule := WindowRule.mk s.control (s.ahead.take 4)
      (step σ (s.control.state (s.ahead.take 4)))
    rule ∈ windowRules σ height B ∧
      step σ s = frameOutcome rule.result (s.ahead.drop 4) := by
  dsimp only
  constructor
  · unfold windowRules
    apply List.mem_flatMap_of_mem (bounded_control_mem σ hs)
    apply List.mem_map_of_mem
    apply words_mem
    · simpa using Nat.min_le_left 4 s.ahead.length
    · intro r hr
      exact (row_mem_alphabet r).2 (hs.2.2.2.2.1 r (List.mem_of_mem_take hr))
  · exact step_window_all σ s

def RuleApplies (σ : Seed) (height B : Nat) (s : State) (out : Outcome) : Prop :=
  ∃ (c : Control) (top suffix : List Row),
    WindowRule.mk c top (step σ (c.state top)) ∈ windowRules σ height B ∧
    (top.length = 4 ∨ suffix = []) ∧
    s = c.state (top ++ suffix) ∧
    out = frameOutcome (step σ (c.state top)) suffix

/-- Every valid generated rule has precisely the original step semantics. -/
theorem rule_applies_sound (σ : Seed) {height B : Nat} {s : State} {out : Outcome}
    (h : RuleApplies σ height B s out) : step σ s = out := by
  obtain ⟨c, top, suffix, _, hbottom, rfl, rfl⟩ := h
  rcases hbottom with hlen | rfl
  · have h := step_frame σ (c.state top) suffix hlen
    simpa [frameState, Control.state] using h
  · simp [frameOutcome_nil]

/-- The finite table contains the exact next rule for every bounded state. -/
theorem rule_applies_complete (σ : Seed) {height B : Nat} {s : State}
    (hs : Bounded σ height B s) : RuleApplies σ height B s (step σ s) := by
  refine ⟨s.control, s.ahead.take 4, s.ahead.drop 4, ?_, ?_, ?_, ?_⟩
  · exact (bounded_window_rule σ hs).1
  · by_cases h : 4 ≤ s.ahead.length
    · left
      simp [Nat.min_eq_left h]
    · right
      exact List.drop_eq_nil_of_le (by omega)
  · cases s
    simp [State.control, Control.state, List.take_append_drop]
  · exact step_window_all σ s

inductive RuleReaches (σ : Seed) (height B : Nat) : State → State → Prop where
  | refl (s : State) : RuleReaches σ height B s s
  | next {s t u : State} :
      RuleReaches σ height B s t → RuleApplies σ height B t (.next u) →
      RuleReaches σ height B s u

theorem rule_reaches_sound (σ : Seed) {height B : Nat} {s t : State}
    (h : RuleReaches σ height B s t) : Reaches σ s t := by
  induction h with
  | refl => exact .refl _
  | next _ hstep ih => exact .next ih (rule_applies_sound σ hstep)

theorem rule_reaches_complete (σ : Seed) {height B : Nat}
    (hB : 78125 ≤ B) (hseed : ∀ i, i < height → ∀ j, σ.cell i j < B)
    {s t : State} (hs : Bounded σ height B s) (h : Reaches σ s t) :
    RuleReaches σ height B s t := by
  induction h with
  | refl => exact .refl _
  | @next t u hreach hstep ih =>
    apply RuleReaches.next ih
    rw [← hstep]
    exact rule_applies_complete σ (reaches_bound σ hB hseed hs hreach)

/-- The finite window table and the row-only model have identical continuing
    runs from a bounded initial state. -/
theorem rule_reaches_iff (σ : Seed) {height B : Nat}
    (hB : 78125 ≤ B) (hseed : ∀ i, i < height → ∀ j, σ.cell i j < B)
    {s t : State} (hs : Bounded σ height B s) :
    RuleReaches σ height B s t ↔ Reaches σ s t :=
  ⟨rule_reaches_sound σ, rule_reaches_complete σ hB hseed hs⟩

def Stops (σ : Seed) (s : State) (out : Outcome) : Prop :=
  ∃ t, Reaches σ s t ∧ step σ t = out

def RuleStops (σ : Seed) (height B : Nat) (s : State) (out : Outcome) : Prop :=
  ∃ t, RuleReaches σ height B s t ∧ RuleApplies σ height B t out

/-- In particular, the table preserves halting and first-column reachability. -/
theorem rule_stops_iff (σ : Seed) {height B : Nat}
    (hB : 78125 ≤ B) (hseed : ∀ i, i < height → ∀ j, σ.cell i j < B)
    {s : State} (hs : Bounded σ height B s) (out : Outcome) :
    RuleStops σ height B s out ↔ Stops σ s out := by
  constructor
  · rintro ⟨t, hreach, hstep⟩
    exact ⟨t, rule_reaches_sound σ hreach, rule_applies_sound σ hstep⟩
  · rintro ⟨t, hreach, hstep⟩
    refine ⟨t, rule_reaches_complete σ hB hseed hs hreach, ?_⟩
    rw [← hstep]
    exact rule_applies_complete σ (reaches_bound σ hB hseed hs hreach)

def finiteSeed (width : Nat) (cells : List Nat) : Seed :=
  ⟨width, fun row col => cells.getD (row * width + col) 0⟩

def seedBound (cells : List Nat) : Nat := cells.sum + 78125

theorem mem_le_sum {x : Nat} {xs : List Nat} (h : x ∈ xs) : x ≤ xs.sum := by
  induction xs with
  | nil => simp at h
  | cons y ys ih =>
    simp only [List.mem_cons] at h
    simp only [List.sum_cons]
    rcases h with rfl | h
    · omega
    · have h' := ih h
      omega

theorem finiteSeed_cell_bound (width : Nat) (cells : List Nat) (i j : Nat) :
    (finiteSeed width cells).cell i j < seedBound cells := by
  simp only [finiteSeed, List.getD_eq_getElem?_getD, seedBound]
  cases heq : cells[i * width + j]? with
  | none => simp
  | some value =>
    have h := mem_le_sum (List.mem_of_getElem? heq)
    simp only [Option.getD]
    omega

/-- Every nonempty finite seed has an explicit initial bound and an exact
    finite-window transition table. This is not yet a reachability decision. -/
theorem finite_seed_rule_stops_iff (width height : Nat) (cells : List Nat)
    (hw : 0 < width) (hh : 0 < height) (out : Outcome) :
    let σ := finiteSeed width cells
    let B := seedBound cells
    RuleStops σ height B (initial σ height) out ↔ Stops σ (initial σ height) out := by
  dsimp only
  apply rule_stops_iff
  · simp [seedBound]
  · intro i _ j
    exact finiteSeed_cell_bound width cells i j
  · apply initial_bound _ hw hh
    intro i _ j
    exact finiteSeed_cell_bound width cells i j

end Alexandria.RowOnly