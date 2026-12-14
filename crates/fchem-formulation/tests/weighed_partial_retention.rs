use std::collections::BTreeMap;

use fchem_formulation::basis::weighed::{
    ArticleBounds, ArticlePoint, ArticleRecord, BalanceCalibration, RetainedFraction, WeighedFeed,
    WeighingRecord,
};
use fchem_formulation::{
    BasisDecl, FormulationCode, FormulationSpec, Rational, RationalInterval, RecipeDecl,
};

fn q(text: &str) -> Rational {
    text.parse().unwrap()
}
fn interval(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}
fn add(a: Rational, b: Rational) -> Rational {
    a.checked_add(b).unwrap()
}
fn sub(a: Rational, b: Rational) -> Rational {
    a.checked_sub(b).unwrap()
}
fn mul(a: Rational, b: Rational) -> Rational {
    a.checked_mul(b).unwrap()
}
fn div(a: Rational, b: Rational) -> Rational {
    a.checked_div(b).unwrap()
}

fn feed(readings: &[(&str, &str, &str)], scale: (&str, &str), offset: (&str, &str)) -> WeighedFeed {
    let fixture = RecipeDecl::from_toml(include_str!("data/recipes/illustrative-2k-pu-a.toml"))
        .unwrap()
        .compile()
        .unwrap()
        .spec;
    let slots = readings
        .iter()
        .map(|(name, _, _)| ((*name).to_owned(), fixture.slots()[*name].clone()))
        .collect();
    let amounts = readings
        .iter()
        .map(|(name, lo, _)| ((*name).to_owned(), q(lo)))
        .collect();
    let spec = FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams).unwrap();
    let programmed_total_g = spec.amounts().values().copied().fold(Rational::ZERO, add);
    WeighedFeed::bind(
        &spec,
        WeighingRecord {
            formulation: spec.id(),
            source: "synthetic feed event".into(),
            calibration: BalanceCalibration {
                source: "synthetic shared calibration".into(),
                scale: interval(scale.0, scale.1),
                offset_g: interval(offset.0, offset.1),
            },
            programmed_total_g,
            indicated_g: readings
                .iter()
                .map(|(name, lo, hi)| ((*name).to_owned(), interval(lo, hi)))
                .collect(),
        },
    )
    .unwrap()
}

fn record(feed: &WeighedFeed, lo: &str, hi: &str, retained: &[&str]) -> ArticleRecord {
    ArticleRecord {
        feed_source: feed.record().source.clone(),
        calibration_source: feed.record().calibration.source.clone(),
        source: "synthetic final whole-article weighing".into(),
        indicated_g: interval(lo, hi),
        retained_slots: retained
            .iter()
            .map(|name| {
                (
                    (*name).to_owned(),
                    "synthetic complete-retention premise".into(),
                )
            })
            .collect(),
    }
}

fn partial(slot: &str, fraction: &str) -> BTreeMap<String, RetainedFraction> {
    BTreeMap::from([(
        slot.to_owned(),
        RetainedFraction {
            fraction: q(fraction),
            source: "synthetic conditional retention premise".into(),
        },
    )])
}

fn coordinates<T: Copy>(
    scalars: [(&str, T); 4],
    maps: [(&str, &BTreeMap<String, T>); 3],
) -> BTreeMap<String, T> {
    scalars
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .chain(maps.into_iter().flat_map(|(name, values)| {
            values
                .iter()
                .map(move |(slot, value)| (format!("{name}:{slot}"), *value))
        }))
        .collect()
}

fn bound_coordinates(b: &ArticleBounds) -> BTreeMap<String, RationalInterval> {
    coordinates(
        [
            ("article", b.article_mass_g),
            ("loss", b.net_loss_g),
            ("unassigned", b.unassigned_loss_g),
            ("remainder", b.remainder_fraction),
        ],
        [
            ("retained", &b.retained_mass_g),
            ("outgoing", &b.outgoing_mass_g),
            ("fraction", &b.retained_fractions),
        ],
    )
}

fn point_coordinates(p: &ArticlePoint) -> BTreeMap<String, Rational> {
    coordinates(
        [
            ("article", p.article_mass_g),
            ("loss", p.net_loss_g),
            ("unassigned", p.unassigned_loss_g),
            ("remainder", p.remainder_fraction),
        ],
        [
            ("retained", &p.retained_mass_g),
            ("outgoing", &p.outgoing_mass_g),
            ("fraction", &p.retained_fractions),
        ],
    )
}

