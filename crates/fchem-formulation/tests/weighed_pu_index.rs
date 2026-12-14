//! The achieved index uses the weighed batch and its shared balance calibration.
use std::collections::BTreeMap;

use fchem_formulation::basis::weighed::{
    ArticleRecord, BalanceCalibration, WeighedFeed, WeighingRecord,
};
use fchem_formulation::recipe::{BoundRecipePu, RecipePuContext};
use fchem_formulation::{
    FormulationCode, QuantityInput, Rational as R, RationalInterval as I, RecipeDecl,
};

fn q(s: &str) -> R {
    s.parse().unwrap()
}
fn i(a: &str, b: &str) -> I {
    I::new(q(a), q(b)).unwrap()
}

fn chemistry(residual: I) -> BoundRecipePu {
    let recipe =
        RecipeDecl::from_toml(include_str!("data/recipes/illustrative-2k-pu-a.toml")).unwrap();
    recipe
        .bind_pu(&RecipePuContext {
            batch_mass_g: None,
            residual_water_g: QuantityInput::specified(residual, "illustrative moisture assay")
                .unwrap(),
            inactive: BTreeMap::from([
                ("solvent".into(), "illustrative inactive solvent".into()),
                ("catalyst".into(), "illustrative inactive catalyst".into()),
            ]),
        })
        .unwrap()
}

fn record(inputs: &BoundRecipePu) -> WeighingRecord {
    WeighingRecord {
        formulation: inputs.bound().formulation_id(),
        source: "batch A".into(),
        programmed_total_g: inputs.batch_mass_g(),
        calibration: BalanceCalibration {
            source: "balance B".into(),
            scale: i("1", "2"),
            offset_g: i("0", "0"),
        },
        indicated_g: inputs
            .bound()
            .slot_masses_g()
            .iter()
            .map(|(k, v)| (k.clone(), I::point(*v)))
            .collect(),
    }
}

fn article(rec: &WeighingRecord, reading: I) -> ArticleRecord {
    ArticleRecord {
        feed_source: rec.source.clone(),
        calibration_source: rec.calibration.source.clone(),
        source: "synthetic whole article".into(),
        indicated_g: reading,
        retained_slots: BTreeMap::new(),
    }
}

#[test]
fn the_minimum_excess_can_be_strictly_inside_a_calibration_edge() {
    use fchem_formulation::{BasisDecl, FormulationSpec, compile_bound_pu};
    // Two readings make the offset derivative change sign at the NCO limit.
    let pu = chemistry(i("0", "0"));
    let slots = ["water", "hdi_trimer"]
        .map(|name| (name.to_owned(), pu.compiled().spec.slots()[name].clone()));
    let readings = BTreeMap::from([
        ("water".to_owned(), q("0.9")),
        ("hdi_trimer".to_owned(), q("20")),
    ]);
    let spec = FormulationSpec::from_amounts(slots.into(), readings.clone(), BasisDecl::MassGrams)
        .unwrap();
    let mut binding = pu.bound().binding().clone();
    binding.expected_formulation = spec.id();
    binding.hydroxyl.clear();
    binding.inactive.clear();
    let bound = compile_bound_pu(&spec, q("20.9"), &binding).unwrap();
    // Solve (0.9*s + o)/18.015 = (20*s + o)*0.221/84.034.
    let ratio = q("799140/16010537");
    for (scale, offset, expected_scale, expected_offset) in [
        (i("1", "1"), i("0", "0.2"), R::ONE, ratio),
        (
            i("1", "2"),
            i("0.07", "0.07"),
            q("0.07").checked_div(ratio).unwrap(),
            q("0.07"),
        ),
        (i("1", "2"), i("0", "0.2"), R::ONE, ratio),
    ] {
        let mut rec = record(&pu);
        rec.formulation = spec.id();
        rec.programmed_total_g = q("20.9");
        rec.indicated_g = readings
            .iter()
            .map(|(k, v)| (k.clone(), I::point(*v)))
            .collect();
        rec.calibration.scale = scale;
        rec.calibration.offset_g = offset;
        let feed = WeighedFeed::bind(&spec, rec).unwrap();
        let achieved = feed.achieved_pu_index(&bound).unwrap();
        let finished = feed
            .finish_article(article(feed.record(), i("18.6", "18.6")))
            .unwrap();
        let check = achieved.check_co2(&finished).unwrap();
        let best = check.minimum().unwrap();
        assert_eq!(
            (best.scale, best.offset_g),
            (expected_scale, expected_offset)
        );
        assert_eq!(
            best,
            check
                .at(&readings, q("18.6"), best.scale, best.offset_g)
                .unwrap()
        );
        assert!(best.excess_loss_lower_g > R::ZERO);
        for s in [scale.lo(), scale.hi()] {
            for o in [offset.lo(), offset.hi()] {
                let corner = check.at(&readings, q("18.6"), s, o).unwrap();
                assert!(best.excess_loss_lower_g < corner.excess_loss_lower_g);
            }
        }
    }
}

