//! Read back every graph the CLI prints. Test the chemistry through the public interfaces.

mod run;

use std::collections::BTreeMap;
use std::io::Write;

use fchem_cli::json::Value;
use fchem_elements::codec::ContentHash;
use fchem_molgraph::read_smiles;
use fchem_polymer::{EndGroup, RepeatUnit, SiteType, parse_bigsmiles};
use run::{Ran, assert_valid, fchem, validate};

const DESC: &str = "FCHEM-IO-BIGSMILES-DESC";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";
const SUITE: &str =
    include_str!("../../../crates/fchem-polymer/tests/oracles/bigsmiles_suite/suite.tsv");

fn inspect(format: &str, text: &str) -> Ran {
    fchem(&["polymer", "inspect", format, text])
}

fn text<'a>(item: &'a Value, field: &str) -> &'a str {
    item.at(field).and_then(Value::as_str).unwrap()
}

fn number(item: &Value, field: &str) -> usize {
    let Value::Number(n) = item.at(field).unwrap() else {
        panic!("missing number {field} in {item:?}")
    };
    n.parse().unwrap()
}

fn fragments(answer: &Ran) -> &[Value] {
    assert_eq!(answer.exit, 0, "{} ms: {}", answer.elapsed_ms, answer.line);
    assert_eq!(answer.text("claim_class"), Some("NoClaim"));
    assert_eq!(
        answer.text("payload.schema"),
        Some("fchem.polymer-graph.v1")
    );
    answer
        .payload()
        .get("fragments")
        .unwrap()
        .as_array()
        .unwrap()
}

/// Turn the displayed graph into a molecule in *output* order. Restore site types from
/// the printed descriptors, independent of the supplied input order or CLI permutation.
fn read_back(item: &Value, role: &str, expected: [u8; 32]) {
    let drawn = text(item, "graph");
    let mut plain = String::new();
    let mut descriptors = Vec::new();
    let mut chars = drawn.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '[' && matches!(chars.peek(), Some('$' | '<' | '>')) {
            let symbol = chars.next().unwrap();
            assert_eq!(chars.next(), Some(']'));
            descriptors.push(
                SiteType::ALL
                    .into_iter()
                    .find(|s| s.symbol() == symbol)
                    .unwrap(),
            );
            plain.push('*');
        } else {
            plain.push(c);
        }
    }
    let molecule = read_smiles(&plain).unwrap();
    let graph = molecule.graph();
    assert_eq!(graph.component_count(), number(item, "components"));
    let sites = item.get("sites").unwrap().as_array().unwrap();
    assert_eq!(sites.len(), number(item, "site_count"));
    assert_eq!(sites.len(), descriptors.len());
    assert_eq!(sites.len(), graph.attachment_sites().len());
    let mut types = BTreeMap::new();
    for ((v, ty), record) in graph
        .attachment_sites()
        .into_iter()
        .zip(descriptors)
        .zip(sites)
    {
        let &[(atom, _)] = graph.neighbors(v) else {
            panic!("expected one bond at {v} in {drawn}");
        };
        assert_eq!(v + 1, number(record, "position"));
        assert_eq!(atom + 1, number(record, "atom"));
        assert_eq!(
            text(record, "element"),
            graph.vertex(atom).unwrap().atom().unwrap().symbol()
        );
        assert_eq!(text(record, "descriptor"), ty.to_string());
        assert_eq!(text(record, "partner"), ty.partner().to_string());
        assert!(types.insert(v, ty).is_none());
    }
    let actual = match role {
        "repeat" => RepeatUnit::new(molecule, types).unwrap().key(),
        "end" => EndGroup::new(molecule, types).unwrap().key(),
        _ => panic!("unknown role"),
    };
    assert_eq!(actual, expected, "round trip of {drawn}");
    assert_eq!(text(item, "role"), role);
    assert_eq!(
        text(item, "typed_key"),
        format!("b3:{}", ContentHash(actual).to_hex())
    );
}

