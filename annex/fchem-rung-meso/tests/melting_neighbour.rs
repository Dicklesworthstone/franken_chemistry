//! FW-77.01: the frozen neighbour melting rule. Every reference temperature here is synthetic.

use std::collections::BTreeMap;

use fchem_elements::{Rational, RefusalCode, Result};
use fchem_molgraph::read_smiles;
use fchem_rung_meso::melting_neighbour::{Chain, Estimate, Family, Method, Rule};

const RULE: &str = include_str!("../../../docs/delivery/FW-73/neighbour_rule.toml");
const EXPOSED: &str = include_str!("../../../docs/delivery/FW-73/exposed_structures.tsv");
const PARITY: &str = include_str!("data/melting_neighbour_parity.tsv");
const FAMILIES: [Family; 3] = [Family::Acid, Family::Alcohol, Family::Alkane];

fn rule() -> &'static Rule {
    Rule::frozen().unwrap()
}

fn chain(text: &str) -> Chain {
    text.parse().unwrap()
}

fn k(text: &str) -> Rational {
    text.parse().unwrap()
}

fn references(pairs: &[(&str, &str)]) -> Vec<(Chain, Rational)> {
    pairs.iter().map(|(c, t)| (chain(c), k(t))).collect()
}

fn float(value: Rational) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}

/// The message of an out-of-domain refusal.
fn refused(result: Result<Estimate>) -> String {
    let refusal = result.unwrap_err();
    assert_eq!(refusal.code, RefusalCode::NetworkDomain, "{refusal:?}");
    assert!(!refusal.next_actions.join("").is_empty(), "{refusal:?}");
    refusal.reason
}

#[test]
fn hand_computed_estimates() {
    // One reference 114 K below the limit of 414.3 K. The gap scales by (12 + 5) / (14 + 5), so it becomes 102 K.
    let one = rule()
        .predict(
            chain("acid:14"),
            &references(&[("acid:12", "300.3")]),
            false,
        )
        .unwrap();
    assert_eq!(one.tm_k, k("312.3"));
    assert_eq!(one.method, Method::FixedOffset);
    // Half a kelvin on the reference scales the same way.
    assert_eq!(
        one.reference_stress_k.lo(),
        k("312.3").checked_sub(k("17/38")).unwrap()
    );
    assert_eq!(
        one.reference_stress_k.hi(),
        k("312.3").checked_add(k("17/38")).unwrap()
    );

    // Gaps of 120 K and 60 K, target halfway: 1/g = 1 / (1/240 + 1/120) = 80 K.
    let between = rule()
        .predict(
            chain("acid:14"),
            &references(&[("acid:12", "294.3"), ("acid:16", "354.3")]),
            false,
        )
        .unwrap();
    assert_eq!(between.tm_k, k("334.3"));
    assert_eq!(between.method, Method::LocalGap);

    // Gaps of 60 K at C14 and 48 K at C16, target C18. The pair alone gives 1 / (2/48 - 1/60) = 40 K. C16 alone gives
    // 48 * 21 / 23 = 1008/23 K. The pair counts with weight 2 / (2 + 4), so the gap is (2 * 1008/23 + 40) / 3 = 2936/69 K.
    let outside = rule()
        .predict(
            chain("acid:18"),
            &references(&[("acid:14", "354.3"), ("acid:16", "366.3")]),
            false,
        )
        .unwrap();
    assert_eq!(outside.tm_k, k("414.3").checked_sub(k("2936/69")).unwrap());
    assert_eq!(outside.method, Method::DampedGap { weight: k("1/3") });
}

struct Row<'a> {
    mode: &'a str,
    target: &'a str,
    references: &'a str,
    /// The carbon counts used and the three temperatures, or nothing for a refusal.
    answer: Option<(Vec<u8>, [f64; 3])>,
}

fn parity() -> impl Iterator<Item = Row<'static>> {
    PARITY
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let &[mode, _, target, references, used, tm, low, high] = fields.as_slice() else {
                panic!("{line:?}");
            };
            let answer = (used != "refused").then(|| {
                (
                    used.split(',').map(|n| n.parse().unwrap()).collect(),
                    [low, tm, high].map(|t| t.parse().unwrap()),
                )
            });
            Row {
                mode,
                target,
                references,
                answer,
            }
        })
}

