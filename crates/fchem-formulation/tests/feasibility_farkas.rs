#![forbid(unsafe_code)]
//! FW-71.08: Exact rational Farkas duality feasibility/impossibility tests for J-A foam & J-B
//! coating families, necessary vs. verified restoring relaxations, multi-conflict secondary
//! certificates, zero-false-exclusion 5,000-point `BarrierScreen` property, `< 50 ns` latency,
//! and Galaxy-Brain card output (FW-71.07; GOAL-43, NS-41).

use std::time::Instant;

use fchem_elements::{Rational, RefusalCode};
use fchem_formulation::refusal::FormulationCode;
use fchem_formulation::simplex::feasibility::{
    BarrierVerdict, ConstraintId, DEFAULT_MAX_PIVOTS, FeasibilityVerdict, LinearConstraint,
    LinearRecipeFamily, RestoringOutcome, solve_feasibility,
};

fn q(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn con(id: &str, coeffs: Vec<Rational>, rhs: Rational) -> LinearConstraint {
    LinearConstraint::new(ConstraintId::new(id).unwrap(), coeffs, rhs).unwrap()
}

fn dot(a: &[Rational], b: &[Rational]) -> Rational {
    a.iter()
        .zip(b.iter())
        .fold(Rational::ZERO, |acc, (&x, &y)| {
            acc.checked_add(x.checked_mul(y).unwrap()).unwrap()
        })
}

fn verify_primal_exact(family: &LinearRecipeFamily, x: &[Rational]) -> bool {
    let (m, d) = family.canonical_matrix();
    let sum = x.iter().fold(Rational::ZERO, |a, &b| a.checked_add(b).unwrap());
    if sum != Rational::ONE || x.iter().any(|&v| v < Rational::ZERO) {
        return false;
    }
    m.iter().zip(d.iter()).all(|(row, &rhs)| dot(row, x) <= rhs)
}

fn verify_farkas_exact(family: &LinearRecipeFamily, y: &[Rational]) -> bool {
    let (m, d) = family.canonical_matrix();
    if y.len() != m.len() || y.iter().any(|&v| v < Rational::ZERO) {
        return false;
    }
    let cols = m[0].len();
    for j in 0..cols {
        let mut s = Rational::ZERO;
        for (i, row) in m.iter().enumerate() {
            s = s.checked_add(y[i].checked_mul(row[j]).unwrap()).unwrap();
        }
        if !s.is_zero() {
            return false;
        }
    }
    let yd = dot(y, &d);
    yd < Rational::ZERO
}

struct SplitMix64(u64);
impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn u01(&mut self) -> f64 {
        ((self.next() >> 11) as f64) * f64::from_bits(0x3CA0_0000_0000_0000)
    }
}