#[test]
fn the_cli_preserves_the_bigsmiles_oracle_and_all_typed_graphs() {
    let mut lines = Vec::new();
    let mut counts = [0; 3];
    for row in SUITE
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let mut fields = row.split('\t');
        let verdict = fields.next().unwrap();
        let input = fields.next().unwrap();
        let answer = inspect("bigsmiles", input);
        match (verdict, parse_bigsmiles(input)) {
            ("valid", Ok(obj)) => {
                counts[0] += 1;
                let rows = fragments(&answer);
                let units = obj.repeat_units().iter().map(|u| ("repeat", u.key()));
                let ends = obj.end_groups().iter().map(|u| ("end", u.key()));
                assert_eq!(
                    rows.len(),
                    obj.repeat_units().len() + obj.end_groups().len()
                );
                for (item, (role, key)) in rows.iter().zip(units.chain(ends)) {
                    read_back(item, role, key);
                }
            }
            ("invalid" | "outside", Err(r)) => {
                if verdict == "outside" {
                    assert_eq!(answer.code(), DESC);
                    counts[1] += 1;
                } else {
                    counts[2] += 1;
                }
                refused(&answer, 2, r.code.as_str());
            }
            _ => panic!("changed library verdict for {row}"),
        }
        lines.push(answer.line);
    }
    assert_eq!(counts, [19, 7, 19]);
    assert_valid(&lines);
}

#[test]
fn two_sites_are_typed_by_input_order_and_survive_a_different_traversal() {
    let mut lines = Vec::new();
    for input in [
        "*CCO*",
        "[*]CC([*])c1ccccc1",
        "C1(C(*))CC1*",
        "[H]C([*])([H])O*",
        "*C/C=C/C*",
        "*C[C@@H](C)O*",
        "*CC(C(=O)[O-])*.[Na+]",
    ] {
        let answer = inspect("psmiles", input);
        let unit = RepeatUnit::from_psmiles(read_smiles(input).unwrap()).unwrap();
        assert_eq!(answer.payload().get("terminals"), Some(&Value::Null));
        let rows = fragments(&answer);
        assert_eq!(rows.len(), 1);
        read_back(&rows[0], "repeat", unit.key());
        lines.push(answer.line);
    }
    // The ring closure across a dot visits the second * first. It remains the tail.
    let jumped = inspect("psmiles", "C1.CC*.C1*");
    assert_eq!(text(&fragments(&jumped)[0], "graph"), "CC[>].CC[<]");
    let unit = RepeatUnit::from_psmiles(read_smiles("C1.CC*.C1*").unwrap()).unwrap();
    read_back(&fragments(&jumped)[0], "repeat", unit.key());
    lines.push(jumped.line);
    let a = inspect("psmiles", "*CCO*");
    let b = inspect("bigsmiles", "{[][<]CCO[>][]}");
    let c = inspect("bigsmiles", "{[][$]CCO[$][]}");
    let d = inspect("bigsmiles", "{[][>]CCO[<][]}");
    let e = inspect("bigsmiles", "{[][>]OCC[<][]}");
    assert_eq!(fragments(&a), fragments(&b));
    assert_ne!(a.text("inputs_blake3"), b.text("inputs_blake3"));
    let key = "payload.fragments.0.typed_key";
    assert_eq!(a.text(key), e.text(key));
    assert_ne!(a.text(key), c.text(key));
    assert_ne!(a.text(key), d.text(key));
    assert_eq!(b.text("payload.terminals.left"), Some("[]"));
    lines.extend([a.line, b.line, c.line, d.line, e.line]);
    assert_valid(&lines);
}

#[test]
fn outer_and_listed_caps_share_their_key_and_are_only_reported_once() {
    let answer = inspect("bigsmiles", "C{[<][<]CCO[>];[<]C,[>]O[>]}O");
    let rows = fragments(&answer);
    assert_eq!(answer.text("payload.terminals.left"), Some("[<]"));
    assert_eq!(answer.text("payload.terminals.right"), Some("[>]"));
    assert_eq!(rows.len(), 3);
    assert_eq!(text(&rows[1], "graph"), "[<]C");
    assert_eq!(text(&rows[2], "graph"), "[>]O");
    let no_caps = inspect("bigsmiles", "{[][<]CCO[>],[<]CCO[>][]}");
    let repeated = fragments(&no_caps);
    assert_eq!(repeated.len(), 2);
    assert_eq!(repeated[0], rows[0]);
    assert_eq!(repeated[1], rows[0]);
    assert_valid(&[answer.line, no_caps.line]);
}

fn refused(answer: &Ran, exit: i32, code: &str) {
    assert_eq!(
        (answer.exit, answer.code()),
        (exit, code),
        "{}",
        answer.line
    );
    assert_eq!(answer.text("claim_class"), Some("Refused"));
    assert_eq!(answer.payload(), &Value::Null);
    assert!(answer.text("refusal.fix").is_some_and(|s| !s.is_empty()));
}

