//! BD-554.01. Compare the scale projection with the vertices of the full
//! two-dimensional feasible polygon, independently of offset elimination.

use super::support::{Input, Log, Rng, input_of, master_seed};
use super::{BasisDecl, Rational, RationalInterval, WeighedFeed, interval, q, recipe, record};
use std::time::Instant;

#[test]
fn an_interior_calibration_can_be_the_only_witness() {
    let spec = recipe(BasisDecl::MassFraction, "3/10", "7/10");
    let mut input = record(&spec);
    input
        .indicated_g
        .insert("solvent".into(), interval("2", "2"));
    input
        .indicated_g
        .insert("catalyst".into(), interval("5", "5"));
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    let verdict = feed.match_command().unwrap();
    assert_eq!(feed.check_command(&verdict), Ok(()));
    let witness = verdict.compatible().unwrap().clone();
    assert_eq!(witness.feasible_scale, interval("4/3", "4/3"));
    assert_eq!(witness.offset_g, q("1/3"));
    for mass in feed.masses() {
        assert!(std::ptr::eq(mass.balance, &feed.record().calibration));
        assert_eq!(mass.source, feed.record().source);
        assert_eq!(mass.indicated_g, feed.record().indicated_g[mass.slot]);
        assert_eq!(mass.programmed_g, feed.programmed_g()[mass.slot]);
        assert!(mass.corrected_g().unwrap().contains(mass.programmed_g));
    }
    let point = feed
        .evaluate(&witness.readings_g, q("4/3"), witness.offset_g)
        .unwrap();
    assert_eq!(&point.mass_g, feed.programmed_g());
    assert_eq!(point.fractions, *spec.amounts());
}

#[test]
fn matching_total_and_each_projection_can_hide_parallel_contradictions() {
    let spec = recipe(BasisDecl::MassGrams, "3", "7");
    let mut input = record(&spec);
    input.calibration.scale = interval("1/2", "2");
    input.calibration.offset_g = interval("-1", "1");
    input
        .indicated_g
        .values_mut()
        .for_each(|r| *r = interval("4", "4"));
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    assert!(feed.total_g().contains(q("10")));
    for mass in feed.masses() {
        assert_eq!(mass.corrected_g().unwrap(), interval("1", "9"));
        assert!(mass.corrected_g().unwrap().contains(mass.programmed_g));
    }
    let verdict = feed.match_command().unwrap();
    assert!(verdict.compatible().is_none());
    assert_eq!(feed.check_command(&verdict), Ok(()));
}

#[test]
fn zero_indication_fixes_the_offset_and_can_leave_an_interval_of_scales() {
    let spec = recipe(BasisDecl::MassGrams, "1", "9");
    let mut input = record(&spec);
    input
        .indicated_g
        .insert("solvent".into(), interval("0", "0"));
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    let verdict = feed.match_command().unwrap();
    assert_eq!(feed.check_command(&verdict), Ok(()));
    let found = verdict.compatible().unwrap().clone();
    assert_eq!(found.feasible_scale, interval("1", "4/3"));
    assert_eq!(found.offset_g, q("1"));
    assert_eq!(found.readings_g["solvent"], Rational::ZERO);
    assert_eq!(found.readings_g["catalyst"], q("8"));

    // Both endpoints still fit. Each singleton nevertheless omits other feasible scales.
    let mut truncated = found.clone();
    truncated.feasible_scale = interval("1", "1");
    assert!(
        feed.check_command(&CommandVerdict::Compatible(truncated.clone()))
            .is_err()
    );
    truncated.feasible_scale = interval("4/3", "4/3");
    truncated.readings_g.insert("catalyst".into(), q("6"));
    assert!(
        feed.check_command(&CommandVerdict::Compatible(truncated))
            .is_err()
    );
}

#[test]
fn exhaustion_is_a_typed_error_and_never_an_empty_intersection() {
    let spec = recipe(BasisDecl::MassGrams, "3", "7");
    let mut input = record(&spec);
    input.calibration.scale = interval("1", "1");
    input.calibration.offset_g = interval("0", "0");
    let tiny = RationalInterval::point(Rational::new(1, i128::MAX).unwrap());
    input.indicated_g.values_mut().for_each(|r| *r = tiny);
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    let refusal = feed.match_command().unwrap_err();
    assert_eq!(refusal.code.as_str(), "FCHEM-NUM-OVERFLOW");
}

