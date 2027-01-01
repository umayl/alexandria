import Pushdown
import WindowPushdown

namespace Alexandria.WindowDecision

open WindowPushdown

variable {a c t r : Nat}

def rule (p : PushRule (Control c t r) (Symbol a)) :
    Pushdown.Rule (Control c t r) (Symbol a) :=
  ⟨p.source, p.top, p.target, p.replacement⟩

def system (rules : Fin r → WindowRule a c t) :
    Pushdown.System (Control c t r) (Symbol a) :=
  ⟨(compiledTable (fun i => (rules i).macro)).map rule⟩

def config (s : Configuration (Control c t r) (Symbol a)) :
    Pushdown.Config (Control c t r) (Symbol a) := ⟨s.1, s.2⟩

theorem step_iff (rules : Fin r → WindowRule a c t)
    (s u : Configuration (Control c t r) (Symbol a)) :
    Pushdown.Step (system rules) (config s) (config u) ↔
      PushStep (fun i => (rules i).macro) s u := by
  rw [Pushdown.step_iff, pushStep_table_iff]
  constructor
  · rintro ⟨p, hp, suffix, hs, ht, hu⟩
    obtain ⟨q, hq, rfl⟩ := List.mem_map.mp hp
    refine ⟨q, hq, suffix, ?_, ?_⟩
    · cases s; simp_all [config, rule]
    · cases u; simp_all [config, rule]
  · rintro ⟨p, hp, suffix, hs, hu⟩
    refine ⟨rule p, List.mem_map.mpr ⟨p, hp, rfl⟩, suffix, ?_, ?_, ?_⟩
    · simp [config, hs, rule]
    · simp [config, hs, rule]
    · simp [config, hu, rule]

theorem reach_iff (rules : Fin r → WindowRule a c t)
    (s u : Configuration (Control c t r) (Symbol a)) :
    Pushdown.Reach (system rules) (config s) (config u) ↔
      Reach (PushStep (fun i => (rules i).macro)) s u := by
  constructor
  · intro h
    have go {x y : Pushdown.Config (Control c t r) (Symbol a)}
        (h : Pushdown.Reach (system rules) x y) :
        Reach (PushStep (fun i => (rules i).macro))
          (x.control, x.stack) (y.control, y.stack) := by
      induction h with
      | refl => exact .refl
      | @cons x y z hs hr ih =>
        have hs' : PushStep (fun i => (rules i).macro)
            (x.control, x.stack) (y.control, y.stack) :=
          (step_iff rules _ _).mp (by simpa [config] using hs)
        exact (Reach.next .refl hs').trans ih
    simpa [config] using go h
  · intro h
    induction h with
    | refl => exact .refl _
    | next _ hs ih => exact Pushdown.Reach.snoc ih ((step_iff rules _ _).mpr hs)

def symbols (a : Nat) : List (Symbol a) :=
  none :: (List.finRange a).map some

theorem mem_symbols (x : Symbol a) : x ∈ symbols a := by
  cases x <;> simp [symbols, List.mem_map, List.mem_finRange]

def terminalReachable (rules : Fin r → WindowRule a c t)
    (initial : Configuration (Outcome c t) (Fin a)) (terminal : Fin t) : Bool :=
  Pushdown.targetControlReachable (system rules) (Control.all c t r) (symbols a)
    (config (lift (encodeConfig initial))) (.base (.inr terminal))

theorem terminalReachable_iff (rules : Fin r → WindowRule a c t)
    (initial : Configuration (Outcome c t) (Fin a)) (terminal : Fin t) :
    terminalReachable rules initial terminal = true ↔
      ∃ stack, Reach (WindowStep rules) initial (.inr terminal, stack) := by
  rw [terminalReachable, Pushdown.targetControlReachable_iff
    (system rules) (Control.all c t r) (symbols a) Control.mem_all mem_symbols]
  rw [← window_terminal_reachability_iff]
  simp only [← reach_iff, config]

private def emptyRule : Fin 1 → WindowRule 1 1 1 := fun _ =>
  ⟨0, .short [] (by decide), .inr 0, []⟩

#guard terminalReachable emptyRule (.inl 0, []) 0
#guard !terminalReachable emptyRule (.inl 0, [0]) 0

end Alexandria.WindowDecision
