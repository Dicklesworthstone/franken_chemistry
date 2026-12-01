//! BD-052.02: reading `data/chemreg/licence-map.toml` as committed (never regenerated here).
//!
//! The pinned counts below were computed independently from the same file with Python's `tomllib` and the
//! `make_licence_map.py` resolution rule (two distinct curators, each with a non-blank rationale), so a reader bug that
//! applies an unsigned row or drops a row shows up as a count mismatch, not as agreement with itself.
//!
//! Green does NOT prove: that any curator's legal reading is right, that a recorded attribution is an authenticated
//! signature (it is not; §47.7 rule 4), or that the map covers licence strings of FrankenSim revisions after 93cb0d8678.

mod support;

use fchem_packs::Rule;
use fchem_packs::licence::LicenseTier;
use fchem_packs::licence::map::{LicenceMap, Resolution};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{CASES, Line, Rng, b3, case_seed, emit, json_str, master_seed, workspace};

const MAP_B3: &str = "e7328e4681de88e49d056ab37c73f2fe06950f47c78c2d1cf9328cb743ab68ab";
const UNSIGNED: &str = "US-Government-NBS-Publication-Attribution-Retained";

fn committed() -> (Vec<u8>, LicenceMap) {
    let bytes = std::fs::read(workspace().join("data/chemreg/licence-map.toml"))
        .expect("committed licence map");
    let map = LicenceMap::parse(std::str::from_utf8(&bytes).expect("UTF-8"))
        .expect("the committed map parses");
    (bytes, map)
}

#[test]
fn committed_map_resolves_as_the_independent_python_reading() {
    let started = Instant::now();
    let (bytes, map) = committed();
    assert_eq!(
        fs_blake3::hash_bytes(&bytes).to_hex(),
        MAP_B3,
        "the map changed: re-derive the pinned counts"
    );
    assert_eq!(map.digest(), *fs_blake3::hash_bytes(&bytes).as_bytes());
    assert_eq!(
        (
            map.upstream_rev.as_str(),
            map.manifests,
            map.distinct_strings
        ),
        ("93cb0d8678", 873, 28)
    );
    let rows: Vec<_> = map.rows().collect();
    assert_eq!(rows.len(), 28);

    let mut proposed_by_tier: BTreeMap<String, usize> = BTreeMap::new();
    let mut rows_by_tier: BTreeMap<String, usize> = BTreeMap::new();
    let mut packs_by_tier: BTreeMap<String, u64> = BTreeMap::new();
    let mut lines = Vec::new();
    for row in &rows {
        *proposed_by_tier
            .entry(row.proposed_tier.to_string())
            .or_default() += 1;
        // Keys are byte-equal to themselves: every row resolves through its own verbatim string.
        let r = map.resolve(&row.licence);
        assert!(std::ptr::eq(r.row.expect("own row"), *row));
        *rows_by_tier.entry(r.tier.to_string()).or_default() += 1;
        *packs_by_tier.entry(r.tier.to_string()).or_default() += row.packs;
        let applied = matches!(r.resolution, Resolution::Applied { .. });
        assert_eq!(applied, row.licence != UNSIGNED, "{}", row.licence);
        lines.push(
            Line::check(
                "BD-052.02",
                format!("licence-map/row/{}", row.licence),
                started,
            )
            .input("licence_map", format!("b3:{MAP_B3}"))
            .input("licence", b3(row.licence.as_bytes()))
            .extra("proposed_tier", json_str(&row.proposed_tier.to_string()))
            .extra("tier", json_str(&r.tier.to_string()))
            .extra("signatures", row.signatures().to_string())
            .render(),
        );
    }
    let expect_rows: BTreeMap<String, usize> =
        [("T-FACTS", 12), ("T-OPEN", 14), ("T-QUARANTINE", 2)]
            .map(|(t, n)| (t.to_owned(), n))
            .into();
    let expect_packs: BTreeMap<String, u64> =
        [("T-FACTS", 588), ("T-OPEN", 282), ("T-QUARANTINE", 3)]
            .map(|(t, n)| (t.to_owned(), n))
            .into();
    // Python: rows by proposed tier 12/15/1, by resolved tier 12/14/2 (the unsigned row proposes T-OPEN).
    let expect_proposed: BTreeMap<String, usize> =
        [("T-FACTS", 12), ("T-OPEN", 15), ("T-QUARANTINE", 1)]
            .map(|(t, n)| (t.to_owned(), n))
            .into();
    assert_eq!(proposed_by_tier, expect_proposed);
    assert_eq!(rows_by_tier, expect_rows);
    assert_eq!(packs_by_tier, expect_packs);
    assert_eq!(packs_by_tier.values().sum::<u64>(), map.manifests);

    // The one row with a single curator stays T-QUARANTINE although it proposes T-OPEN.
    let r = map.resolve(UNSIGNED);
    assert_eq!(
        r.row.expect("row exists").proposed_tier,
        LicenseTier::OpenRedistributable
    );
    assert_eq!(r.tier, LicenseTier::QuarantinedNoRedistribute);
    assert_eq!(r.resolution, Resolution::Unsigned { signatures: 1 });
    emit("bd052_02_rows.jsonl", &lines);
}

