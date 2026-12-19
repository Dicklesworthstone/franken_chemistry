// The site checks command.rs against the bytes the FW-59.04 Lean comparison used, so its lint is allowed here.
#[allow(clippy::manual_is_multiple_of)]
#[path = "weighed_feed/command.rs"]
mod command;
#[path = "weighed_feed/relations.rs"]
mod relations;
mod support;

use std::collections::BTreeMap;

use fchem_formulation::basis::weighed::{ArticleRecord, BalanceCalibration, WeighedFeed, WeighingRecord};
use fchem_formulation::{BasisDecl, FormulationCode, FormulationId, FormulationSpec, Rational,
    RationalInterval, RecipeDecl};

fn q(text: &str) -> Rational {
    text.parse().unwrap()
}

fn interval(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

fn recipe(basis: BasisDecl, a: &str, b: &str) -> FormulationSpec {
    let fixture = include_str!("data/recipes/illustrative-2k-pu-a.toml");
    let compiled = RecipeDecl::from_toml(fixture).unwrap().compile().unwrap();
    let slots = ["solvent", "catalyst"].into_iter()
        .map(|key| (key.to_owned(), compiled.spec.slots()[key].clone())).collect();
    let amounts = BTreeMap::from([("solvent".into(), q(a)), ("catalyst".into(), q(b))]);
    FormulationSpec::from_amounts(slots, amounts, basis).unwrap()
}

fn record(recipe: &FormulationSpec) -> WeighingRecord {
    WeighingRecord {
        formulation: recipe.id(),
        source: "illustrative weighing event A".into(),
        calibration: BalanceCalibration {
            source: "illustrative balance calibration B".into(),
            scale: interval("1", "2"),
            offset_g: interval("0", "1"),
        },
        programmed_total_g: q("10"),
        indicated_g: BTreeMap::from([
            ("solvent".into(), interval("2", "3")),
            ("catalyst".into(), interval("6", "8")),
        ]),
    }
}

#[test]
fn shared_calibration_returns_sharp_bounds_and_feasible_joint_points() {
    let recipe = recipe(BasisDecl::MassGrams, "3", "7");
    let feed = WeighedFeed::bind(&recipe, record(&recipe)).unwrap();
    let bounds = feed.fraction_bounds().unwrap();
    assert_eq!(feed.total_g(), interval("8", "24"));
    assert_eq!(bounds["solvent"], interval("1/5", "4/11"));
    assert_eq!(bounds["catalyst"], interval("7/11", "4/5"));
    assert_eq!(feed.programmed_g(), recipe.amounts());

    // Direct normalization at 11^4 interior and boundary realizations.
    for i in 0..=10 {
        for j in 0..=10 {
            let a = Rational::new(20 + i, 10).unwrap();
            let b = Rational::new(60 + 2*j, 10).unwrap();
            let readings = BTreeMap::from([("solvent".into(), a), ("catalyst".into(), b)]);
            for k in 0..=10 {
                for l in 0..=10 {
                    let scale = Rational::new(10+k, 10).unwrap();
                    let offset = Rational::new(l, 10).unwrap();
                    let point = feed.evaluate(&readings, scale, offset).unwrap();
                    let total = a.checked_add(b).unwrap().checked_mul(scale).unwrap()
                        .checked_add(offset.checked_mul(q("2")).unwrap()).unwrap();
                    let expected_a = a.checked_mul(scale).unwrap().checked_add(offset).unwrap();
                    assert_eq!(point.mass_g["solvent"], expected_a);
                    assert_eq!(point.fractions["solvent"], expected_a.checked_div(total).unwrap());
                    assert_eq!(total, point.total_g);
                    assert_eq!(point.fractions["solvent"].checked_add(point.fractions["catalyst"]).unwrap(), Rational::ONE);
                    for (slot, fraction) in &point.fractions {
                        assert!(bounds[slot].contains(*fraction));
                    }
                }
            }
        }
    }
}

#[test]
fn relative_commands_are_scaled_separately_and_a_common_scale_cancels() {
    let recipe = recipe(BasisDecl::MassFraction, "1/4", "3/4");
    let mut input = record(&recipe);
    input.programmed_total_g = q("12");
    input.calibration.offset_g = interval("0", "0");
    input.indicated_g.insert("solvent".into(), interval("2", "2"));
    input.indicated_g.insert("catalyst".into(), interval("8", "8"));
    let feed = WeighedFeed::bind(&recipe, input).unwrap();
    assert_eq!(feed.programmed_g()["solvent"], q("3"));
    assert_eq!(feed.total_g(), interval("10", "20"));
    assert_eq!(feed.fraction_bounds().unwrap()["solvent"], interval("1/5", "1/5"));
    assert_eq!(recipe.amounts()["solvent"], q("1/4"));
}

#[test]
fn mismatched_records_and_nonphysical_supports_refuse() {
    let recipe = recipe(BasisDecl::MassGrams, "3", "7");
    let refuses = |input| assert_eq!(
        WeighedFeed::bind(&recipe, input).unwrap_err().code, FormulationCode::CompositionEnclosure
    );
    let mut input = record(&recipe);
    input.formulation = FormulationId::from_full_bytes([0; 32]);
    refuses(input);
    let mut input = record(&recipe);
    input.indicated_g.remove("catalyst");
    refuses(input);
    let mut input = record(&recipe);
    input.calibration.offset_g = interval("-3", "1");
    refuses(input);
    let mut input = record(&recipe);
    input.indicated_g.values_mut().for_each(|r| *r = interval("0", "1"));
    refuses(input);
    let mut input = record(&recipe);
    input.calibration.scale = interval("0", "1");
    refuses(input);
    let mut input = record(&recipe);
    input.programmed_total_g = q("9");
    refuses(input);
}

#[test]
fn proportional_gram_commands_cannot_share_a_weighing_record() {
    let small = recipe(BasisDecl::MassGrams, "3", "7");
    let large = recipe(BasisDecl::MassGrams, "30", "70");
    assert_eq!(small.id(), large.id());
    assert!(WeighedFeed::bind(&small, record(&small)).is_ok());
    assert!(WeighedFeed::bind(&large, record(&small)).is_err());
}

fn article_record(feed: &WeighedFeed) -> ArticleRecord {
    ArticleRecord {
        feed_source: feed.record().source.clone(),
        calibration_source: feed.record().calibration.source.clone(),
        source: "finished test article after conditioning".into(),
        indicated_g: interval("6", "7"),
        retained_slots: BTreeMap::from([("catalyst".into(), "declared whole-slot retention".into())]),
    }
}

#[test]
fn article_loss_and_fractions_share_one_balance_at_both_weighings() {
    let recipe = recipe(BasisDecl::MassGrams, "7", "3");
    let mut input = record(&recipe);
    input.indicated_g = BTreeMap::from([
        ("solvent".into(), interval("6", "8")),
        ("catalyst".into(), interval("2", "3")),
    ]);
    let feed = WeighedFeed::bind(&recipe, input).unwrap();
    let result = feed.finish_article(article_record(&feed)).unwrap();
    let bounds = result.bounds();
    assert_eq!(bounds.article_mass_g, interval("6", "15"));
    assert_eq!(bounds.net_loss_g, interval("1", "11"));
    assert_eq!(bounds.retained_fractions["catalyst"], interval("2/7", "4/7"));
    assert_eq!(bounds.remainder_fraction, interval("3/7", "5/7"));

    for a in [q("6"), q("7"), q("8")] {
        for b in [q("2"), q("5/2"), q("3")] {
            let feed_readings = BTreeMap::from([("solvent".into(), a), ("catalyst".into(), b)]);
            for article in [q("6"), q("13/2"), q("7")] {
                for scale in [q("1"), q("3/2"), q("2")] {
                    for offset in [q("0"), q("1/2"), q("1")] {
                        let p = result.evaluate(&feed_readings, article, scale, offset).unwrap();
                        let final_g = article.checked_mul(scale).unwrap().checked_add(offset).unwrap();
                        let retained_g = b.checked_mul(scale).unwrap().checked_add(offset).unwrap();
                        let feed_g = a.checked_mul(scale).unwrap().checked_add(offset).unwrap()
                            .checked_add(retained_g).unwrap();
                        assert_eq!(p.net_loss_g, feed_g.checked_sub(final_g).unwrap());
                        assert!(bounds.net_loss_g.contains(p.net_loss_g));
                        assert_eq!(p.retained_fractions["catalyst"], retained_g.checked_div(final_g).unwrap());
                        assert!(bounds.retained_fractions["catalyst"].contains(p.retained_fractions["catalyst"]));
                        assert_eq!(p.remainder_fraction.checked_add(p.retained_fractions["catalyst"]).unwrap(), Rational::ONE);
                    }
                }
            }
        }
    }
}

#[test]
fn article_binding_refuses_inconsistent_whole_batch_accounting() {
    let recipe = recipe(BasisDecl::MassGrams, "3", "7");
    let feed = WeighedFeed::bind(&recipe, record(&recipe)).unwrap();
    let mut record = article_record(&feed);
    // Catalyst reading extends to 8; an article as light as 6 cannot retain it all.
    assert!(feed.finish_article(record.clone()).is_err());
    record.retained_slots.clear();
    assert!(feed.finish_article(record.clone()).is_ok());
    let mut wrong = record.clone();
    wrong.feed_source = "different batch".into();
    assert!(feed.finish_article(wrong).is_err());
    let mut wrong = record.clone();
    wrong.calibration_source = "different balance".into();
    assert!(feed.finish_article(wrong).is_err());
    let mut wrong = record.clone();
    wrong.indicated_g = interval("8", "9");
    assert!(feed.finish_article(wrong).is_err());
    let mut wrong = record.clone();
    wrong.indicated_g = interval("0", "8");
    assert!(feed.finish_article(wrong).is_err());
    record.retained_slots.insert("unweighed".into(), "declared".into());
    assert!(feed.finish_article(record).is_err());
}

#[test]
fn retained_pcm_capacity_uses_its_identified_core_and_one_shared_article_balance() {
    use fchem_formulation::basis::weighed::ArticleDscTransfer;
    use fchem_formulation::{
        CoreDscCard, DscBranch, DscMassBasis, DscScan, IngredientRef, LicenseTier,
        QuantityInput, SpecRevisionRef,
    };
    let spec = RecipeDecl::from_toml(include_str!("data/recipes/illustrative-visco-pcm-b.toml"))
        .unwrap().compile().unwrap().spec;
    let mut input = record(&spec);
    input.programmed_total_g = q("80");
    input.indicated_g = spec.slots().keys().map(|name| (name.clone(), interval("10", "10"))).collect();
    input.indicated_g.insert("mpcm".into(), interval("8", "10"));
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    let mut record = article_record(&feed);
    record.indicated_g = interval("50", "60");
    record.retained_slots = BTreeMap::from([("mpcm".into(), "all capsule mass retained".into())]);
    let article = feed.finish_article(record.clone()).unwrap();
    let mut transfer = ArticleDscTransfer {
        capsule_slot: "mpcm".into(),
        branch: DscBranch::Melting,
        core_retention_source: "synthetic intact core/shell premise".into(),
        enthalpy_transfer_source: "synthetic complete second heating on card support".into(),
    };
    let IngredientRef::PcmSubassembly { core, shell, .. } = spec.slots()["mpcm"].ingredient() else {
        panic!("fixture needs an identified capsule");
    };
    let make_card = |ingredient: &IngredientRef| CoreDscCard::new(
        ingredient.clone(),
        SpecRevisionRef::new(fs_blake3::hash_bytes(b"synthetic DSC"), "r1", LicenseTier::OpenRedistributable).unwrap(),
        QuantityInput::measured(interval("180", "200"), "synthetic DSC control").unwrap(),
        DscMassBasis::Core,
        DscScan { branch: DscBranch::Melting, scan_rate_k_per_min: q("5"), cycle_index: 2, thermal_history: "second heating".into() },
    ).unwrap();
    let card = make_card(core);
    let result = article.intact_core_capacity(&spec, &transfer, &card).unwrap();
    assert_eq!(result.core_mass_g, interval("32/5", "189/10"));
    assert_eq!(result.core_fraction, interval("8/75", "33/170"));
    assert_eq!(result.total_j, interval("1152", "3780"));
    assert_eq!(result.per_finished_g_j, interval("96/5", "660/17"));

    let mut readings: BTreeMap<_, _> = spec.slots().keys().map(|name| (name.clone(), q("10"))).collect();
    for mass in [q("8"), q("9"), q("10")] {
        readings.insert("mpcm".into(), mass);
        for scale in [q("1"), q("3/2"), q("2")] {
            for offset in [q("0"), q("1/2"), q("1")] {
                for final_reading in [q("50"), q("55"), q("60")] {
                    let point = article.evaluate(&readings, final_reading, scale, offset).unwrap();
                    for share in [q("4/5"), q("17/20"), q("9/10")] {
                        for h in [q("180"), q("190"), q("200")] {
                            let j = mass.checked_mul(scale).unwrap().checked_add(offset).unwrap()
                                .checked_mul(share).unwrap().checked_mul(h).unwrap();
                            assert!(result.total_j.contains(j));
                            assert!(result.per_finished_g_j.contains(j.checked_div(point.article_mass_g).unwrap()));
                        }
                    }
                }
            }
        }
    }
    assert!(article.intact_core_capacity(&spec, &transfer, &make_card(shell)).is_err());
    transfer.branch = DscBranch::Crystallization;
    assert!(article.intact_core_capacity(&spec, &transfer, &card).is_err());
    transfer.branch = DscBranch::Melting;
    record.retained_slots.clear();
    assert!(feed.finish_article(record).unwrap().intact_core_capacity(&spec, &transfer, &card).is_err());
    transfer.enthalpy_transfer_source.clear();
    assert!(article.intact_core_capacity(&spec, &transfer, &card).is_err());
}
