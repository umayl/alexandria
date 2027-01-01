import RowOnly
import WindowPushdown

/- From the repository root, using PowerShell and the pinned lean-toolchain:
New-Item -ItemType Directory -Force target\lean | Out-Null
lean -R proofs -o target\lean\RowOnly.olean proofs\RowOnly.lean
lean -R proofs -o target\lean\WindowPushdown.olean proofs\WindowPushdown.lean
$env:LEAN_PATH = Join-Path (Get-Location) 'target\lean'
lean -R proofs proofs\RowOnlyWindow.lean
Only compiler output is placed in target; neither imported source is changed. -/

namespace Alexandria.RowOnlyWindow

open Alexandria

/-- All bounds here are supplied by the actual finite seed construction below,
not by an assumed simulation or reachability equivalence. -/
structure Model where
  seed : RowOnly.Seed
  height : Nat
  bound : Nat
  width_pos : 0 < seed.width
  height_pos : 0 < height
  bound_large : 78125 ≤ bound
  cell_bound : ∀ i, i < height → ∀ j, seed.cell i j < bound

def Model.alphabet (m : Model) := RowOnly.rowAlphabet m.height m.bound
def Model.controls (m : Model) := RowOnly.controlAlphabet m.height m.bound m.seed.width
def Model.table (m : Model) := RowOnly.windowRules m.seed m.height m.bound

theorem Model.initial_bounded (m : Model) :
    RowOnly.Bounded m.seed m.height m.bound (RowOnly.initial m.seed m.height) :=
  RowOnly.initial_bound m.seed m.width_pos m.height_pos m.cell_bound

theorem Model.alphabet_nonempty (m : Model) : 0 < m.alphabet.length := by
  have h : RowOnly.Row.seed 0 ∈ m.alphabet :=
    (RowOnly.row_mem_alphabet _).mpr m.height_pos
  exact List.length_pos_of_mem h

theorem Model.controls_nonempty (m : Model) : 0 < m.controls.length :=
  List.length_pos_of_mem (RowOnly.bounded_control_mem m.seed m.initial_bounded)

/-- Total effective coding; on alphabet members the remainder is the genuine
list index. No assumption that unrelated Row values are bounded is made. -/
def code {α : Type} [DecidableEq α] (xs : List α) (positive : 0 < xs.length)
    (x : α) : Fin xs.length :=
  ⟨xs.idxOf x % xs.length, Nat.mod_lt _ positive⟩

theorem code_get {α : Type} [DecidableEq α] (xs : List α) (positive)
    (x : α) (member : x ∈ xs) : xs.get (code xs positive x) = x := by
  have he : code xs positive x = RowOnly.finiteIndex xs x member := by
    apply Fin.ext
    exact Nat.mod_eq_of_lt (List.idxOf_lt_length_iff.mpr member)
  rw [he]
  exact RowOnly.finiteIndex_get xs x member

def Model.rowCode (m : Model) := code m.alphabet m.alphabet_nonempty
def Model.controlCode (m : Model) := code m.controls m.controls_nonempty
def Model.rows (m : Model) (rs : List RowOnly.Row) := rs.map m.rowCode
def Model.unrows (m : Model) (rs : List (Fin m.alphabet.length)) := rs.map m.alphabet.get

theorem Model.rowCode_get (m : Model) (r : RowOnly.Row)
    (h : RowOnly.RowBound m.height m.bound r) :
    m.alphabet.get (m.rowCode r) = r :=
  code_get _ _ _ ((RowOnly.row_mem_alphabet r).mpr h)

theorem Model.rows_decode (m : Model) (rs : List RowOnly.Row)
    (h : ∀ r ∈ rs, RowOnly.RowBound m.height m.bound r) :
    m.unrows (m.rows rs) = rs := by
  simp only [Model.unrows, Model.rows, List.map_map]
  calc
    _ = rs.map id := List.map_congr_left (fun r hr => m.rowCode_get r (h r hr))
    _ = rs := List.map_id rs