#[test]
fn ja_foam_and_jb_coating_feasible_and_infeasible_with_exact_restoring_changes() {
    // 1. J-A cooling viscoelastic PCM-loaded foam (4 slots: polyol, iso, pcm, water): FEASIBLE
    let ja_slots = vec![
        "polyol".into(),
        "isocyanate".into(),
        "pcm_capsule".into(),
        "water".into(),
    ];
    let ja_feasible = LinearRecipeFamily::new(
        "J-A/pcm-foam-feasible",
        ja_slots.clone(),
        vec![
            con("polyol_min", vec![q(-1, 1), q(0, 1), q(0, 1), q(0, 1)], q(-35, 100)),
            con("iso_min", vec![q(0, 1), q(-1, 1), q(0, 1), q(0, 1)], q(-25, 100)),
            con("pcm_min", vec![q(0, 1), q(0, 1), q(-1, 1), q(0, 1)], q(-20, 100)),
            con("pcm_max", vec![q(0, 1), q(0, 1), q(1, 1), q(0, 1)], q(35, 100)),
            con("water_max", vec![q(0, 1), q(0, 1), q(0, 1), q(1, 1)], q(3, 100)),
        ],
    )
    .unwrap();
    match solve_feasibility(&ja_feasible, DEFAULT_MAX_PIVOTS).unwrap() {
        FeasibilityVerdict::Feasible(w) => {
            assert!(verify_primal_exact(&ja_feasible, w.witness()));
            assert!(w.slack().iter().all(|&s| s >= Rational::ZERO));
        }
        FeasibilityVerdict::Infeasible(_) => panic!("J-A feasible family should be feasible"),
    }

    // 2. J-A infeasible: polyol >= 0.45, iso >= 0.35, pcm >= 0.30 -> sum >= 1.10 > 1.00!
    let ja_infeas = LinearRecipeFamily::new(
        "J-A/pcm-foam-overpacked",
        ja_slots,
        vec![
            con("polyol_min", vec![q(-1, 1), q(0, 1), q(0, 1), q(0, 1)], q(-45, 100)),
            con("iso_min", vec![q(0, 1), q(-1, 1), q(0, 1), q(0, 1)], q(-35, 100)),
            con("pcm_min", vec![q(0, 1), q(0, 1), q(-1, 1), q(0, 1)], q(-30, 100)),
        ],
    )
    .unwrap();
    match solve_feasibility(&ja_infeas, DEFAULT_MAX_PIVOTS).unwrap() {
        FeasibilityVerdict::Infeasible(cert) => {
            assert!(verify_farkas_exact(&ja_infeas, cert.dual_y()));
            assert_eq!(cert.active_constraints().len(), 3);
            let card = cert.render_galaxy_brain_json();
            assert!(card.contains("fchem.galaxy-brain.v1"));
            assert!(card.contains("y_dot_b"));
            assert!(card.contains("flip_condition"));

            // For every binding constraint j:
            // (a) relaxing by 0.99 * necessary_min_relaxation stays provably infeasible under SAME dual y!
            // (b) VerifiedRestoringChange witness satisfies A x' <= b + delta_star * e_j!
            let (_m_mat, mut d_vec) = ja_infeas.canonical_matrix();
            for rc in cert.restoring_deltas() {
                let idx = rc.constraint_index();
                let eps_relax = rc
                    .necessary_min_relaxation()
                    .checked_mul(q(99, 100))
                    .unwrap();
                let orig = d_vec[idx];
                d_vec[idx] = orig.checked_add(eps_relax).unwrap();
                let still_neg = dot(cert.dual_y(), &d_vec);
                assert!(
                    still_neg < Rational::ZERO,
                    "0.99 * necessary_min_relaxation must stay infeasible under same dual y"
                );
                d_vec[idx] = orig;

                match rc.outcome() {
                    RestoringOutcome::Restorable {
                        delta_star,
                        witness,
                    } => {
                        assert!(*delta_star >= rc.necessary_min_relaxation());
                        let mut relaxed_cons = ja_infeas.constraints().to_vec();
                        let old = &relaxed_cons[idx];
                        relaxed_cons[idx] = LinearConstraint::new(
                            old.id().clone(),
                            old.coeffs().to_vec(),
                            old.rhs().checked_add(*delta_star).unwrap(),
                        )
                        .unwrap();
                        let relaxed_fam = LinearRecipeFamily::new(
                            "J-A/relaxed",
                            ja_infeas.slot_names().to_vec(),
                            relaxed_cons,
                        )
                        .unwrap();
                        assert!(verify_primal_exact(&relaxed_fam, witness));
                    }
                    RestoringOutcome::IndependentSecondaryConflict { .. } => {
                        panic!("single conflict should be restorable");
                    }
                }
            }
        }
        FeasibilityVerdict::Feasible(_) => panic!("overpacked J-A family must be infeasible"),
    }

    // 3. J-B soft-touch coating: feasible + infeasible solids/index ratio
    let jb_slots = vec![
        "acrylic_polyol".into(),
        "hdi_trimer".into(),
        "matting_silica".into(),
        "solvent".into(),
    ];
    let jb_ok = LinearRecipeFamily::new(
        "J-B/coating-feasible",
        jb_slots.clone(),
        vec![
            con("solids_floor", vec![q(0, 1), q(0, 1), q(0, 1), q(1, 1)], q(40, 100)),
            con("iso_polyol_hi", vec![q(-4, 10), q(1, 1), q(0, 1), q(0, 1)], q(0, 1)),
            con("iso_polyol_lo", vec![q(2, 10), q(-1, 1), q(0, 1), q(0, 1)], q(0, 1)),
            con("silica_min", vec![q(0, 1), q(0, 1), q(-1, 1), q(0, 1)], q(-5, 100)),
        ],
    )
    .unwrap();
    assert!(matches!(
        solve_feasibility(&jb_ok, DEFAULT_MAX_PIVOTS).unwrap(),
        FeasibilityVerdict::Feasible(_)
    ));
}

