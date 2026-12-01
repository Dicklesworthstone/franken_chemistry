//! BD-055.01: the §8.2 method-keyed Tg key family and the legacy key in the key registry, with mandatory axes.
//!
//! Green proves: the registry holds exactly the seven §8.2 keys, each with exactly its §8.2 mandatory axes (checked
//! against a table typed here from the plan, not against the crate's own constant), all `snake_case` with no `fchem_`
//! prefix; a query omitting `heating_rate`, or carrying it as `heating_rate_known [0,0]` or non-positive, refuses
//! `FCHEM-ID-MISSING-AXIS` naming `heating_rate` on every key that declares it (OPEN-ID-01: no default heating rate),
//! while a supplied positive rate with the other axes passes; historical record context `*_known [0,0]` reads as
//! unknown, never as zero or absent, and writes back as `*_known [0,0]` (INV-ID-03); the legacy key's entry records
//! both spellings and either resolves to it (§30.4 rule 6); and, over seeded random axis subsets (1,000 per key), the
//! check passes exactly when the oracle says it should, naming the first failing axis in declared order.
//! Green does NOT prove: anything about pooling (`FCHEM-ID-POOLED-METHOD` is BD-050's G-CLM-04 L5), estimand
//! comparability (BD-454), anchoring (GR-3 in `grant()`, BD-450), or that any value supplied is physically right.

mod support;

