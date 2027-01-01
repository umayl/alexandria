import Init

/-!
An executable, bounded reachability search for pushdown systems.
Rules replace the top stack symbol by a finite word, whose head is the new top.

Finite pop-summary saturation below decides unbounded reachability to an empty
stack.  A marked-stack reduction also decides whether a target control is
reachable with any stack.  Exact reachability of an arbitrary target
configuration is characterized by bounded searches but not decided here.
-/

namespace Pushdown

structure Rule (Control Alphabet : Type) where
  source : Control
  top : Alphabet
  target : Control
  push : List Alphabet

structure Config (Control Alphabet : Type) where
  control : Control
  stack : List Alphabet
  deriving DecidableEq

structure System (Control Alphabet : Type) where
  rules : List (Rule Control Alphabet)

variable {Control Alphabet : Type} [DecidableEq Control] [DecidableEq Alphabet]

def Rule.apply (r : Rule Control Alphabet) (c : Config Control Alphabet) :
    Option (Config Control Alphabet) :=
  match c.stack with
  | [] => none
  | a :: rest =>
    if c.control = r.source ∧ a = r.top then
      some ⟨r.target, r.push ++ rest⟩
    else none

def successors (s : System Control Alphabet) (c : Config Control Alphabet) :
    List (Config Control Alphabet) :=
  s.rules.filterMap (fun r => r.apply c)

def Step (s : System Control Alphabet) (c d : Config Control Alphabet) : Prop :=
  ∃ r ∈ s.rules, r.apply c = some d

theorem mem_successors_iff (s : System Control Alphabet) (c d : Config Control Alphabet) :
    d ∈ successors s c ↔ Step s c d := by
  simp [successors, Step]

theorem step_iff (s : System Control Alphabet) (c d : Config Control Alphabet) :
    Step s c d ↔
      ∃ r ∈ s.rules, ∃ rest, c.control = r.source ∧ c.stack = r.top :: rest ∧
        d = ⟨r.target, r.push ++ rest⟩ := by
  constructor
  · rintro ⟨r, hr, happly⟩
    cases hstack : c.stack with
    | nil => simp [Rule.apply, hstack] at happly
    | cons a rest =>
      by_cases hm : c.control = r.source ∧ a = r.top
      · have hd : (⟨r.target, r.push ++ rest⟩ : Config Control Alphabet) = d := by
          simpa [Rule.apply, hstack, hm] using happly
        exact ⟨r, hr, rest, hm.1, by simp [hm.2], hd.symm⟩
      · simp [Rule.apply, hstack, hm] at happly
  · rintro ⟨r, hr, rest, hc, hstack, rfl⟩
    exact ⟨r, hr, by simp [Rule.apply, hstack, hc]⟩

inductive Reach (s : System Control Alphabet) : Config Control Alphabet →
    Config Control Alphabet → Prop where
  | refl (c) : Reach s c c
  | cons {c d e} : Step s c d → Reach s d e → Reach s c e

def search (s : System Control Alphabet) : Nat → Config Control Alphabet →
    List (Config Control Alphabet)
  | 0, c => [c]
  | n + 1, c => c :: (successors s c).flatMap (search s n)

inductive Within (s : System Control Alphabet) : Nat → Config Control Alphabet →
    Config Control Alphabet → Prop where
  | zero (n c) : Within s n c c
  | step {n c d e} : Step s c d → Within s n d e → Within s (n + 1) c e

theorem mem_search_iff (s : System Control Alphabet) (n : Nat)
    (c d : Config Control Alphabet) : d ∈ search s n c ↔ Within s n c d := by
  induction n generalizing c with
  | zero =>
    simp only [search, List.mem_singleton]
    constructor
    · intro h
      subst d
      exact Within.zero 0 c
    · intro h
      cases h with
      | zero => rfl
  | succ n ih =>
    simp only [search, List.mem_cons, List.mem_flatMap, mem_successors_iff, ih]
    constructor
    · intro h
      rcases h with h | ⟨e, hs, hw⟩
      · subst d
        exact Within.zero _ c
      · exact Within.step hs hw
    · intro h
      cases h with
      | zero => exact Or.inl rfl
      | step hs hw => exact Or.inr ⟨_, hs, hw⟩

def boundedReachable (s : System Control Alphabet) (n : Nat)
    (c d : Config Control Alphabet) : Bool :=
  decide (d ∈ search s n c)

theorem boundedReachable_iff (s : System Control Alphabet) (n : Nat)
    (c d : Config Control Alphabet) :
    boundedReachable s n c d = true ↔ Within s n c d := by
  simp [boundedReachable, mem_search_iff]

theorem within_reach {s : System Control Alphabet} {n : Nat}
    {c d : Config Control Alphabet} (h : Within s n c d) : Reach s c d := by
  induction h with
  | zero => exact Reach.refl _
  | step hs _ ih => exact Reach.cons hs ih

theorem Reach.snoc {s : System Control Alphabet} {c d e : Config Control Alphabet}
    (h : Reach s c d) (hs : Step s d e) : Reach s c e := by
  induction h with
  | refl => exact Reach.cons hs (Reach.refl _)
  | cons hstep _ ih => exact Reach.cons hstep (ih hs)

theorem reach_exists_within {s : System Control Alphabet}
    {c d : Config Control Alphabet} (h : Reach s c d) : ∃ n, Within s n c d := by
  induction h with
  | refl c => exact ⟨0, Within.zero 0 c⟩
  | cons hs _ ih =>
    obtain ⟨n, hn⟩ := ih
    exact ⟨n + 1, Within.step hs hn⟩

theorem reach_iff_exists_mem_search (s : System Control Alphabet)
    (c d : Config Control Alphabet) :
    Reach s c d ↔ ∃ n, d ∈ search s n c := by
  constructor
  · intro h
    obtain ⟨n, hn⟩ := reach_exists_within h
    exact ⟨n, (mem_search_iff s n c d).2 hn⟩
  · rintro ⟨n, hn⟩
    exact within_reach ((mem_search_iff s n c d).1 hn)

def appendStack (c : Config Control Alphabet) (suffix : List Alphabet) :
    Config Control Alphabet :=
  ⟨c.control, c.stack ++ suffix⟩

