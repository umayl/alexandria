import Init

namespace Alexandria.WindowPushdown

abbrev Outcome (controls terminals : Nat) := Sum (Fin controls) (Fin terminals)

/-- Finite rules may inspect a complete short stack, or four symbols above an
arbitrary suffix. The bottom marker is not an alphabet symbol. -/
inductive Window (alphabet : Nat) where
  | short (symbols : List (Fin alphabet)) (bound : symbols.length < 4)
  | four (a b c d : Fin alphabet)

structure WindowRule (alphabet controls terminals : Nat) where
  source : Fin controls
  window : Window alphabet
  target : Outcome controls terminals
  replacement : List (Fin alphabet)

abbrev Symbol (alphabet : Nat) := Option (Fin alphabet)

def encode {a : Nat} (s : List (Fin a)) : List (Symbol a) :=
  s.map some ++ [none]

def Window.input {a : Nat} : Window a → List (Symbol a)
  | .short s _ => encode s
  | .four a b c d => [some a, some b, some c, some d]

def Window.output {a : Nat} (w : Window a) (s : List (Fin a)) : List (Symbol a) :=
  match w with
  | .short _ _ => encode s
  | .four _ _ _ _ => s.map some

theorem Window.input_nonempty {a : Nat} (w : Window a) : w.input ≠ [] := by
  cases w <;> simp [Window.input, encode]

theorem Window.input_bound {a : Nat} (w : Window a) : w.input.length ≤ 4 := by
  cases w with
  | short s h => simp [Window.input, encode]; omega
  | four a b c d => simp [Window.input]

/-- A bounded nonempty prefix rewrite. This layer also applies to windows of
other fixed widths; here the bound is four. -/
structure MacroRule (symbol : Type) (controls terminals : Nat) where
  source : Fin controls
  target : Outcome controls terminals
  input : List symbol
  output : List symbol
  nonempty : input ≠ []
  bound : input.length ≤ 4

def WindowRule.macro {a c t : Nat} (r : WindowRule a c t) :
    MacroRule (Symbol a) c t :=
  ⟨r.source, r.target, r.window.input, r.window.output r.replacement,
    r.window.input_nonempty, r.window.input_bound⟩

abbrev Configuration (control symbol : Type) := control × List symbol

inductive Reach {state : Type} (step : state → state → Prop) (initial : state) :
    state → Prop where
  | refl : Reach step initial initial
  | next {s u} : Reach step initial s → step s u → Reach step initial u

theorem Reach.trans {state : Type} {step : state → state → Prop} {s u v : state}
    (h : Reach step s u) (k : Reach step u v) : Reach step s v := by
  induction k with
  | refl => exact h
  | next _ e ih => exact .next ih e

variable {S : Type} {c t r : Nat}

inductive MacroStep (rules : Fin r → MacroRule S c t) :
    Configuration (Outcome c t) S → Configuration (Outcome c t) S → Prop where
  | fire (i : Fin r) (suffix : List S) :
      MacroStep rules (.inl (rules i).source, (rules i).input ++ suffix)
        ((rules i).target, (rules i).output ++ suffix)

/-- Intermediate controls are private to a rule and to a consumed-prefix
length. Even unused controls belong to an explicitly finite type. -/
inductive Control (c t r : Nat) where
  | base : Outcome c t → Control c t r
  | scan : Fin r → Fin 5 → Control c t r
  deriving DecidableEq

structure PushRule (control symbol : Type) where
  source : control
  top : symbol
  target : control
  replacement : List symbol

def stage (rules : Fin r → MacroRule S c t) (i : Fin r) (n : Fin 5) :
    Control c t r :=
  if n.val = 0 then .base (.inl (rules i).source) else .scan i n

/-- A finite, executable family of ordinary one-symbol rules (five slots per
window rule). A final matched symbol is rewritten, not popped in advance.
Thus an empty logical stack still has its bottom-marker rewrite anchor. -/
def compiled (rules : Fin r → MacroRule S c t) (i : Fin r) (n : Fin 5) :
    Option (PushRule (Control c t r) S) :=
  if h : n.val < (rules i).input.length then
    match (rules i).input.drop n.val with
    | [] => none
    | x :: rest =>
      if rest.isEmpty then
        some ⟨stage rules i n, x, .base (rules i).target, (rules i).output⟩
      else
        some ⟨stage rules i n, x, .scan i ⟨n.val + 1, by
          have := (rules i).bound
          omega⟩, []⟩
  else none