use fchem_registry::record::keys::{HEATING_RATE, TG_KEYS, is_snake_case};
use fchem_registry::{
    AnchorRole, AxisState, Error, KeyEntry, KeyQuery, KeyRegistry, LEGACY_TG, LEGACY_TG_COMPILED,
    MethodFamily, RefusalCode,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{LogLine, Rng, b3, case_seed, json_str, master_seed};

const BEAD: &str = "BD-055.01";
const CASES_PER_KEY: u64 = 1_000;

/// §8.2, typed from the plan text: key, method family, mandatory axes, anchor role.
const PLAN_8_2: [(&str, MethodFamily, &[&str], AnchorRole); 7] = [
    (
        "tg_dsc_midpoint",
        MethodFamily::Dsc,
        &[
            "heating_rate",
            "cooling_rate",
            "thermal_history",
            "specimen_mass",
        ],
        AnchorRole::AnchorKey,
    ),
    (
        "tg_dsc_onset",
        MethodFamily::Dsc,
        &[
            "heating_rate",
            "cooling_rate",
            "thermal_history",
            "specimen_mass",
        ],
        AnchorRole::MethodKey,
    ),
    (
        "tg_dma_tan_delta_peak",
        MethodFamily::Dma,
        &[
            "frequency",
            "heating_rate",
            "strain_amplitude",
            "deformation_mode",
            "specimen_geometry",
        ],
        AnchorRole::MethodKey,
    ),
    (
        "tg_dma_loss_modulus_peak",
        MethodFamily::Dma,
        &[
            "frequency",
            "heating_rate",
            "strain_amplitude",
            "deformation_mode",
            "specimen_geometry",
        ],
        AnchorRole::MethodKey,
    ),
    (
        "tg_dma_storage_onset",
        MethodFamily::Dma,
        &[
            "frequency",
            "heating_rate",
            "strain_amplitude",
            "deformation_mode",
            "specimen_geometry",
        ],
        AnchorRole::MethodKey,
    ),
    (
        "tg_tma",
        MethodFamily::Tma,
        &["heating_rate", "load", "specimen_geometry"],
        AnchorRole::MethodKey,
    ),
    (
        "glass_transition_temperature",
        MethodFamily::Unstated,
        &[],
        AnchorRole::Never,
    ),
];

/// 10 K/min in K/s: an in-domain heating rate.
const RATE_10_K_PER_MIN: f64 = 10.0 / 60.0;

fn full_query(key: &str, axes: &[&str]) -> KeyQuery {
    axes.iter().fold(KeyQuery::new(key), |q, axis| {
        if *axis == HEATING_RATE {
            q.stated(axis, RATE_10_K_PER_MIN)
        } else {
            q.stated(axis, 1.0)
        }
    })
}

fn missing_axis(result: Result<&KeyEntry, Error>) -> Option<String> {
    let refusal = result.err()?.refusal()?.clone();
    assert_eq!(refusal.code, RefusalCode::MissingAxis, "{refusal}");
    let start = refusal.reason.find("axis `")? + "axis `".len();
    let end = refusal.reason[start..].find('`')? + start;
    Some(refusal.reason[start..end].to_owned())
}

fn line(stage: &str, started: Instant) -> LogLine {
    LogLine::check(BEAD, format!("keys/tg/{stage}"), started)
}

/// A case whose expected result is the refusal `code`.
trait Refused {
    fn refused(self, code: &str) -> Self;
}

impl Refused for LogLine {
    fn refused(mut self, code: &str) -> Self {
        self.refusal = Some(code.to_owned());
        self
    }
}

#[test]
fn tg_keys_unit_each_key_has_exactly_its_axes_and_names_follow_the_rules() {
    let started = Instant::now();
    let registry = KeyRegistry::tg();
    assert_eq!(
        registry.len(),
        PLAN_8_2.len(),
        "exactly the seven §8.2 keys"
    );
    for (name, method, axes, anchor) in PLAN_8_2 {
        let entry = registry
            .entry(name)
            .unwrap_or_else(|| panic!("{name} missing"));
        let declared: Vec<&str> = entry.mandatory_axes().iter().map(String::as_str).collect();
        assert_eq!(declared, axes, "{name}: mandatory axes");
        assert_eq!(entry.method(), method, "{name}");
        assert_eq!(entry.anchor(), anchor, "{name}");
        assert!(
            is_snake_case(name) && !name.starts_with("fchem_"),
            "{name}: §8.1 naming"
        );
        assert_eq!(
            entry.requires_heating_rate(),
            axes.contains(&HEATING_RATE),
            "{name}"
        );
    }
    assert_eq!(TG_KEYS.len(), 7);
    // Planted: the naming rules refuse a prefixed key, a non-snake_case key, a duplicate key and a duplicate axis.
    for (bad, why) in [
        (
            vec![KeyEntry::new(
                "fchem_tg_dsc_midpoint",
                MethodFamily::Dsc,
                "x",
                &["heating_rate"],
                AnchorRole::MethodKey,
            )],
            "fchem_ prefix",
        ),
        (
            vec![KeyEntry::new(
                "TgDscMidpoint",
                MethodFamily::Dsc,
                "x",
                &[],
                AnchorRole::MethodKey,
            )],
            "not snake_case",
        ),
        (
            vec![KeyEntry::new(
                "tg-dsc-midpoint",
                MethodFamily::Dsc,
                "x",
                &[],
                AnchorRole::MethodKey,
            )],
            "kebab spelling",
        ),
        (
            vec![
                KeyEntry::new("tg_tma", MethodFamily::Tma, "x", &[], AnchorRole::MethodKey),
                KeyEntry::new("tg_tma", MethodFamily::Tma, "y", &[], AnchorRole::MethodKey),
            ],
            "duplicate key",
        ),
        (
            vec![KeyEntry::new(
                "tg_tma",
                MethodFamily::Tma,
                "x",
                &["load", "load"],
                AnchorRole::MethodKey,
            )],
            "duplicate axis",
        ),
    ] {
        assert!(
            matches!(KeyRegistry::build(bad, &[]), Err(Error::Rejected { .. })),
            "planted {why} was accepted"
        );
    }
    let render = line("registry", started)
        .input("plan_8_2", b3(format!("{PLAN_8_2:?}").as_bytes()))
        .extra("keys", registry.len().to_string())
        .render();
    support::emit("bd055_01_registry.jsonl", &[render]);
}

#[test]
fn tg_keys_unit_missing_or_unknown_heating_rate_refuses_naming_it() {
    let started = Instant::now();
    let registry = KeyRegistry::tg();
    let mut lines = Vec::new();
    let dsc = PLAN_8_2[0].2;
    let others: Vec<&str> = dsc.iter().copied().filter(|a| *a != HEATING_RATE).collect();
    let without = full_query("tg_dsc_midpoint", &others);
    let unknown = full_query("tg_dsc_midpoint", &others).unknown(HEATING_RATE);
    let zero = full_query("tg_dsc_midpoint", &others).stated(HEATING_RATE, 0.0);
    let negative = full_query("tg_dsc_midpoint", &others).stated(HEATING_RATE, -RATE_10_K_PER_MIN);
    let nan = full_query("tg_dsc_midpoint", &others).stated(HEATING_RATE, f64::NAN);
    for (case, query) in [
        ("omitted", &without),
        ("known-00", &unknown),
        ("zero", &zero),
        ("negative", &negative),
        ("nan", &nan),
    ] {
        let named = missing_axis(registry.check_query(query));
        assert_eq!(named.as_deref(), Some(HEATING_RATE), "{case}");
        lines.push(
            line(&format!("heating-rate-{case}"), started)
                .input("query", b3(format!("{query:?}").as_bytes()))
                .refused("FCHEM-ID-MISSING-AXIS")
                .extra("axis", json_str(HEATING_RATE))
                .render(),
        );
    }
    // Every key that declares heating_rate refuses heating_rate_known [0,0]; the legacy key declares no rate.
    for (name, _, axes, _) in PLAN_8_2 {
        let rest: Vec<&str> = axes
            .iter()
            .copied()
            .filter(|a| *a != HEATING_RATE)
            .collect();
        let result = registry.check_query(&full_query(name, &rest).unknown(HEATING_RATE));
        if axes.contains(&HEATING_RATE) {
            assert_eq!(
                missing_axis(result).as_deref(),
                Some(HEATING_RATE),
                "{name}"
            );
        } else {
            assert!(result.is_ok(), "{name} declares no heating_rate");
        }
    }
    // Honest control: a supplied in-domain rate and every other axis pass; another axis carried as *_known passes.
    let honest = full_query("tg_dsc_midpoint", dsc);
    assert_eq!(
        registry.check_query(&honest).expect("honest query").name(),
        "tg_dsc_midpoint"
    );
    let carried = full_query("tg_dsc_midpoint", dsc).unknown("thermal_history");
    assert!(registry.check_query(&carried).is_ok());
    // A different omitted axis is named, in declared order.
    let no_cooling = full_query(
        "tg_dsc_midpoint",
        &["heating_rate", "thermal_history", "specimen_mass"],
    );
    assert_eq!(
        missing_axis(registry.check_query(&no_cooling)).as_deref(),
        Some("cooling_rate")
    );
    // A query by the legacy key's compiled spelling resolves to the legacy entry; an unknown key is rejected.
    assert!(
        registry
            .check_query(&KeyQuery::new(LEGACY_TG_COMPILED))
            .is_ok()
    );
    assert!(matches!(
        registry.check_query(&KeyQuery::new("tg_dsc_midpoint_typo")),
        Err(Error::Rejected { .. })
    ));
    lines.push(
        line("heating-rate-supplied", started)
            .input("query", b3(format!("{honest:?}").as_bytes()))
            .render(),
    );
    support::emit("bd055_01_heating_rate.jsonl", &lines);
}

#[test]
fn tg_keys_unit_historical_records_keep_unknown_context_as_known_00() {
    let started = Instant::now();
    let registry = KeyRegistry::tg();
    // A historical DSC record: rate unknown, thermal history unknown, the other two axes stated.
    let bounds: BTreeMap<String, (f64, f64)> = [
        ("heating_rate_known", (0.0, 0.0)),
        ("thermal_history_known", (0.0, 0.0)),
        ("cooling_rate", (0.1, 0.1)),
        ("specimen_mass", (1e-5, 1e-5)),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_owned(), b))
    .collect();
    let query = KeyQuery::from_validity("tg_dsc_onset", &bounds);
    for axis in [HEATING_RATE, "thermal_history"] {
        assert_eq!(
            query.axes().get(axis),
            Some(&AxisState::Unknown),
            "{axis}: unknown context is neither zero nor absent"
        );
    }
    assert!(
        !query.axes().contains_key("heating_rate_known"),
        "the flag is not read as an axis value"
    );
    assert_eq!(
        query.to_validity(),
        bounds,
        "unknown context writes back as *_known [0,0]"
    );
    // The unknown rate refuses (OPEN-ID-01); the unknown thermal history is carried, so adding a rate passes.
    assert_eq!(
        missing_axis(registry.check_query(&query)).as_deref(),
        Some(HEATING_RATE)
    );
    let with_rate = query.clone().stated(HEATING_RATE, RATE_10_K_PER_MIN);
    assert!(registry.check_query(&with_rate).is_ok());
    // Planted readings: dropping the unknown axis refuses it as omitted; reading it as zero rate refuses it too.
    let dropped = KeyQuery::from_validity(
        "tg_dsc_onset",
        &bounds
            .iter()
            .filter(|(a, _)| a.as_str() != "thermal_history_known")
            .map(|(a, b)| (a.clone(), *b))
            .collect(),
    )
    .stated(HEATING_RATE, RATE_10_K_PER_MIN);
    assert_eq!(
        missing_axis(registry.check_query(&dropped)).as_deref(),
        Some("thermal_history")
    );
    let render = line("historical-known-00", started)
        .input("bounds", b3(format!("{bounds:?}").as_bytes()))
        .refused("FCHEM-ID-MISSING-AXIS")
        .extra("axis", json_str(HEATING_RATE))
        .render();
    support::emit("bd055_01_historical.jsonl", &[render]);
}

