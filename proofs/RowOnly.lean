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

end Alexandria.RowOnly