inductive PushStep (rules : Fin r → MacroRule S c t) :
    Configuration (Control c t r) S → Configuration (Control c t r) S → Prop where
  | fire (i : Fin r) (n : Fin 5) (p : PushRule (Control c t r) S)
      (present : compiled rules i n = some p) (suffix : List S) :
      PushStep rules (p.source, p.top :: suffix)
        (p.target, p.replacement ++ suffix)

/-- An explicit finite ordinary rule table, not an infinite rule schema. -/
def compiledTable (rules : Fin r → MacroRule S c t) :
    List (PushRule (Control c t r) S) :=
  (List.finRange r).flatMap fun i =>
    (List.finRange 5).filterMap (compiled rules i)

theorem mem_compiledTable (rules : Fin r → MacroRule S c t)
    (p : PushRule (Control c t r) S) :
    p ∈ compiledTable rules ↔ ∃ i n, compiled rules i n = some p := by
  simp [compiledTable, List.mem_flatMap, List.mem_filterMap, List.mem_finRange]

theorem pushStep_table_iff (rules : Fin r → MacroRule S c t) (s u) :
    PushStep rules s u ↔ ∃ p ∈ compiledTable rules, ∃ suffix,
      s = (p.source, p.top :: suffix) ∧
      u = (p.target, p.replacement ++ suffix) := by
  constructor
  · intro h
    cases h with
    | fire i n p hp suffix =>
      exact ⟨p, (mem_compiledTable rules p).mpr ⟨i, n, hp⟩, suffix, rfl, rfl⟩
  · rintro ⟨p, hp, suffix, rfl, rfl⟩
    obtain ⟨i, n, hn⟩ := (mem_compiledTable rules p).mp hp
    exact .fire i n p hn suffix

private theorem compiled_source (rules : Fin r → MacroRule S c t)
    (i : Fin r) (n : Fin 5) (p : PushRule (Control c t r) S)
    (h : compiled rules i n = some p) : p.source = stage rules i n := by
  unfold compiled at h
  split at h
  · split at h
    · contradiction
    · split at h <;> cases h <;> rfl
  · contradiction

theorem terminal_has_no_step (rules : Fin r → MacroRule S c t)
    {s u} (h : PushStep rules s u) (terminal : Fin t) :
    s.1 ≠ .base (.inr terminal) := by
  cases h with
  | fire i n p present suffix =>
    change p.source ≠ .base (.inr terminal)
    rw [compiled_source rules i n p present]
    by_cases hz : n.val = 0 <;> simp [stage, hz]

def Control.all (c t r : Nat) : List (Control c t r) :=
  (List.finRange c).map (fun q => .base (.inl q)) ++
  (List.finRange t).map (fun q => .base (.inr q)) ++
  (List.finRange r).flatMap (fun i => (List.finRange 5).map (.scan i))

theorem Control.mem_all (q : Control c t r) : q ∈ Control.all c t r := by
  cases q with
  | base q => cases q <;> simp [Control.all, List.mem_map, List.mem_finRange]
  | scan i n =>
    simp [Control.all, List.mem_flatMap, List.mem_map, List.mem_finRange]

def lift (s : Configuration (Outcome c t) S) : Configuration (Control c t r) S :=
  (.base s.1, s.2)

/-- A scan remembers the genuinely reachable source stack by reattaching only
the symbols already checked. Unchecked symbols need not match the rule. -/
inductive Good (rules : Fin r → MacroRule S c t)
    (initial : Configuration (Outcome c t) S) :
    Configuration (Control c t r) S → Prop where
  | base {q s} : Reach (MacroStep rules) initial (q, s) →
      Good rules initial (.base q, s)
  | scan (i : Fin r) (n : Fin 5) (stack : List S)
      (positive : 0 < n.val) (proper : n.val < (rules i).input.length)
      (reachable : Reach (MacroStep rules) initial
        (.inl (rules i).source, (rules i).input.take n.val ++ stack)) :
      Good rules initial (.scan i n, stack)

private theorem source_good (rules : Fin r → MacroRule S c t)
    (initial : Configuration (Outcome c t) S) (i : Fin r) (n : Fin 5)
    (stack : List S) (h : Good rules initial (stage rules i n, stack)) :
    Reach (MacroStep rules) initial
      (.inl (rules i).source, (rules i).input.take n.val ++ stack) := by
  by_cases hz : n.val = 0
  · simp only [stage, hz, ite_eq_left] at h
    cases h with
    | base hr => simpa [hz] using hr
  · simp only [stage, hz] at h
    cases h with
    | scan _ _ stack _ _ hr => exact hr

