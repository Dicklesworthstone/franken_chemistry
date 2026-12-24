//! Fixed rational oracles evaluated independently with Python Fraction from
//! the literal relations in plan §31.2 and illustrative inputs in §31.5–31.6.
//! These fixtures are synthetic arithmetic controls, not product measurements.

use fchem_elements::{Rational as R, RationalInterval as I, RefusalCode};
use fchem_formulation::*;
use std::collections::{BTreeMap, BTreeSet};

fn q(s: &str) -> R {
    s.parse().expect("valid test rational")
}
fn interval(lo: &str, hi: &str) -> I {
    I::new(q(lo), q(hi)).unwrap()
}
fn sample(lo: &str, hi: &str) -> QuantityInput {
    QuantityInput::illustrative(interval(lo, hi), "plan §31, illustrative only").unwrap()
}
fn polyol(name: &str, mass: &str, lo: &str, hi: &str) -> PolyolInput {
    PolyolInput {
        name: name.into(),
        mass_g: q(mass),
        oh_number: OhNumber::new(sample(lo, hi)).unwrap(),
    }
}
fn coating(ranges: bool) -> PuRecipe {
    PuRecipe {
        polyols: if ranges {
            vec![
                polyol("diol", "70", "108", "116"),
                polyol("triol", "10", "320", "340"),
            ]
        } else {
            vec![
                polyol("diol", "70", "112", "112"),
                polyol("triol", "10", "330", "330"),
            ]
        },
        additional_active_h: vec![],
        acids: vec![],
        acid_convention: AcidConvention::ExcludeDeclared,
        water_g: Some(sample("0.06", "0.06")),
        nco_content: NcoContent::new(if ranges {
            sample("21.5", "22.1")
        } else {
            sample("21.8", "21.8")
        })
        .unwrap(),
        target_index: IsocyanateIndex::new(q("105")).unwrap(),
    }
}
fn foam(ranges: bool) -> PuRecipe {
    PuRecipe {
        polyols: if ranges {
            vec![
                polyol("polyol_a", "70", "54", "58"),
                polyol("polyol_b", "30", "160", "180"),
            ]
        } else {
            vec![
                polyol("polyol_a", "70", "56", "56"),
                polyol("polyol_b", "30", "170", "170"),
            ]
        },
        additional_active_h: vec![EquivalentInput {
            name: "deoa_2oh_plus_1nh".into(),
            mass_g: q("0.5"),
            equivalent_weight: EquivalentWeight::new(sample("5257/150", "5257/150")).unwrap(),
        }],
        acids: vec![],
        acid_convention: AcidConvention::ExcludeDeclared,
        water_g: Some(sample("1.8", "1.8")),
        nco_content: NcoContent::new(if ranges {
            sample("30.5", "31.5")
        } else {
            sample("31", "31")
        })
        .unwrap(),
        target_index: IsocyanateIndex::new(q("90")).unwrap(),
    }
}
fn amounts(values: &[(&str, &str)]) -> BTreeMap<String, R> {
    values
        .iter()
        .map(|(name, value)| (name.to_string(), q(value)))
        .collect()
}

#[test]
fn coating_nominal_matches_independent_exact_oracle() {
    let out = compile_pu(&coating(false)).unwrap();
    assert_eq!(out.hydroxyl_equivalents, I::point(q("2228/11221")));
    assert_eq!(out.water_equivalents, I::point(q("8/1201")));
    assert_eq!(
        out.required_isocyanate_mass_g,
        I::point(q("87151535349/2098471270"))
    );
    assert!(!out.admitted());
    assert!(out.receipts.iter().all(|r| !r.admitted()));
}

#[test]
fn foam_nominal_counts_two_water_equivalents_and_deoa_nh() {
    let out = compile_pu(&foam(false)).unwrap();
    assert_eq!(out.hydroxyl_equivalents, I::point(q("1804/11221")));
    assert_eq!(out.water_equivalents, I::point(q("240/1201")));
    assert_eq!(out.additional_equivalents, I::point(q("75/5257")));
    assert_eq!(
        out.required_isocyanate_mass_g,
        I::point(q("1434706003860957/31374455730100"))
    );
    assert!(
        out.water_equivalents.lo()
            > out
                .total_active_h_equivalents
                .hi()
                .checked_div(q("2"))
                .unwrap()
    );
}

