import RowOnlyWindow
import WindowDecision

namespace Alexandria.RowOnlyDecision

open RowOnlyWindow

def stops (width height : Nat) (cells : List Nat)
    (hw : 0 < width) (hh : 0 < height) (terminal : Fin 2) : Bool :=
  let m := finiteModel width height cells hw hh
  WindowDecision.terminalReachable m.rules
    (m.config (RowOnly.initial m.seed height)) terminal

theorem stops_iff (width height : Nat) (cells : List Nat)
    (hw : 0 < width) (hh : 0 < height) (terminal : Fin 2) :
    stops width height cells hw hh terminal = true ↔
      RowOnly.Stops (RowOnly.finiteSeed width cells)
        (RowOnly.initial (RowOnly.finiteSeed width cells) height)
        (terminalOutcome terminal) := by
  let m := finiteModel width height cells hw hh
  change WindowDecision.terminalReachable m.rules
      (m.config (RowOnly.initial m.seed m.height)) terminal = true ↔
    RowOnly.Stops m.seed (RowOnly.initial m.seed m.height) (terminalOutcome terminal)
  rw [WindowDecision.terminalReachable_iff]
  exact m.window_stops_iff (RowOnly.initial m.seed m.height) m.initial_bounded terminal

theorem halts_iff (width height : Nat) (cells : List Nat)
    (hw : 0 < width) (hh : 0 < height) :
    stops width height cells hw hh ⟨0, by decide⟩ = true ↔
      RowOnly.Stops (RowOnly.finiteSeed width cells)
        (RowOnly.initial (RowOnly.finiteSeed width cells) height) .halted :=
  stops_iff width height cells hw hh ⟨0, by decide⟩

theorem first_column_iff (width height : Nat) (cells : List Nat)
    (hw : 0 < width) (hh : 0 < height) :
    stops width height cells hw hh ⟨1, by decide⟩ = true ↔
      RowOnly.Stops (RowOnly.finiteSeed width cells)
        (RowOnly.initial (RowOnly.finiteSeed width cells) height) .column :=
  stops_iff width height cells hw hh ⟨1, by decide⟩

end Alexandria.RowOnlyDecision