// Half-planes a*s + b*o <= c for the calibration and the two slots.
// Small integer inputs allow exact cross products with no library arithmetic.
fn vertex_scales([al, ah]: [i128; 2], [bl, bh]: [i128; 2]) -> Option<RationalInterval> {
    let lines = [
        (-1, 0, -1),
        (1, 0, 2),
        (0, -1, 1),
        (0, 1, 1),
        (al, 1, 3),
        (-ah, -1, -3),
        (bl, 1, 7),
        (-bh, -1, -7),
    ];
    let mut scales = Vec::new();
    for (i, &(a, b, c)) in lines.iter().enumerate() {
        for &(d, e, f) in &lines[..i] {
            let det = a * e - b * d;
            if det == 0 {
                continue;
            }
            let s = (c * e - b * f) * det.signum();
            let o = (a * f - c * d) * det.signum();
            if lines
                .iter()
                .all(|&(x, y, z)| x * s + y * o <= z * det.abs())
            {
                scales.push(Rational::new(s, det.abs()).unwrap());
            }
        }
    }
    Some(RationalInterval::new(*scales.iter().min()?, *scales.iter().max()?).unwrap())
}

#[test]
fn seeded_scale_extrema_and_exact_witnesses_preserve_the_command() {
    const CASES: usize = 1_000;
    let start = Instant::now();
    let seed = master_seed(554011);
    let mut rng = Rng::new(seed);
    let spec = recipe(BasisDecl::MassGrams, "3", "7");
    let id = spec.id();
    let report = |count: usize, outcome: &str| {
        let mut log = Log::new("weighed_command.jsonl", "BD-554.01");
        log.record(
            "solvent-catalyst-command",
            vec![
                ("generator".into(), input_of(include_str!("command.rs"))),
                ("formulation".into(), input_of(&id.display())),
                ("seed".into(), Input::Seed(seed)),
                ("cases".into(), input_of(&CASES.to_string())),
            ],
            vec![("cases".into(), count.to_string())],
            outcome,
            None,
            start,
        );
        log.emit();
    };
    for case in 0..CASES {
        let mut draw = |base: i128, count: usize| {
            let lo = base + rng.below(count) as i128;
            [lo, lo + rng.below(4) as i128]
        };
        let a = draw(1, 5);
        let b = draw(2, 8);
        let mut input = record(&spec);
        input.calibration.offset_g = interval("-1", "1");
        for (name, [lo, hi]) in [("solvent", a), ("catalyst", b)] {
            input.indicated_g.insert(
                name.into(),
                RationalInterval::new(Rational::integer(lo), Rational::integer(hi)).unwrap(),
            );
        }
        let expected = vertex_scales(a, b);
        let actual = WeighedFeed::bind(&spec, input).and_then(|feed| {
            let verdict = feed.match_command()?;
            let checked = feed.check_command(&verdict).is_ok();
            let found = verdict.compatible().cloned();
            let replayed = checked
                && found.as_ref().is_none_or(|m| {
                    feed.evaluate(&m.readings_g, m.feasible_scale.lo(), m.offset_g)
                        .is_ok_and(|p| p.mass_g == *spec.amounts() && p.total_g == q("10"))
                });
            Ok((
                found.map(|m| m.feasible_scale),
                replayed,
                feed.record().formulation,
            ))
        });
        if actual.as_ref().ok() != Some(&(expected, true, id)) || spec.id() != id {
            report(case + 1, "FAIL");
            panic!(
                "seed={seed} case={case} a={a:?} b={b:?} before={id:?} after={:?} expected={expected:?} got={actual:?}",
                spec.id()
            );
        }
    }
    report(CASES, "PASS");
}

// ---- FW-57.02: certificates for "incompatible", checked against a brute-force oracle ----

use super::{BalanceCalibration, FormulationSpec, RecipeDecl, WeighingRecord};
use fchem_formulation::basis::weighed::{CommandConflict, CommandVerdict, OffsetLine, ScaleBound};
use std::collections::BTreeMap;

// Distinct masses ensure that replacing a slot name really changes its constraint.
const NAMES: [&str; 6] = [
    "catalyst",
    "solvent",
    "water",
    "triol",
    "polyester_diol",
    "hdi_trimer",
];
const MASSES: [i128; 6] = [7, 3, 5, 4, 6, 8];