theorem words_facts {alphabet : List RowOnly.Row} {n : Nat} {rs : List RowOnly.Row}
    (h : rs ∈ RowOnly.words alphabet n) :
    rs.length ≤ n ∧ ∀ r ∈ rs, r ∈ alphabet := by
  induction n generalizing rs with
  | zero =>
    simp only [RowOnly.words, List.mem_singleton] at h
    subst rs
    simp
  | succ n ih =>
    cases rs with
    | nil => simp
    | cons r rest =>
      have hp : r ∈ alphabet ∧ rest ∈ RowOnly.words alphabet n := by
        simpa [RowOnly.words, List.mem_flatMap, List.mem_map] using h
      obtain ⟨hl, hr⟩ := ih hp.2
      refine ⟨by simp; omega, ?_⟩
      intro x hx
      rcases List.mem_cons.mp hx with rfl | hx
      · exact hp.1
      · exact hr x hx

theorem Model.rule_facts (m : Model) (rule : RowOnly.WindowRule) (h : rule ∈ m.table) :
    rule.control ∈ m.controls ∧ rule.top.length ≤ 4 ∧
    (∀ r ∈ rule.top, RowOnly.RowBound m.height m.bound r) ∧
    rule.result = RowOnly.step m.seed (rule.control.state rule.top) := by
  simp only [Model.table, RowOnly.windowRules, List.mem_flatMap, List.mem_map] at h
  obtain ⟨c, hc, top, ht, rfl⟩ := h
  obtain ⟨hl, hr⟩ := words_facts ht
  exact ⟨hc, hl, fun r h => (RowOnly.row_mem_alphabet r).mp (hr r h), rfl⟩

def Model.config (m : Model) (s : RowOnly.State) :
    WindowPushdown.Configuration (WindowPushdown.Outcome m.controls.length 2)
      (Fin m.alphabet.length) :=
  (.inl (m.controlCode s.control), m.rows s.ahead)

def Model.window (m : Model) : List RowOnly.Row → WindowPushdown.Window m.alphabet.length
  | [] => .short [] (by simp)
  | [x] => .short [m.rowCode x] (by simp)
  | [x, y] => .short [m.rowCode x, m.rowCode y] (by simp)
  | [x, y, z] => .short [m.rowCode x, m.rowCode y, m.rowCode z] (by simp)
  | x :: y :: z :: w :: _ => .four (m.rowCode x) (m.rowCode y) (m.rowCode z) (m.rowCode w)

def Model.target (m : Model) : RowOnly.Outcome → WindowPushdown.Outcome m.controls.length 2
  | .next s => .inl (m.controlCode s.control)
  | .halted => .inr ⟨0, by decide⟩
  | .column => .inr ⟨1, by decide⟩

def Model.replacement (m : Model) : RowOnly.Outcome → List (Fin m.alphabet.length)
  | .next s => m.rows s.ahead
  | .halted => []
  | .column => []

/-- Direct translation of each entry of RowOnly.windowRules; terminal rules
leave any uninspected suffix in place, since only terminal control is observed. -/
def Model.translate (m : Model) (rule : RowOnly.WindowRule) :
    WindowPushdown.WindowRule m.alphabet.length m.controls.length 2 :=
  ⟨m.controlCode rule.control, m.window rule.top,
    m.target rule.result, m.replacement rule.result⟩

def Model.rules (m : Model) (i : Fin m.table.length) :=
  m.translate (m.table.get i)

def Model.RepOutcome (m : Model) (out : RowOnly.Outcome)
    (cfg : WindowPushdown.Configuration (WindowPushdown.Outcome m.controls.length 2)
      (Fin m.alphabet.length)) :
    Prop :=
  match out with
  | .next s => cfg = m.config s
  | .halted => cfg.1 = .inr ⟨0, by decide⟩
  | .column => cfg.1 = .inr ⟨1, by decide⟩

theorem Model.window_short (m : Model) {top : List RowOnly.Row} {symbols}
    {bound : symbols.length < 4}
    (h : m.window top = .short symbols bound) :
    top.length < 4 ∧ symbols = m.rows top := by
  cases top with
  | nil => cases h; simp [Model.rows]
  | cons x rest =>
    cases rest with
    | nil => cases h; simp [Model.rows]
    | cons y rest =>
      cases rest with
      | nil => cases h; simp [Model.rows]
      | cons z rest =>
        cases rest with
        | nil => cases h; simp [Model.rows]
        | cons w rest => contradiction