#[test]
fn unmapped_string_is_quarantine() {
    let started = Instant::now();
    let (_, map) = committed();
    for s in [
        "",
        "CC-BY-NC-4.0",
        "Proprietary; all rights reserved",
        "cc-by-4.0",
    ] {
        let r = map.resolve(s);
        assert_eq!(
            (r.tier, r.resolution),
            (LicenseTier::QuarantinedNoRedistribute, Resolution::Unmapped),
            "{s:?}"
        );
    }
    let line = Line::check("BD-052.02", "licence-map/unmapped", started)
        .input("licence_map", format!("b3:{MAP_B3}"))
        .render();
    emit("bd052_02_unmapped.jsonl", &[line]);
}

fn planted(attributions: &str) -> String {
    format!(
        "schema = \"fchem.licence-map.v1\"\nupstream = \"x\"\nupstream_rev = \"r\"\nmanifests = 1\n\
         distinct_strings = 1\ndefault_tier = \"T-QUARANTINE\"\n\n[[row]]\nlicence = \"Planted-Licence\"\npacks = 1\n\
         proposed_tier = \"T-OPEN\"\nconditions = \"c\"\nattributions = [\n{attributions}]\n"
    )
}

#[test]
fn rows_without_two_distinct_attributed_curators_are_not_applied() {
    let started = Instant::now();
    let a = "  { curator = \"alice\", date = \"2026-11-30\", rationale = \"reason\" },\n";
    let cases = [
        (
            "one-curator",
            a.to_owned(),
            Resolution::Unsigned { signatures: 1 },
        ),
        (
            "same-curator-twice",
            format!("{a}{a}"),
            Resolution::Unsigned { signatures: 1 },
        ),
        (
            "blank-rationale",
            format!("{a}  {{ curator = \"bob\", date = \"2026-11-30\", rationale = \"  \" }},\n"),
            Resolution::Unsigned { signatures: 1 },
        ),
        (
            "no-curator",
            String::new(),
            Resolution::Unsigned { signatures: 0 },
        ),
        // A curator name is compared trimmed: one curator with and without a trailing space signs once.
        (
            "same-curator-padded",
            format!(
                "{a}  {{ curator = \"alice \", date = \"2026-11-30\", rationale = \"agree\" }},\n"
            ),
            Resolution::Unsigned { signatures: 1 },
        ),
        // A blank curator name is no curator, with a rationale or not.
        (
            "blank-curator",
            format!("{a}  {{ curator = \"  \", date = \"2026-11-30\", rationale = \"agree\" }},\n"),
            Resolution::Unsigned { signatures: 1 },
        ),
        (
            "two-blank-curators",
            "  { curator = \"\", date = \"2026-11-30\", rationale = \"r\" },\n  \
             { curator = \" \", date = \"2026-11-30\", rationale = \"r\" },\n"
                .to_owned(),
            Resolution::Unsigned { signatures: 0 },
        ),
        (
            "two-distinct-padded (honest control)",
            "  { curator = \" alice\", date = \"2026-11-30\", rationale = \"r\" },\n  \
             { curator = \"bob \", date = \"2026-11-30\", rationale = \"agree\" },\n"
                .to_owned(),
            Resolution::Applied { signatures: 2 },
        ),
        (
            "two-distinct (honest control)",
            format!(
                "{a}  {{ curator = \"bob\", date = \"2026-11-30\", rationale = \"agree\" }},\n"
            ),
            Resolution::Applied { signatures: 2 },
        ),
    ];
    let mut lines = Vec::new();
    for (name, attributions, expected) in cases {
        let text = planted(&attributions);
        let map = LicenceMap::parse(&text).expect(name);
        let r = map.resolve("Planted-Licence");
        assert_eq!(r.resolution, expected, "{name}");
        let tier = if matches!(expected, Resolution::Applied { .. }) {
            LicenseTier::OpenRedistributable
        } else {
            LicenseTier::QuarantinedNoRedistribute
        };
        assert_eq!(r.tier, tier, "{name}");
        lines.push(
            Line::check(
                "BD-052.02",
                format!("licence-map/signatures/{name}"),
                started,
            )
            .input("map", b3(text.as_bytes()))
            .extra("tier", json_str(&r.tier.to_string()))
            .render(),
        );
    }
    emit("bd052_02_signatures.jsonl", &lines);
}