#[test]
fn water_reading_can_switch_inside_its_box_and_residual_is_already_in_the_feed() {
    let pu = chemistry(i("0.01", "0.1"));
    let mut rec = record(&pu);
    rec.indicated_g.insert("water".into(), i("0", "4"));
    rec.indicated_g.insert("hdi_trimer".into(), i("20", "25"));
    let feed = WeighedFeed::bind(&pu.compiled().spec, rec.clone()).unwrap();
    let achieved = feed.achieved_pu_index(pu.bound()).unwrap();
    let finished = feed.finish_article(article(&rec, i("124", "126"))).unwrap();
    let check = achieved.check_co2(&finished).unwrap();
    let best = check.minimum().unwrap();
    let mol = q("4.42").checked_div(q("84.034")).unwrap();
    assert_eq!(best.max_water_extent_mol, mol);
    assert_eq!(
        best.water_g,
        mol.checked_mul(q("18.015"))
            .unwrap()
            .checked_sub(q("0.1"))
            .unwrap()
    );
    assert_eq!(
        best.net_loss_g,
        q("14.05").checked_add(best.water_g).unwrap()
    );
    let mut readings = feed.programmed_g().clone();
    readings.insert("water".into(), best.water_g);
    readings.insert("hdi_trimer".into(), q("20"));
    assert_eq!(
        check.at(&readings, q("126"), R::ONE, R::ZERO).unwrap(),
        best
    );
    assert!(check.at(&readings, q("127"), R::ONE, R::ZERO).is_err());
    assert!(check.at(&readings, q("126"), q("3"), R::ZERO).is_err());
    readings.remove("water");
    assert!(check.at(&readings, q("126"), R::ONE, R::ZERO).is_err());
    rec.source = "another weighing".into();
    let other = WeighedFeed::bind(&pu.compiled().spec, rec.clone()).unwrap();
    let wrong = other
        .finish_article(article(&rec, i("124", "126")))
        .unwrap();
    assert_eq!(
        achieved.check_co2(&wrong).unwrap_err().code,
        FormulationCode::CompositionEnclosure
    );
    assert_eq!(feed.record().formulation, pu.compiled().spec.id());
}

#[test]
fn measured_gas_retention_uses_the_delivered_masses_and_clips_only_feasible_extents() {
    // Fix the corrected masses. Changing the assay then changes how much gas
    // could be produced at exhaustion, never the two checkpoint readings.
    let balance = |iso: &str, water: &str, moisture: I, loss: &str| {
        let pu = chemistry(moisture);
        let mut rec = record(&pu);
        rec.indicated_g.insert("water".into(), i(water, water));
        rec.indicated_g.insert("hdi_trimer".into(), i(iso, iso));
        let feed = WeighedFeed::bind(&pu.compiled().spec, rec.clone()).unwrap();
        let readings = rec
            .indicated_g
            .iter()
            .map(|(k, r)| (k.clone(), r.lo()))
            .collect();
        let mass = feed.total_g().lo().checked_sub(q(loss)).unwrap();
        let finished = feed.finish_article(article(&rec, I::point(mass))).unwrap();
        let achieved = feed.achieved_pu_index(pu.bound()).unwrap();
        let check = achieved.check_co2(&finished).unwrap();
        let result = check.balance_at(&readings, mass, R::ONE, R::ZERO).unwrap();
        assert_eq!(
            result.loss,
            check.at(&readings, mass, R::ONE, R::ZERO).unwrap()
        );
        assert_eq!(result.generated_co2_g.hi(), result.loss.co2_ceiling_g);
        result
    };
    // Excess delivered NCO forces all water to react under this assumption.
    // With residual water, generation spans 0.10..0.11 mol. Loss is 0.05 mol.
    let moisture = i("0", "0.18015");
    let row = balance("100", "1.8015", moisture, "2.20045");
    assert_eq!(row.water_extent_mol, i("0.1", "0.11"));
    assert_eq!(row.generated_co2_g, i("4.4009", "4.84099"));
    assert_eq!(row.minimum_retained_co2_g, q("2.20045"));
    assert_eq!(row.retained_fraction_if_only_co2, Some(i("1/2", "6/11")));
    let part = balance("100", "1.8015", moisture, "4.4009");
    assert_eq!(part.retained_fraction_if_only_co2, Some(i("0", "1/11")));
    let exact = balance("100", "1.8015", moisture, "4.84099");
    assert_eq!(exact.retained_fraction_if_only_co2, Some(I::point(R::ZERO)));
    let excess = balance("100", "1.8015", moisture, "5");
    assert_eq!(excess.retained_fraction_if_only_co2, None);
    assert_eq!(excess.loss.excess_loss_lower_g, q("0.15901"));

    // No NCO means no gas and an undefined retention fraction even at zero
    // loss. In contrast, every positive generation at zero loss must remain.
    let zero = balance("0", "1.8015", moisture, "0");
    assert_eq!(zero.generated_co2_g, I::point(R::ZERO));
    assert_eq!(zero.retained_fraction_if_only_co2, None);
    let partial = balance("10", "1.8015", moisture, "0");
    assert_eq!(partial.water_extent_mol.lo(), R::ZERO);
    assert_eq!(
        partial.water_extent_mol.hi(),
        q("2.21").checked_div(q("84.034")).unwrap()
    );
    assert_eq!(
        partial.retained_fraction_if_only_co2,
        Some(I::point(R::ONE))
    );
    let overlap = balance("10", "1.8015", moisture, "1");
    let fractions = overlap.retained_fraction_if_only_co2.unwrap();
    assert_eq!(fractions.lo(), R::ZERO);
    assert!(fractions.hi() > R::ZERO && fractions.hi() < R::ONE);
}