/// How far an estimate is from the Python program's answer, in kelvin. Both must have used the same references.
fn difference(got: &Estimate, (used, expected): &(Vec<u8>, [f64; 3])) -> f64 {
    let carbons: Vec<u8> = got.references.iter().map(|(c, _)| c.carbon).collect();
    assert_eq!(&carbons, used, "{got:?}");
    let stress = got.reference_stress_k;
    [stress.lo(), got.tm_k, stress.hi()]
        .into_iter()
        .zip(expected)
        .map(|(a, b)| (float(a) - b).abs())
        .fold(0.0, f64::max)
}

/// Ask all 10,830 one- and two-reference questions about C6 to C24. The table holds the 586 that the Python program
/// answered, so a missing row means that it refused.
#[test]
fn every_explicit_question_matches_the_python_program() {
    let mut answers: BTreeMap<(Chain, Vec<u8>), _> = parity()
        .filter(|row| row.mode == "explicit")
        .map(|row| {
            let asked = row.references.split(',').map(|n| n.parse().unwrap());
            let target = Chain::of(&read_smiles(row.target).unwrap()).unwrap();
            ((target, asked.collect()), row.answer.unwrap())
        })
        .collect();
    assert_eq!(answers.len(), 586);
    let (mut asked, mut worst) = (0, 0.0_f64);
    for family in FAMILIES {
        let line = |carbon: u8| {
            (
                Chain { family, carbon },
                Rational::integer(245 + 3 * i128::from(carbon)),
            )
        };
        for carbon in 6..=24 {
            let target = Chain { family, carbon };
            for i in 6..=24 {
                for j in i..=24 {
                    let picked = if i == j { vec![i] } else { vec![i, j] };
                    let given: Vec<_> = picked.iter().copied().map(line).collect();
                    let got = rule().predict(target, &given, true);
                    asked += 1;
                    match answers.remove(&(target, picked)) {
                        Some(expected) => worst = worst.max(difference(&got.unwrap(), &expected)),
                        None => drop(refused(got)),
                    }
                }
            }
        }
    }
    assert_eq!((asked, answers.len()), (10_830, 0));
    assert!(worst < 1e-9, "{worst} K");
}

/// The 59 recorded structures against three synthetic libraries, with and without the exploratory permission.
#[test]
fn every_recorded_structure_matches_the_python_program() {
    let (mut answered, mut refusals, mut worst) = (0, 0, 0.0_f64);
    for row in parity().filter(|row| row.mode != "explicit") {
        let exploratory = row.mode == "library-exploratory";
        let Ok(target) = Chain::of(&read_smiles(row.target).unwrap()) else {
            // The ketones and biphenyl are mixture partners in the record.
            assert!(row.answer.is_none(), "{}", row.target);
            refusals += 1;
            continue;
        };
        let library: Vec<_> = row
            .references
            .split(',')
            .map(|entry| {
                let (carbon, t) = entry.split_once('=').unwrap();
                let carbon = carbon.parse().unwrap();
                let family = target.family;
                (Chain { family, carbon }, k(t))
            })
            .collect();
        let got = rule().compare(target, &library, exploratory);
        match row.answer {
            Some(expected) => {
                worst = worst.max(difference(&got.unwrap(), &expected));
                answered += 1;
            }
            None => {
                refused(got);
                refusals += 1;
            }
        }
    }
    assert_eq!(answered + refusals, 59 * 2 * 3);
    // By default only the 20 even acids and alcohols. With permission also 19 alkanes and 7 odd alcohols.
    assert_eq!(answered, (20 + 46) * 3);
    assert!(worst < 1e-9, "{worst} K");
}

/// The list's own identities, recomputed by the molecule library, and its family and carbon columns.
#[test]
fn chains_have_the_recorded_molecular_identities() {
    let (mut chains, mut others) = (0, 0);
    for line in EXPOSED.lines().skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        let &[id, family, carbon, _, smiles, role] = fields.as_slice() else {
            panic!("{line:?}");
        };
        let molecule = read_smiles(smiles).unwrap();
        assert_eq!(molecule.id().unwrap().display(), id, "{smiles}");
        let Ok(found) = Chain::of(&molecule) else {
            assert!(["ketone", "biphenyl"].contains(&family), "{line}");
            others += 1;
            continue;
        };
        assert_eq!(found, chain(&format!("{family}:{carbon}")));
        let exposure = rule().exposure(found).unwrap();
        assert_eq!(
            (exposure.molecule_id.as_str(), exposure.role.as_str()),
            (id, role)
        );
        chains += 1;
    }
    assert_eq!((chains, others), (53, 6));
}

