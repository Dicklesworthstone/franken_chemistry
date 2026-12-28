//! FW-60.02e: null runs for the fchem-admit arms of G-CLM-02, G-CLM-04, G-GYM-09 and G-ID-92.
//!
//! The variants are equivalent spellings of a molar-mass request's formula. Each element's count is split across one
//! to three tokens, part of the formula is sometimes written as a parenthesised group with a multiplier of 2 or 3, and
//! the tokens are shuffled. `Formula::parse` reads every spelling as the same composition, so every gate must give
//! the base spelling's verdict on each one:
//! - G-CLM-04, G-GYM-09 and G-CLM-02 (their honest K-VER control): the honest request admits. The recomputed exact
//!   enclosure, its binary64 pair and the admitted proposition's predicate, table, applicability and canonical inputs
//!   equal the base spelling's. A caller-minted `Validated` on the same request is refused `FCHEM-CLM-RAW-COLOR`.
//! - G-ID-92 isotope convention: a lot declared enriched in H without isotope data gets the base spelling's
//!   outcome, and `check_isotope_convention` accepts it. The outcome is a refusal, `FCHEM-ID-ISOTOPE-CONVENTION`, when
//!   the formula holds H, and the standard claim when it does not (carbon dioxide).
//! - G-ID-92 distinct claims: ordinary and `[2]H`-labelled 1,4-butanediol, each respelled, stay distinct.
//!
//! A false alarm is a refused honest request, a changed value or a changed verdict. The planted check keys the
//! admission by the formula text as written, so it misses on every respelled variant. The run also counts the
//! spellings that change `Definition::id`. Since version 2 of its domain tag the id frames the composition, so the
//! count must be 0 (1,372 of 1,536 under version 1; fc-bd-001-j5j7l).
//!
//! Green does NOT prove: G-ID-92's no-batch-value arm under variants (its fixture is a rendered index with no formula
//! text), or anything about requests other than molar mass.

mod support;

use fchem_admit::admit::render::{check_distinct_claims, check_isotope_convention};
use fchem_admit::enclosure::{Definition, Recomputed};
use fchem_admit::{Admitter, KVerRequest, RefusalCode};
use fchem_elements::Element;
use fchem_elements::isotope::IsotopicDeclaration;
use fchem_elements::molar_mass::MolarMassUnit;
use fs_evidence::{Color, ValidityDomain};
use support::*;

type Atoms = &'static [(&'static str, u32)];

/// The honest fixtures, as element tokens with counts.
const FIXTURES: [(&str, Atoms); 6] = [
    ("water", &[("H", 2), ("O", 1)]),
    ("carbon-dioxide", &[("C", 1), ("O", 2)]),
    ("butanediol", &[("C", 4), ("H", 10), ("O", 2)]),
    ("glucose", &[("C", 6), ("H", 12), ("O", 6)]),
    ("urea", &[("C", 1), ("H", 4), ("N", 2), ("O", 1)]),
    ("ethanolamine", &[("C", 2), ("H", 7), ("N", 1), ("O", 1)]),
];
const BUTANEDIOL: Atoms = &[("C", 4), ("H", 10), ("O", 2)];
const BUTANEDIOL_D2: Atoms = &[("C", 4), ("H", 8), ("[2]H", 2), ("O", 2)];
const SPELLINGS: u64 = 256;

fn token(symbol: &str, n: u32) -> String {
    if n == 1 {
        symbol.to_owned()
    } else {
        format!("{symbol}{n}")
    }
}

fn base(atoms: Atoms) -> String {
    atoms.iter().map(|(s, n)| token(s, *n)).collect()
}

fn shuffle<T>(items: &mut [T], rng: &mut Rng) {
    for i in (1..items.len()).rev() {
        items.swap(i, rng.index(i + 1));
    }
}

/// Another spelling of `atoms`: counts split across tokens, an optional `(...)k` group, the tokens shuffled.
fn respell(atoms: Atoms, rng: &mut Rng) -> String {
    let k = 2 + rng.below(2) as u32;
    let grouped = rng.chance(40);
    let (mut group, mut tokens) = (Vec::new(), Vec::new());
    for &(symbol, n) in atoms {
        let g = if grouped {
            rng.below(u64::from(n / k) + 1) as u32
        } else {
            0
        };
        if g > 0 {
            group.push(token(symbol, g));
        }
        let mut left = n - g * k;
        let parts = 1 + rng.below(3) as u32;
        for part in 0..parts {
            if left == 0 {
                break;
            }
            let take = if part + 1 == parts {
                left
            } else {
                (1 + rng.below(u64::from(left)) as u32).min(left)
            };
            tokens.push(token(symbol, take));
            left -= take;
        }
    }
    if !group.is_empty() {
        shuffle(&mut group, rng);
        tokens.push(format!("({}){k}", group.concat()));
    }
    shuffle(&mut tokens, rng);
    tokens.concat()
}

fn mm(formula: &str) -> Definition {
    Definition::MolarMass {
        formula: formula.into(),
        unit: MolarMassUnit::GramPerMole,
    }
}

/// The recomputed value and the proposition's content, the definition id left out.
fn same_value(a: &Recomputed, b: &Recomputed) -> bool {
    a.exact == b.exact
        && a.lo.to_bits() == b.lo.to_bits()
        && a.hi.to_bits() == b.hi.to_bits()
        && a.proposition.predicate == b.proposition.predicate
        && a.proposition.table == b.proposition.table
        && a.proposition.applicability == b.proposition.applicability
        && a.proposition.inputs == b.proposition.inputs
        && a.proposition.nuclide_table == b.proposition.nuclide_table
}