#[test]
fn every_projection_matches_independent_joint_corner_oracle() {
    let feed = feed(
        &[
            ("solvent", "10", "12"),
            ("catalyst", "2", "3"),
            ("water", "4", "5"),
        ],
        ("9/10", "11/10"),
        ("-1/10", "1/10"),
    );
    let declarations = partial("solvent", "1/2");
    let article = feed
        .finish_article_with_partial_retention(
            record(&feed, "19/2", "21/2", &["catalyst"]),
            declarations.clone(),
        )
        .unwrap();
    assert_eq!(article.partial_retention(), &declarations);
    let mut extrema = BTreeMap::<String, RationalInterval>::new();

    // Enumerate the ORIGINAL six-dimensional support, not independently
    // projected mass/fraction intervals. Direct mass accounting is the oracle.
    for corner in 0..64 {
        let endpoint = |range: RationalInterval, bit: usize| {
            if corner & (1 << bit) == 0 {
                range.lo()
            } else {
                range.hi()
            }
        };
        let readings: BTreeMap<_, _> = feed
            .record()
            .indicated_g
            .iter()
            .enumerate()
            .map(|(i, (name, range))| (name.clone(), endpoint(*range, i)))
            .collect();
        let final_reading = endpoint(article.record().indicated_g, 3);
        let scale = endpoint(feed.record().calibration.scale, 4);
        let offset = endpoint(feed.record().calibration.offset_g, 5);
        let corrected = |reading| add(mul(reading, scale), offset);
        let solvent = corrected(readings["solvent"]);
        let catalyst = corrected(readings["catalyst"]);
        let water = corrected(readings["water"]);
        let final_mass = corrected(final_reading);
        let retained_solvent = div(solvent, q("2"));
        let outgoing_solvent = sub(solvent, retained_solvent);
        let total = add(add(solvent, catalyst), water);
        let loss = sub(total, final_mass);
        let unassigned = sub(loss, outgoing_solvent);
        let remainder = sub(sub(final_mass, catalyst), retained_solvent);
        let expected = BTreeMap::from([
            ("article".into(), final_mass),
            ("loss".into(), loss),
            ("unassigned".into(), unassigned),
            ("remainder".into(), div(remainder, final_mass)),
            ("retained:solvent".into(), retained_solvent),
            ("retained:catalyst".into(), catalyst),
            ("outgoing:solvent".into(), outgoing_solvent),
            ("outgoing:catalyst".into(), Rational::ZERO),
            ("fraction:solvent".into(), div(retained_solvent, final_mass)),
            ("fraction:catalyst".into(), div(catalyst, final_mass)),
        ]);
        let point = article
            .evaluate(&readings, final_reading, scale, offset)
            .unwrap();
        assert_eq!(point_coordinates(&point), expected, "corner {corner}");
        assert_eq!(add(final_mass, loss), total);
        assert_eq!(add(retained_solvent, outgoing_solvent), solvent);
        assert_eq!(add(add(retained_solvent, catalyst), remainder), final_mass);
        assert_eq!(add(outgoing_solvent, unassigned), loss);
        assert!(unassigned >= Rational::ZERO && remainder >= Rational::ZERO);
        assert_eq!(
            add(
                add(
                    point.retained_fractions["solvent"],
                    point.retained_fractions["catalyst"]
                ),
                point.remainder_fraction
            ),
            Rational::ONE
        );
        for (name, value) in expected {
            extrema
                .entry(name)
                .and_modify(|range| {
                    *range = RationalInterval::new(range.lo().min(value), range.hi().max(value))
                        .unwrap();
                })
                .or_insert(RationalInterval::point(value));
        }
    }
    // Equality of endpoints checks sharpness, not merely enclosure.
    assert_eq!(extrema, bound_coordinates(article.bounds()));
    assert_eq!(article.bounds().unassigned_loss_g.lo(), q("3/10"));
}

#[test]
fn shared_scale_cancels_in_fully_accounted_loss() {
    let feed = feed(
        &[("solvent", "6", "6"), ("catalyst", "4", "4")],
        ("1", "2"),
        ("0", "0"),
    );
    let article = feed
        .finish_article_with_partial_retention(
            record(&feed, "7", "7", &["catalyst"]),
            partial("solvent", "1/2"),
        )
        .unwrap();
    let bounds = article.bounds();
    assert_eq!(bounds.net_loss_g, interval("3", "6"));
    assert_eq!(bounds.outgoing_mass_g["solvent"], interval("3", "6"));
    assert_eq!(bounds.unassigned_loss_g, interval("0", "0"));
    assert_eq!(bounds.remainder_fraction, interval("0", "0"));
    assert_eq!(bounds.retained_fractions["solvent"], interval("3/7", "3/7"));
    assert_eq!(
        bounds.retained_fractions["catalyst"],
        interval("4/7", "4/7")
    );
    for scale in [q("1"), q("3/2"), q("2")] {
        let readings = BTreeMap::from([("solvent".into(), q("6")), ("catalyst".into(), q("4"))]);
        let point = article
            .evaluate(&readings, q("7"), scale, Rational::ZERO)
            .unwrap();
        assert_eq!(point.unassigned_loss_g, Rational::ZERO);
        assert_eq!(point.outgoing_mass_g["solvent"], point.net_loss_g);
    }
}