private theorem take_drop_next (word : List S) (n : Nat) (x : S) (rest : List S)
    (h : word.drop n = x :: rest) :
    word.take (n + 1) = word.take n ++ [x] ∧ word.drop (n + 1) = rest := by
  induction word generalizing n with
  | nil => simp at h
  | cons y ys ih =>
    cases n with
    | zero =>
      simp only [List.drop_zero, List.cons.injEq] at h
      rcases h with ⟨rfl, rfl⟩
      simp
    | succ n =>
      simp only [List.drop_succ_cons] at h
      obtain ⟨ht, hd⟩ := ih n h
      constructor
      · simp [List.take_succ_cons, ht]
      · simpa [List.drop_succ_cons] using hd

theorem good_preserved (rules : Fin r → MacroRule S c t)
    (initial : Configuration (Outcome c t) S) {s u}
    (good : Good rules initial s) (step : PushStep rules s u) :
    Good rules initial u := by
  cases step with
  | fire i n p present suffix =>
    by_cases hn : n.val < (rules i).input.length
    · cases he : (rules i).input.drop n.val with
      | nil => simp [compiled, hn, he] at present
      | cons x rest =>
        cases rest with
        | nil =>
          simp [compiled, hn, he] at present
          cases present
          have hr := source_good rules initial i n (x :: suffix) good
          have hw := List.take_append_drop n.val (rules i).input
          rw [he] at hw
          have hs : (rules i).input.take n.val ++ x :: suffix =
              (rules i).input ++ suffix := by
            calc
              _ = ((rules i).input.take n.val ++ [x]) ++ suffix := by
                simp [List.append_assoc]
              _ = _ := congrArg (fun w => w ++ suffix) hw
          rw [hs] at hr
          exact .base (.next hr (.fire i suffix))
        | cons y rest =>
          simp [compiled, hn, he] at present
          cases present
          have hr := source_good rules initial i n (x :: suffix) good
          obtain ⟨ht, _⟩ := take_drop_next (rules i).input n.val x (y :: rest) he
          have hl := congrArg List.length he
          simp only [List.length_drop, List.length_cons] at hl
          refine Good.scan i ⟨n.val + 1, by have := (rules i).bound; omega⟩
            suffix (by change 0 < n.val + 1; omega)
            (by change n.val + 1 < (rules i).input.length; omega) ?_
          simpa [ht, List.append_assoc] using hr
    · simp [compiled, hn] at present

theorem reachable_good (rules : Fin r → MacroRule S c t)
    (initial : Configuration (Outcome c t) S) {s}
    (h : Reach (PushStep rules) (lift initial) s) : Good rules initial s := by
  induction h with
  | refl => exact .base .refl
  | next _ hs ih => exact good_preserved rules initial ih hs

theorem compiled_sound (rules : Fin r → MacroRule S c t)
    (initial final : Configuration (Outcome c t) S)
    (h : Reach (PushStep rules) (lift initial) (lift final)) :
    Reach (MacroStep rules) initial final := by
  have hg := reachable_good rules initial h
  cases final with
  | mk q stack =>
    cases hg with
    | base hr => exact hr

private theorem scan_complete (rules : Fin r → MacroRule S c t)
    (i : Fin r) (suffix remaining : List S) (n : Fin 5)
    (hd : (rules i).input.drop n.val = remaining)
    (hn : n.val < (rules i).input.length) :
    Reach (PushStep rules) (stage rules i n, remaining ++ suffix)
      (.base (rules i).target, (rules i).output ++ suffix) := by
  induction remaining generalizing n with
  | nil =>
    have hlen := congrArg List.length hd
    simp only [List.length_drop, List.length_nil] at hlen
    omega
  | cons x rest ih =>
    cases rest with
    | nil =>
      exact .next .refl (.fire i n
        ⟨stage rules i n, x, .base (rules i).target, (rules i).output⟩
        (by simp [compiled, hn, hd]) suffix)
    | cons y rest =>
      have hlen := congrArg List.length hd
      simp only [List.length_drop, List.length_cons] at hlen
      have hb : n.val + 1 < 5 := by have := (rules i).bound; omega
      let nn : Fin 5 := ⟨n.val + 1, hb⟩
      obtain ⟨_, hdnext⟩ := take_drop_next (rules i).input n.val x (y :: rest) hd
      have hnnext : nn.val < (rules i).input.length := by
        change n.val + 1 < (rules i).input.length
        omega
      have hs : stage rules i nn = .scan i nn := by
        simp [stage, nn]
      have first : Reach (PushStep rules)
          (stage rules i n, (x :: y :: rest) ++ suffix)
          (.scan i nn, (y :: rest) ++ suffix) :=
        .next .refl (.fire i n ⟨stage rules i n, x, .scan i nn, []⟩
          (by simp [compiled, hn, hd, nn]) ((y :: rest) ++ suffix))
      rw [← hs] at first
      exact first.trans (ih nn hdnext hnnext)