#[test]
fn coating_datasheet_endpoints_are_exact_and_enclose_nominal() {
    let out = compile_pu(&coating(true)).unwrap();
    assert_eq!(
        out.required_isocyanate_mass_g,
        interval("16855035516/425469863", "90027893118/2069593225")
    );
    let nominal = compile_pu(&coating(false))
        .unwrap()
        .required_isocyanate_mass_g
        .lo();
    assert!(out.required_isocyanate_mass_g.lo() < nominal);
    assert!(out.required_isocyanate_mass_g.hi() > nominal);
}

#[test]
fn foam_datasheet_endpoints_are_exact_and_enclose_nominal() {
    let out = compile_pu(&foam(true)).unwrap();
    assert_eq!(
        out.required_isocyanate_mass_g,
        interval(
            "156076817992077/3542277259850",
            "1464720645793221/30868416121550"
        )
    );
    let nominal = compile_pu(&foam(false))
        .unwrap()
        .required_isocyanate_mass_g
        .lo();
    assert!(out.required_isocyanate_mass_g.lo() < nominal);
    assert!(out.required_isocyanate_mass_g.hi() > nominal);
}

#[test]
fn absent_water_is_refused_instead_of_silently_using_dry_recipe() {
    let mut recipe = foam(false);
    recipe.water_g = None;
    let err = compile_pu(&recipe).unwrap_err();
    assert_eq!(err.code, RefusalCode::UnstatedUncertainty);
    assert!(!err.next_actions.is_empty());
    recipe.water_g = Some(QuantityInput::command(R::ZERO));
    let dry = compile_pu(&recipe).unwrap();
    assert_eq!(
        dry.required_isocyanate_mass_g,
        I::point(q("557786641437/26123610100"))
    );
    assert!(
        compile_pu(&foam(false))
            .unwrap()
            .required_isocyanate_mass_g
            .lo()
            > dry
                .required_isocyanate_mass_g
                .hi()
                .checked_mul(q("2"))
                .unwrap()
    );
}

#[test]
fn measured_moisture_bounds_and_source_survive_the_full_trace() {
    let mut recipe = coating(false);
    recipe.water_g = Some(
        QuantityInput::measured(
            interval("0.05", "0.07"),
            "moisture measurement M-001; stated bounds",
        )
        .unwrap(),
    );
    let out = compile_pu(&recipe).unwrap();
    assert!(out.required_isocyanate_mass_g.lo() < out.required_isocyanate_mass_g.hi());
    let aggregate = out.receipts.last().unwrap();
    let water = aggregate
        .inputs
        .iter()
        .find(|i| i.name == "total_participating_water")
        .unwrap();
    assert_eq!(water.value.kind(), InputKind::Measurement);
    assert_eq!(
        water.value.source(),
        "moisture measurement M-001; stated bounds"
    );
    assert_eq!(water.value.bounds(), interval("0.05", "0.07"));
}

#[test]
fn source_is_required_for_noncommand_inputs() {
    assert_eq!(
        QuantityInput::specified(interval("1", "2"), "")
            .unwrap_err()
            .code,
        RefusalCode::UnstatedUncertainty
    );
    assert_eq!(
        QuantityInput::measured(interval("1", "2"), "  ")
            .unwrap_err()
            .code,
        RefusalCode::UnstatedUncertainty
    );
}

#[test]
fn acid_counting_is_explicit_and_reported() {
    let mut recipe = coating(false);
    recipe.acids = vec![AcidInput {
        name: "diol_acid".into(),
        mass_g: q("70"),
        acid_number: AcidNumber::new(sample("1", "1")).unwrap(),
    }];
    let excluded = compile_pu(&recipe).unwrap();
    assert_eq!(excluded.acid_equivalents, I::point(q("14/11221")));
    assert_eq!(
        excluded.required_isocyanate_mass_g,
        compile_pu(&coating(false))
            .unwrap()
            .required_isocyanate_mass_g
    );
    recipe.acid_convention = AcidConvention::CountActiveHydrogen;
    let counted = compile_pu(&recipe).unwrap();
    assert_eq!(
        counted.total_active_h_equivalents,
        excluded
            .total_active_h_equivalents
            .checked_add(excluded.acid_equivalents)
            .unwrap()
    );
    assert!(counted.required_isocyanate_mass_g.lo() > excluded.required_isocyanate_mass_g.hi());
    assert!(counted.receipts.last().unwrap().operation.contains("COOH"));
}