#[test]
fn multiple_partial_slots_combine_fractional_weights_for_the_shared_offset() {
    let feed = feed(
        &[("solvent", "6", "6"), ("catalyst", "4", "4")],
        ("1", "2"),
        ("0", "1"),
    );
    let mut declarations = partial("solvent", "1/2");
    declarations.extend(partial("catalyst", "1/2"));
    let article = feed
        .finish_article_with_partial_retention(record(&feed, "5", "5", &[]), declarations)
        .unwrap();
    let bounds = article.bounds();
    assert_eq!(bounds.net_loss_g, interval("5", "11"));
    assert_eq!(bounds.unassigned_loss_g, interval("0", "0"));
    assert_eq!(bounds.remainder_fraction, interval("0", "0"));
    assert_eq!(
        bounds.retained_fractions["solvent"],
        interval("7/12", "3/5")
    );
    assert_eq!(
        bounds.retained_fractions["catalyst"],
        interval("2/5", "5/12")
    );
    let readings = BTreeMap::from([("solvent".into(), q("6")), ("catalyst".into(), q("4"))]);
    for scale in [q("1"), q("3/2"), q("2")] {
        for offset in [q("0"), q("1/2"), q("1")] {
            let p = article.evaluate(&readings, q("5"), scale, offset).unwrap();
            assert_eq!(
                add(p.outgoing_mass_g["solvent"], p.outgoing_mass_g["catalyst"]),
                p.net_loss_g
            );
            assert_eq!(
                add(p.retained_mass_g["solvent"], p.retained_mass_g["catalyst"]),
                p.article_mass_g
            );
            assert_eq!(p.unassigned_loss_g, Rational::ZERO);
        }
    }
}

#[test]
fn impossible_retention_and_assigned_loss_refuse_the_whole_support() {
    let feed = feed(
        &[("solvent", "6", "6"), ("catalyst", "4", "4")],
        ("1", "1"),
        ("0", "0"),
    );
    // Fully accounted material forces exactly seven grams: either side violates
    // a different balance. Even a support containing seven must refuse if an
    // endpoint is infeasible; the constructor must not condition it away.
    for (lo, hi) in [("6", "6"), ("9", "9"), ("6", "7"), ("7", "8")] {
        let result = feed.finish_article_with_partial_retention(
            record(&feed, lo, hi, &["catalyst"]),
            partial("solvent", "1/2"),
        );
        assert_eq!(
            result.unwrap_err().code,
            FormulationCode::CompositionEnclosure
        );
    }
    assert!(
        feed.finish_article_with_partial_retention(
            record(&feed, "7", "7", &["catalyst"]),
            partial("solvent", "1/2"),
        )
        .is_ok()
    );
}

#[test]
fn zero_and_one_are_explicit_mass_accounting_premises() {
    let feed = feed(
        &[("solvent", "6", "6"), ("catalyst", "4", "4")],
        ("1", "1"),
        ("0", "0"),
    );
    let removed = feed
        .finish_article_with_partial_retention(
            record(&feed, "4", "4", &["catalyst"]),
            partial("solvent", "0"),
        )
        .unwrap();
    assert_eq!(
        removed.bounds().retained_mass_g["solvent"],
        interval("0", "0")
    );
    assert_eq!(
        removed.bounds().outgoing_mass_g["solvent"],
        interval("6", "6")
    );
    assert_eq!(
        removed.bounds().retained_fractions["solvent"],
        interval("0", "0")
    );
    assert_eq!(removed.bounds().unassigned_loss_g, interval("0", "0"));
    // Omitting a slot leaves its loss unassigned; declaring zero assigns all
    // its mass to outgoing material and can therefore contradict a weighing.
    assert!(
        feed.finish_article(record(&feed, "7", "7", &["catalyst"]))
            .is_ok()
    );
    assert!(
        feed.finish_article_with_partial_retention(
            record(&feed, "7", "7", &["catalyst"]),
            partial("solvent", "0"),
        )
        .is_err()
    );
    let full = feed
        .finish_article(record(&feed, "10", "10", &["solvent", "catalyst"]))
        .unwrap();
    let one = feed
        .finish_article_with_partial_retention(
            record(&feed, "10", "10", &["catalyst"]),
            partial("solvent", "1"),
        )
        .unwrap();
    assert_eq!(
        bound_coordinates(full.bounds()),
        bound_coordinates(one.bounds())
    );
}