theorem step_appendStack {s : System Control Alphabet} {c d : Config Control Alphabet}
    (h : Step s c d) (suffix : List Alphabet) :
    Step s (appendStack c suffix) (appendStack d suffix) := by
  obtain ⟨r, hr, rest, hc, hstack, hd⟩ := (step_iff s c d).1 h
  apply (step_iff s _ _).2
  refine ⟨r, hr, rest ++ suffix, hc, ?_, ?_⟩
  · simp [appendStack, hstack]
  · simp [appendStack, hd, List.append_assoc]

theorem reach_appendStack {s : System Control Alphabet} {c d : Config Control Alphabet}
    (h : Reach s c d) (suffix : List Alphabet) :
    Reach s (appendStack c suffix) (appendStack d suffix) := by
  induction h with
  | refl => exact Reach.refl _
  | cons hs _ ih => exact Reach.cons (step_appendStack hs suffix) ih

end Pushdown

/-!
Finite pop summaries.  A summary `(p, a, q)` describes a path that consumes
exactly `a` above an otherwise untouched stack suffix.
-/
namespace Pushdown

variable {Control Alphabet : Type} [DecidableEq Control] [DecidableEq Alphabet]

structure PopSummary (Control Alphabet : Type) where
  source : Control
  symbol : Alphabet
  target : Control
  deriving DecidableEq

def PopValid (s : System Control Alphabet) (t : PopSummary Control Alphabet) : Prop :=
  Reach s ⟨t.source, [t.symbol]⟩ ⟨t.target, []⟩

def popTargets (ts : List (PopSummary Control Alphabet)) (p : Control) (a : Alphabet) :
    List Control :=
  (ts.filter (fun t => decide (t.source = p ∧ t.symbol = a))).map PopSummary.target

def wordEnds (ts : List (PopSummary Control Alphabet)) :
    Control → List Alphabet → List Control
  | p, [] => [p]
  | p, a :: rest => (popTargets ts p a).flatMap (fun q => wordEnds ts q rest)

theorem popTargets_spec (ts : List (PopSummary Control Alphabet)) (p q : Control)
    (a : Alphabet) :
    q ∈ popTargets ts p a ↔
      ∃ t ∈ ts, t.source = p ∧ t.symbol = a ∧ t.target = q := by
  simp only [popTargets, List.mem_map, List.mem_filter, decide_eq_true_eq]
  constructor
  · rintro ⟨t, ⟨ht, hp, ha⟩, hq⟩
    exact ⟨t, ht, hp, ha, hq⟩
  · rintro ⟨t, ht, hp, ha, hq⟩
    exact ⟨t, ⟨ht, hp, ha⟩, hq⟩