#[test]
fn semantic_domains_refuse_invalid_or_division_by_zero_inputs() {
    for (lo, hi) in [("0", "0"), ("-1", "2"), ("99", "101")] {
        assert_eq!(
            NcoContent::new(sample(lo, hi)).unwrap_err().code,
            RefusalCode::CompositionUnclosed
        );
    }
    // fc-bd-001-caadp: an NCO mass fraction typed as mass percent is refused; real contents, from 1 %, are not.
    for (lo, hi) in [("0.215", "0.221"), ("0.5", "0.5"), ("0.99", "2")] {
        let refused = NcoContent::new(sample(lo, hi)).unwrap_err();
        assert_eq!(refused.code, RefusalCode::CompositionUnclosed, "{lo}..{hi}");
        assert!(
            refused.reason.contains("below 1 %"),
            "{lo}..{hi}: {refused}"
        );
        assert!(
            refused
                .next_actions
                .iter()
                .any(|a| a.contains("0.218 is 21.8")),
            "{lo}..{hi}: {refused}"
        );
    }
    for (lo, hi) in [("1", "1"), ("2", "2"), ("21.5", "22.1"), ("50", "50")] {
        assert!(NcoContent::new(sample(lo, hi)).is_ok(), "{lo}..{hi}");
    }
    // fc-bd-001-aphdf: a density in kg/m³, or at a temperature in °C, is refused; physical ones are not.
    for (lo, hi, t, fix) in [
        ("1080", "1120", "298.15", "1100 kg/m³ is 1.1 g/cm³"),
        ("26", "26", "298.15", "1100 kg/m³ is 1.1 g/cm³"),
        ("1.1", "1.1", "25", "25 °C is 298.15 K"),
    ] {
        let refused = Density::new(sample(lo, hi), q(t)).unwrap_err();
        assert_eq!(
            refused.code,
            RefusalCode::CompositionUnclosed,
            "{lo}..{hi} at {t}"
        );
        assert!(
            refused.next_actions.iter().any(|a| a.contains(fix)),
            "{lo}..{hi} at {t}: {refused}"
        );
    }
    for t in ["100", "298.15", "500"] {
        assert!(Density::new(sample("0.6", "22.6"), q(t)).is_ok(), "{t}");
    }
    assert!(EquivalentWeight::new(sample("0", "1")).is_err());
    assert!(OhNumber::new(sample("-1", "1")).is_err());
    assert!(AcidNumber::new(sample("-1", "1")).is_err());
    assert!(IsocyanateIndex::new(q("-1")).is_err());
    // fc-bd-001-ftm27: an NCO:OH ratio typed as the index, and an index of 0, are refused; real indices are not.
    for ratio in ["1.05", "21/20", "9.99", "0"] {
        let refused = IsocyanateIndex::new(q(ratio)).unwrap_err();
        assert_eq!(refused.code, RefusalCode::CompositionUnclosed, "{ratio}");
        assert!(refused.reason.contains("below 10"), "{ratio}: {refused}");
        assert!(
            refused.next_actions.iter().any(|a| a.contains("index 105")),
            "{ratio}: {refused}"
        );
    }
    for index in ["10", "50", "105", "1000"] {
        assert_eq!(IsocyanateIndex::new(q(index)).unwrap().value(), q(index));
    }
    let mut recipe = coating(false);
    recipe.water_g = Some(sample("-0.01", "0.01"));
    assert!(compile_pu(&recipe).is_err());
}

#[test]
fn zero_active_h_is_not_a_defined_dosage_problem() {
    let mut recipe = coating(false);
    recipe.polyols.clear();
    recipe.water_g = Some(QuantityInput::command(R::ZERO));
    assert_eq!(
        compile_pu(&recipe).unwrap_err().code,
        RefusalCode::CompositionUnclosed
    );
}

#[test]
fn overflow_is_typed_and_never_wrapped() {
    let mut recipe = coating(false);
    recipe.polyols[0].mass_g = R::integer(i128::MAX);
    assert_eq!(compile_pu(&recipe).unwrap_err().code, RefusalCode::Overflow);
    assert_eq!(
        ExactSimplex::from_masses(amounts(&[("a", &i128::MAX.to_string()), ("b", "1")]))
            .unwrap_err()
            .code,
        RefusalCode::Overflow
    );
}

#[test]
fn slot_order_does_not_change_any_balance_or_receipt() {
    let recipe = coating(true);
    let expected = compile_pu(&recipe).unwrap();
    let mut reversed = recipe.clone();
    reversed.polyols.reverse();
    assert_eq!(compile_pu(&reversed).unwrap(), expected);
}