theorem Model.window_four (m : Model) {top : List RowOnly.Row} {x y z w}
    (hlen : top.length ≤ 4) (h : m.window top = .four x y z w) :
    top.length = 4 ∧ m.rows top = [x, y, z, w] := by
  cases top with
  | nil => contradiction
  | cons a rest =>
    cases rest with
    | nil => contradiction
    | cons b rest =>
      cases rest with
      | nil => contradiction
      | cons c rest =>
        cases rest with
        | nil => contradiction
        | cons d rest =>
          have hr : rest = [] := by
            apply List.length_eq_zero_iff.mp
            simp only [List.length_cons] at hlen
            omega
          subst rest
          cases h
          simp [Model.rows]

theorem Model.source_decode (m : Model) (s : RowOnly.State)
    (bounded : RowOnly.Bounded m.seed m.height m.bound s)
    (c : RowOnly.Control) (hc : c ∈ m.controls) (top : List RowOnly.Row)
    (ht : ∀ r ∈ top, RowOnly.RowBound m.height m.bound r)
    (suffix : List (Fin m.alphabet.length))
    (h : (.inl (m.controlCode c), m.rows top ++ suffix) = m.config s) :
    c = s.control ∧ s.ahead = top ++ m.unrows suffix ∧
    suffix = m.rows (m.unrows suffix) := by
  obtain ⟨hq, hs⟩ := Prod.mk.inj h
  have hq' := Sum.inl.inj hq
  have hcontrol := congrArg m.controls.get hq'
  have hcs := RowOnly.bounded_control_mem m.seed bounded
  have hcget : m.controls.get (m.controlCode c) = c := code_get _ _ _ hc
  have hsget : m.controls.get (m.controlCode s.control) = s.control :=
    code_get _ _ _ hcs
  rw [hcget, hsget] at hcontrol
  have hdecode := congrArg m.unrows hs
  have happ : m.unrows (m.rows top ++ suffix) =
      m.unrows (m.rows top) ++ m.unrows suffix := by
    simp [Model.unrows, List.map_append]
  rw [happ, m.rows_decode top ht,
    m.rows_decode s.ahead bounded.2.2.2.2.1] at hdecode
  have hstack := hdecode.symm
  have hcanonical : m.rows top ++ suffix = m.rows top ++ m.rows (m.unrows suffix) := by
    calc
      _ = m.rows s.ahead := hs
      _ = _ := by rw [hstack]; simp [Model.rows, List.map_append]
  exact ⟨hcontrol, hstack, List.append_cancel_left hcanonical⟩

theorem state_reconstruct (s : RowOnly.State) : s.control.state s.ahead = s := by
  cases s
  rfl

theorem Model.rule_apply (m : Model) (rule : RowOnly.WindowRule)
    (member : rule ∈ m.table) (suffix : List RowOnly.Row)
    (bottom : rule.top.length = 4 ∨ suffix = []) :
    RowOnly.RuleApplies m.seed m.height m.bound
      (rule.control.state (rule.top ++ suffix))
      (RowOnly.frameOutcome rule.result suffix) := by
  have hf := (m.rule_facts rule member).2.2.2
  have he : RowOnly.WindowRule.mk rule.control rule.top
      (RowOnly.step m.seed (rule.control.state rule.top)) = rule := by
    cases rule
    simp_all
  exact ⟨rule.control, rule.top, suffix, by rw [he]; exact member, bottom, rfl,
    by rw [hf]⟩

