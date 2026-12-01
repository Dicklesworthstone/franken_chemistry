//! BD-038.05: the BigSMILES subset parser. Unit: valid objects parse into repeat units and end groups with the
//! descriptor types on the right `*` sites (including around explicit `[H]`); a malformed or mismatched descriptor
//! refuses `FCHEM-IO-BIGSMILES-DESC`. Metamorphic: outer fragments and `;` end groups name the same spec, and the
//! global `<`/`>` swap names the same spec. Property: arbitrary input never panics (12,000 inputs from a logged
//! master seed: 0–256-byte strings and single-character mutations of the unit-test strings).
//!
//! Green does NOT prove parity with full BigSMILES (G-ID-07, M3) or that a parsed string names a real material; the
//! no-panic property samples inputs and is not exhaustive.

mod support;

use SiteType::{Gt, Lt};
use fchem_polymer::{
    Architecture, Code, EndGroups, FCHEM_IO_BIGSMILES_DESC, PolymerSpec, Refusal, SiteType,
    Terminal, parse_bigsmiles,
};
use std::time::Instant;
use support::{Log, Rng, end, master_seed, mwd, unit};

const VALID: &[&str] = &[
    "{[][$]CC[$][]}",
    "{[][<]CCO[>][]}",
    "{[][$]CC[$],[$]CC(CC)[$][]}",
    "{[][$]CC[$],[$]CC([$])[$][]}",
    "{[][<]C(=O)CCCCC(=O)[<],[>]NCCCCCCN[>];[>]O[H],[<][H][]}",
    "[H]O{[>][<]C(=O)CCCCC(=O)[<],[>]NCCCCCCN[>][<]}[H]",
    "{[>][<]C[C@@H](C)[>][<]}",
    "{[][$]CC(C)(C(=O)[O-])[$].[Na+][]}",
    "{[][H]C([<])([H])O[>][]}",
];

const REFUSED: &[(&str, &str)] = &[
    ("{[][<]CC[<][]}", "mismatched descriptor"),
    ("{[<][$]CC[$][]}", "mismatched descriptor"),
    ("{[][$]CC[$];[<][H][]}", "mismatched descriptor"),
    ("{[][$1]CC[$1][]}", "outside the M0 subset"),
    (
        "{[][<]CC{[>][<]CCO[>][<]}[>][]}",
        "more than one stochastic object",
    ),
    ("{[]CC,CC(CC)[]}", "needs at least two"),
    ("{[$]CC[$]}", "needs at least two"),
    ("{[][$]CC[]}", "needs at least two"),
    ("{[][$]CC[$];[$]CC[$][]}", "exactly one"),
    ("{[][$]=CC=[$][]}", "single bond"),
    ("{[][$]CC[#A][$][]}", "placeholder"),
    ("{[][$]CC*[$][]}", "bare *"),
    ("{[][$]C[]C[$][]}", "allowed only as a terminal"),
    ("[H]{[][$]CC[$][]}", "empty terminal"),
    ("CCO", "no stochastic object"),
    ("{[][$]CC[$][]", "unbalanced"),
    ("{[][$]CC[$][]}\u{e9}", "non-ASCII"),
];

fn spec_of(text: &str) -> PolymerSpec {
    parse_bigsmiles(text)
        .unwrap()
        .into_spec(Architecture::Linear, mwd("2000", "2200"))
        .unwrap()
}

#[test]
fn valid_objects_parse() {
    let mut log = Log::new("bd038_05_bigsmiles_valid.jsonl", "BD-038.05");
    for (index, text) in VALID.iter().enumerate() {
        let started = Instant::now();
        let parsed = parse_bigsmiles(text);
        log.case(
            &format!("polymer/bigsmiles/valid-{index}"),
            text,
            parsed.is_ok(),
            parsed.as_ref().err().map(|r| r.code.as_str()),
            &format!(
                "expected a parse; observed {:?}",
                parsed.as_ref().err().map(|r| &r.reason)
            ),
            started,
        );
        let parsed = parsed.unwrap_or_else(|r| panic!("{text}: {r}"));
        assert!(
            parsed.repeat_units().iter().all(|u| u.sites().len() >= 2),
            "{text}"
        );
    }
    // Shape checks on two of them.
    let nylon = parse_bigsmiles(VALID[4]).unwrap();
    assert_eq!(
        (nylon.repeat_units().len(), nylon.end_groups().len()),
        (2, 2)
    );
    assert_eq!(
        (nylon.left(), nylon.right()),
        (Terminal::Empty, Terminal::Empty)
    );
    let tactic = parse_bigsmiles(VALID[6]).unwrap();
    assert_eq!(
        (tactic.left(), tactic.right()),
        (Terminal::Site(Gt), Terminal::Site(Lt))
    );
    log.emit();
}