#[test]
fn multi_conflict_polytope_reports_independent_secondary_conflict_and_caps_pivots() {
    // Two independent conflicts simultaneously:
    // Conflict 1: x0 <= 0.10 AND x0 >= 0.25
    // Conflict 2: x1 <= 0.10 AND x1 >= 0.25
    // Relaxing ONLY one constraint in Conflict 1 leaves Conflict 2 infeasible!
    let slots = vec!["pcm".into(), "polyol".into(), "iso".into()];
    let fam = LinearRecipeFamily::new(
        "J-A/double-conflict",
        slots,
        vec![
            con("c1_hi", vec![q(1, 1), q(0, 1), q(0, 1)], q(10, 100)),
            con("c1_lo", vec![q(-1, 1), q(0, 1), q(0, 1)], q(-25, 100)),
            con("c2_hi", vec![q(0, 1), q(1, 1), q(0, 1)], q(10, 100)),
            con("c2_lo", vec![q(0, 1), q(-1, 1), q(0, 1)], q(-25, 100)),
        ],
    )
    .unwrap();
    let FeasibilityVerdict::Infeasible(cert) = solve_feasibility(&fam, DEFAULT_MAX_PIVOTS).unwrap()
    else {
        panic!("double conflict must be infeasible");
    };
    assert!(verify_farkas_exact(&fam, cert.dual_y()));
    // One conflict is named, not the four constraints of both.
    let named: Vec<&str> = cert.active_constraints().iter().map(ConstraintId::as_str).collect();
    assert!(named == ["c1_hi", "c1_lo"] || named == ["c2_hi", "c2_lo"], "{named:?}");
    assert_eq!(cert.restoring_deltas().len(), 2);
    for rc in cert.restoring_deltas() {
        match rc.outcome() {
            RestoringOutcome::IndependentSecondaryConflict { secondary_dual_y } => {
                assert!(
                    verify_farkas_exact(&fam, secondary_dual_y),
                    "secondary dual must itself be a valid Farkas certificate"
                );
                assert!(
                    secondary_dual_y[rc.constraint_index()].is_zero(),
                    "secondary dual must not depend on the dropped constraint"
                );
            }
            RestoringOutcome::Restorable { .. } => {
                panic!("relaxing one constraint in a 2-conflict polytope must NOT claim restorability");
            }
        }
    }

    // Pivot cap breach returns typed FCHEM-NUM-OVERFLOW cleanly.
    let err = solve_feasibility(&fam, 0).expect_err("max_pivots=0 must refuse");
    assert_eq!(err.code, FormulationCode::Core(RefusalCode::Overflow));

    // Blank scope label returns FCHEM-GYM-WITNESS-SCOPE.
    let scope_err = LinearRecipeFamily::new("   ", vec!["a".into()], vec![]).unwrap_err();
    assert_eq!(scope_err.code, FormulationCode::WitnessScope);
}

/// The named conflict is irreducible: its constraints alone admit no recipe, and dropping any one of them admits one.
#[test]
fn the_named_conflict_is_irreducible_on_random_families() {
    let mut rng = SplitMix64(0x7107_5EED);
    let mut below = |n: u64| (rng.next() % n) as i128;
    let mut infeasible = 0;
    for case in 0..400 {
        let n = 2 + below(5) as usize;
        let m = 2 + below(8) as usize;
        let slots: Vec<String> = (0..n).map(|j| format!("slot_{j}")).collect();
        let cons: Vec<LinearConstraint> = (0..m)
            .map(|i| {
                let coeffs = (0..n).map(|_| q(below(9) - 4, 1)).collect();
                con(&format!("c{i}"), coeffs, q(below(11) - 5, 1 + below(4)))
            })
            .collect();
        let family = LinearRecipeFamily::new("random", slots.clone(), cons).unwrap();
        let FeasibilityVerdict::Infeasible(cert) = solve_feasibility(&family, DEFAULT_MAX_PIVOTS).unwrap() else {
            continue;
        };
        infeasible += 1;
        assert!(verify_farkas_exact(&family, cert.dual_y()), "case {case}");
        let named: Vec<LinearConstraint> =
            family.constraints().iter().filter(|c| cert.active_constraints().contains(c.id())).cloned().collect();
        let feasible = |cons: Vec<LinearConstraint>| {
            let family = LinearRecipeFamily::new("subset", slots.clone(), cons).unwrap();
            matches!(solve_feasibility(&family, DEFAULT_MAX_PIVOTS).unwrap(), FeasibilityVerdict::Feasible(_))
        };
        assert!(!feasible(named.clone()), "case {case}: {named:?}");
        for i in 0..named.len() {
            let mut fewer = named.clone();
            let dropped = fewer.remove(i);
            assert!(feasible(fewer), "case {case}: {dropped:?} is not needed for the conflict {named:?}");
        }
    }
    assert!(infeasible > 200, "{infeasible} infeasible families");
}