/-- Decode an actual translated-table transition. This proves exact short
matching and preserves the four-symbol rule's entire uninspected suffix. -/
theorem Model.transition_sound (m : Model) (s : RowOnly.State)
    (bounded : RowOnly.Bounded m.seed m.height m.bound s) {physical next}
    (step : WindowPushdown.WindowStep m.rules physical next)
    (encoded : physical = m.config s) :
    ∃ out, RowOnly.RuleApplies m.seed m.height m.bound s out ∧
      m.RepOutcome out next := by
  cases step with
  | short i symbols bound matched =>
    let rule := m.table.get i
    have member : rule ∈ m.table := List.get_mem _ i
    obtain ⟨hc, hl, ht, hr⟩ := m.rule_facts rule member
    change m.window rule.top = .short symbols bound at matched
    obtain ⟨hshort, hsymbols⟩ := m.window_short matched
    change (.inl (m.controlCode rule.control), symbols) = m.config s at encoded
    have he : (.inl (m.controlCode rule.control), m.rows rule.top ++ []) = m.config s := by
      simpa [hsymbols] using encoded
    obtain ⟨hctrl, hstack, _⟩ := m.source_decode s bounded rule.control hc rule.top ht [] he
    have hstate : s = rule.control.state (rule.top ++ []) := by
      rw [hctrl]
      simpa [Model.unrows, hstack] using (state_reconstruct s).symm
    refine ⟨rule.result, ?_, ?_⟩
    · rw [hstate]
      simpa [RowOnly.frameOutcome_nil] using m.rule_apply rule member [] (Or.inr rfl)
    · change m.RepOutcome rule.result
        (m.target rule.result, m.replacement rule.result)
      cases rule.result <;> rfl
  | four i x y z w suffix matched =>
    let rule := m.table.get i
    have member : rule ∈ m.table := List.get_mem _ i
    obtain ⟨hc, hl, ht, hr⟩ := m.rule_facts rule member
    change m.window rule.top = .four x y z w at matched
    obtain ⟨hlen, hsymbols⟩ := m.window_four hl matched
    change (.inl (m.controlCode rule.control), [x, y, z, w] ++ suffix) = m.config s at encoded
    have he : (.inl (m.controlCode rule.control), m.rows rule.top ++ suffix) = m.config s := by
      simpa [hsymbols] using encoded
    obtain ⟨hctrl, hstack, hcanonical⟩ :=
      m.source_decode s bounded rule.control hc rule.top ht suffix he
    have hstate : s = rule.control.state (rule.top ++ m.unrows suffix) := by
      rw [hctrl, ← hstack]
      exact (state_reconstruct s).symm
    refine ⟨RowOnly.frameOutcome rule.result (m.unrows suffix), ?_, ?_⟩
    · rw [hstate]
      exact m.rule_apply rule member (m.unrows suffix) (Or.inl hlen)
    · change m.RepOutcome (RowOnly.frameOutcome rule.result (m.unrows suffix))
        (m.target rule.result, m.replacement rule.result ++ suffix)
      cases rule.result with
      | next u =>
        change (.inl (m.controlCode u.control), m.rows u.ahead ++ suffix) =
          m.config (RowOnly.frameState u (m.unrows suffix))
        calc
          _ = (.inl (m.controlCode u.control),
              m.rows u.ahead ++ m.rows (m.unrows suffix)) :=
            congrArg (fun tail =>
              ((Sum.inl (m.controlCode u.control) : WindowPushdown.Outcome m.controls.length 2),
                m.rows u.ahead ++ tail))
              hcanonical
          _ = _ := by
            simp [Model.config, RowOnly.frameState, RowOnly.State.control,
              Model.rows, List.map_append]
      | halted => rfl
      | column => rfl

theorem Model.window_cases (m : Model) (top : List RowOnly.Row) (h : top.length ≤ 4) :
    (∃ bound, m.window top = .short (m.rows top) bound) ∨
    ∃ x y z w, m.rows top = [x, y, z, w] ∧ m.window top = .four x y z w := by
  cases top with
  | nil => exact .inl ⟨by simp [Model.rows], rfl⟩
  | cons a rest =>
    cases rest with
    | nil => exact .inl ⟨by simp [Model.rows], rfl⟩
    | cons b rest =>
      cases rest with
      | nil => exact .inl ⟨by simp [Model.rows], rfl⟩
      | cons c rest =>
        cases rest with
        | nil => exact .inl ⟨by simp [Model.rows], rfl⟩
        | cons d rest =>
          have hr : rest = [] := by
            apply List.length_eq_zero_iff.mp
            simp only [List.length_cons] at h
            omega
          subst rest
          exact .inr ⟨m.rowCode a, m.rowCode b, m.rowCode c, m.rowCode d, rfl, rfl⟩

theorem Model.config_state (m : Model) (c : RowOnly.Control) (top : List RowOnly.Row) :
    m.config (c.state top) = (.inl (m.controlCode c), m.rows top) := by
  cases c
  rfl