fn oracle_recipe(count: usize) -> FormulationSpec {
    let fixture = include_str!("../data/recipes/illustrative-2k-pu-a.toml");
    let compiled = RecipeDecl::from_toml(fixture).unwrap().compile().unwrap();
    let names = &NAMES[..count];
    let slots = names
        .iter()
        .map(|k| ((*k).to_owned(), compiled.spec.slots()[*k].clone()))
        .collect();
    let amounts = names
        .iter()
        .zip(MASSES)
        .map(|(&k, m)| (k.to_owned(), Rational::new(m, 1).unwrap()))
        .collect();
    FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams).unwrap()
}

/// One case of FW-57.02's generator: the recipe index, the common denominator `d`, and integer numerators over `d`
/// for the scale, offset and each slot's indicated interval, with the slot's programmed mass `m` in grams.
struct OracleCase {
    arity: usize,
    d: i128,
    control: bool,
    scale: [i128; 2],
    offset: [i128; 2],
    slots: Vec<(i128, [i128; 2])>,
}

/// Draw one case. The draws come in a fixed order, so a seed replays the sweep.
fn oracle_case(rng: &mut Rng, case: usize, recipes: usize) -> OracleCase {
    let i = case % recipes;
    let masses = &MASSES[..i + 2];
    let d = 4 + rng.below(97) as i128;
    let h = d / 4;
    let mut draw = |max: i128| rng.below((max + 1) as usize) as i128;
    // Give every arity at least 5,000 true controls. Other cases include point readings
    // and degenerate balance boxes. Minimum corrected mass is (3/4)*2 - 1 > 0.
    let control = case % 4 == 0;
    let sl = d - h + draw(if control { h } else { 2 * h });
    let scale = [sl, (if control { d } else { sl }) + draw(3 * h)];
    let ol = -d + draw(if control { d } else { d + 2 * h });
    let offset = [ol, (if control { 0 } else { ol }) + draw(3 * h)];
    let slots = masses
        .iter()
        .map(|&m| {
            let lo = d * m - d + draw(if control { d } else { 2 * d });
            let hi = if control {
                d * m + draw(d)
            } else if draw(2) == 0 {
                lo
            } else {
                lo + draw(d)
            };
            (m, [lo, hi])
        })
        .collect();
    OracleCase {
        arity: i,
        d,
        control,
        scale,
        offset,
        slots,
    }
}

/// The weighing record of one case, bound to the recipe with the same slots.
fn oracle_record(
    spec: &FormulationSpec,
    d: i128,
    scale: [i128; 2],
    offset: [i128; 2],
    slots: &[(i128, [i128; 2])],
) -> WeighingRecord {
    let value = |n| Rational::new(n, d).unwrap();
    let mut record = WeighingRecord {
        formulation: spec.id(),
        source: "illustrative oracle record".into(),
        programmed_total_g: Rational::new(slots.iter().map(|(m, _)| m).sum(), 1).unwrap(),
        calibration: BalanceCalibration {
            source: "illustrative oracle calibration".into(),
            scale: RationalInterval::new(value(scale[0]), value(scale[1])).unwrap(),
            offset_g: RationalInterval::new(value(offset[0]), value(offset[1])).unwrap(),
        },
        indicated_g: BTreeMap::new(),
    };
    for (name, (_, [lo, hi])) in NAMES.iter().zip(slots) {
        record.indicated_g.insert(
            (*name).into(),
            RationalInterval::new(value(*lo), value(*hi)).unwrap(),
        );
    }
    record
}

/// Integer half-planes a·s + b·o <= c after clearing denominator d. Slot m is in grams.
fn half_planes(
    d: i128,
    scale: [i128; 2],
    offset: [i128; 2],
    slots: &[(i128, [i128; 2])],
) -> Vec<(i128, i128, i128)> {
    let mut lines = vec![
        (-d, 0, -scale[0]),
        (d, 0, scale[1]),
        (0, -d, -offset[0]),
        (0, d, offset[1]),
    ];
    for &(m, [rl, rh]) in slots {
        lines.push((-rh, -d, -d * m));
        lines.push((rl, d, d * m));
    }
    lines
}