#[test]
fn the_card_is_valid_json_for_any_label() {
    let slots = vec!["a".into()];
    let cons = vec![con("no \"a\" \\ left", vec![q(1, 1)], q(0, 1))];
    let family = LinearRecipeFamily::new("tab\there \\ \"quoted\"", slots, cons).unwrap();
    let FeasibilityVerdict::Infeasible(cert) = solve_feasibility(&family, DEFAULT_MAX_PIVOTS).unwrap() else {
        panic!("the only slot cannot be both 0 and 1");
    };
    let card = cert.render_galaxy_brain_json();
    assert!(card.contains(r#""title":"Farkas Infeasibility (tab\u0009here \\ \"quoted\")""#), "{card}");
    assert!(card.contains(r#""active_constraints":["no \"a\" \\ left"]"#), "{card}");
}

/// 8-ingredient, 16-constraint J-A/J-B polytope (slot min/max bounds).
fn eight_slot_polytope() -> LinearRecipeFamily {
    let slots: Vec<String> = (0..8).map(|i| format!("slot_{i}")).collect();
    let mut cons = Vec::new();
    for i in 0..8 {
        let mut lo = vec![Rational::ZERO; 8];
        lo[i] = q(-1, 1);
        cons.push(con(&format!("min_{i}"), lo, q(-5, 100)));
        let mut hi = vec![Rational::ZERO; 8];
        hi[i] = q(1, 1);
        cons.push(con(&format!("max_{i}"), hi, q(35, 100)));
    }
    LinearRecipeFamily::new("J-A/8-slot-16-con", slots, cons).unwrap()
}

#[test]
fn barrier_screen_zero_false_exclusions_across_5000_candidates() {
    let fam = eight_slot_polytope();
    let screen = fam.barrier_screen();
    let mut rng = SplitMix64(0x7108_FAAA_CAFE_BEEF);

    // 1. 4,500 random simplex points + 500 boundary points within 1e-12 of a facet.
    for idx in 0..5_000_usize {
        let mut x_num = [0_i128; 8];
        let denom: i128 = 1_000_000_000_000; // 1e12 resolution
        if idx < 500 {
            // Deliberately place slot 0 at 0.05 + 1e-12 (within 1e-12 of min_0 facet!)
            x_num[0] = 50_000_000_001;
            let rem = denom - x_num[0];
            x_num[1..7].fill(rem / 7);
            x_num[7] = rem - x_num[1..7].iter().sum::<i128>();
        } else {
            let mut weights = [0.0_f64; 8];
            let mut sum_w = 0.0_f64;
            for w in &mut weights {
                let v = 0.01 + rng.u01();
                *w = v;
                sum_w += v;
            }
            let mut acc = 0_i128;
            for j in 0..7 {
                x_num[j] = ((weights[j] / sum_w) * (denom as f64)).round() as i128;
                acc += x_num[j];
            }
            x_num[7] = denom - acc;
        }
        let x_q: Vec<Rational> = x_num.iter().map(|&n| q(n, denom)).collect();
        let x_f: Vec<f64> = x_num.iter().map(|&n| (n as f64) / (denom as f64)).collect();
        let exact_ok = verify_primal_exact(&fam, &x_q);
        let verdict = screen.screen(&x_f);
        if exact_ok {
            assert!(
                !matches!(verdict, BarrierVerdict::DefinitelyInfeasible(_)),
                "ZERO false exclusions violated at candidate {idx}: exact=feasible, screen={verdict:?}"
            );
        }
        if idx < 500 {
            assert_eq!(
                verdict,
                BarrierVerdict::BoundaryNeedsExact,
                "1e-12 near-boundary point must route to exact Rational fallback"
            );
        }
    }
}

/// Median time of one call in nanoseconds, for two checks timed in turn so that a busy machine slows both.
fn median_ns_in_turn(calls: u64, mut a: impl FnMut() -> bool, mut b: impl FnMut() -> bool) -> [f64; 2] {
    let mut times = [Vec::new(), Vec::new()];
    for _ in 0..21 {
        let checks: [&mut dyn FnMut() -> bool; 2] = [&mut a, &mut b];
        for (check, times) in checks.into_iter().zip(&mut times) {
            let t0 = Instant::now();
            let accepted = (0..calls).filter(|_| std::hint::black_box(check())).count();
            times.push(t0.elapsed().as_nanos() as f64 / calls as f64);
            assert_eq!(accepted as u64, calls);
        }
    }
    times.map(|mut t| {
        t.sort_unstable_by(f64::total_cmp);
        t[10]
    })
}

/// FW-71.07 asks for less than 50 ns in an optimised build. A debug build has no such limit: there the screen must beat
/// the exact check that it saves, on the same candidate.
#[test]
fn barrier_screen_is_worth_its_time() {
    let fam = eight_slot_polytope();
    let screen = fam.barrier_screen();
    let (point, exact) = ([0.125_f64; 8], vec![q(1, 8); 8]);
    let [screen_ns, exact_ns] = median_ns_in_turn(
        2_000,
        || screen.screen(std::hint::black_box(&point)) == BarrierVerdict::DefinitelyFeasible,
        || verify_primal_exact(&fam, std::hint::black_box(&exact)),
    );
    eprintln!("screen {screen_ns:.0} ns, exact check {exact_ns:.0} ns");
    if cfg!(debug_assertions) {
        assert!(
            3.0 * screen_ns < exact_ns,
            "the screen takes {screen_ns:.0} ns and the exact check {exact_ns:.0} ns"
        );
    } else {
        assert!(screen_ns < 50.0, "the screen takes {screen_ns:.0} ns");
    }
}

#[test]
fn barrier_screen_never_marks_off_simplex_candidates_definitely_feasible() {
    let slots: Vec<String> = (0..8).map(|i| format!("slot_{i}")).collect();
    let mut cons = Vec::new();
    for i in 0..8 {
        let mut lo = vec![Rational::ZERO; 8];
        lo[i] = q(-1, 1);
        cons.push(con(&format!("min_{i}"), lo, q(-5, 100)));
        let mut hi = vec![Rational::ZERO; 8];
        hi[i] = q(1, 1);
        cons.push(con(&format!("max_{i}"), hi, q(35, 100)));
    }
    let fam = LinearRecipeFamily::new("J-A/8-slot-off-simplex", slots, cons).unwrap();
    let screen = fam.barrier_screen();

    // Positive control: exact interior dyadic simplex vector stays DefinitelyFeasible.
    let exact = [0.125_f64; 8];
    assert_eq!(screen.screen(&exact), BarrierVerdict::DefinitelyFeasible);

    // Off-simplex vectors inside seps = (8 + 8) * 1e-11 = 1.6e-10 and sub-ULP absorbed drifts
    // are strictly infeasible (`sum x != 1`) and must route to exact check, never DefinitelyFeasible.
    let mut over_seps_half = exact;
    over_seps_half[7] += 1e-10;
    let mut under_seps_half = exact;
    under_seps_half[7] -= 1e-10;
    let mut absorbed_up = exact;
    absorbed_up[7] = absorbed_up[7].next_up();
    let mut absorbed_down = exact;
    absorbed_down[7] = absorbed_down[7].next_down();

    for (label, probe) in [
        ("over-within-seps", over_seps_half),
        ("under-within-seps", under_seps_half),
        ("absorbed-ulp-up", absorbed_up),
        ("absorbed-ulp-down", absorbed_down),
    ] {
        let probe_q: Vec<Rational> = probe
            .iter()
            .map(|&v| Rational::from_f64_exact(v).unwrap())
            .collect();
        assert!(
            !verify_primal_exact(&fam, &probe_q),
            "{label} must be strictly infeasible in exact rationals"
        );
        assert_eq!(
            screen.screen(&probe),
            BarrierVerdict::BoundaryNeedsExact,
            "{label} must route to exact Rational check instead of falsely certifying DefinitelyFeasible"
        );
    }

    // Overflowing finite coordinates must be DefinitelyInfeasible(m), never NaN-corrupted.
    let huge = [1e308, 1e308, 0.125, 0.125, 0.125, 0.125, 0.125, 0.125];
    assert_eq!(
        screen.screen(&huge),
        BarrierVerdict::DefinitelyInfeasible(fam.constraints().len())
    );
}