#[test]
fn fw60_02e_admit_gates_raise_no_false_alarm_on_formula_spellings() {
    let seed = master_seed(600_232);
    let mut rng = Rng::new(seed);
    let raw = RefusalCode::Claim(fchem_claim::RefusalCode::RawColor);
    let minted = Color::Validated {
        regime: ValidityDomain::unconstrained().with("T_K", 290.0, 310.0),
        dataset: "caller-minted".into(),
    };
    let enriched = IsotopicDeclaration::modified([Element::parse("H").unwrap()]);
    let (mut kver, mut isotope, mut distinct) = (0usize, 0usize, 0usize);
    let (mut false_alarms, mut first) = (0usize, Vec::new());
    let (mut minted_refused, mut planted, mut ids_changed, mut isotope_refused) =
        (0usize, 0usize, 0usize, 0usize);
    let mut alarm = |what: String, first: &mut Vec<String>| {
        false_alarms += 1;
        if first.len() < 5 {
            first.push(what);
        }
    };
    for (name, atoms) in FIXTURES {
        let base_text = base(atoms);
        let base_def = mm(&base_text);
        let base_r = base_def.recompute().expect("the base spelling recomputes");
        let base_lot = Definition::MaterialMolarMass {
            formula: base_text.clone(),
            unit: MolarMassUnit::GramPerMole,
            declared: enriched.clone(),
        }
        .recompute();
        for _ in 0..SPELLINGS {
            let text = respell(atoms, &mut rng);
            let def = mm(&text);
            kver += 1;
            planted += usize::from(text != base_text);
            let mut admitter = Admitter::new();
            match def.recompute() {
                Ok(r) if same_value(&r, &base_r) => {
                    let claim = honest(&format!("null.{name}"), &def);
                    match admitter.admit_kver(&KVerRequest::new(&claim, &def, admitter.policy())) {
                        Ok(admission) => {
                            let record = admitter.record(admission.handle().receipt());
                            match record {
                                Some(rec)
                                    if rec.proposition().inputs == base_r.proposition.inputs =>
                                {
                                    ids_changed +=
                                        usize::from(rec.proposition().definition != base_def.id());
                                }
                                other => alarm(
                                    format!(
                                        "{text}: record present {}, inputs differ",
                                        other.is_some()
                                    ),
                                    &mut first,
                                ),
                            }
                        }
                        Err(e) => alarm(format!("{text}: honest K-VER refused: {e}"), &mut first),
                    }
                    let minted_verdict = admitter.admit_kver(
                        &KVerRequest::new(&claim, &def, admitter.policy()).proposing(&minted),
                    );
                    match minted_verdict {
                        Err(refusal) if refusal.code == raw => minted_refused += 1,
                        other => alarm(
                            format!("{text}: minted Validated gave {:?}", other.map(|_| ())),
                            &mut first,
                        ),
                    }
                }
                other => alarm(
                    format!("{text}: recompute {:?}", other.map(|r| r.exact)),
                    &mut first,
                ),
            }
            isotope += 1;
            let lot = Definition::MaterialMolarMass {
                formula: text.clone(),
                unit: MolarMassUnit::GramPerMole,
                declared: enriched.clone(),
            };
            let outcome = lot.recompute();
            let same_verdict = match (&outcome, &base_lot) {
                (Err(a), Err(b)) => a.code == b.code,
                (Ok(a), Ok(b)) => same_value(a, b),
                _ => false,
            };
            isotope_refused += usize::from(outcome.is_err());
            if !same_verdict
                || check_isotope_convention(&enriched, &text, outcome.as_ref()).is_err()
            {
                alarm(
                    format!("{text}: enriched lot gave {:?}", outcome.map(|r| r.exact)),
                    &mut first,
                );
            }
        }
    }
    let ordinary_base = mm(&base(BUTANEDIOL)).recompute().unwrap();
    let labelled_base = mm(&base(BUTANEDIOL_D2)).recompute().unwrap();
    for _ in 0..SPELLINGS {
        let (o, l) = (
            respell(BUTANEDIOL, &mut rng),
            respell(BUTANEDIOL_D2, &mut rng),
        );
        distinct += 1;
        planted += usize::from(o != base(BUTANEDIOL) || l != base(BUTANEDIOL_D2));
        match (mm(&o).recompute(), mm(&l).recompute()) {
            (Ok(ordinary), Ok(labelled))
                if check_distinct_claims(&ordinary, &labelled).is_ok()
                    && ordinary.exact.hi() < labelled.exact.lo()
                    && same_value(&ordinary, &ordinary_base)
                    && same_value(&labelled, &labelled_base) => {}
            (a, b) => alarm(
                format!(
                    "{o} / {l}: {:?} / {:?}",
                    a.map(|r| r.exact),
                    b.map(|r| r.exact)
                ),
                &mut first,
            ),
        }
    }
    let variants = kver + isotope + distinct;
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-CLM-02\",\"G-CLM-04\",\"G-GYM-09\",\"G-ID-92\"],\
         \"arm\":\"admit-formula-spellings\",\"variants\":{variants},\"kver_variants\":{kver},\
         \"isotope_convention_variants\":{isotope},\"isotope_convention_refusals\":{isotope_refused},\"distinct_claim_variants\":{distinct},\
         \"false_alarms\":{false_alarms},\"minted_refused\":{minted_refused},\"planted_text_key_alarms\":{planted},\
         \"definition_ids_changed\":{ids_changed}}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert_eq!(minted_refused, kver, "a minted Validated crossed K-VER");
    assert_eq!(
        ids_changed, 0,
        "seed {seed}: a spelling moved the definition id"
    );
    assert!(planted > 0, "no spelling differed from its base");
}