/// Scale extrema of the feasible polygon from its vertices; None when no vertex is feasible.
fn oracle(lines: &[(i128, i128, i128)]) -> Option<RationalInterval> {
    let mut scales = Vec::new();
    for (i, &(a, b, c)) in lines.iter().enumerate() {
        for &(d, e, f) in &lines[..i] {
            let det = a * e - b * d;
            if det == 0 {
                continue;
            }
            let s = (c * e - b * f) * det.signum();
            let o = (a * f - c * d) * det.signum();
            if lines
                .iter()
                .all(|&(x, y, z)| x * s + y * o <= z * det.abs())
            {
                scales.push(Rational::new(s, det.abs()).unwrap());
            }
        }
    }
    Some(RationalInterval::new(*scales.iter().min()?, *scales.iter().max()?).unwrap())
}

fn altered_lines(line: &OffsetLine) -> [OffsetLine; 3] {
    let delta = Rational::new(1, 1000).unwrap();
    let other = if line.slot.as_deref() == Some(NAMES[0]) {
        NAMES[1]
    } else {
        NAMES[0]
    };
    [
        OffsetLine {
            reading_g: line.reading_g.checked_add(delta).unwrap(),
            ..line.clone()
        },
        OffsetLine {
            mass_g: line.mass_g.checked_add(delta).unwrap(),
            ..line.clone()
        },
        OffsetLine {
            slot: Some(other.to_owned()),
            ..line.clone()
        },
    ]
}

/// Change one field at a time, and separately reverse the direction.
fn tampered(conflict: &CommandConflict) -> Vec<CommandConflict> {
    let delta = Rational::new(1, 1000).unwrap();
    match conflict {
        CommandConflict::Parallel { lower, upper } => {
            let mut out = vec![CommandConflict::Parallel {
                lower: upper.clone(),
                upper: lower.clone(),
            }];
            out.extend(altered_lines(lower).map(|lower| CommandConflict::Parallel {
                lower,
                upper: upper.clone(),
            }));
            out.extend(altered_lines(upper).map(|upper| CommandConflict::Parallel {
                lower: lower.clone(),
                upper,
            }));
            out
        }
        CommandConflict::Crossing { floor, ceiling } => {
            let mut out = vec![CommandConflict::Crossing {
                floor: ceiling.clone(),
                ceiling: floor.clone(),
            }];
            for (which, bound) in [(0, floor), (1, ceiling)] {
                let mut variants = Vec::new();
                match bound {
                    ScaleBound::Calibration(scale) => {
                        variants.push(ScaleBound::Calibration(scale.checked_add(delta).unwrap()));
                    }
                    ScaleBound::Pair {
                        lower,
                        upper,
                        scale,
                    } => {
                        let moved = scale.checked_add(delta).unwrap();
                        variants.push(ScaleBound::Pair {
                            lower: lower.clone(),
                            upper: upper.clone(),
                            scale: moved,
                        });
                        variants.extend(altered_lines(lower).map(|lower| ScaleBound::Pair {
                            lower,
                            upper: upper.clone(),
                            scale: *scale,
                        }));
                        variants.extend(altered_lines(upper).map(|upper| ScaleBound::Pair {
                            lower: lower.clone(),
                            upper,
                            scale: *scale,
                        }));
                    }
                }
                for v in variants {
                    out.push(if which == 0 {
                        CommandConflict::Crossing {
                            floor: v,
                            ceiling: ceiling.clone(),
                        }
                    } else {
                        CommandConflict::Crossing {
                            floor: floor.clone(),
                            ceiling: v,
                        }
                    });
                }
            }
            out
        }
    }
}