#[test]
fn splitting_a_declared_polyol_preserves_equivalents_and_dose() {
    let original = coating(false);
    let mut split = original.clone();
    split.polyols = vec![
        polyol("diol_part_1", "20", "112", "112"),
        polyol("diol_part_2", "50", "112", "112"),
        original.polyols[1].clone(),
    ];
    let a = compile_pu(&original).unwrap();
    let b = compile_pu(&split).unwrap();
    assert_eq!(a.total_active_h_equivalents, b.total_active_h_equivalents);
    assert_eq!(a.required_isocyanate_mass_g, b.required_isocyanate_mass_g);
}

#[test]
fn duplicates_and_excessive_slots_refuse() {
    let mut recipe = coating(false);
    recipe.polyols.push(recipe.polyols[0].clone());
    assert!(compile_pu(&recipe).is_err());
    recipe.polyols = (0..=MAX_SLOTS)
        .map(|n| polyol(&format!("p{n}"), "1", "56", "56"))
        .collect();
    assert!(compile_pu(&recipe).is_err());
}

#[test]
fn exact_simplex_rejects_nonclosure_and_negative_amounts() {
    let valid = ExactSimplex::new(amounts(&[("a", "0.7"), ("b", "0.2"), ("c", "0.1")])).unwrap();
    assert_eq!(
        valid
            .fractions()
            .values()
            .try_fold(R::ZERO, |s, x| s.checked_add(*x))
            .unwrap(),
        R::ONE
    );
    assert!(
        ExactSimplex::new(amounts(&[
            ("a", "0.7"),
            ("b", "0.2"),
            ("c", "0.0999999999999999")
        ]))
        .is_err()
    );
    assert!(ExactSimplex::new(amounts(&[("a", "1.1"), ("b", "-0.1")])).is_err());
    assert!(ExactSimplex::new(BTreeMap::new()).is_err());
}

#[test]
fn mass_basis_is_explicit_and_recovers_pure_and_zero_endpoints() {
    let pure = ExactSimplex::from_masses(amounts(&[("a", "7")])).unwrap();
    assert_eq!(pure.feed.fractions()["a"], R::ONE);
    let zero = ExactSimplex::from_masses(amounts(&[("a", "7"), ("b", "0")])).unwrap();
    assert_eq!(zero.feed.fractions()["a"], R::ONE);
    assert_eq!(zero.feed.fractions()["b"], R::ZERO);
    assert_eq!(zero.total, q("7"));
    assert!(ExactSimplex::from_masses(amounts(&[("a", "0")])).is_err());
}

#[test]
fn pphp_is_not_a_simplex_and_retains_its_reference_basis() {
    let parts = amounts(&[
        ("polyol_a", "70"),
        ("polyol_b", "30"),
        ("water", "1.8"),
        ("capsules", "15"),
    ]);
    assert!(ExactSimplex::new(parts.clone()).is_err());
    let refs: BTreeSet<_> = ["polyol_a".to_string(), "polyol_b".to_string()].into();
    let result = ExactSimplex::from_pphp(parts.clone(), refs.clone()).unwrap();
    assert_eq!(result.total, q("116.8"));
    assert_eq!(result.feed.fractions()["water"], q("9/584"));
    assert_eq!(
        result.source_basis,
        AmountBasis::Pphp {
            polyol_reference: refs
        }
    );
    assert!(ExactSimplex::from_pphp(parts.clone(), ["polyol_a".to_string()].into()).is_err());
    assert!(ExactSimplex::from_pphp(parts, ["missing".to_string()].into()).is_err());
}

#[test]
fn convention_identity_is_full_and_explicitly_unadmitted() {
    let c = pu_convention();
    assert_eq!(c.id, "PU-CONV-1");
    assert_eq!(c.content_blake3.len(), 64);
    assert!(c.content_blake3.chars().all(|x| x.is_ascii_hexdigit()));
    assert!(c.status.contains("not re-verified"));
    let out = compile_pu(&coating(false)).unwrap();
    assert!(
        out.receipts
            .iter()
            .all(|r| r.convention == c && !r.admitted())
    );
}