#[test]
fn actual_nco_delivered_changes_the_index_and_common_scale_cancels() {
    let pu = chemistry(i("0", "0"));
    let mut record = record(&pu);
    let iso = record.indicated_g["hdi_trimer"]
        .lo()
        .checked_div(q("2"))
        .unwrap();
    record
        .indicated_g
        .insert("hdi_trimer".into(), I::point(iso));
    let feed = WeighedFeed::bind(&pu.compiled().spec, record).unwrap();
    let achieved = feed.achieved_pu_index(pu.bound()).unwrap();
    assert_eq!(
        achieved.index(),
        pu.bound()
            .supplied_index()
            .checked_div(i("2", "2"))
            .unwrap()
    );
    assert_eq!(achieved.feed().record().source, "batch A");
    assert_eq!(
        achieved.chemistry().supplied_index(),
        pu.bound().supplied_index()
    );
    assert_eq!(
        achieved.active_h_lower_bound_eq(),
        pu.bound().balance().total_active_h_equivalents.lo()
    );
    assert!(!achieved.admitted());
}

#[test]
fn shared_offset_assays_and_moisture_have_attained_index_extrema() {
    let pu = chemistry(i("0.01", "0.03"));
    let mut rec = record(&pu);
    rec.indicated_g.insert("hdi_trimer".into(), i("20", "25"));
    rec.indicated_g
        .insert("polyester_diol".into(), i("60", "70"));
    rec.calibration.offset_g = i("-0.04", "0.01");
    let feed = WeighedFeed::bind(&pu.compiled().spec, rec).unwrap();
    let achieved = feed.achieved_pu_index(pu.bound()).unwrap();
    let mut indices = Vec::new();
    for scale in [q("1"), q("1.5"), q("2")] {
        for offset in [q("-0.04"), q("0"), q("0.01")] {
            let mass = |reading: R| {
                reading
                    .checked_mul(scale)
                    .unwrap()
                    .checked_add(offset)
                    .unwrap()
            };
            for iso in [q("20"), q("25")] {
                for diol in [q("60"), q("70")] {
                    let mut readings = feed.programmed_g().clone();
                    readings.insert("hdi_trimer".into(), iso);
                    readings.insert("polyester_diol".into(), diol);
                    let selected = achieved.index_at(&readings, scale, offset).unwrap();
                    let first = indices.len();
                    for oh in [q("108"), q("116")] {
                        for triol_oh in [q("320"), q("340")] {
                            for nco in [q("21.5"), q("22.1")] {
                                for residual in [q("0.01"), q("0.03")] {
                                    let water_eq = mass(q("0.06"))
                                        .checked_add(residual)
                                        .unwrap()
                                        .checked_div(q("9.0075"))
                                        .unwrap();
                                    let h = mass(diol)
                                        .checked_mul(oh)
                                        .unwrap()
                                        .checked_add(mass(q("10")).checked_mul(triol_oh).unwrap())
                                        .unwrap()
                                        .checked_div(q("56105"))
                                        .unwrap()
                                        .checked_add(water_eq)
                                        .unwrap();
                                    let index = mass(iso)
                                        .checked_mul(nco)
                                        .unwrap()
                                        .checked_div(q("42.017"))
                                        .unwrap()
                                        .checked_div(h)
                                        .unwrap();
                                    indices.push(index);
                                }
                            }
                        }
                    }
                    // With the weighing fixed, all 16 assay and moisture
                    // corners still contribute to this conditional range.
                    let values = &indices[first..];
                    assert_eq!(values.len(), 16);
                    assert_eq!(selected.lo(), *values.iter().min().unwrap());
                    assert_eq!(selected.hi(), *values.iter().max().unwrap());
                    assert!(selected.lo() < selected.hi());
                }
            }
        }
    }
    assert_eq!(achieved.index().lo(), *indices.iter().min().unwrap());
    assert_eq!(achieved.index().hi(), *indices.iter().max().unwrap());
}