#[test]
fn malformed_maps_refuse() {
    let a = "  { curator = \"alice\", date = \"d\", rationale = \"r\" },\n";
    let base = planted(a);
    let cases = [
        (
            "open default",
            base.replace(
                "default_tier = \"T-QUARANTINE\"",
                "default_tier = \"T-OPEN\"",
            ),
        ),
        (
            "wrong schema",
            base.replace("fchem.licence-map.v1", "fchem.licence-map.v2"),
        ),
        (
            "unknown tier",
            base.replace("proposed_tier = \"T-OPEN\"", "proposed_tier = \"T-PUBLIC\""),
        ),
        (
            "duplicate key",
            format!(
                "{base}\n[[row]]\nlicence = \"Planted-Licence\"\npacks = 1\nproposed_tier = \"T-OPEN\"\nconditions = \"c\"\nattributions = []\n"
            ),
        ),
        ("float", base.replace("packs = 1", "packs = 1.5")),
        (
            "bad escape",
            base.replace("conditions = \"c\"", "conditions = \"\\q\""),
        ),
        ("plain table", format!("{base}[other]\n")),
    ];
    for (name, text) in cases {
        let refusal = LicenceMap::parse(&text).expect_err(name);
        assert_eq!(refusal.rule, Rule::LicenceMap, "{name}: {refusal}");
    }
}

/// Property: any string not byte-equal to a signed key maps to T-QUARANTINE (perturbations of signed keys by one
/// whitespace, case or Unicode-normalisation edit, and random strings).
#[test]
fn any_string_not_byte_equal_to_a_signed_key_is_quarantine() {
    let started = Instant::now();
    let (_, map) = committed();
    let signed: Vec<String> = map
        .rows()
        .filter(|r| r.signatures() >= 2)
        .map(|r| r.licence.clone())
        .collect();
    let master = master_seed(0x5eed_0052_0002);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let key = &signed[rng.index(signed.len())];
        let chars: Vec<char> = key.chars().collect();
        let at = rng.index(chars.len());
        let probe: String = match rng.below(6) {
            0 => format!("{key} "),
            1 => format!(" {key}"),
            2 => {
                let mut c = chars.clone();
                let i = (0..c.len())
                    .map(|k| (at + k) % c.len())
                    .find(|&k| c[k].is_ascii_alphabetic())
                    .expect("a letter");
                c[i] = if c[i].is_ascii_uppercase() {
                    c[i].to_ascii_lowercase()
                } else {
                    c[i].to_ascii_uppercase()
                };
                c.into_iter().collect()
            }
            3 => {
                chars
                    .iter()
                    .enumerate()
                    .map(|(i, &c)| if i == at && c == '-' { '\u{2010}' } else { c })
                    .collect::<String>()
                    + if chars[at] == '-' { "" } else { "\u{0301}" }
            }
            4 => {
                let mut c = chars.clone();
                c.insert(at, '\u{200b}');
                c.into_iter().collect()
            }
            _ => (0..1 + rng.index(40))
                .map(|_| char::from(b' ' + rng.below(95) as u8))
                .collect(),
        };
        let r = map.resolve(&probe);
        if map.rows().any(|row| row.licence == probe) {
            continue; // a random string that happens to be a key is not a perturbation
        }
        assert_eq!(
            (r.tier, r.resolution),
            (LicenseTier::QuarantinedNoRedistribute, Resolution::Unmapped),
            "seed {seed}: {probe:?} from {key:?}"
        );
    }
    let line = Line::check("BD-052.02", "licence-map/perturbation-property", started)
        .seed(master)
        .input("licence_map", format!("b3:{MAP_B3}"))
        .extra("cases", CASES.to_string())
        .render();
    emit("bd052_02_property.jsonl", &[line]);
}