#[test]
fn duplicate_labels_across_equivalent_channels_refuse() {
    let mut recipe = coating(false);
    recipe.additional_active_h.push(EquivalentInput {
        name: "diol".into(),
        mass_g: q("70"),
        equivalent_weight: EquivalentWeight::new(sample("500", "500")).unwrap(),
    });
    let err = compile_pu(&recipe).unwrap_err();
    assert_eq!(err.code, RefusalCode::CompositionUnclosed);
    assert!(
        err.next_actions
            .iter()
            .any(|action| action.contains("disjoint functional sites"))
    );

    recipe.additional_active_h.clear();
    recipe.acids.push(AcidInput {
        name: "diol".into(),
        mass_g: q("70"),
        acid_number: AcidNumber::new(sample("1", "1")).unwrap(),
    });
    assert_eq!(
        compile_pu(&recipe).unwrap_err().code,
        RefusalCode::CompositionUnclosed
    );

    recipe.acids[0].name = "extra".into();
    recipe.additional_active_h.push(EquivalentInput {
        name: "extra".into(),
        mass_g: q("1"),
        equivalent_weight: EquivalentWeight::new(sample("100", "100")).unwrap(),
    });
    assert_eq!(
        compile_pu(&recipe).unwrap_err().code,
        RefusalCode::CompositionUnclosed
    );
}

#[test]
fn separately_declared_functional_site_contributions_are_allowed() {
    let mut recipe = coating(false);
    recipe.additional_active_h.push(EquivalentInput {
        name: "additional_nh_sites".into(),
        mass_g: q("1"),
        equivalent_weight: EquivalentWeight::new(sample("100", "100")).unwrap(),
    });
    recipe.acids.push(AcidInput {
        name: "diol_cooh_sites".into(),
        mass_g: q("70"),
        acid_number: AcidNumber::new(sample("1", "1")).unwrap(),
    });
    recipe.acid_convention = AcidConvention::CountActiveHydrogen;
    let out = compile_pu(&recipe).unwrap();
    assert_eq!(out.additional_equivalents, I::point(q("1/100")));
    assert_eq!(out.acid_equivalents, I::point(q("14/11221")));
}

/// f20lj: `ExactSimplex::from_masses` on generated nonnegative amounts, for `formal/match/Simplex.lean`, which runs
/// `FChem.Simplex.fractions` on the same amounts. Each `FW59S` line holds the amounts in slot order and Rust's
/// total and fractions, or `refused`. Case families, by `case % 4`:
/// - 0: integers 0 to 4, so all-zero totals occur;
/// - 1: fractions with denominators up to 12;
/// - 2: family 1 times a common factor p/q with p, q up to 10^6;
/// - 3: up to MAX_SLOTS slots.
///
/// Amounts stay far below `i128` overflow, which the model leaves out. `FCHEM_FW59_SIMPLEX` sets the count (default
/// 20,000). Run with `-- --ignored --nocapture`.
#[test]
#[ignore = "fc-bd-001-f20lj dump: run with --ignored --nocapture, then formal/match_vs_rust.py"]
fn fw59_simplex_dump_amounts_and_rust_fractions() {
    let cases: u64 = std::env::var("FCHEM_FW59_SIMPLEX")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000);
    let seed: u64 = 590_006;
    let mut state = seed;
    let mut draw = |bound: u64| {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % bound
    };
    println!("FW59S {{\"seed\":{seed},\"cases\":{cases}}}");
    for case in 0..cases {
        let family = case % 4;
        let slots = if family == 3 {
            1 + draw(MAX_SLOTS as u64)
        } else {
            1 + draw(8)
        };
        let factor = R::new(1 + draw(1_000_000) as i128, 1 + draw(1_000_000) as i128).unwrap();
        let mut map = BTreeMap::new();
        for slot in 0..slots {
            let value = match family {
                0 => R::integer(draw(5) as i128),
                _ => R::new(draw(1_000) as i128, 1 + draw(12) as i128).unwrap(),
            };
            let value = if family == 2 {
                value.checked_mul(factor).unwrap()
            } else {
                value
            };
            map.insert(format!("s{slot:02}"), value);
        }
        let shown: Vec<String> = map.values().map(|v| format!("\"{v}\"")).collect();
        let rust = match ExactSimplex::from_masses(map) {
            Ok(d) => {
                let fractions: Vec<String> =
                    d.feed.fractions().values().map(|v| v.to_string()).collect();
                format!("total={} fractions={}", d.total, fractions.join(","))
            }
            Err(_) => "refused".to_string(),
        };
        println!(
            "FW59S {{\"case\":{case},\"family\":{family},\"amounts\":[{}],\"rust\":\"{rust}\"}}",
            shown.join(",")
        );
    }
}