#[test]
fn keep_graph_refusals_distinct_from_usage_and_site_errors() {
    let mut lines = Vec::new();
    for (answer, exit, code) in [
        (inspect("psmiles", "*C(C*"), 2, "FCHEM-IO-SMILES-SYNTAX"),
        (
            inspect("psmiles", "*C(C)(C)(C)*"),
            2,
            "FCHEM-IO-SMILES-VALENCE",
        ),
        (
            inspect("psmiles", "*[C@H2]C*"),
            2,
            "FCHEM-IO-SMILES-STEREO-AMBIG",
        ),
        (
            inspect("psmiles", &format!("*{}*", "C".repeat(201))),
            2,
            "FCHEM-IO-GRAPH-SIZE-CAP",
        ),
        (inspect("psmiles", "*=CC*"), 2, DESC),
        (inspect("psmiles", "*CC(*)*"), 2, DESC),
        (inspect("bigsmiles", "C1CC1"), 2, DESC),
        (inspect("smiles", "*CC*"), 1, USAGE),
        (fchem(&["polymer", "inspect", "psmiles"]), 1, USAGE),
        (
            fchem(&["polymer", "inspect", "psmiles", "*CC*", "extra"]),
            1,
            USAGE,
        ),
        (inspect("bigsmiles", "--no-such-flag"), 1, USAGE),
    ] {
        refused(&answer, exit, code);
        lines.push(answer.line);
    }
    let help = fchem(&["polymer", "inspect", "--help"]);
    let words = help.payload().get("arguments").unwrap().to_json();
    for expected in [
        "TEXT",
        "psmiles",
        "bigsmiles",
        "single quotes",
        "polymer mwd",
    ] {
        assert!(words.contains(expected), "{words}");
    }
    lines.push(help.line);
    assert_valid(&lines);
}

#[test]
fn inconsistent_sites_and_invented_material_fields_do_not_validate() {
    let answer = inspect("psmiles", "*CCO*");
    assert_valid(std::slice::from_ref(&answer.line));
    for (before, after) in [
        (r#""partner":"[>]""#, r#""partner":"[<]""#),
        (r#""position":1"#, r#""position":0"#),
        (r#""role":"repeat""#, r#""role":"end""#),
        (r#""site_count":2"#, r#""site_count":3"#),
        (r#""typed_key":"b3:"#, r#""typed_key":"short:"#),
        (
            r#""terminals":null"#,
            r#""terminals":{"left":"[]","right":"[]"}"#,
        ),
        (r#""fragments":["#, r#""mn":2500,"fragments":["#),
    ] {
        let change = answer.line.replacen(before, after, 1);
        assert_ne!(change, answer.line, "{before}");
        assert!(Value::parse(change.trim_end()).is_ok(), "{change}");
        assert!(validate(&[change]).unwrap_err().contains("PAYLOAD-SHAPE"));
    }
}

#[test]
fn replay_detects_a_changed_typed_key() {
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let folder = base.join(format!("polymer-{}-{t}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let record = |name: &str, line: &str| {
        let path = folder.join(name);
        let mut file = std::fs::File::create_new(&path).unwrap();
        file.write_all(line.as_bytes()).unwrap();
        file.sync_all().unwrap();
        fchem(&["replay", path.to_str().unwrap()])
    };
    let answer = inspect("bigsmiles", "{[][$]CC[$][]}");
    let again = record("original.json", &answer.line);
    assert_eq!(again.exit, 0, "{}", again.line);
    assert_eq!(again.payload().get("same"), Some(&Value::Bool(true)));
    let other = inspect("psmiles", "*CC*");
    let key = "payload.fragments.0.typed_key";
    let altered = answer
        .line
        .replacen(answer.text(key).unwrap(), other.text(key).unwrap(), 1);
    assert_ne!(answer.line, altered);
    let changed = record("changed.json", &altered);
    assert_eq!(
        (changed.exit, changed.code()),
        (2, "FCHEM-GYM-REPLAY-DIFFERS"),
        "{}",
        changed.line
    );
    assert!(changed.line.contains(key), "{}", changed.line);
    assert_valid(&[answer.line, again.line, other.line, changed.line]);
}