#[test]
fn descriptors_map_to_sites_in_text_order_around_explicit_hydrogens() {
    // [H]C([<])([H])O[>]: perception folds both [H] atoms, shifting vertex indices; the < must stay on the carbon's
    // site and the > on the oxygen's, so the unit is *CO* typed <,> and not >,<.
    let with_h = parse_bigsmiles("{[][H]C([<])([H])O[>][]}").unwrap();
    let plain = parse_bigsmiles("{[][<]CO[>][]}").unwrap();
    let key = with_h.repeat_units()[0].key();
    assert_eq!(key, plain.repeat_units()[0].key());
    assert_eq!(key, unit("*CO*", &[Lt, Gt]).key());
    assert_ne!(key, unit("*CO*", &[Gt, Lt]).key());
    // The typed sites are * vertices of the perceived graph, one per descriptor.
    let unit = &with_h.repeat_units()[0];
    let graph = unit.molecule().graph();
    assert_eq!(unit.sites().len(), 2);
    assert!(unit.sites().keys().all(|&v| graph.vertices()[v].is_site()));
    // An end group's descriptor type is kept: [>]O[H] is *O typed >.
    let nylon = parse_bigsmiles(VALID[4]).unwrap();
    assert!(
        nylon
            .end_groups()
            .iter()
            .any(|g| g.key() == end("*O", Gt).key())
    );
    assert!(
        nylon
            .end_groups()
            .iter()
            .any(|g| g.key() == end("*[H]", Lt).key())
    );
}

#[test]
fn equivalent_strings_name_the_same_spec() {
    // Outer end fragments and ';' end groups are two spellings of the same capped nylon-6,6.
    let outer = spec_of("[H]O{[>][<]C(=O)CCCCC(=O)[<],[>]NCCCCCCN[>][<]}[H]");
    let listed = spec_of("{[][<]C(=O)CCCCC(=O)[<],[>]NCCCCCCN[>];[>]O[H],[<][H][]}");
    assert_eq!(outer.id(), listed.id());
    // Unit and end-group order, atom order within a unit, and the global < / > swap do not change the id.
    let reordered = spec_of("{[][>]NCCCCCCN[>],[<]C(=O)CCCCC(=O)[<];[<][H],[>]O[H][]}");
    assert_eq!(reordered.id(), listed.id());
    assert_eq!(
        spec_of("{[][<]CCO[>][]}").id(),
        spec_of("{[][>]CCO[<][]}").id()
    );
    assert_eq!(
        spec_of("{[][<]CCO[>][]}").id(),
        spec_of("{[][>]O(CC[<])[]}").id()
    );
    // ... but dropping an end group or the head/tail typing does.
    let dropped = spec_of("{[][<]C(=O)CCCCC(=O)[<],[>]NCCCCCCN[>];[>]O[H][]}");
    assert_ne!(dropped.id(), listed.id());
    assert_ne!(
        spec_of("{[][$]CCO[$][]}").id(),
        spec_of("{[][<]CCO[>][]}").id()
    );
    // The string names no MWD or architecture: the same string with other fields is another spec.
    let other_mwd = parse_bigsmiles("{[][<]CCO[>][]}")
        .unwrap()
        .into_spec(Architecture::Linear, mwd("2000", "2300"));
    assert_ne!(other_mwd.unwrap().id(), spec_of("{[][<]CCO[>][]}").id());
    // No end group in the string is EndGroups::Unstated, never an empty stated list.
    assert!(matches!(
        spec_of("{[][<]CCO[>][]}").end_groups(),
        EndGroups::Unstated
    ));
}