theorem Model.rule_fires (m : Model) (i : Fin m.table.length) (suffix : List RowOnly.Row)
    (bottom : (m.table.get i).top.length = 4 ∨ suffix = []) :
    ∃ cfg, WindowPushdown.WindowStep m.rules
      (m.config ((m.table.get i).control.state ((m.table.get i).top ++ suffix))) cfg ∧
      m.RepOutcome (RowOnly.frameOutcome (m.table.get i).result suffix) cfg := by
  let rule := m.table.get i
  have hl := (m.rule_facts rule (List.get_mem _ i)).2.1
  rcases m.window_cases rule.top hl with ⟨bound, matched⟩ | ⟨x, y, z, w, htop, matched⟩
  · have hs := (m.window_short matched).1
    have hn : rule.top.length ≠ 4 := by omega
    have ht : suffix = [] := bottom.resolve_left hn
    subst suffix
    refine ⟨(m.target rule.result, m.replacement rule.result), ?_, ?_⟩
    · have hstep := WindowPushdown.WindowStep.short (rules := m.rules) i
        (m.rows rule.top) bound matched
      change WindowPushdown.WindowStep m.rules
        (.inl (m.controlCode rule.control), m.rows rule.top)
        (m.target rule.result, m.replacement rule.result) at hstep
      simpa only [List.append_nil, Model.config_state] using hstep
    · change m.RepOutcome (RowOnly.frameOutcome rule.result [])
        (m.target rule.result, m.replacement rule.result)
      rw [RowOnly.frameOutcome_nil]
      cases rule.result <;> rfl
  · refine ⟨(m.target rule.result, m.replacement rule.result ++ m.rows suffix), ?_, ?_⟩
    · have hstep := WindowPushdown.WindowStep.four (rules := m.rules)
        i x y z w (m.rows suffix) matched
      change WindowPushdown.WindowStep m.rules
        (.inl (m.controlCode rule.control), [x, y, z, w] ++ m.rows suffix)
        (m.target rule.result, m.replacement rule.result ++ m.rows suffix) at hstep
      rw [← htop] at hstep
      change WindowPushdown.WindowStep m.rules
        (.inl (m.controlCode rule.control), m.rows (rule.top ++ suffix))
        (m.target rule.result, m.replacement rule.result ++ m.rows suffix)
      simpa only [Model.rows, List.map_append] using hstep
    · change m.RepOutcome (RowOnly.frameOutcome rule.result suffix)
        (m.target rule.result, m.replacement rule.result ++ m.rows suffix)
      cases rule.result <;>
        simp [Model.RepOutcome, Model.target, Model.replacement, Model.config,
          RowOnly.frameOutcome, RowOnly.frameState, RowOnly.State.control,
          Model.rows, List.map_append]

/-- Every application of the existing RowOnly table has an actual translated
window rule, including complete short stacks and four-symbol framed stacks. -/
theorem Model.transition_complete (m : Model) {s out}
    (h : RowOnly.RuleApplies m.seed m.height m.bound s out) :
    ∃ cfg, WindowPushdown.WindowStep m.rules (m.config s) cfg ∧ m.RepOutcome out cfg := by
  obtain ⟨c, top, suffix, member, bottom, rfl, rfl⟩ := h
  obtain ⟨i, hi⟩ := List.get_of_mem member
  change m.table.get i = RowOnly.WindowRule.mk c top (RowOnly.step m.seed (c.state top)) at hi
  have hb : (m.table.get i).top.length = 4 ∨ suffix = [] := by
    simpa only [hi] using bottom
  have hf := m.rule_fires i suffix hb
  simpa only [hi] using hf

def terminalOutcome (terminal : Fin 2) : RowOnly.Outcome :=
  if terminal.val = 0 then .halted else .column

theorem Model.rep_target (m : Model) (out : RowOnly.Outcome) (cfg)
    (h : m.RepOutcome out cfg) : cfg.1 = m.target out := by
  cases out with
  | next s => change cfg = m.config s at h; subst cfg; rfl
  | halted => exact h
  | column => exact h

theorem Model.terminal_target (m : Model) (terminal : Fin 2) :
    m.target (terminalOutcome terminal) = .inr terminal := by
  by_cases hz : terminal.val = 0
  · have he : terminal = ⟨0, by decide⟩ := Fin.ext hz
    subst terminal
    rfl
  · have he : terminal = ⟨1, by decide⟩ := by
      apply Fin.ext
      change terminal.val = 1
      have := terminal.isLt
      omega
    subst terminal
    rfl

theorem window_terminal_no_step {a c t r : Nat}
    (rules : Fin r → WindowPushdown.WindowRule a c t) {s u}
    (h : WindowPushdown.WindowStep rules s u) (terminal : Fin t) :
    s.1 ≠ .inr terminal := by
  cases h <;> simp