#[test]
fn every_verdict_carries_evidence_that_a_separate_checker_confirms() {
    const CASES: usize = 100_000;
    let start = Instant::now();
    let seed = master_seed(570_002);
    let mut rng = Rng::new(seed);
    let recipes: Vec<_> = (2..=6).map(oracle_recipe).collect();
    let (mut compatible, mut incompatible, mut parallel, mut foreign_checked) =
        (0usize, 0usize, 0usize, 0usize);
    let (mut wrong_witnesses, mut mutations) = (0usize, 0usize);
    let mut last_conflict: Option<CommandConflict> = None;
    let mut last_match: Option<CommandVerdict> = None;
    let report = |counts: [usize; 6], outcome: &str| {
        let mut log = Log::new("weighed_conflict.jsonl", "BD-554.01");
        log.record(
            "fw-57.02-conflict-certificates-vs-vertex-oracle",
            vec![
                ("generator".into(), input_of(include_str!("command.rs"))),
                (
                    "formulations".into(),
                    input_of(
                        &recipes
                            .iter()
                            .map(|s| s.id().display())
                            .collect::<Vec<_>>()
                            .join("\n"),
                    ),
                ),
                ("seed".into(), Input::Seed(seed)),
            ],
            vec![
                ("cases".into(), CASES.to_string()),
                ("compatible".into(), counts[0].to_string()),
                ("incompatible".into(), counts[1].to_string()),
                ("parallel".into(), counts[2].to_string()),
                ("foreign_certificates_checked".into(), counts[3].to_string()),
                ("wrong_witnesses_rejected".into(), counts[4].to_string()),
                (
                    "certificate_mutations_rejected".into(),
                    counts[5].to_string(),
                ),
                (
                    "per_slot_count_2_to_6".into(),
                    (CASES / recipes.len()).to_string(),
                ),
            ],
            outcome,
            None,
            start,
        );
        log.emit();
    };
    for case in 0..CASES {
        let OracleCase {
            arity: i,
            d,
            control,
            scale,
            offset,
            slots,
        } = oracle_case(&mut rng, case, recipes.len());
        let spec = &recipes[i];
        let mut draw = |max: i128| rng.below((max + 1) as usize) as i128;
        let feed = WeighedFeed::bind(spec, oracle_record(spec, d, scale, offset, &slots)).unwrap();
        let expected = oracle(&half_planes(d, scale, offset, &slots));
        let verdict = feed.match_command().unwrap();
        let context = format!(
            "seed={seed} case={case} d={d} scale={scale:?} offset={offset:?} slots={slots:?}"
        );
        assert!(!control || expected.is_some(), "{context}");
        assert_eq!(
            feed.check_command(&verdict),
            Ok(()),
            "{context} verdict={verdict:?}"
        );
        // Check the previous record before replacing either saved answer.
        if let Some(conflict) = &last_conflict {
            let ok = feed
                .check_command(&CommandVerdict::Incompatible(conflict.clone()))
                .is_ok();
            assert!(
                !ok || expected.is_none(),
                "{context} accepted a foreign conflict {conflict:?}"
            );
            foreign_checked += 1;
        }
        if let Some(found) = &last_match {
            let ok = feed.check_command(found).is_ok();
            assert!(
                !ok || expected.is_some(),
                "{context} accepted a foreign witness {found:?}"
            );
        }
        match (&verdict, &expected) {
            (CommandVerdict::Compatible(found), Some(range)) => {
                assert_eq!(&found.feasible_scale, range, "{context}");
                compatible += 1;
                let mut moved = found.clone();
                // Holding every reading and the scale fixed leaves no other valid offset.
                moved.offset_g = moved
                    .offset_g
                    .checked_add(Rational::new(1 + draw(999), 1000).unwrap())
                    .unwrap();
                assert!(
                    feed.check_command(&CommandVerdict::Compatible(moved))
                        .is_err(),
                    "{context}"
                );
                wrong_witnesses += 1;
                last_match = Some(verdict.clone());
            }
            (CommandVerdict::Incompatible(conflict), None) => {
                incompatible += 1;
                parallel += usize::from(matches!(conflict, CommandConflict::Parallel { .. }));
                for bad in tampered(conflict) {
                    let checked = feed.check_command(&CommandVerdict::Incompatible(bad.clone()));
                    assert!(checked.is_err(), "{context} accepted tampered {bad:?}");
                    mutations += 1;
                }
                last_conflict = Some(conflict.clone());
            }
            _ => {
                report(
                    [
                        compatible,
                        incompatible,
                        parallel,
                        foreign_checked,
                        wrong_witnesses,
                        mutations,
                    ],
                    "FAIL",
                );
                panic!("{context} expected={expected:?} verdict={verdict:?}");
            }
        }
    }
    // A run that never produces one of the two answers has not tested the certificate path.
    assert!(
        compatible >= CASES / 10 && incompatible >= CASES / 10,
        "{compatible} vs {incompatible}"
    );
    assert_eq!(wrong_witnesses, compatible);
    assert!(mutations >= 7 * incompatible);
    report(
        [
            compatible,
            incompatible,
            parallel,
            foreign_checked,
            wrong_witnesses,
            mutations,
        ],
        "PASS",
    );
}