#[test]
fn a_chain_is_known_by_its_structure_and_not_by_its_spelling() {
    let of = |text: &str| Chain::of(&read_smiles(text).unwrap());
    for text in [
        "CCCCCCCC(=O)O",
        "OC(=O)CCCCCCC",
        "O=C(O)CCCCCCC",
        "C(CCC(=O)O)CCCC",
        "[CH3]CCCCCCC(=O)[OH]",
    ] {
        assert_eq!(of(text).unwrap(), chain("acid:8"), "{text}");
    }
    assert_eq!(of("OCCCCCCCC").unwrap(), chain("alcohol:8"));
    assert_eq!(of("C(CCC)CCCC").unwrap(), chain("alkane:8"));
    for text in [
        "OCCCCCCCO",
        "CCCC(O)CCCC",
        "CCCCOCCCC",
        "CC(C)CCCCC",
        "C1CCCCCCC1",
        "C=CCCCCCC",
        "CCCCCCCCN",
        "CC(=O)CCCCC",
        "CCCCCCC(=O)OC",
        "CCCCCCCC(=O)[O-]",
        "[13CH3]CCCCCCC(=O)O",
        "c1ccccc1-c2ccccc2",
    ] {
        assert_eq!(
            of(text).unwrap_err().code,
            RefusalCode::NetworkDomain,
            "{text}"
        );
    }
    for text in ["", "acid", "acid:", "acid:300", "ester:8", "CCCCCCCO"] {
        let refusal = text.parse::<Chain>().unwrap_err();
        assert_eq!(refusal.code, RefusalCode::NetworkDomain, "{text}");
    }
}

#[test]
fn questions_outside_the_rule_are_refused() {
    let ask = |target: &str, given: &[(&str, &str)], exploratory: bool| {
        refused(rule().predict(chain(target), &references(given), exploratory))
    };
    // The four defects the bead names, except for the edited rule file below.
    let own = [("acid:14", "327"), ("acid:16", "336")];
    assert!(ask("acid:14", &own, false).contains("its own reference"));
    let odd = [("acid:13", "310"), ("acid:17", "330")];
    for exploratory in [false, true] {
        assert!(ask("acid:15", &odd, exploratory).contains("odd acids"));
    }

    let near = [("alkane:12", "263"), ("alkane:16", "291")];
    assert!(ask("alkane:14", &near, false).contains("exploratory"));
    assert!(
        rule()
            .predict(chain("alkane:14"), &references(&near), true)
            .is_ok()
    );
    assert!(ask("acid:26", &[("acid:24", "357")], false).contains("chain lengths"));
    assert!(ask("acid:14", &[], false).contains("not 0"));
    let three = [("acid:10", "305"), ("acid:12", "317"), ("acid:16", "336")];
    assert!(ask("acid:14", &three, false).contains("not 3"));
    let twice = [("acid:12", "317"), ("acid:12", "318.5")];
    assert!(ask("acid:14", &twice, false).contains("same structure"));
    for stranger in ["alcohol:12", "acid:13", "acid:26"] {
        assert!(ask("acid:14", &[(stranger, "317")], false).contains("family and carbon parity"));
    }
    assert!(ask("acid:14", &[("acid:12", "44")], false).contains("not between"));
    assert!(ask("acid:14", &[("acid:22", "350")], false).contains("too far"));
    assert!(ask("acid:14", &[("acid:10", "305"), ("acid:16", "336")], false).contains("too far"));
    // Exactly 1 K apart is unresolved. So is a pair in the wrong order.
    for lower in ["335", "340"] {
        let pair = [("acid:12", lower), ("acid:16", "336")];
        assert!(ask("acid:14", &pair, false).contains("expected order"));
    }
    // Below a steep pair the reciprocal gap changes sign. Above it the estimate is too sensitive.
    let steep = [("acid:14", "200"), ("acid:16", "380")];
    assert!(ask("acid:12", &steep, false).contains("does not reach"));
    assert!(ask("acid:22", &steep, false).contains("leaves 150 to 400 K"));
    assert!(ask("acid:6", &[("acid:12", "200")], false).contains("leaves 150 to 400 K"));

    let library = references(&[("acid:12", "317"), ("acid:12", "317"), ("acid:16", "336")]);
    assert!(refused(rule().compare(chain("acid:14"), &library, false)).contains("twice"));
}