theorem Model.continuing_complete (m : Model) (initial : RowOnly.State)
    (bounded : RowOnly.Bounded m.seed m.height m.bound initial) {s}
    (h : RowOnly.Reaches m.seed initial s) :
    WindowPushdown.Reach (WindowPushdown.WindowStep m.rules) (m.config initial) (m.config s) := by
  induction h with
  | refl => exact .refl
  | @next t u hreach hstep ih =>
    have hb := RowOnly.reaches_bound m.seed m.bound_large m.cell_bound bounded hreach
    have ha := RowOnly.rule_applies_complete m.seed hb
    rw [hstep] at ha
    obtain ⟨cfg, hs, hr⟩ := m.transition_complete ha
    change cfg = m.config u at hr
    subst cfg
    exact .next ih hs

def Model.Sound (m : Model) (initial : RowOnly.State)
    (cfg : WindowPushdown.Configuration (WindowPushdown.Outcome m.controls.length 2)
      (Fin m.alphabet.length)) : Prop :=
  (∃ s, RowOnly.Reaches m.seed initial s ∧
    RowOnly.Bounded m.seed m.height m.bound s ∧ cfg = m.config s) ∨
  ∃ terminal : Fin 2, cfg.1 = .inr terminal ∧
    RowOnly.Stops m.seed initial (terminalOutcome terminal)

theorem Model.reach_sound (m : Model) (initial : RowOnly.State)
    (bounded : RowOnly.Bounded m.seed m.height m.bound initial) {cfg}
    (h : WindowPushdown.Reach (WindowPushdown.WindowStep m.rules) (m.config initial) cfg) :
    m.Sound initial cfg := by
  induction h with
  | refl => exact .inl ⟨initial, .refl _, bounded, rfl⟩
  | next _ hs ih =>
    rcases ih with ⟨s, hr, hb, he⟩ | ⟨terminal, he, _⟩
    · obtain ⟨out, ha, hrep⟩ := m.transition_sound s hb hs he
      have hstep := RowOnly.rule_applies_sound m.seed ha
      cases out with
      | next u =>
        exact .inl ⟨u, .next hr hstep,
          RowOnly.step_bound m.seed m.bound_large m.cell_bound hb hstep, hrep⟩
      | halted => exact .inr ⟨⟨0, by decide⟩, hrep, s, hr, hstep⟩
      | column => exact .inr ⟨⟨1, by decide⟩, hrep, s, hr, hstep⟩
    · exact False.elim (window_terminal_no_step m.rules hs terminal he)

theorem Model.window_stops_iff (m : Model) (initial : RowOnly.State)
    (bounded : RowOnly.Bounded m.seed m.height m.bound initial) (terminal : Fin 2) :
    (∃ stack, WindowPushdown.Reach (WindowPushdown.WindowStep m.rules)
      (m.config initial) (.inr terminal, stack)) ↔
    RowOnly.Stops m.seed initial (terminalOutcome terminal) := by
  constructor
  · rintro ⟨stack, h⟩
    rcases m.reach_sound initial bounded h with ⟨s, _, _, he⟩ | ⟨k, he, hs⟩
    · have hc := congrArg Prod.fst he
      simp [Model.config] at hc
    · have hk : terminal = k := Sum.inr.inj he
      subst k
      exact hs
  · rintro ⟨s, hr, hstep⟩
    have hb := RowOnly.reaches_bound m.seed m.bound_large m.cell_bound bounded hr
    have ha := RowOnly.rule_applies_complete m.seed hb
    rw [hstep] at ha
    obtain ⟨⟨q, stack⟩, hs, hrep⟩ := m.transition_complete ha
    have hq : q = .inr terminal := (m.rep_target _ _ hrep).trans (m.terminal_target terminal)
    subst q
    exact ⟨stack, .next (m.continuing_complete initial bounded hr) hs⟩

/-- The desired bridge: RowOnly's real generated finite table, followed by
WindowPushdown's one-symbol compilation, preserves halt/first-column reachability. -/
theorem Model.pushdown_stops_iff (m : Model) (initial : RowOnly.State)
    (bounded : RowOnly.Bounded m.seed m.height m.bound initial) (terminal : Fin 2) :
    (∃ stack, WindowPushdown.Reach
      (WindowPushdown.PushStep (fun i => (m.rules i).macro))
      (WindowPushdown.lift (WindowPushdown.encodeConfig (m.config initial)))
      (.base (.inr terminal), stack)) ↔
    RowOnly.Stops m.seed initial (terminalOutcome terminal) := by
  rw [WindowPushdown.window_terminal_reachability_iff]
  exact m.window_stops_iff initial bounded terminal