#[test]
fn malformed_and_mismatched_descriptors_refuse_desc() {
    let mut log = Log::new("bd038_05_bigsmiles_refuse.jsonl", "BD-038.05");
    for (index, (text, reason)) in REFUSED.iter().enumerate() {
        let started = Instant::now();
        let result = parse_bigsmiles(text);
        let observed: Option<(Code, String)> = result
            .as_ref()
            .err()
            .map(|r: &Refusal| (r.code, r.reason.clone()));
        let ok = matches!(&observed, Some((Code::BigsmilesDesc, text)) if text.contains(reason));
        log.case(
            &format!("polymer/bigsmiles/refuse-{index}"),
            text,
            ok,
            observed.as_ref().map(|(code, _)| code.as_str()),
            &format!("expected {FCHEM_IO_BIGSMILES_DESC} ({reason}); observed {observed:?}"),
            started,
        );
        assert!(
            ok,
            "{text}: expected {FCHEM_IO_BIGSMILES_DESC} ({reason}); observed {observed:?}"
        );
        let refusal = result.unwrap_err();
        assert!(
            !refusal.next_actions.is_empty(),
            "{text}: a refusal names its repair"
        );
    }
    // A SMILES error inside a unit keeps molgraph's typed code.
    let syntax = parse_bigsmiles("{[][$]C(C[$][]}").unwrap_err();
    assert!(
        syntax.code.as_str().starts_with("FCHEM-IO-SMILES-"),
        "{syntax}"
    );
    log.emit();
}

/// The grammar alphabet the generator draws from most of the time.
const ALPHABET: &[u8] = b"{}[]$<>,;.()=#@+-*/\\%0123456789CNOSPFIclnoscHBrNa ";

fn random_string(rng: &mut Rng) -> String {
    let len = rng.below(257);
    let bytes: Vec<u8> = (0..len)
        .map(|_| {
            if rng.below(5) == 0 {
                (rng.next_u64() & 0xff) as u8
            } else {
                ALPHABET[rng.below(ALPHABET.len())]
            }
        })
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn mutation(rng: &mut Rng) -> String {
    let base: Vec<u8> = {
        let pool: Vec<&str> = VALID
            .iter()
            .copied()
            .chain(REFUSED.iter().map(|(t, _)| *t))
            .collect();
        pool[rng.below(pool.len())].bytes().collect()
    };
    let mut bytes = base;
    let at = rng.below(bytes.len() + 1);
    let byte = ALPHABET[rng.below(ALPHABET.len())];
    match rng.below(3) {
        0 if at < bytes.len() => bytes[at] = byte,
        1 if at < bytes.len() => {
            bytes.remove(at);
        }
        _ => bytes.insert(at, byte),
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn arbitrary_input_never_panics() {
    let seed = master_seed(0xb165_0385);
    let cases = 12_000;
    let mut log = Log::new("bd038_05_bigsmiles_no_panic.jsonl", "BD-038.05");
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    let (mut parsed, mut refused) = (0usize, 0usize);
    for index in 0..cases {
        let input = if index % 2 == 0 {
            random_string(&mut rng)
        } else {
            mutation(&mut rng)
        };
        let outcome = std::panic::catch_unwind(|| parse_bigsmiles(&input).is_ok());
        match outcome {
            Ok(true) => parsed += 1,
            Ok(false) => refused += 1,
            Err(_) => panic!(
                "case {index} panicked; master seed {seed} (FCHEM_TEST_SEED={seed}); input {input:?}"
            ),
        }
    }
    // The mutations keep some strings valid, so both verdicts occur: the property is not vacuous.
    assert!(
        parsed > 0 && refused > 0,
        "parsed {parsed}, refused {refused}"
    );
    println!("no-panic: {cases} inputs, {parsed} parsed, {refused} refused, master seed {seed}");
    log.property("polymer/bigsmiles/no-panic", seed, cases, true, started);
    log.emit();
}