theorem Reach.trans {s : System Control Alphabet} {c d e : Config Control Alphabet}
    (h : Reach s c d) (h' : Reach s d e) : Reach s c e := by
  induction h with
  | refl => exact h'
  | cons hs _ ih => exact Reach.cons hs (ih h')

theorem wordEnds_sound (s : System Control Alphabet)
    (ts : List (PopSummary Control Alphabet))
    (hvalid : ∀ t ∈ ts, PopValid s t) (p q : Control) (w : List Alphabet)
    (h : q ∈ wordEnds ts p w) : Reach s ⟨p, w⟩ ⟨q, []⟩ := by
  induction w generalizing p with
  | nil =>
    simp only [wordEnds, List.mem_singleton] at h
    subst q
    exact Reach.refl _
  | cons a rest ih =>
    simp only [wordEnds, List.mem_flatMap] at h
    obtain ⟨mid, hm, hend⟩ := h
    obtain ⟨t, ht, hp, ha, hq⟩ := (popTargets_spec ts p mid a).1 hm
    have hpop := hvalid t ht
    unfold PopValid at hpop
    rw [hp, ha, hq] at hpop
    have hframe : Reach s ⟨p, a :: rest⟩ ⟨mid, rest⟩ := by
      simpa [appendStack] using reach_appendStack hpop rest
    exact hframe.trans (ih mid hend)

end Pushdown

/-!
A separate finite-universe saturation engine.  This does not by itself make
pushdown configuration reachability finite: stacks can have unbounded length.
-/
namespace FiniteSaturation

variable {α : Type} [DecidableEq α]

def Stable (f : List α → List α) (xs : List α) : Prop :=
  ∀ x ∈ f xs, x ∈ xs

instance (f : List α → List α) (xs : List α) : Decidable (Stable f xs) := by
  unfold Stable
  infer_instance

def run (f : List α → List α) : Nat → List α → List α
  | 0, xs => xs
  | n + 1, xs =>
    if Stable f xs then xs else run f n (f xs)

theorem exists_new {xs ys : List α} (h : ¬ ys ⊆ xs) :
    ∃ x, x ∈ ys ∧ x ∉ xs := by
  induction ys with
  | nil => exact False.elim (h (by simp))
  | cons y ys ih =>
    by_cases hy : y ∈ xs
    · have htail : ¬ ys ⊆ xs := by
        intro ht
        exact h (List.cons_subset.mpr ⟨hy, ht⟩)
      obtain ⟨x, hx, hn⟩ := ih htail
      exact ⟨x, by simp [hx], hn⟩
    · exact ⟨y, by simp, hy⟩

theorem nodup_length_le_of_subset {xs ys : List α} (hn : xs.Nodup) (hs : xs ⊆ ys) :
    xs.length ≤ ys.length := by
  induction xs generalizing ys with
  | nil => simp
  | cons x xs ih =>
    have hn' := List.nodup_cons.mp hn
    have hx : x ∈ ys := hs (by simp)
    have hsub : xs ⊆ ys.filter (fun y => decide (y ≠ x)) := by
      intro y hy
      have hne : y ≠ x := by
        intro heq
        subst y
        exact hn'.1 hy
      exact List.mem_filter.mpr ⟨hs (by simp [hy]), by simp [hne]⟩
    have hlen := ih hn'.2 hsub
    have hlt : (ys.filter (fun y => decide (y ≠ x))).length < ys.length :=
      List.length_filter_lt_length_iff_exists.mpr ⟨x, hx, by simp⟩
    simp only [List.length_cons]
    exact Nat.le_trans (Nat.succ_le_succ hlen) (Nat.succ_le_of_lt hlt)

theorem run_spec (domain : List α) (f : List α → List α)
    (hnext : ∀ xs, xs.Nodup → xs ⊆ domain →
      (f xs).Nodup ∧ f xs ⊆ domain ∧ xs ⊆ f xs)
    (fuel : Nat) (xs : List α) (hnodup : xs.Nodup)
    (hsub : xs ⊆ domain) (hbound : domain.length < xs.length + fuel) :
    let result := run f fuel xs
    result.Nodup ∧ result ⊆ domain ∧ xs ⊆ result ∧ Stable f result := by
  induction fuel generalizing xs with
  | zero =>
    have hlen := nodup_length_le_of_subset hnodup hsub
    simp only [Nat.add_zero] at hbound
    exact False.elim (Nat.not_lt_of_ge hlen hbound)
  | succ fuel ih =>
    simp only [run]
    split
    · rename_i hstable
      exact ⟨hnodup, hsub, List.Subset.refl _, hstable⟩
    · rename_i hstable
      have hnext' := hnext xs hnodup hsub
      have hnotsub : ¬ f xs ⊆ xs := by
        intro hs
        apply hstable
        intro x hx
        exact hs hx
      obtain ⟨x, hx, hnot⟩ := exists_new hnotsub
      have hlong : xs.length < (f xs).length := by
        have hnodup' : (x :: xs).Nodup := List.nodup_cons.mpr ⟨hnot, hnodup⟩
        have hsub' : x :: xs ⊆ f xs := List.cons_subset.mpr ⟨hx, hnext'.2.2⟩
        have hlen := nodup_length_le_of_subset hnodup' hsub'
        simp only [List.length_cons] at hlen
        exact Nat.lt_of_succ_le hlen
      have hbound' : domain.length < (f xs).length + fuel := by
        have hle := Nat.add_le_add_right (Nat.succ_le_of_lt hlong) fuel
        have hle' : xs.length + (fuel + 1) ≤ (f xs).length + fuel := by
          simpa only [Nat.add_succ, Nat.succ_add] using hle
        exact Nat.lt_of_lt_of_le hbound hle'
      have hr := ih (f xs) hnext'.1 hnext'.2.1 hbound'
      exact ⟨hr.1, hr.2.1, List.Subset.trans hnext'.2.2 hr.2.2.1, hr.2.2.2⟩

theorem run_invariant (f : List α → List α) (P : α → Prop)
    (hpres : ∀ xs, (∀ x ∈ xs, P x) → ∀ x ∈ f xs, P x)
    (fuel : Nat) (xs : List α) (hxs : ∀ x ∈ xs, P x) :
    ∀ x ∈ run f fuel xs, P x := by
  induction fuel generalizing xs with
  | zero => exact hxs
  | succ n ih =>
    simp only [run]
    split
    · exact hxs
    · exact ih (f xs) (hpres xs hxs)

/-- One finite-graph saturation step, restricted to the given domain. -/
def advance (domain : List α) (edge : α → α → Bool) (xs : List α) : List α :=
  domain.filter (fun y => decide (y ∈ xs) || xs.any (fun x => edge x y))

theorem mem_advance (domain : List α) (edge : α → α → Bool) (xs : List α) (y : α) :
    y ∈ advance domain edge xs ↔
      y ∈ domain ∧ (y ∈ xs ∨ ∃ x ∈ xs, edge x y = true) := by
  simp [advance, List.any_eq_true]

theorem advance_spec (domain : List α) (edge : α → α → Bool)
    (hdomain : domain.Nodup) (xs : List α) (_ : xs.Nodup) (hsub : xs ⊆ domain) :
    (advance domain edge xs).Nodup ∧ advance domain edge xs ⊆ domain ∧
      xs ⊆ advance domain edge xs := by
  refine ⟨List.Nodup.sublist List.filter_sublist hdomain, ?_, ?_⟩
  · intro x hx
    exact ((mem_advance domain edge xs x).1 hx).1
  · intro x hx
    exact (mem_advance domain edge xs x).2 ⟨hsub hx, Or.inl hx⟩

inductive GraphReach (domain : List α) (edge : α → α → Bool) (seeds : List α) :
    α → Prop where
  | seed {x} : x ∈ seeds → GraphReach domain edge seeds x
  | step {x y} : GraphReach domain edge seeds x → y ∈ domain →
      edge x y = true → GraphReach domain edge seeds y

def graphSearch (domain : List α) (edge : α → α → Bool) (seeds : List α) : List α :=
  run (advance domain edge) (domain.length + 1) seeds

theorem graphSearch_sound (domain : List α) (edge : α → α → Bool)
    (seeds : List α) {y : α} (hy : y ∈ graphSearch domain edge seeds) :
    GraphReach domain edge seeds y := by
  apply run_invariant (advance domain edge) (GraphReach domain edge seeds) ?_
    (domain.length + 1) seeds ?_ y hy
  · intro xs hxs z hz
    rcases (mem_advance domain edge xs z).1 hz with ⟨hzdomain, hz⟩
    rcases hz with hz | ⟨x, hx, hedge⟩
    · exact hxs z hz
    · exact GraphReach.step (hxs x hx) hzdomain hedge
  · intro x hx
    exact GraphReach.seed hx

theorem graphSearch_complete (domain : List α) (edge : α → α → Bool)
    (seeds : List α) (hdomain : domain.Nodup) (hseeds : seeds.Nodup)
    (hsub : seeds ⊆ domain) {y : α} (hy : GraphReach domain edge seeds y) :
    y ∈ graphSearch domain edge seeds := by
  have hr := run_spec domain (advance domain edge) (advance_spec domain edge hdomain)
    (domain.length + 1) seeds hseeds hsub
      (Nat.lt_of_lt_of_le (Nat.lt_succ_self domain.length) (Nat.le_add_left _ _))
  have hstable := hr.2.2.2
  induction hy with
  | seed hx => exact hr.2.2.1 hx
  | step _ hydomain hedge ih =>
    apply hstable
    exact (mem_advance domain edge _ _).2 ⟨hydomain, Or.inr ⟨_, ih, hedge⟩⟩

theorem graphSearch_iff (domain : List α) (edge : α → α → Bool)
    (seeds : List α) (hdomain : domain.Nodup) (hseeds : seeds.Nodup)
    (hsub : seeds ⊆ domain) (y : α) :
    y ∈ graphSearch domain edge seeds ↔ GraphReach domain edge seeds y :=
  ⟨graphSearch_sound domain edge seeds,
    graphSearch_complete domain edge seeds hdomain hseeds hsub⟩

end FiniteSaturation

namespace Pushdown

variable {Control Alphabet : Type} [DecidableEq Control] [DecidableEq Alphabet]

/-- A path whose intermediate and final configurations remain in `domain`. -/
inductive RestrictedReach (s : System Control Alphabet)
    (domain : List (Config Control Alphabet)) (start : Config Control Alphabet) :
    Config Control Alphabet → Prop where
  | refl : RestrictedReach s domain start start
  | step {c d} : RestrictedReach s domain start c → d ∈ domain → Step s c d →
      RestrictedReach s domain start d

def restrictedSearch (s : System Control Alphabet) (domain : List (Config Control Alphabet))
    (start : Config Control Alphabet) : List (Config Control Alphabet) :=
  FiniteSaturation.graphSearch domain
    (fun c d => decide (d ∈ successors s c)) [start]

theorem restrictedSearch_sound (s : System Control Alphabet)
    (domain : List (Config Control Alphabet)) (start d : Config Control Alphabet)
    (h : d ∈ restrictedSearch s domain start) : RestrictedReach s domain start d := by
  have hg := FiniteSaturation.graphSearch_sound domain
    (fun c d => decide (d ∈ successors s c)) [start] h
  clear h
  induction hg with
  | seed hx =>
    simp only [List.mem_singleton] at hx
    cases hx
    exact RestrictedReach.refl
  | step _ hd he ih =>
    have hs : Step s _ _ := (mem_successors_iff s _ _).1 (of_decide_eq_true he)
    exact RestrictedReach.step ih hd hs

theorem restrictedSearch_complete (s : System Control Alphabet)
    (domain : List (Config Control Alphabet)) (start d : Config Control Alphabet)
    (hdomain : domain.Nodup) (hstart : start ∈ domain)
    (h : RestrictedReach s domain start d) : d ∈ restrictedSearch s domain start := by
  apply FiniteSaturation.graphSearch_complete domain
    (fun c d => decide (d ∈ successors s c)) [start] hdomain
    (by simp) (by simpa using hstart)
  induction h with
  | refl => exact FiniteSaturation.GraphReach.seed (by simp)
  | step _ hd hs ih =>
    exact FiniteSaturation.GraphReach.step ih hd
      (decide_eq_true ((mem_successors_iff s _ _).2 hs))

theorem restrictedSearch_iff (s : System Control Alphabet)
    (domain : List (Config Control Alphabet)) (start d : Config Control Alphabet)
    (hdomain : domain.Nodup) (hstart : start ∈ domain) :
    d ∈ restrictedSearch s domain start ↔ RestrictedReach s domain start d :=
  ⟨restrictedSearch_sound s domain start d,
    restrictedSearch_complete s domain start d hdomain hstart⟩

def restrictedReachable (s : System Control Alphabet)
    (domain : List (Config Control Alphabet)) (start d : Config Control Alphabet) : Bool :=
  decide (d ∈ restrictedSearch s domain start)

theorem restrictedReachable_iff (s : System Control Alphabet)
    (domain : List (Config Control Alphabet)) (start d : Config Control Alphabet)
    (hdomain : domain.Nodup) (hstart : start ∈ domain) :
    restrictedReachable s domain start d = true ↔ RestrictedReach s domain start d := by
  simp [restrictedReachable, restrictedSearch_iff s domain start d hdomain hstart]

theorem RestrictedReach.reach {s : System Control Alphabet}
    {domain : List (Config Control Alphabet)} {start d : Config Control Alphabet}
    (h : RestrictedReach s domain start d) : Reach s start d := by
  induction h with
  | refl => exact Reach.refl _
  | step _ _ hs ih => exact ih.snoc hs

private def exampleSystem : System Nat Nat :=
  ⟨[⟨0, 1, 0, [2]⟩, ⟨0, 2, 1, []⟩]⟩

example : boundedReachable exampleSystem 2 ⟨0, [1]⟩ ⟨1, []⟩ = true := by decide
example : boundedReachable exampleSystem 1 ⟨0, [1]⟩ ⟨1, []⟩ = false := by decide
example : restrictedReachable exampleSystem [⟨0, [1]⟩, ⟨0, [2]⟩, ⟨1, []⟩]
    ⟨0, [1]⟩ ⟨1, []⟩ = true := by decide
example : restrictedReachable exampleSystem [⟨0, [1]⟩, ⟨1, []⟩]
    ⟨0, [1]⟩ ⟨1, []⟩ = false := by decide

end Pushdown

namespace Pushdown

variable {Control Alphabet : Type} [DecidableEq Control] [DecidableEq Alphabet]

def popAdvance (s : System Control Alphabet) (domain : List (PopSummary Control Alphabet))
    (ts : List (PopSummary Control Alphabet)) : List (PopSummary Control Alphabet) :=
  domain.filter fun t =>
    decide (t ∈ ts) || s.rules.any (fun r =>
      decide (r.source = t.source ∧ r.top = t.symbol ∧
        t.target ∈ wordEnds ts r.target r.push))

theorem mem_popAdvance (s : System Control Alphabet) (domain ts : List (PopSummary Control Alphabet))
    (t : PopSummary Control Alphabet) :
    t ∈ popAdvance s domain ts ↔ t ∈ domain ∧
      (t ∈ ts ∨ ∃ r ∈ s.rules, r.source = t.source ∧ r.top = t.symbol ∧
        t.target ∈ wordEnds ts r.target r.push) := by
  simp only [popAdvance, List.mem_filter, Bool.or_eq_true, decide_eq_true_eq,
    List.any_eq_true]

theorem popAdvance_spec (s : System Control Alphabet)
    (domain : List (PopSummary Control Alphabet)) (hdomain : domain.Nodup)
    (ts : List (PopSummary Control Alphabet)) (_ : ts.Nodup) (hsub : ts ⊆ domain) :
    (popAdvance s domain ts).Nodup ∧ popAdvance s domain ts ⊆ domain ∧
      ts ⊆ popAdvance s domain ts := by
  refine ⟨List.Nodup.sublist List.filter_sublist hdomain, ?_, ?_⟩
  · intro t ht
    exact ((mem_popAdvance s domain ts t).1 ht).1
  · intro t ht
    exact (mem_popAdvance s domain ts t).2 ⟨hsub ht, Or.inl ht⟩

def popSaturate (s : System Control Alphabet) (domain : List (PopSummary Control Alphabet)) :
    List (PopSummary Control Alphabet) :=
  FiniteSaturation.run (popAdvance s domain) (domain.length + 1) []

theorem popSaturate_sound (s : System Control Alphabet)
    (domain : List (PopSummary Control Alphabet)) (t : PopSummary Control Alphabet)
    (ht : t ∈ popSaturate s domain) : PopValid s t := by
  apply FiniteSaturation.run_invariant (popAdvance s domain) (PopValid s) ?_
    (domain.length + 1) [] ?_ t ht
  · intro ts hts u hu
    rcases (mem_popAdvance s domain ts u).1 hu with ⟨_, hu⟩
    rcases hu with hu | ⟨r, hr, hp, ha, hend⟩
    · exact hts u hu
    · have hword := wordEnds_sound s ts hts r.target u.target r.push hend
      have hstep : Step s ⟨u.source, [u.symbol]⟩ ⟨r.target, r.push⟩ := by
        apply (step_iff s _ _).2
        refine ⟨r, hr, [], hp.symm, ?_, ?_⟩
        · simp [ha]
        · simp
      exact Reach.cons hstep hword
  · intro t ht
    simp at ht

theorem popSaturate_closed (s : System Control Alphabet)
    (domain : List (PopSummary Control Alphabet)) (hdomain : domain.Nodup)
    (t : PopSummary Control Alphabet) (ht : t ∈ domain)
    (r : Rule Control Alphabet) (hr : r ∈ s.rules)
    (hp : r.source = t.source) (ha : r.top = t.symbol)
    (hend : t.target ∈ wordEnds (popSaturate s domain) r.target r.push) :
    t ∈ popSaturate s domain := by
  have hspec := FiniteSaturation.run_spec domain (popAdvance s domain)
    (popAdvance_spec s domain hdomain) (domain.length + 1) [] (by simp) (by simp)
      (by simp)
  apply hspec.2.2.2 t
  exact (mem_popAdvance s domain _ t).2 ⟨ht, Or.inr ⟨r, hr, hp, ha, hend⟩⟩

theorem step_strip_suffix {s : System Control Alphabet} {p : Control} {a : Alphabet}
    {front suffix : List Alphabet} {d : Config Control Alphabet}
    (h : Step s ⟨p, (a :: front) ++ suffix⟩ d) :
    ∃ c, d = appendStack c suffix ∧ Step s ⟨p, a :: front⟩ c := by
  obtain ⟨r, hr, rest, hp, hstack, hd⟩ := (step_iff s _ _).1 h
  simp only [List.cons_append, List.cons.injEq] at hstack
  obtain ⟨ha, hrest⟩ := hstack
  refine ⟨⟨r.target, r.push ++ front⟩, ?_, ?_⟩
  · simp [hd, appendStack, ← hrest, List.append_assoc]
  · apply (step_iff s _ _).2
    exact ⟨r, hr, front, hp, by simp [ha], rfl⟩

theorem Reach.split_frame {s : System Control Alphabet} {c d : Config Control Alphabet}
    (h : Reach s c d) :
    ∀ (p : Control) (front suffix : List Alphabet),
      c = ⟨p, front ++ suffix⟩ → d.stack = [] →
      ∃ q, Reach s ⟨p, front⟩ ⟨q, []⟩ ∧ Reach s ⟨q, suffix⟩ d := by
  induction h with
  | refl c =>
    intro p front suffix hc hd
    subst c
    have he : front ++ suffix = [] := hd
    obtain ⟨hf, hs⟩ := List.append_eq_nil_iff.mp he
    subst front
    subst suffix
    exact ⟨p, Reach.refl _, Reach.refl _⟩
  | @cons c d e hs hr ih =>
    intro p front suffix hc he
    subst c
    cases front with
    | nil =>
      refine ⟨p, Reach.refl _, ?_⟩
      simpa using Reach.cons hs hr
    | cons a front =>
      obtain ⟨next, hd, hstrip⟩ := step_strip_suffix hs
      subst d
      obtain ⟨q, hfront, hsuffix⟩ :=
        ih next.control next.stack suffix rfl he
      exact ⟨q, Reach.cons hstrip hfront, hsuffix⟩

theorem Within.weaken {s : System Control Alphabet} {n : Nat}
    {c d : Config Control Alphabet} (h : Within s n c d) : Within s (n + 1) c d := by
  induction h with
  | zero => exact Within.zero _ _
  | step hs _ ih => exact Within.step hs ih

theorem Within.split_frame {s : System Control Alphabet} {n : Nat}
    {c d : Config Control Alphabet} (h : Within s n c d) :
    ∀ (p : Control) (front suffix : List Alphabet),
      c = ⟨p, front ++ suffix⟩ → d.stack = [] →
      ∃ q, Within s n ⟨p, front⟩ ⟨q, []⟩ ∧ Within s n ⟨q, suffix⟩ d := by
  induction h with
  | zero n c =>
    intro p front suffix hc hd
    subst c
    have he : front ++ suffix = [] := hd
    obtain ⟨hf, hs⟩ := List.append_eq_nil_iff.mp he
    subst front
    subst suffix
    exact ⟨p, Within.zero _ _, Within.zero _ _⟩
  | @step n c d e hs hr ih =>
    intro p front suffix hc he
    subst c
    cases front with
    | nil =>
      refine ⟨p, Within.zero _ _, ?_⟩
      simpa using Within.step hs hr
    | cons a front =>
      obtain ⟨next, hd, hstrip⟩ := step_strip_suffix hs
      subst d
      obtain ⟨q, hfront, hsuffix⟩ := ih next.control next.stack suffix rfl he
      exact ⟨q, Within.step hstrip hfront, hsuffix.weaken⟩

theorem wordEnds_complete_of_bounded_pops (s : System Control Alphabet)
    (ts : List (PopSummary Control Alphabet)) (n : Nat)
    (hpops : ∀ p a q, Within s n ⟨p, [a]⟩ ⟨q, []⟩ → ⟨p, a, q⟩ ∈ ts)
    (p q : Control) (w : List Alphabet)
    (h : Within s n ⟨p, w⟩ ⟨q, []⟩) : q ∈ wordEnds ts p w := by
  induction w generalizing p with
  | nil =>
    cases h with
    | zero => simp [wordEnds]
    | step hs _ =>
      obtain ⟨r, _, rest, _, hstack, _⟩ := (step_iff s _ _).1 hs
      simp at hstack
  | cons a rest ih =>
    have h' : Within s n ⟨p, [a] ++ rest⟩ ⟨q, []⟩ := by simpa using h
    obtain ⟨mid, hleft, hright⟩ := h'.split_frame p [a] rest rfl rfl
    simp only [wordEnds, List.mem_flatMap]
    refine ⟨mid, ?_, ih mid hright⟩
    exact (popTargets_spec ts p mid a).2 ⟨⟨p, a, mid⟩, hpops p a mid hleft, rfl, rfl, rfl⟩

theorem popSaturate_complete_bounded (s : System Control Alphabet)
    (domain : List (PopSummary Control Alphabet)) (hdomain : domain.Nodup)
    (hcover : ∀ p a q, (⟨p, a, q⟩ : PopSummary Control Alphabet) ∈ domain)
    (n : Nat) :
    ∀ p a q, Within s n ⟨p, [a]⟩ ⟨q, []⟩ → ⟨p, a, q⟩ ∈ popSaturate s domain := by
  induction n with
  | zero =>
    intro p a q h
    cases h
  | succ n ih =>
    intro p a q h
    cases h with
    | step hs hw =>
      obtain ⟨r, hr, rest, hp, hstack, hd⟩ := (step_iff s _ _).1 hs
      simp only [List.cons.injEq, List.nil_eq] at hstack
      obtain ⟨ha, hrest⟩ := hstack
      subst rest
      subst hd
      apply popSaturate_closed s domain hdomain ⟨p, a, q⟩ (hcover p a q) r hr
      · exact hp.symm
      · exact ha.symm
      · exact wordEnds_complete_of_bounded_pops s _ n ih r.target q r.push (by simpa using hw)

theorem popSaturate_iff (s : System Control Alphabet)
    (domain : List (PopSummary Control Alphabet)) (hdomain : domain.Nodup)
    (hcover : ∀ p a q, (⟨p, a, q⟩ : PopSummary Control Alphabet) ∈ domain)
    (p : Control) (a : Alphabet) (q : Control) :
    (⟨p, a, q⟩ : PopSummary Control Alphabet) ∈ popSaturate s domain ↔
      Reach s ⟨p, [a]⟩ ⟨q, []⟩ := by
  constructor
  · exact popSaturate_sound s domain ⟨p, a, q⟩
  · intro h
    obtain ⟨n, hn⟩ := reach_exists_within h
    exact popSaturate_complete_bounded s domain hdomain hcover n p a q hn

def popWordReachable (s : System Control Alphabet)
    (domain : List (PopSummary Control Alphabet)) (p q : Control) (w : List Alphabet) :
    Bool :=
  decide (q ∈ wordEnds (popSaturate s domain) p w)

theorem popWordReachable_iff (s : System Control Alphabet)
    (domain : List (PopSummary Control Alphabet)) (hdomain : domain.Nodup)
    (hcover : ∀ p a q, (⟨p, a, q⟩ : PopSummary Control Alphabet) ∈ domain)
    (p q : Control) (w : List Alphabet) :
    popWordReachable s domain p q w = true ↔ Reach s ⟨p, w⟩ ⟨q, []⟩ := by
  simp only [popWordReachable, decide_eq_true_eq]
  constructor
  · intro h
    exact wordEnds_sound s _ (fun t ht => popSaturate_sound s domain t ht) p q w h
  · intro h
    obtain ⟨n, hn⟩ := reach_exists_within h
    exact wordEnds_complete_of_bounded_pops s _ n
      (popSaturate_complete_bounded s domain hdomain hcover n) p q w hn

def distinct {α : Type} [DecidableEq α] : List α → List α
  | [] => []
  | x :: xs =>
    let tail := distinct xs
    if x ∈ tail then tail else x :: tail

theorem mem_distinct {α : Type} [DecidableEq α] (x : α) (xs : List α) :
    x ∈ distinct xs ↔ x ∈ xs := by
  induction xs generalizing x with
  | nil => simp [distinct]
  | cons y ys ih =>
    simp only [distinct]
    split
    · rename_i hy
      rw [ih x]
      have hy' : y ∈ ys := (ih y).mp hy
      constructor
      · intro hx
        exact List.mem_cons_of_mem _ hx
      · intro hx
        rcases List.mem_cons.mp hx with h | h
        · subst x
          exact hy'
        · exact h
    · rename_i hy
      simp only [List.mem_cons, ih]

theorem distinct_nodup {α : Type} [DecidableEq α] (xs : List α) : (distinct xs).Nodup := by
  induction xs with
  | nil => simp [distinct]
  | cons x xs ih =>
    simp only [distinct]
    split
    · exact ih
    · rename_i hx
      exact List.nodup_cons.mpr ⟨hx, ih⟩

def popDomain (controls : List Control) (alphabet : List Alphabet) :
    List (PopSummary Control Alphabet) :=
  distinct (controls.flatMap fun p =>
    alphabet.flatMap fun a => controls.map fun q => ⟨p, a, q⟩)

theorem popDomain_nodup (controls : List Control) (alphabet : List Alphabet) :
    (popDomain controls alphabet).Nodup :=
  distinct_nodup _

theorem popDomain_cover (controls : List Control) (alphabet : List Alphabet)
    (hc : ∀ p, p ∈ controls) (ha : ∀ a, a ∈ alphabet) (p : Control) (a : Alphabet)
    (q : Control) : (⟨p, a, q⟩ : PopSummary Control Alphabet) ∈ popDomain controls alphabet := by
  apply (mem_distinct _ _).2
  simp only [List.mem_flatMap, List.mem_map]
  exact ⟨p, hc p, a, ha a, q, hc q, rfl⟩

def finitePopReachable (s : System Control Alphabet) (controls : List Control)
    (alphabet : List Alphabet) (p q : Control) (w : List Alphabet) : Bool :=
  popWordReachable s (popDomain controls alphabet) p q w

theorem finitePopReachable_iff (s : System Control Alphabet) (controls : List Control)
    (alphabet : List Alphabet) (hc : ∀ p, p ∈ controls) (ha : ∀ a, a ∈ alphabet)
    (p q : Control) (w : List Alphabet) :
    finitePopReachable s controls alphabet p q w = true ↔ Reach s ⟨p, w⟩ ⟨q, []⟩ :=
  popWordReachable_iff s _ (popDomain_nodup controls alphabet)
    (popDomain_cover controls alphabet hc ha) p q w

private def popExample : System Bool Bool :=
  ⟨[⟨false, false, false, [true, true]⟩,
    ⟨false, true, true, []⟩, ⟨true, true, true, []⟩]⟩

example : finitePopReachable popExample [false, true] [false, true]
    false true [false] = true := by decide

example : finitePopReachable popExample [false, true] [false, true]
    false false [false] = false := by decide

end Pushdown

/-! Reduction of target-control reachability to empty-stack reachability. -/
namespace Pushdown

variable {Control Alphabet : Type} [DecidableEq Control] [DecidableEq Alphabet]

def markedAlphabet (alphabet : List Alphabet) : List (Option Alphabet) :=
  none :: alphabet.map some

def markedControls (controls : List Control) : List (Option Control) :=
  none :: controls.map some

def markConfig (c : Config Control Alphabet) : Config (Option Control) (Option Alphabet) :=
  ⟨some c.control, c.stack.map some ++ [none]⟩

def markRule (r : Rule Control Alphabet) : Rule (Option Control) (Option Alphabet) :=
  ⟨some r.source, some r.top, some r.target, r.push.map some⟩

def switchRule (target : Control) (a : Option Alphabet) :
    Rule (Option Control) (Option Alphabet) :=
  ⟨some target, a, none, []⟩

def drainRule (a : Option Alphabet) : Rule (Option Control) (Option Alphabet) :=
  ⟨none, a, none, []⟩

def drainSystem (s : System Control Alphabet) (alphabet : List Alphabet) (target : Control) :
    System (Option Control) (Option Alphabet) :=
  ⟨s.rules.map markRule ++ (markedAlphabet alphabet).map (switchRule target) ++
    (markedAlphabet alphabet).map drainRule⟩

omit [DecidableEq Alphabet] in
theorem markedAlphabet_cover (alphabet : List Alphabet) (ha : ∀ a, a ∈ alphabet) :
    ∀ a, a ∈ markedAlphabet alphabet := by
  intro a
  cases a with
  | none => simp [markedAlphabet]
  | some a => simp [markedAlphabet, ha a]

omit [DecidableEq Control] in
theorem markedControls_cover (controls : List Control) (hc : ∀ p, p ∈ controls) :
    ∀ p, p ∈ markedControls controls := by
  intro p
  cases p with
  | none => simp [markedControls]
  | some p => simp [markedControls, hc p]

theorem markStep (s : System Control Alphabet) (alphabet : List Alphabet) (target : Control)
    {c d : Config Control Alphabet} (h : Step s c d) :
    Step (drainSystem s alphabet target) (markConfig c) (markConfig d) := by
  obtain ⟨r, hr, rest, hc, hstack, hd⟩ := (step_iff s c d).1 h
  apply (step_iff _ _ _).2
  refine ⟨markRule r, ?_, rest.map some ++ [none], ?_, ?_, ?_⟩
  · exact List.mem_append.mpr (Or.inl
      (List.mem_append.mpr (Or.inl (List.mem_map.mpr ⟨r, hr, rfl⟩))))
  · simp [markConfig, markRule, hc]
  · simp [markConfig, markRule, hstack]
  · simp [markConfig, markRule, hd, List.map_append, List.append_assoc]

theorem markReach (s : System Control Alphabet) (alphabet : List Alphabet) (target : Control)
    {c d : Config Control Alphabet} (h : Reach s c d) :
    Reach (drainSystem s alphabet target) (markConfig c) (markConfig d) := by
  induction h with
  | refl => exact Reach.refl _
  | cons hs _ ih => exact Reach.cons (markStep s alphabet target hs) ih

theorem drainStep (s : System Control Alphabet) (alphabet : List Alphabet) (target : Control)
    (a : Option Alphabet) (ha : a ∈ markedAlphabet alphabet) (rest : List (Option Alphabet)) :
    Step (drainSystem s alphabet target) ⟨none, a :: rest⟩ ⟨none, rest⟩ := by
  apply (step_iff _ _ _).2
  refine ⟨drainRule a, ?_, rest, rfl, rfl, ?_⟩
  · exact List.mem_append.mpr (Or.inr (List.mem_map.mpr ⟨a, ha, rfl⟩))
  · rfl

theorem switchStep (s : System Control Alphabet) (alphabet : List Alphabet) (target : Control)
    (a : Option Alphabet) (ha : a ∈ markedAlphabet alphabet) (rest : List (Option Alphabet)) :
    Step (drainSystem s alphabet target) ⟨some target, a :: rest⟩ ⟨none, rest⟩ := by
  apply (step_iff _ _ _).2
  refine ⟨switchRule target a, ?_, rest, rfl, rfl, ?_⟩
  · exact List.mem_append.mpr (Or.inl
      (List.mem_append.mpr (Or.inr (List.mem_map.mpr ⟨a, ha, rfl⟩))))
  · rfl

theorem drainAll (s : System Control Alphabet) (alphabet : List Alphabet) (target : Control)
    (ha : ∀ a, a ∈ alphabet) (stack : List (Option Alphabet)) :
    Reach (drainSystem s alphabet target) ⟨none, stack⟩ ⟨none, []⟩ := by
  induction stack with
  | nil => exact Reach.refl _
  | cons a rest ih =>
    exact Reach.cons (drainStep s alphabet target a (markedAlphabet_cover alphabet ha a) rest) ih

theorem markDrain (s : System Control Alphabet) (alphabet : List Alphabet) (target : Control)
    (ha : ∀ a, a ∈ alphabet) (stack : List Alphabet) :
    Reach (drainSystem s alphabet target) (markConfig ⟨target, stack⟩) ⟨none, []⟩ := by
  cases stack with
  | nil =>
    exact Reach.cons
      (switchStep s alphabet target none (markedAlphabet_cover alphabet ha none) [])
      (Reach.refl _)
  | cons a rest =>
    simp only [markConfig, List.map_cons, List.cons_append]
    exact Reach.cons
      (switchStep s alphabet target (some a) (markedAlphabet_cover alphabet ha (some a))
        (rest.map some ++ [none]))
      (drainAll s alphabet target ha (rest.map some ++ [none]))

theorem targetControl_complete (s : System Control Alphabet) (alphabet : List Alphabet)
    (target : Control) (ha : ∀ a, a ∈ alphabet) (start : Config Control Alphabet)
    {stack : List Alphabet} (h : Reach s start ⟨target, stack⟩) :
    Reach (drainSystem s alphabet target) (markConfig start) ⟨none, []⟩ :=
  (markReach s alphabet target h).trans (markDrain s alphabet target ha stack)

theorem marked_step_cases (s : System Control Alphabet) (alphabet : List Alphabet)
    (target : Control) (start : Config Control Alphabet)
    {d : Config (Option Control) (Option Alphabet)}
    (h : Step (drainSystem s alphabet target) (markConfig start) d) :
    (∃ next, Step s start next ∧ d = markConfig next) ∨ start.control = target := by
  obtain ⟨r, hr, tail, hp, hstack, hd⟩ := (step_iff _ _ _).1 h
  change r ∈ s.rules.map markRule ++ (markedAlphabet alphabet).map (switchRule target) ++
    (markedAlphabet alphabet).map drainRule at hr
  rcases List.mem_append.mp hr with hr | hr
  · rcases List.mem_append.mp hr with hr | hr
    · obtain ⟨original, horiginal, rfl⟩ := List.mem_map.mp hr
      cases start with
      | mk p stack =>
        have hp' : p = original.source := by simpa [markConfig, markRule] using hp
        cases stack with
        | nil =>
          simp [markConfig, markRule] at hstack
        | cons a rest =>
          simp only [markConfig, markRule, List.map_cons, List.cons_append, List.cons.injEq,
            Option.some.injEq] at hstack
          obtain ⟨ha, htail⟩ := hstack
          left
          refine ⟨⟨original.target, original.push ++ rest⟩, ?_, ?_⟩
          · apply (step_iff s _ _).2
            exact ⟨original, horiginal, rest, hp', by simp [ha], rfl⟩
          · simp [hd, markConfig, markRule, ← htail, List.map_append, List.append_assoc]
    · obtain ⟨a, _, rfl⟩ := List.mem_map.mp hr
      right
      simpa [markConfig, switchRule] using hp
  · obtain ⟨a, _, rfl⟩ := List.mem_map.mp hr
    simp [markConfig, drainRule] at hp

theorem targetControl_sound_aux (s : System Control Alphabet) (alphabet : List Alphabet)
    (target : Control) {c d : Config (Option Control) (Option Alphabet)}
    (h : Reach (drainSystem s alphabet target) c d) :
    ∀ start, c = markConfig start → d = ⟨none, []⟩ →
      ∃ stack, Reach s start ⟨target, stack⟩ := by
  induction h with
  | refl c =>
    intro start hc he
    rw [he] at hc
    have := congrArg Config.control hc
    simp [markConfig] at this
  | @cons c d e hs hr ih =>
    intro start hc he
    subst c
    rcases marked_step_cases s alphabet target start hs with ⟨next, hstep, hnext⟩ | ht
    · obtain ⟨stack, hreach⟩ := ih next hnext he
      exact ⟨stack, Reach.cons hstep hreach⟩
    · cases start with
      | mk p stack =>
        simp only at ht
        subst p
        exact ⟨stack, Reach.refl _⟩

theorem targetControl_sound (s : System Control Alphabet) (alphabet : List Alphabet)
    (target : Control) (start : Config Control Alphabet)
    (h : Reach (drainSystem s alphabet target) (markConfig start) ⟨none, []⟩) :
    ∃ stack, Reach s start ⟨target, stack⟩ :=
  targetControl_sound_aux s alphabet target h start rfl rfl

def targetControlReachable (s : System Control Alphabet) (controls : List Control)
    (alphabet : List Alphabet) (start : Config Control Alphabet) (target : Control) : Bool :=
  finitePopReachable (drainSystem s alphabet target) (markedControls controls)
    (markedAlphabet alphabet) (some start.control) none (start.stack.map some ++ [none])

theorem targetControlReachable_iff (s : System Control Alphabet) (controls : List Control)
    (alphabet : List Alphabet) (hc : ∀ p, p ∈ controls) (ha : ∀ a, a ∈ alphabet)
    (start : Config Control Alphabet) (target : Control) :
    targetControlReachable s controls alphabet start target = true ↔
      ∃ stack, Reach s start ⟨target, stack⟩ := by
  have hpop := finitePopReachable_iff (drainSystem s alphabet target)
    (markedControls controls) (markedAlphabet alphabet)
    (markedControls_cover controls hc) (markedAlphabet_cover alphabet ha)
    (some start.control) none (start.stack.map some ++ [none])
  constructor
  · intro h
    apply targetControl_sound s alphabet target start
    exact hpop.mp h
  · rintro ⟨stack, h⟩
    apply hpop.mpr
    exact targetControl_complete s alphabet target ha start h

theorem targetControlReachable_false_iff (s : System Control Alphabet) (controls : List Control)
    (alphabet : List Alphabet) (hc : ∀ p, p ∈ controls) (ha : ∀ a, a ∈ alphabet)
    (start : Config Control Alphabet) (target : Control) :
    targetControlReachable s controls alphabet start target = false ↔
      ¬ ∃ stack, Reach s start ⟨target, stack⟩ := by
  rw [← targetControlReachable_iff s controls alphabet hc ha start target]
  cases targetControlReachable s controls alphabet start target <;> simp

private def controlExample : System Bool Bool :=
  ⟨[⟨false, false, true, [true, true]⟩]⟩

example : targetControlReachable controlExample [false, true] [false, true]
    ⟨false, [false]⟩ true = true := by decide

example : targetControlReachable controlExample [false, true] [false, true]
    ⟨false, []⟩ true = false := by decide

example : targetControlReachable controlExample [false, true] [false, true]
    ⟨false, []⟩ false = true := by decide

end Pushdown