#[test]
fn hand_built_certificates_for_the_three_kinds_of_conflict() {
    let spec = recipe(BasisDecl::MassGrams, "3", "7");
    // Parallel: both point readings 4 g force o = 3 - 4s and o = 7 - 4s at once. The fixed scale and wide offset keep
    // every other pair from crossing first, so the search reaches the parallel pair.
    let mut input = record(&spec);
    input.calibration.scale = interval("1", "1");
    input.calibration.offset_g = interval("-3", "10");
    input
        .indicated_g
        .values_mut()
        .for_each(|r| *r = interval("4", "4"));
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    let verdict = feed.match_command().unwrap();
    assert_eq!(feed.check_command(&verdict), Ok(()));
    let Some(CommandConflict::Parallel { lower, upper }) = verdict.conflict() else {
        panic!("{verdict:?}")
    };
    assert_eq!(
        (lower.slot.as_deref(), upper.slot.as_deref()),
        (Some("catalyst"), Some("solvent"))
    );
    assert_eq!(verdict.conflict().unwrap().slots(), ["catalyst", "solvent"]);

    // Crossing against the calibration: solvent read 1/2 g needs s >= 4 when the offset is at most 1, and the
    // balance allows s <= 2. The catalyst range is wide enough to stay out of it.
    let mut input = record(&spec);
    input
        .indicated_g
        .insert("solvent".into(), interval("1/2", "1/2"));
    input
        .indicated_g
        .insert("catalyst".into(), interval("1", "10"));
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    let verdict = feed.match_command().unwrap();
    assert_eq!(feed.check_command(&verdict), Ok(()));
    let Some(CommandConflict::Crossing { floor, ceiling }) = verdict.conflict() else {
        panic!("{verdict:?}")
    };
    assert!(floor.scale() > ceiling.scale());
    assert_eq!(verdict.conflict().unwrap().slots(), ["solvent"]);

    // A certificate copied onto a record it does not describe is refused.
    let other = WeighedFeed::bind(&spec, record(&spec)).unwrap();
    assert!(other.check_command(&verdict).is_err());

    // Neither scale edge is involved. Nonnegative offset forces 2s <= 3,
    // but subtracting the two point readings gives 2s = 4.
    let mut input = record(&spec);
    input.calibration.scale = interval("1/2", "2");
    input.calibration.offset_g = interval("0", "2");
    input
        .indicated_g
        .insert("solvent".into(), interval("2", "2"));
    input
        .indicated_g
        .insert("catalyst".into(), interval("4", "4"));
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    let verdict = feed.match_command().unwrap();
    assert_eq!(feed.check_command(&verdict), Ok(()));
    let Some(CommandConflict::Crossing {
        floor: ScaleBound::Pair { scale: floor, .. },
        ceiling: ScaleBound::Pair { scale: ceiling, .. },
    }) = verdict.conflict()
    else {
        panic!("{verdict:?}")
    };
    assert_eq!((*floor, *ceiling), (q("2"), q("3/2")));
}

// ---- FW-59.04: FW-57.02's records with Rust's verdict, for the Lean model to recompute ----

fn line_text(line: &OffsetLine) -> String {
    let slot = line.slot.as_deref().unwrap_or("calibration");
    format!("{slot}:{}:{}", line.mass_g, line.reading_g)
}

fn bound_text(bound: &ScaleBound) -> String {
    match bound {
        ScaleBound::Calibration(scale) => format!("calibration:{scale}"),
        ScaleBound::Pair {
            lower,
            upper,
            scale,
        } => format!("pair({},{}):{scale}", line_text(lower), line_text(upper)),
    }
}

/// The verdict as one line of text: every rational exact, every cited line with its slot.
/// `formal/match/Match.lean` prints the Lean model's verdict in the same form.
fn verdict_text(verdict: &CommandVerdict) -> String {
    match verdict {
        CommandVerdict::Compatible(found) => format!(
            "compatible scale=[{},{}] offset={} readings={}",
            found.feasible_scale.lo(),
            found.feasible_scale.hi(),
            found.offset_g,
            found
                .readings_g
                .iter()
                .map(|(slot, reading)| format!("{slot}:{reading}"))
                .collect::<Vec<_>>()
                .join(",")
        ),
        CommandVerdict::Incompatible(CommandConflict::Parallel { lower, upper }) => format!(
            "parallel lower={} upper={}",
            line_text(lower),
            line_text(upper)
        ),
        CommandVerdict::Incompatible(CommandConflict::Crossing { floor, ceiling }) => format!(
            "crossing floor={} ceiling={}",
            bound_text(floor),
            bound_text(ceiling)
        ),
    }
}