#[test]
fn an_edited_record_is_refused() {
    let edits = [
        (RULE.replace("limit_K = 414.3", "limit_K = 414.4"), None),
        (format!("{RULE}\n"), None),
        (
            RULE.to_owned(),
            Some(EXPOSED.replacen("alkane", "alkone", 1)),
        ),
    ];
    for (rule, exposed) in edits {
        let exposed = exposed.unwrap_or_else(|| EXPOSED.to_owned());
        assert!(rule != RULE || exposed != EXPOSED);
        let refusal = Rule::read(&rule, &exposed).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::SourceUnresolved);
        assert!(refusal.reason.contains("digest"), "{}", refusal.reason);
    }
    assert!(Rule::read(RULE, EXPOSED).is_ok());
}

#[test]
fn order_and_unused_entries_change_nothing() {
    let target = chain("acid:14");
    let bank = references(&[
        ("acid:8", "290"),
        ("acid:10", "305"),
        ("acid:12", "317"),
        ("acid:16", "336"),
        ("acid:18", "343"),
    ]);
    let expected = rule().compare(target, &bank, false).unwrap();
    assert_eq!(expected.references, bank[2..4]);
    assert_eq!(
        rule().predict(target, &[bank[3], bank[2]], false).unwrap(),
        expected
    );
    for turn in 0..bank.len() {
        let mut turned = bank.clone();
        turned.rotate_left(turn);
        assert_eq!(rule().compare(target, &turned, false).unwrap(), expected);
        turned.reverse();
        // The target's own temperature and entries of another family or parity play no part, whatever they say.
        turned.extend(references(&[
            ("acid:14", "999"),
            ("acid:13", "1"),
            ("alkane:14", "279"),
        ]));
        assert_eq!(rule().compare(target, &turned, false).unwrap(), expected);
    }
    for unused in [0, 1, 4] {
        let mut fewer = bank.clone();
        fewer.remove(unused);
        assert_eq!(rule().compare(target, &fewer, false).unwrap(), expected);
    }
}

/// With one fixed pair of references, a longer chain never gets a lower estimate.
#[test]
fn estimates_rise_with_chain_length() {
    let mut steps = 0;
    for (low, high) in [("250", "252"), ("290", "310"), ("330", "371.5")] {
        for i in (6..=20).step_by(2) {
            for j in [i + 2, i + 4] {
                let series = |carbon| Chain {
                    family: Family::Alcohol,
                    carbon,
                };
                let pair = [(series(i), k(low)), (series(j), k(high))];
                let mut last = None;
                for carbon in (6..=24).step_by(2) {
                    let tm = match pair.iter().find(|(c, _)| c.carbon == carbon) {
                        Some((_, t)) => *t,
                        None => match rule().predict(series(carbon), &pair, false) {
                            Ok(estimate) => estimate.tm_k,
                            Err(_) => continue,
                        },
                    };
                    if let Some(shorter) = last.replace(tm) {
                        assert!(shorter < tm, "C{carbon} from C{i} and C{j}");
                        steps += 1;
                    }
                }
            }
        }
    }
    assert!(steps > 100, "{steps}");
}

#[test]
fn the_recorded_errors_go_with_the_chains_they_scored() {
    let names = |text: &str| -> Vec<&str> {
        rule()
            .history(chain(text))
            .map(|p| p.name.as_str())
            .collect()
    };
    assert_eq!(names("acid:14"), ["even_bradley"]);
    assert_eq!(names("alkane:15"), ["alkane_bradley", "alkane_webbook"]);
    assert!(names("alcohol:15").is_empty());

    let polar = rule().history(chain("acid:6")).next().unwrap();
    assert_eq!(polar.mean_abs_error_k, k("1.45"));
    assert_eq!((polar.within, polar.count), (18, 20));
    assert_eq!(polar.misses, [chain("acid:6"), chain("acid:22")]);
    let alkane = rule().history(chain("alkane:15")).next().unwrap();
    assert!(alkane.scored(chain("alkane:15")) && !alkane.scored(chain("alkane:16")));
    assert_eq!(rule().within_k, k("3"));
    assert_eq!(
        rule().exposure(chain("alkane:15")).unwrap().role,
        "TRANSFER:target"
    );
    assert_eq!(
        rule().exposure(chain("alcohol:7")).unwrap().role,
        "TRANSFER:target"
    );
    assert!(rule().exposure(chain("alcohol:21")).is_none());
}