theorem macro_simulated (rules : Fin r → MacroRule S c t) {s u}
    (h : MacroStep rules s u) : Reach (PushStep rules) (lift s) (lift u) := by
  cases h with
  | fire i suffix =>
    have hn : 0 < (rules i).input.length :=
      List.length_pos_iff.mpr (rules i).nonempty
    simpa [lift, stage] using
      scan_complete rules i suffix (rules i).input ⟨0, by omega⟩ rfl hn

theorem compiled_complete (rules : Fin r → MacroRule S c t)
    (initial final : Configuration (Outcome c t) S)
    (h : Reach (MacroStep rules) initial final) :
    Reach (PushStep rules) (lift initial) (lift final) := by
  induction h with
  | refl => exact .refl
  | next _ hs ih => exact ih.trans (macro_simulated rules hs)

/-- Only boundary controls are observed. A failed partial match remains in
its rule's private scan controls and cannot yield a false terminal outcome. -/
theorem boundary_reachability_iff (rules : Fin r → MacroRule S c t)
    (initial final : Configuration (Outcome c t) S) :
    Reach (PushStep rules) (lift initial) (lift final) ↔
      Reach (MacroStep rules) initial final :=
  ⟨compiled_sound rules initial final, compiled_complete rules initial final⟩

theorem terminal_reachability_iff (rules : Fin r → MacroRule S c t)
    (initial : Configuration (Outcome c t) S) (terminal : Fin t) :
    (∃ stack, Reach (PushStep rules) (lift initial) (.base (.inr terminal), stack)) ↔
      ∃ stack, Reach (MacroStep rules) initial (.inr terminal, stack) := by
  constructor
  · rintro ⟨stack, h⟩
    exact ⟨stack, compiled_sound rules initial (.inr terminal, stack) h⟩
  · rintro ⟨stack, h⟩
    exact ⟨stack, compiled_complete rules initial (.inr terminal, stack) h⟩

/-- The original window machine has logical stacks with an explicit encoded
bottom. Short rules match the entire logical stack, including length zero. -/
inductive WindowStep {a c t r : Nat} (rules : Fin r → WindowRule a c t) :
    Configuration (Outcome c t) (Fin a) →
    Configuration (Outcome c t) (Fin a) → Prop where
  | short (i : Fin r) (symbols : List (Fin a)) (bound : symbols.length < 4)
      (matched : (rules i).window = .short symbols bound) :
      WindowStep rules (.inl (rules i).source, symbols)
        ((rules i).target, (rules i).replacement)
  | four (i : Fin r) (x₀ x₁ x₂ x₃ : Fin a) (suffix : List (Fin a))
      (matched : (rules i).window = .four x₀ x₁ x₂ x₃) :
      WindowStep rules (.inl (rules i).source, [x₀, x₁, x₂, x₃] ++ suffix)
        ((rules i).target, (rules i).replacement ++ suffix)

def encodeConfig {a c t : Nat} (s : Configuration (Outcome c t) (Fin a)) :
    Configuration (Outcome c t) (Symbol a) := (s.1, encode s.2)

private theorem encode_prefix {a : Nat} (front stack : List (Fin a))
    (suffix : List (Symbol a)) (h : encode stack = front.map some ++ suffix) :
    ∃ tail, stack = front ++ tail ∧ suffix = encode tail := by
  induction front generalizing stack with
  | nil => exact ⟨stack, rfl, by simpa using h.symm⟩
  | cons x xs ih =>
    cases stack with
    | nil => simp [encode] at h
    | cons y ys =>
      change some y :: encode ys = some x :: (xs.map some ++ suffix) at h
      obtain ⟨hy, hs⟩ := List.cons.inj h
      have hyx : y = x := Option.some.inj hy
      subst y
      obtain ⟨tail, ht, hf⟩ := ih ys hs
      exact ⟨tail, by simp [ht], hf⟩