#[test]
fn selecting_an_index_cannot_rewrite_the_original_batch_support() {
    let pu = chemistry(i("0", "0.01"));
    let feed = WeighedFeed::bind(&pu.compiled().spec, record(&pu)).unwrap();
    let achieved = feed.achieved_pu_index(pu.bound()).unwrap();
    let original = achieved.index();
    let readings = feed.programmed_g();
    let refuse = |values: &BTreeMap<String, R>, scale, offset| {
        let err = achieved.index_at(values, scale, offset).unwrap_err();
        assert_eq!(err.code, FormulationCode::CompositionEnclosure);
    };
    refuse(readings, q("2.1"), R::ZERO);
    refuse(readings, R::ONE, q("0.01"));
    let mut changed = readings.clone();
    changed.remove("triol");
    refuse(&changed, R::ONE, R::ZERO);
    changed.insert("triol".into(), q("10.1"));
    refuse(&changed, R::ONE, R::ZERO);
    changed.insert("triol".into(), q("10"));
    changed.insert("extra".into(), R::ZERO);
    refuse(&changed, R::ONE, R::ZERO);
    assert_eq!(achieved.index(), original);
    assert_eq!(feed.record().calibration.scale, i("1", "2"));
    assert!(achieved.index_at(readings, R::ONE, R::ZERO).is_ok());
}

#[test]
fn zero_demand_or_moisture_that_cannot_fit_the_weighed_batch_refuses() {
    let pu = chemistry(i("0", "0"));
    let mut rec = record(&pu);
    for name in ["polyester_diol", "triol", "water"] {
        rec.indicated_g.insert(name.into(), i("0", "1"));
    }
    let feed = WeighedFeed::bind(&pu.compiled().spec, rec).unwrap();
    assert_eq!(
        feed.achieved_pu_index(pu.bound()).unwrap_err().code,
        FormulationCode::CompositionEnclosure
    );

    let pu = chemistry(i("3", "4"));
    let mut rec = record(&pu);
    rec.indicated_g
        .values_mut()
        .for_each(|mass| *mass = i("0.01", "0.1"));
    let feed = WeighedFeed::bind(&pu.compiled().spec, rec).unwrap();
    let err = feed.achieved_pu_index(pu.bound()).unwrap_err();
    assert!(err.reason.contains("water") && err.reason.contains("exceed"));
}

#[test]
fn zero_delivered_isocyanate_is_a_valid_zero_index_with_positive_demand() {
    let pu = chemistry(i("0", "0"));
    let mut rec = record(&pu);
    rec.indicated_g.insert("hdi_trimer".into(), i("0", "0"));
    let feed = WeighedFeed::bind(&pu.compiled().spec, rec).unwrap();
    let achieved = feed.achieved_pu_index(pu.bound()).unwrap();
    assert!(achieved.active_h_lower_bound_eq() > R::ZERO);
    assert_eq!(achieved.index(), i("0", "0"));
}

#[test]
fn weighed_accounting_preserves_total_equivalent_weight_and_disjoint_acid_policy() {
    use fchem_formulation::{AcidConvention, AcidNumber, EquivalentWeight, compile_bound_pu};

    let pu = chemistry(i("0", "0"));
    let feed = WeighedFeed::bind(&pu.compiled().spec, record(&pu)).unwrap();
    let mut assays = pu.bound().binding().clone();
    assays.hydroxyl.remove("triol");
    assays.active_h.insert(
        "triol".into(),
        EquivalentWeight::new(QuantityInput::specified(i("150", "180"), "total H assay").unwrap())
            .unwrap(),
    );
    assays.acids.insert(
        "polyester_diol".into(),
        AcidNumber::new(QuantityInput::specified(i("1", "5"), "disjoint acid assay").unwrap())
            .unwrap(),
    );
    let mut results = Vec::new();
    for policy in [
        AcidConvention::ExcludeDeclared,
        AcidConvention::CountActiveHydrogen,
    ] {
        assays.acid_convention = policy;
        let expected = compile_bound_pu(&pu.compiled().spec, pu.batch_mass_g(), &assays).unwrap();
        let measured = feed.achieved_pu_index(&expected).unwrap();
        assert_eq!(measured.index(), expected.supplied_index());
        results.push(measured.index());
    }
    assert!(results[1].hi() < results[0].hi());
}