/// One case of the FW-59.04 grid. The calibration box is on quarters, and the readings are whole grams within two
/// grams of the programmed mass. So pair scales often tie with each other and with the calibration bounds, and equal
/// readings on slots with different masses give parallel lines. FW-57.02's draws rarely do either. When the offset is
/// nonnegative, one case in eight reads one slot as exactly 0 g; that line is parallel to the upper offset limit.
/// Every case binds: each reading is 0 or at least 2 g, the scale is at least 3/4 and the offset at least -1 g.
fn grid_case(rng: &mut Rng, case: usize, recipes: usize) -> OracleCase {
    let i = case % recipes;
    let mut draw = |max: i128| rng.below((max + 1) as usize) as i128;
    let sl = 3 + draw(2);
    let scale = [sl, sl + draw(2)];
    let ol = -4 + 2 * draw(3);
    let offset = [ol, ol + 2 * draw(2)];
    let zero = ol >= 0 && draw(7) == 0;
    let mut slots: Vec<_> = MASSES[..i + 2]
        .iter()
        .map(|&m| {
            let lo = 4 * (m - 1 + draw(3));
            (m, [lo, lo + 4 * draw(1)])
        })
        .collect();
    if zero {
        let k = draw(i as i128 + 1) as usize;
        slots[k].1 = [0, 0];
    }
    OracleCase {
        arity: i,
        d: 4,
        control: false,
        scale,
        offset,
        slots,
    }
}

/// Prints one `FW59 {json}` line per record: the record (slots in the feed's name order, rationals reduced) and
/// Rust's verdict. `formal/match_vs_rust.py` runs the Lean model on each record and compares the verdicts exactly.
/// Ignored by default because it prints about 14 MB. `FCHEM_FW59_CASES` sets the number of FW-57.02 records
/// (default 20,000) and `FCHEM_FW59_GRID` the number of grid records that follow them (default 20,000).
#[test]
#[ignore = "FW-59.04 dump: run with --ignored --nocapture, then formal/match_vs_rust.py"]
fn fw59_04_dump_records_and_rust_verdicts() {
    let count = |var: &str| -> usize {
        std::env::var(var)
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(20_000)
    };
    let (cases, grid) = (count("FCHEM_FW59_CASES"), count("FCHEM_FW59_GRID"));
    let seed = master_seed(590_004);
    let mut rng = Rng::new(seed);
    let recipes: Vec<_> = (2..=6).map(oracle_recipe).collect();
    println!("FW59 {{\"seed\":{seed},\"cases\":{}}}", cases + grid);
    for case in 0..cases + grid {
        let c = if case < cases {
            oracle_case(&mut rng, case, recipes.len())
        } else {
            grid_case(&mut rng, case, recipes.len())
        };
        let spec = &recipes[c.arity];
        let feed =
            WeighedFeed::bind(spec, oracle_record(spec, c.d, c.scale, c.offset, &c.slots)).unwrap();
        let text = verdict_text(&feed.match_command().unwrap());
        let frac = |n: i128| Rational::new(n, c.d).unwrap().to_string();
        let mut slots: Vec<_> = NAMES.iter().zip(&c.slots).collect();
        slots.sort_by_key(|(name, _)| **name);
        let slots = slots
            .iter()
            .map(|(name, (m, [lo, hi]))| {
                format!("[\"{name}\",\"{m}\",\"{}\",\"{}\"]", frac(*lo), frac(*hi))
            })
            .collect::<Vec<_>>()
            .join(",");
        println!(
            "FW59 {{\"case\":{case},\"scale\":[\"{}\",\"{}\"],\"offset\":[\"{}\",\"{}\"],\"slots\":[{slots}],\"rust\":\"{text}\"}}",
            frac(c.scale[0]),
            frac(c.scale[1]),
            frac(c.offset[0]),
            frac(c.offset[1]),
        );
    }
}