private theorem encode_exact {a : Nat} (stack short : List (Fin a))
    (suffix : List (Symbol a)) (h : encode stack = encode short ++ suffix) :
    stack = short ∧ suffix = [] := by
  have hp : encode stack = short.map some ++ (none :: suffix) := by
    simpa [encode, List.append_assoc] using h
  obtain ⟨tail, hs, ht⟩ := encode_prefix short stack (none :: suffix) hp
  cases tail with
  | nil =>
    simp [encode] at ht
    exact ⟨by simpa using hs, ht⟩
  | cons x xs => simp [encode] at ht

theorem window_step_encoded {a c t r : Nat} (rules : Fin r → WindowRule a c t)
    {s u} (h : WindowStep rules s u) :
    MacroStep (fun i => (rules i).macro) (encodeConfig s) (encodeConfig u) := by
  cases h with
  | short i symbols bound matched =>
    simpa [encodeConfig, WindowRule.macro, matched, Window.input, Window.output]
      using MacroStep.fire (rules := fun i => (rules i).macro) i []
  | four i a b c d suffix matched =>
    simpa [encodeConfig, WindowRule.macro, matched, Window.input, Window.output,
      encode, List.map_append, List.append_assoc]
      using MacroStep.fire (rules := fun i => (rules i).macro) i (encode suffix)

theorem macro_step_decoded {a c t r : Nat} (rules : Fin r → WindowRule a c t)
    {physical next} (h : MacroStep (fun i => (rules i).macro) physical next)
    (logical : Configuration (Outcome c t) (Fin a))
    (encoded : physical = encodeConfig logical) :
    ∃ target, WindowStep rules logical target ∧ next = encodeConfig target := by
  cases h with
  | fire i suffix =>
    rcases logical with ⟨q, stack⟩
    obtain ⟨hq, hs⟩ := Prod.mk.inj encoded
    simp only [WindowRule.macro] at hq hs
    subst q
    cases hw : (rules i).window with
    | short symbols bound =>
      simp only [hw, Window.input] at hs
      obtain ⟨he, hf⟩ := encode_exact stack symbols suffix hs.symm
      subst stack
      subst suffix
      refine ⟨((rules i).target, (rules i).replacement),
        .short i symbols bound hw, ?_⟩
      simp [WindowRule.macro, hw, Window.output, encodeConfig]
    | four a b c d =>
      have hp : encode stack = [a, b, c, d].map some ++ suffix := by
        simpa [hw, Window.input] using hs.symm
      obtain ⟨tail, he, hf⟩ := encode_prefix [a, b, c, d] stack suffix hp
      subst stack
      subst suffix
      refine ⟨((rules i).target, (rules i).replacement ++ tail),
        .four i a b c d tail hw, ?_⟩
      simp [WindowRule.macro, hw, Window.output, encodeConfig, encode,
        List.map_append, List.append_assoc]

theorem window_reach_encoded {a c t r : Nat} (rules : Fin r → WindowRule a c t)
    {s u} (h : Reach (WindowStep rules) s u) :
    Reach (MacroStep (fun i => (rules i).macro)) (encodeConfig s) (encodeConfig u) := by
  induction h with
  | refl => exact .refl
  | next _ hs ih => exact .next ih (window_step_encoded rules hs)

theorem macro_reach_decoded {a c t r : Nat} (rules : Fin r → WindowRule a c t)
    (initial : Configuration (Outcome c t) (Fin a)) {physical}
    (h : Reach (MacroStep (fun i => (rules i).macro)) (encodeConfig initial) physical) :
    ∃ target, Reach (WindowStep rules) initial target ∧ physical = encodeConfig target := by
  induction h with
  | refl => exact ⟨initial, .refl, rfl⟩
  | next _ hs ih =>
    obtain ⟨logical, hr, he⟩ := ih
    obtain ⟨target, ht, hf⟩ := macro_step_decoded rules hs logical he
    exact ⟨target, .next hr ht, hf⟩

private theorem proper_take {a : Nat} (w : Window a) (n : Nat)
    (h : n < w.input.length) :
    ∃ symbols : List (Fin a), w.input.take n = symbols.map some := by
  cases w with
  | short symbols bound =>
    simp only [Window.input, encode, List.length_append, List.length_map,
      List.length_singleton] at h
    refine ⟨symbols.take n, ?_⟩
    change (symbols.map some ++ [none]).take n = (symbols.take n).map some
    rw [List.take_append_of_le_length (by simp; omega)]
    exact List.map_take.symm
  | four x₀ x₁ x₂ x₃ =>
    refine ⟨[x₀, x₁, x₂, x₃].take n, ?_⟩
    change ([x₀, x₁, x₂, x₃].map some).take n =
      ([x₀, x₁, x₂, x₃].take n).map some
    exact List.map_take.symm