#[test]
fn invalid_declarations_and_out_of_support_realizations_refuse() {
    let feed = feed(
        &[("solvent", "6", "6"), ("catalyst", "4", "4")],
        ("1", "2"),
        ("0", "0"),
    );
    let input = record(&feed, "7", "7", &["catalyst"]);
    for declaration in [
        partial("solvent", "-1/2"),
        partial("solvent", "3/2"),
        partial("missing", "1/2"),
        partial("catalyst", "1"),
        partial("catalyst", "0"),
    ] {
        assert_eq!(
            feed.finish_article_with_partial_retention(input.clone(), declaration)
                .unwrap_err()
                .code,
            FormulationCode::CompositionEnclosure
        );
    }
    let mut missing_source = partial("solvent", "1/2");
    missing_source.get_mut("solvent").unwrap().source = "  \t ".into();
    assert_eq!(
        feed.finish_article_with_partial_retention(input.clone(), missing_source)
            .unwrap_err()
            .code,
        FormulationCode::CompositionEnclosure
    );
    let article = feed
        .finish_article_with_partial_retention(input, partial("solvent", "1/2"))
        .unwrap();
    let readings = BTreeMap::from([("solvent".into(), q("6")), ("catalyst".into(), q("4"))]);
    for (article_reading, scale, offset) in [
        (q("8"), q("1"), q("0")),
        (q("7"), q("3"), q("0")),
        (q("7"), q("1"), q("1")),
    ] {
        assert!(
            article
                .evaluate(&readings, article_reading, scale, offset)
                .is_err()
        );
    }
    let mut outside = readings;
    outside.insert("solvent".into(), q("5"));
    assert!(article.evaluate(&outside, q("7"), q("1"), q("0")).is_err());
}

#[test]
fn legacy_full_retention_is_unchanged_and_partial_one_is_equivalent() {
    let feed = feed(
        &[("solvent", "6", "8"), ("catalyst", "2", "3")],
        ("1", "2"),
        ("0", "1"),
    );
    let old = feed
        .finish_article(record(&feed, "6", "7", &["catalyst"]))
        .unwrap();
    let empty = feed
        .finish_article_with_partial_retention(
            record(&feed, "6", "7", &["catalyst"]),
            BTreeMap::new(),
        )
        .unwrap();
    let one = feed
        .finish_article_with_partial_retention(
            record(&feed, "6", "7", &[]),
            partial("catalyst", "1"),
        )
        .unwrap();
    assert_eq!(
        bound_coordinates(old.bounds()),
        bound_coordinates(empty.bounds())
    );
    assert_eq!(
        bound_coordinates(old.bounds()),
        bound_coordinates(one.bounds())
    );
    assert!(old.partial_retention().is_empty());
    assert_eq!(old.bounds().article_mass_g, interval("6", "15"));
    assert_eq!(old.bounds().net_loss_g, interval("1", "11"));
    assert_eq!(
        old.bounds().retained_fractions["catalyst"],
        interval("2/7", "4/7")
    );
    assert_eq!(old.bounds().remainder_fraction, interval("3/7", "5/7"));
    assert_eq!(old.bounds().outgoing_mass_g["catalyst"], interval("0", "0"));
    assert_eq!(old.bounds().unassigned_loss_g, old.bounds().net_loss_g);
}

#[test]
fn proportional_mass_units_preserve_fractions_and_formulation_identity() {
    let small = feed(
        &[("solvent", "6", "8"), ("catalyst", "4", "5")],
        ("1", "2"),
        ("0", "1"),
    );
    let large = feed(
        &[("solvent", "60", "80"), ("catalyst", "40", "50")],
        ("1", "2"),
        ("0", "10"),
    );
    assert_eq!(small.record().formulation, large.record().formulation);
    let small_article = small
        .finish_article_with_partial_retention(
            record(&small, "5", "6", &[]),
            partial("solvent", "1/2"),
        )
        .unwrap();
    let large_article = large
        .finish_article_with_partial_retention(
            record(&large, "50", "60", &[]),
            partial("solvent", "1/2"),
        )
        .unwrap();
    let scaled = bound_coordinates(large_article.bounds());
    for (name, range) in bound_coordinates(small_article.bounds()) {
        let factor = if name == "remainder" || name.starts_with("fraction:") {
            Rational::ONE
        } else {
            q("10")
        };
        assert_eq!(
            scaled[&name],
            range.checked_mul(RationalInterval::point(factor)).unwrap(),
            "{name}"
        );
    }
}