/// Both spellings of every reused upstream key resolve to its one entry.
fn both_spellings_recorded(registry: &KeyRegistry, source: &str, compiled: &str) -> bool {
    let (Some(a), Some(b)) = (registry.get(source), registry.get(compiled)) else {
        return false;
    };
    a == b && registry.spellings(source) == Some((source.to_owned(), compiled.to_owned()))
}

#[test]
fn tg_keys_unit_legacy_key_records_both_spellings() {
    let started = Instant::now();
    let registry = KeyRegistry::tg();
    assert!(both_spellings_recorded(
        &registry,
        LEGACY_TG,
        LEGACY_TG_COMPILED
    ));
    assert_eq!(
        registry.get(LEGACY_TG_COMPILED).map(KeyEntry::name),
        Some(LEGACY_TG)
    );
    assert_eq!(
        registry.get(LEGACY_TG).map(KeyEntry::anchor),
        Some(AnchorRole::Never)
    );
    // Planted: an entry recorded under one spelling only fails the check (the compiled name silently misses).
    let entries: Vec<KeyEntry> = TG_KEYS
        .iter()
        .map(|(n, m, c, a, r)| KeyEntry::new(n, *m, c, a, *r))
        .collect();
    let one_spelling =
        KeyRegistry::build(entries.clone(), &[(LEGACY_TG, LEGACY_TG)]).expect("builds");
    assert!(!both_spellings_recorded(
        &one_spelling,
        LEGACY_TG,
        LEGACY_TG_COMPILED
    ));
    assert!(one_spelling.get(LEGACY_TG_COMPILED).is_none());
    let unrecorded = KeyRegistry::build(entries.clone(), &[]).expect("builds");
    assert!(!both_spellings_recorded(
        &unrecorded,
        LEGACY_TG,
        LEGACY_TG_COMPILED
    ));
    // Planted: the compiled spelling bound to a second key refuses FCHEM-ID-SOURCE-AMBIGUOUS.
    let ambiguous = KeyRegistry::build(
        entries.clone(),
        &[
            (LEGACY_TG, LEGACY_TG_COMPILED),
            ("tg_tma", LEGACY_TG_COMPILED),
        ],
    );
    assert_eq!(
        ambiguous.err().and_then(|e| e.code()),
        Some(RefusalCode::SourceAmbiguous)
    );
    // Planted: a compiled spelling that is another registered key's name. A lookup by it would reach that key, so the
    // reused key's compiled name would silently miss (§30.7 "key spelling drift"); it refuses the same code.
    let shadowed = KeyRegistry::build(
        entries,
        &[(LEGACY_TG, LEGACY_TG_COMPILED), ("tg_tma", "tg_dsc_onset")],
    );
    assert_eq!(
        shadowed.err().and_then(|e| e.code()),
        Some(RefusalCode::SourceAmbiguous),
        "a compiled spelling naming another registered key was accepted"
    );
    let render = line("legacy-spellings", started)
        .input(
            "spellings",
            b3(format!("{LEGACY_TG}\n{LEGACY_TG_COMPILED}").as_bytes()),
        )
        .render();
    support::emit("bd055_01_spellings.jsonl", &[render]);
}

