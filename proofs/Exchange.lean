import Init

namespace Alexandria.Exchange

/- The logical slots in examples/folio_circuit.rs. This is a finite gate
   certificate, not a simulation theorem for the geometry of a whole Book. -/

inductive Value where
  | zero | one | empty
  deriving DecidableEq

open Value

def bit (b : Bool) : Value := if b then one else zero

abbrev State := Value × List Value
abbrev Test := Nat × Value

-- A matching slot swaps with last_fail. Equal operands would re-arm the
-- same test, so they are explicitly forbidden rather than treated as a pass.
def step (s : State) (t : Test) : Option State := do
  let old ← s.2[t.1]?
  if old != t.2 then return s
  if old == s.1 then none
  else return (old, s.2.set t.1 s.1)

def run (slots : List Value) (code : List Test) : Option State :=
  code.foldlM step (empty, slots)

def fork : List Test :=
  [(0, one), (1, zero), (1, empty), (2, one), (0, empty), (2, empty)]

def nand : List Test :=
  [(0, zero), (1, one), (0, empty), (2, zero),
   (2, empty), (3, one), (1, empty), (3, empty)]

theorem fork_spec (x : Bool) :
    run [bit x, zero, one] fork = some (empty, [bit x, bit x, bit (!x)]) := by
  cases x <;> decide

theorem nand_spec (x y : Bool) :
    run [bit x, bit y, zero, one] nand =
      some (empty, [bit (x || y), bit (x && y), bit (x && y), bit (!(x && y))]) := by
  cases x <;> cases y <;> decide

end Alexandria.Exchange