/-- The marker is permanent even during unsuccessful partial matches: every
reachable physical stack is a list of alphabet symbols followed by one bottom.
In particular the physical stack is never empty. -/
theorem reachable_stack_encoded {a c t r : Nat} (rules : Fin r → WindowRule a c t)
    (initial : Configuration (Outcome c t) (Fin a)) {physical}
    (h : Reach (PushStep (fun i => (rules i).macro))
      (lift (encodeConfig initial)) physical) :
    ∃ stack : List (Fin a), physical.2 = encode stack := by
  have hg := reachable_good (fun i => (rules i).macro) (encodeConfig initial) h
  cases hg with
  | base hr =>
    obtain ⟨target, _, he⟩ := macro_reach_decoded rules initial hr
    exact ⟨target.2, congrArg Prod.snd he⟩
  | scan i n stack positive proper hr =>
    obtain ⟨target, _, he⟩ := macro_reach_decoded rules initial hr
    have hs := congrArg Prod.snd he
    obtain ⟨front, hf⟩ := proper_take (rules i).window n.val proper
    change (rules i).window.input.take n.val ++ stack = encode target.2 at hs
    rw [hf] at hs
    obtain ⟨tail, _, ht⟩ := encode_prefix front target.2 stack hs.symm
    exact ⟨tail, ht⟩

theorem reachable_stack_nonempty {a c t r : Nat} (rules : Fin r → WindowRule a c t)
    (initial : Configuration (Outcome c t) (Fin a)) {physical}
    (h : Reach (PushStep (fun i => (rules i).macro))
      (lift (encodeConfig initial)) physical) : physical.2 ≠ [] := by
  obtain ⟨stack, hs⟩ := reachable_stack_encoded rules initial h
  simp [hs, encode]

/-- Effective reduction from the original finite window machine to the
ordinary finite one-symbol system, for each terminal outcome separately.
This theorem is a reduction, not a pushdown reachability decision algorithm. -/
theorem window_terminal_reachability_iff {a c t r : Nat}
    (rules : Fin r → WindowRule a c t)
    (initial : Configuration (Outcome c t) (Fin a)) (terminal : Fin t) :
    (∃ stack, Reach (PushStep (fun i => (rules i).macro))
      (lift (encodeConfig initial)) (.base (.inr terminal), stack)) ↔
    ∃ stack, Reach (WindowStep rules) initial (.inr terminal, stack) := by
  rw [terminal_reachability_iff]
  constructor
  · rintro ⟨stack, h⟩
    obtain ⟨⟨q, logical⟩, hr, he⟩ := macro_reach_decoded rules initial h
    have hq : Sum.inr terminal = q := congrArg Prod.fst he
    subst q
    exact ⟨logical, hr⟩
  · rintro ⟨stack, h⟩
    exact ⟨encode stack, window_reach_encoded rules h⟩

/-- The zero-length top needs no epsilon push: rewrite the bottom itself.
This also allows an empty replacement without losing that marker. -/
theorem empty_top_simulated {a c t r : Nat} (rules : Fin r → WindowRule a c t)
    (i : Fin r) (matched : (rules i).window = .short [] (by simp)) :
    Reach (PushStep (fun i => (rules i).macro))
      (.base (.inl (rules i).source), [none])
      (.base (rules i).target, encode (rules i).replacement) := by
  simpa [lift, encodeConfig, encode] using
    macro_simulated (fun i => (rules i).macro)
      (window_step_encoded rules (WindowStep.short i [] (by simp) matched))

/-- Four-symbol rewriting preserves every deep suffix, with its order and
bottom marker unchanged, independently of the replacement length. -/
theorem four_top_simulated {a c t r : Nat} (rules : Fin r → WindowRule a c t)
    (i : Fin r) (x₀ x₁ x₂ x₃ : Fin a) (suffix : List (Fin a))
    (matched : (rules i).window = .four x₀ x₁ x₂ x₃) :
    Reach (PushStep (fun i => (rules i).macro))
      (.base (.inl (rules i).source), encode ([x₀, x₁, x₂, x₃] ++ suffix))
      (.base (rules i).target, encode ((rules i).replacement ++ suffix)) := by
  exact macro_simulated (fun i => (rules i).macro)
    (window_step_encoded rules (WindowStep.four i x₀ x₁ x₂ x₃ suffix matched))

end Alexandria.WindowPushdown