#[derive(Clone, Copy, Debug)]
enum Draw {
    Absent,
    Value,
    Unknown,
}

#[test]
fn tg_keys_property_mandatory_axis_check_matches_the_oracle() {
    let started = Instant::now();
    let registry = KeyRegistry::tg();
    let master = master_seed(0x0055_0001);
    let mut lines = Vec::new();
    for (k, (name, _, axes, _)) in PLAN_8_2.iter().enumerate() {
        let (mut passed, mut refused) = (0u64, 0u64);
        for case in 0..CASES_PER_KEY {
            let seed = case_seed(master, ((k as u64) << 32) | case);
            let mut rng = Rng::new(seed);
            let mut query = KeyQuery::new(name);
            let mut draws = Vec::new();
            for axis in *axes {
                let draw = match rng.below(3) {
                    0 => Draw::Absent,
                    1 => Draw::Value,
                    _ => Draw::Unknown,
                };
                query = match draw {
                    Draw::Absent => query,
                    Draw::Value => query.stated(axis, 1e-3 + rng.below(10_000) as f64 / 100.0),
                    Draw::Unknown => query.unknown(axis),
                };
                draws.push((*axis, draw));
            }
            // Axes outside the key's declaration never decide the check (the legacy key declares none).
            if rng.below(2) == 0 && !axes.contains(&HEATING_RATE) {
                query = query.unknown(HEATING_RATE);
            }
            let expected_axis = draws.iter().find_map(|(axis, draw)| match draw {
                Draw::Absent => Some(*axis),
                Draw::Unknown if *axis == HEATING_RATE => Some(*axis),
                _ => None,
            });
            // Every refusal must be FCHEM-ID-MISSING-AXIS naming an axis: any other error is a failure, never read as
            // "no axis named" (which would match an expected pass).
            let observed_axis = match registry.check_query(&query) {
                Ok(_) => None,
                Err(e) => Some(missing_axis(Err(e.clone())).unwrap_or_else(|| {
                    panic!(
                        "seed {seed} key {name} axes {draws:?}: refused without naming an axis: {e}"
                    )
                })),
            };
            assert_eq!(
                observed_axis.as_deref(),
                expected_axis,
                "seed {seed} key {name} axes {draws:?}: expected refusal naming {expected_axis:?}"
            );
            if expected_axis.is_some() {
                refused += 1;
            } else {
                passed += 1;
            }
        }
        if !axes.is_empty() {
            assert!(passed > 0 && refused > 0, "{name}: both branches exercised");
        }
        lines.push(
            line(&format!("property/{name}"), started)
                .input("seed", format!("seed:{master}"))
                .extra("cases", CASES_PER_KEY.to_string())
                .extra("passed", passed.to_string())
                .extra("refused", refused.to_string())
                .render(),
        );
    }
    support::emit("bd055_01_property.jsonl", &lines);
}
