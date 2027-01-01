import Init

namespace Alexandria.Generational

-- Natural-number model of the two-dimensional synthesis action. It matches
-- `hyper.rs` when the current ID is below 78125, so Rust addition cannot wrap.
def synth (x back : Nat) : Nat :=
  (x + (x % 3125 + back % 3125 + (x / 15625) % 5 + 1) % 3125 + 1) % 78125

-- A synthesized glyph advances by between 1 and 3125 modulo the alphabet size.
theorem synth_step (x back : Nat) :
    ∃ delta, 1 ≤ delta ∧ delta ≤ 3125 ∧ synth x back = (x + delta) % 78125 := by
  let base := (x % 3125 + back % 3125 + (x / 15625) % 5 + 1) % 3125
  have hb : base < 3125 := Nat.mod_lt _ (by decide)
  refine ⟨base + 1, by omega, by omega, ?_⟩
  simp [synth, base, Nat.add_assoc]

def synthRun : Nat → List Nat → Nat
  | x, [] => x
  | x, back :: rest => synthRun (synth x back) rest

theorem synth_run_lt (backs : List Nat) (x : Nat) (hx : x < 78125) :
    synthRun x backs < 78125 := by
  induction backs generalizing x with
  | nil => exact hx
  | cons back rest ih =>
    apply ih
    unfold synth
    exact Nat.mod_lt _ (by decide)

theorem synth_run_delta (backs : List Nat) (x : Nat) (hx : x < 78125) :
    ∃ delta, backs.length ≤ delta ∧ delta ≤ 3125 * backs.length ∧
      synthRun x backs = (x + delta) % 78125 := by
  induction backs generalizing x with
  | nil =>
    refine ⟨0, by simp, by simp, ?_⟩
    simp [synthRun, Nat.mod_eq_of_lt hx]
  | cons back rest ih =>
    obtain ⟨d, hd, hd', he⟩ := synth_step x back
    have hy : synth x back < 78125 := by
      unfold synth
      exact Nat.mod_lt _ (by decide)
    obtain ⟨total, ht, ht', hrun⟩ := ih (synth x back) hy
    refine ⟨d + total, by simp only [List.length_cons]; omega,
      by simp only [List.length_cons]; omega, ?_⟩
    rw [synthRun, hrun, he]
    rw [Nat.mod_add_mod, Nat.add_assoc]

/-- No sequence of one to 24 consecutive synthesis actions can return to
    its initial glyph, regardless of the back neighbor at each step. -/
theorem no_short_synth_cycle (x : Nat) (backs : List Nat)
    (hne : backs ≠ []) (hlen : backs.length ≤ 24) :
    synthRun x backs ≠ x := by
  intro h
  have hx : x < 78125 := by
    cases backs with
    | nil => contradiction
    | cons back rest =>
      have hval : synthRun x (back :: rest) < 78125 := by
        change synthRun (synth x back) rest < 78125
        apply synth_run_lt
        unfold synth
        exact Nat.mod_lt _ (by decide)
      rw [h] at hval
      exact hval
  obtain ⟨delta, hmin, hmax, heq⟩ := synth_run_delta backs x hx
  have hlenpos : 0 < backs.length := List.length_pos_iff.mpr hne
  have hm := Nat.mod_add_div (x + delta) 78125
  rw [← heq, h] at hm
  omega

end Alexandria.Generational