def finiteModel (width height : Nat) (cells : List Nat)
    (hw : 0 < width) (hh : 0 < height) : Model where
  seed := RowOnly.finiteSeed width cells
  height := height
  bound := RowOnly.seedBound cells
  width_pos := hw
  height_pos := hh
  bound_large := by simp [RowOnly.seedBound]
  cell_bound := fun i _ j => RowOnly.finiteSeed_cell_bound width cells i j

/-- For any nonempty finite seed, outcome 0 is halt and outcome 1 is the first
column insertion. Both directions use the actual finite-seed rule table. -/
theorem finite_seed_pushdown_stops_iff (width height : Nat) (cells : List Nat)
    (hw : 0 < width) (hh : 0 < height) (terminal : Fin 2) :
    let m := finiteModel width height cells hw hh
    (∃ stack, WindowPushdown.Reach
      (WindowPushdown.PushStep (fun i => (m.rules i).macro))
      (WindowPushdown.lift (WindowPushdown.encodeConfig
        (m.config (RowOnly.initial m.seed height))))
      (.base (.inr terminal), stack)) ↔
    RowOnly.Stops (RowOnly.finiteSeed width cells)
      (RowOnly.initial (RowOnly.finiteSeed width cells) height) (terminalOutcome terminal) := by
  dsimp only
  let m := finiteModel width height cells hw hh
  exact m.pushdown_stops_iff (RowOnly.initial m.seed m.height) m.initial_bounded terminal

/-- The same bridge stated directly for RowOnly.RuleStops over its generated
table; this is not a separately postulated window-machine equivalence. -/
theorem finite_seed_table_pushdown_iff (width height : Nat) (cells : List Nat)
    (hw : 0 < width) (hh : 0 < height) (terminal : Fin 2) :
    let m := finiteModel width height cells hw hh
    (∃ stack, WindowPushdown.Reach
      (WindowPushdown.PushStep (fun i => (m.rules i).macro))
      (WindowPushdown.lift (WindowPushdown.encodeConfig
        (m.config (RowOnly.initial m.seed height))))
      (.base (.inr terminal), stack)) ↔
    RowOnly.RuleStops (RowOnly.finiteSeed width cells) height (RowOnly.seedBound cells)
      (RowOnly.initial (RowOnly.finiteSeed width cells) height) (terminalOutcome terminal) := by
  dsimp only
  exact (finite_seed_pushdown_stops_iff width height cells hw hh terminal).trans
    (RowOnly.finite_seed_rule_stops_iff width height cells hw hh (terminalOutcome terminal)).symm

theorem finite_seed_halt_iff (width height : Nat) (cells : List Nat)
    (hw : 0 < width) (hh : 0 < height) :
    let m := finiteModel width height cells hw hh
    (∃ stack, WindowPushdown.Reach
      (WindowPushdown.PushStep (fun i => (m.rules i).macro))
      (WindowPushdown.lift (WindowPushdown.encodeConfig
        (m.config (RowOnly.initial m.seed height))))
      (.base (.inr ⟨0, by decide⟩), stack)) ↔
    RowOnly.Stops (RowOnly.finiteSeed width cells)
      (RowOnly.initial (RowOnly.finiteSeed width cells) height) .halted :=
  finite_seed_pushdown_stops_iff width height cells hw hh ⟨0, by decide⟩

theorem finite_seed_first_column_iff (width height : Nat) (cells : List Nat)
    (hw : 0 < width) (hh : 0 < height) :
    let m := finiteModel width height cells hw hh
    (∃ stack, WindowPushdown.Reach
      (WindowPushdown.PushStep (fun i => (m.rules i).macro))
      (WindowPushdown.lift (WindowPushdown.encodeConfig
        (m.config (RowOnly.initial m.seed height))))
      (.base (.inr ⟨1, by decide⟩), stack)) ↔
    RowOnly.Stops (RowOnly.finiteSeed width cells)
      (RowOnly.initial (RowOnly.finiteSeed width cells) height) .column :=
  finite_seed_pushdown_stops_iff width height cells hw hh ⟨1, by decide⟩

end Alexandria.RowOnlyWindow
