/-!
# Straight-line programs for the square stream

A grammar is a list of rules, newest first. Rule `pair i j` concatenates the expansions at
indices `i` and `j` of the older rules (a missing index expands to `[]`). The output is the
expansion of the newest rule.

`slp_lower`: every such grammar whose output is the length-`T` prefix of the square stream
(bit `t` is `true` iff `t = k * k` with `2 ≤ k`) has at least `completeBlocks T` rules, the
number of `a ≥ 2` with `(a + 1)² < T`. `slp_sqrt` turns this into `m ≤ G.length` whenever
`(m + 2)² < T`. `constant_slp`: the constant stream of length `2 ^ n` has a grammar with
`n + 1` rules.
-/

inductive Rule where
  | leaf (b : Bool)
  | pair (i j : Nat)
  deriving DecidableEq

def expand : Rule → List (List Bool) → List Bool
  | .leaf b, _ => [b]
  | .pair i j, E => E.getD i [] ++ E.getD j []

def exps : List Rule → List (List Bool)
  | [] => []
  | r :: rs => expand r (exps rs) :: exps rs

/-- The two halves of every pair rule. -/
def splits : List Rule → List (List Bool × List Bool)
  | [] => []
  | .leaf _ :: rs => splits rs
  | .pair i j :: rs => ((exps rs).getD i [], (exps rs).getD j []) :: splits rs

/-- `x` occurs in `s` starting at position `n`. -/
def OccAt (s x : List Bool) (n : Nat) : Prop :=
  ∀ k, k < x.length → s[n + k]? = x[k]?

def sq (t : Nat) : Bool := decide (∃ k, k < t + 1 ∧ 2 ≤ k ∧ k * k = t)

def squarePrefix (T : Nat) : List Bool := (List.range T).map sq

/-- Bits from `a²` to `(a + 1)²` inclusive. -/
def block (a : Nat) : List Bool := true :: (List.replicate (2 * a) false ++ [true])

def completeBlocks (T : Nat) : Nat :=
  ((List.range T).filter (fun a => decide (2 ≤ a ∧ (a + 1) * (a + 1) < T))).length

/-! ## Grammar facts -/

theorem splits_length_le : ∀ G : List Rule, (splits G).length ≤ G.length
  | [] => by simp [splits]
  | .leaf _ :: rs => by have := splits_length_le rs; simp [splits]; omega
  | .pair _ _ :: rs => by have := splits_length_le rs; simp [splits]; omega

theorem splits_sub : ∀ (r : Rule) (rs : List Rule) (q : List Bool × List Bool),
    q ∈ splits rs → q ∈ splits (r :: rs)
  | .leaf _, _, _, h => by simpa [splits] using h
  | .pair _ _, _, _, h => by simp [splits, h]

theorem getD_mem_or_nil (E : List (List Bool)) (i : Nat) :
    E.getD i [] ∈ E ∨ E.getD i [] = [] := by
  rw [List.getD_eq_getElem?_getD]
  cases h : E[i]? with
  | none => right; rfl
  | some w => left; exact List.mem_of_getElem? h

theorem lt_of_getElem?_some {l : List Bool} {i : Nat} {b : Bool} (h : l[i]? = some b) :
    i < l.length :=
  Nat.lt_of_not_le fun hc => by rw [List.getElem?_eq_none hc] at h; cases h

theorem occ_lt {s x : List Bool} {n k : Nat} (h : OccAt s x n) (hk : k < x.length) :
    n + k < s.length := by
  have := h k hk
  rw [List.getElem?_eq_getElem hk] at this
  exact lt_of_getElem?_some this

theorem occ_trans {s w x : List Bool} {p o : Nat} (hsw : OccAt s w p) (hwx : OccAt w x o) :
    OccAt s x (p + o) := by
  intro k hk
  rw [show p + o + k = p + (o + k) by omega, hsw (o + k) (occ_lt hwx hk), hwx k hk]

/-- `x` at `n` in `s` lies inside an occurrence of `u ++ v` for a split `(u, v) ∈ S`,
with at least one symbol of `x` on each side of the split. -/
def Crosses (S : List (List Bool × List Bool)) (s x : List Bool) (n : Nat) : Prop :=
  ∃ u v p o, (u, v) ∈ S ∧ OccAt s (u ++ v) p ∧ OccAt (u ++ v) x o ∧
    n = p + o ∧ o < u.length ∧ u.length < o + x.length

theorem crossing_pair (S : List (List Bool × List Bool)) (E : List (List Bool))
    (a b : List Bool) (hab : (a, b) ∈ S)
    (ih : ∀ s ∈ E, ∀ x n, 2 ≤ x.length → OccAt s x n → Crosses S s x n)
    (ha : a ∈ E ∨ a = []) (hb : b ∈ E ∨ b = [])
    (x : List Bool) (n : Nat) (hx : 2 ≤ x.length) (hocc : OccAt (a ++ b) x n) :
    Crosses S (a ++ b) x n := by
  by_cases h1 : a.length ≤ n
  · have hb' : OccAt b x (n - a.length) := by
      intro k hk
      have := hocc k hk
      rw [List.getElem?_append_right (by omega), show n + k - a.length = n - a.length + k by
        omega] at this
      exact this
    rcases hb with hb | rfl
    · obtain ⟨u, v, p, o, hm, h1', h2, h3, h4, h5⟩ := ih b hb x _ hx hb'
      refine ⟨u, v, a.length + p, o, hm, ?_, h2, by omega, h4, h5⟩
      intro k hk
      rw [List.getElem?_append_right (by omega), show a.length + p + k - a.length = p + k by
        omega]
      exact h1' k hk
    · exact absurd (occ_lt hb' (k := 0) (by omega)) (by simp)
  · by_cases h2 : n + x.length ≤ a.length
    · have ha' : OccAt a x n := by
        intro k hk
        rw [← hocc k hk, List.getElem?_append_left (by omega)]
      rcases ha with ha | rfl
      · obtain ⟨u, v, p, o, hm, h1', h2', h3, h4, h5⟩ := ih a ha x n hx ha'
        refine ⟨u, v, p, o, hm, ?_, h2', h3, h4, h5⟩
        intro k hk
        rw [List.getElem?_append_left (occ_lt h1' hk), h1' k hk]
      · simp only [List.length_nil] at h2; omega
    · exact ⟨a, b, 0, n, hab, fun k _ => by simp, hocc, by omega, by omega, by omega⟩

/-- Crossing lemma: every occurrence of a word of length at least 2 in an expansion
straddles the split of some pair rule. -/
theorem crossing : ∀ (G : List Rule) (s : List Bool), s ∈ exps G →
    ∀ (x : List Bool) (n : Nat), 2 ≤ x.length → OccAt s x n → Crosses (splits G) s x n
  | [], s, hs, _, _, _, _ => by simp [exps] at hs
  | r :: rs, s, hs, x, n, hx, hocc => by
    have ih : ∀ s ∈ exps rs, ∀ x n, 2 ≤ x.length → OccAt s x n →
        Crosses (splits (r :: rs)) s x n := by
      intro s hs x n hx hocc
      obtain ⟨u, v, p, o, hm, h⟩ := crossing rs s hs x n hx hocc
      exact ⟨u, v, p, o, splits_sub r rs _ hm, h⟩
    simp only [exps, List.mem_cons] at hs
    rcases hs with rfl | hs
    · cases r with
      | leaf b =>
        have := occ_lt hocc (k := 1) (by omega)
        simp [expand] at this
      | pair i j =>
        exact crossing_pair _ (exps rs) _ _ (by simp [splits]) ih
          (getD_mem_or_nil _ _) (getD_mem_or_nil _ _) x n hx hocc
    · exact ih s hs x n hx hocc

/-! ## Counting -/

theorem pigeon {α β : Type} [DecidableEq β] (R : α → β → Prop) :
    ∀ (A : List α) (S : List β), A.Nodup → (∀ a ∈ A, ∃ b ∈ S, R a b) →
    (∀ a₁ ∈ A, ∀ a₂ ∈ A, ∀ b, R a₁ b → R a₂ b → a₁ = a₂) → A.length ≤ S.length
  | [], _, _, _, _ => by simp
  | a :: A, S, hnd, hex, huniq => by
    obtain ⟨b, hb, hab⟩ := hex a (by simp)
    have hnd' := List.nodup_cons.mp hnd
    have ih := pigeon R A (S.erase b) hnd'.2
      (by
        intro a' ha'
        obtain ⟨b', hb', hab'⟩ := hex a' (by simp [ha'])
        refine ⟨b', ?_, hab'⟩
        have hne : b' ≠ b := by
          intro he
          subst he
          have := huniq a' (by simp [ha']) a (by simp) b' hab' hab
          subst this
          exact hnd'.1 ha'
        exact (List.mem_erase_of_ne hne).mpr hb')
      (fun a₁ h₁ a₂ h₂ => huniq a₁ (by simp [h₁]) a₂ (by simp [h₂]))
    have := List.length_erase_of_mem hb
    have := List.length_pos_of_mem hb
    simp
    omega

/-! ## The square stream -/

theorem sq_mono {m n : Nat} (h : m ≤ n) : m * m ≤ n * n := Nat.mul_le_mul h h

theorem lt_of_sq_lt {m n : Nat} (h : m * m < n * n) : m < n :=
  Nat.lt_of_not_le fun hc => absurd h (Nat.not_lt.mpr (sq_mono hc))

theorem succ_sq (c : Nat) : (c + 1) * (c + 1) = c * c + 2 * c + 1 := by
  rw [Nat.add_mul, Nat.mul_add]; omega

theorem sq_true {t : Nat} : sq t = true ↔ ∃ k, 2 ≤ k ∧ k * k = t := by
  unfold sq
  simp only [decide_eq_true_eq]
  constructor
  · rintro ⟨k, _, h1, h2⟩; exact ⟨k, h1, h2⟩
  · rintro ⟨k, h1, h2⟩; exact ⟨k, by have := Nat.le_mul_self k; omega, h1, h2⟩

theorem prefix_get {T i : Nat} (h : i < T) : (squarePrefix T)[i]? = some (sq i) := by
  simp [squarePrefix, h]

theorem prefix_some {T i : Nat} {b : Bool} (h : (squarePrefix T)[i]? = some b) : sq i = b := by
  have hi : i < T := by
    have := lt_of_getElem?_some h
    simpa [squarePrefix] using this
  rw [prefix_get hi] at h
  cases h; rfl

theorem block_length (a : Nat) : (block a).length = 2 * a + 2 := by
  simp [block]

theorem block_first (a : Nat) : (block a)[0]? = some true := rfl

theorem block_mid {a k : Nat} (h1 : 1 ≤ k) (h2 : k ≤ 2 * a) : (block a)[k]? = some false := by
  obtain ⟨j, rfl⟩ : ∃ j, k = j + 1 := ⟨k - 1, by omega⟩
  simp only [block, List.getElem?_cons_succ]
  rw [List.getElem?_append_left (by simp; omega), List.getElem?_replicate, ite_eq_left (by omega)]

theorem block_last (a : Nat) : (block a)[2 * a + 1]? = some true := by
  simp only [block, List.getElem?_cons_succ]
  rw [List.getElem?_append_right (by simp)]
  simp

theorem not_sq_between {a k : Nat} (h1 : 1 ≤ k) (h2 : k ≤ 2 * a) : sq (a * a + k) = false := by
  cases hs : sq (a * a + k) with
  | false => rfl
  | true =>
    obtain ⟨c, _, hc⟩ := sq_true.mp hs
    have hac : a < c := lt_of_sq_lt (by omega)
    have := sq_mono (show a + 1 ≤ c by omega)
    have := succ_sq a
    omega

theorem occ_block {T a : Nat} (ha : 2 ≤ a) (h : (a + 1) * (a + 1) < T) :
    OccAt (squarePrefix T) (block a) (a * a) := by
  have hsq := succ_sq a
  intro k hk
  rw [block_length] at hk
  rw [prefix_get (by omega)]
  by_cases h0 : k = 0
  · subst h0
    rw [Nat.add_zero, block_first, sq_true.mpr ⟨a, ha, rfl⟩]
  · by_cases hl : k = 2 * a + 1
    · subst hl
      rw [block_last, sq_true.mpr ⟨a + 1, by omega, by omega⟩]
    · rw [block_mid (by omega) (by omega), not_sq_between (by omega) (by omega)]

/-- The block for `a` occurs in the square stream only at `a²`. -/
theorem occ_block_unique {T a n : Nat} (ha : 2 ≤ a) (h : OccAt (squarePrefix T) (block a) n) :
    n = a * a := by
  have bit : ∀ k, k < 2 * a + 2 → ∀ b, (block a)[k]? = some b → sq (n + k) = b := by
    intro k hk b hb
    have := h k (by rw [block_length]; exact hk)
    rw [hb] at this
    exact prefix_some this
  obtain ⟨c, hc2, hc⟩ := sq_true.mp (bit 0 (by omega) true (block_first a))
  obtain ⟨d, _, hd⟩ := sq_true.mp (bit (2 * a + 1) (by omega) true (block_last a))
  have hcs := succ_sq c
  by_cases hlt : c < a
  · have hf := bit (2 * c + 1) (by omega) false (block_mid (by omega) (by omega))
    rw [sq_true.mpr ⟨c + 1, by omega, by omega⟩] at hf
    cases hf
  · by_cases hgt : a < c
    · have hcd : c < d := lt_of_sq_lt (by omega)
      have := sq_mono (show c + 1 ≤ d by omega)
      omega
    · have : c = a := by omega
      subst this
      omega

/-! ## Main results -/

theorem slp_lower (G : List Rule) (T : Nat) (h : (exps G).head? = some (squarePrefix T)) :
    completeBlocks T ≤ G.length := by
  have hs : squarePrefix T ∈ exps G := by
    cases hG : exps G with
    | nil => rw [hG] at h; cases h
    | cons s ss =>
      rw [hG] at h
      simp only [List.head?_cons, Option.some.injEq] at h
      subst h
      simp
  refine Nat.le_trans ?_ (splits_length_le G)
  unfold completeBlocks
  apply pigeon (fun a (uv : List Bool × List Bool) => ∃ p o,
    OccAt (squarePrefix T) (uv.1 ++ uv.2) p ∧ OccAt (uv.1 ++ uv.2) (block a) o ∧
    a * a = p + o ∧ o < uv.1.length ∧ uv.1.length < o + (block a).length)
  · exact List.Sublist.nodup (List.filter_sublist ..) List.nodup_range
  · intro a ha
    simp only [List.mem_filter, List.mem_range, decide_eq_true_eq] at ha
    obtain ⟨u, v, p, o, hm, h1, h2, h3, h4, h5⟩ :=
      crossing G _ hs (block a) (a * a) (by rw [block_length]; omega) (occ_block ha.2.1 ha.2.2)
    exact ⟨(u, v), hm, p, o, h1, h2, h3, h4, h5⟩
  · intro a₁ h₁ a₂ h₂ uv ⟨p₁, o₁, h11, h12, h13, h14, h15⟩ ⟨p₂, o₂, h21, h22, h23, h24, h25⟩
    simp only [List.mem_filter, List.mem_range, decide_eq_true_eq] at h₁ h₂
    have e1 := occ_block_unique h₁.2.1 (occ_trans h21 h12)
    rw [block_length] at h15 h25
    have s1 := succ_sq a₁
    have s2 := succ_sq a₂
    by_cases hlt : a₁ < a₂
    · have := sq_mono (show a₁ + 1 ≤ a₂ by omega)
      omega
    · by_cases hgt : a₂ < a₁
      · have e2 := occ_block_unique h₂.2.1 (occ_trans h11 h22)
        have := sq_mono (show a₂ + 1 ≤ a₁ by omega)
        omega
      · omega

theorem blocks_ge (T m : Nat) (h : (m + 2) * (m + 2) < T) : m ≤ completeBlocks T := by
  have := pigeon (fun (a b : Nat) => a + 2 = b) (List.range m)
    ((List.range T).filter (fun a => decide (2 ≤ a ∧ (a + 1) * (a + 1) < T)))
    List.nodup_range
    (by
      intro a ha
      simp only [List.mem_range] at ha
      refine ⟨a + 2, ?_, rfl⟩
      have := sq_mono (show a + 2 + 1 ≤ m + 2 by omega)
      have := Nat.le_mul_self (m + 2)
      simp only [List.mem_filter, List.mem_range, decide_eq_true_eq]
      omega)
    (fun _ _ _ _ _ h1 h2 => by omega)
  simpa [completeBlocks] using this

/-- Any grammar printing the first `T` square-stream bits has at least `m` rules when
`(m + 2)² < T`, i.e. roughly `√T - 2` rules. -/
theorem slp_sqrt (G : List Rule) (T m : Nat) (h : (exps G).head? = some (squarePrefix T))
    (hm : (m + 2) * (m + 2) < T) : m ≤ G.length :=
  Nat.le_trans (blocks_ge T m hm) (slp_lower G T h)

def constG : Nat → List Rule
  | 0 => [.leaf false]
  | n + 1 => .pair 0 0 :: constG n

theorem constG_length (n : Nat) : (constG n).length = n + 1 := by
  induction n with
  | zero => rfl
  | succ n ih => simp [constG, ih]

theorem constG_out : ∀ n, (exps (constG n)).head? = some (List.replicate (2 ^ n) false)
  | 0 => rfl
  | n + 1 => by
    have ih := constG_out n
    cases hE : exps (constG n) with
    | nil => rw [hE] at ih; cases ih
    | cons w ws =>
      rw [hE] at ih
      simp only [List.head?_cons, Option.some.injEq] at ih
      simp only [constG, exps, hE, expand, List.head?_cons, Option.some.injEq]
      rw [show (w :: ws).getD 0 [] = w from rfl, ih, List.replicate_append_replicate,
        Nat.pow_succ]
      congr 1
      omega

theorem constant_slp (n : Nat) :
    ∃ G : List Rule, G.length = n + 1 ∧ (exps G).head? = some (List.replicate (2 ^ n) false) :=
  ⟨constG n, constG_length n, constG_out n⟩
