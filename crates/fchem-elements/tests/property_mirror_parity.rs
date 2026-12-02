//! BD-604.03 mirror parity: `xtask` is std-only (BD-017) and mirrors the §45.5 value sets as strings in
//! `xtask/src/check_contracts/properties.rs`; this test fails when a mirror differs from this crate's typed properties
//! (`codec::properties`, BD-604.01). It reads the xtask source text (the workspace is synced whole to an rch worker),
//! extracts each mirrored `pub const NAME: [&str; N] = [...]` array, and compares it, in order, with the typed set.
//!
//! What green does NOT prove: that `check-contracts` uses each mirror the way this crate uses the type (the xtask unit
//! tests and `xtask/tests/check_contracts_determinism.rs` test the reader).

mod support;

use fchem_elements::codec::properties::{
    BoundProvenance, DeterminismClass, NumericalSemantics, ReplayScope, StochasticEstimand,
};
use std::time::Instant;
use support::log56::{Line, b3};

const MIRROR: &str = "../../xtask/src/check_contracts/properties.rs";

/// The string literals of `pub const <name>: [&str; N] = [ ... ];` in `src`.
fn mirrored(src: &str, name: &str) -> Vec<String> {
    let head = format!("pub const {name}: [&str; ");
    let at = src
        .find(&head)
        .unwrap_or_else(|| panic!("the xtask mirror lost `{name}`"));
    let body = &src[at..];
    let open = body.find("= [").expect("array literal") + 3;
    let close = body[open..].find("];").expect("array end") + open;
    let declared: usize = body[head.len()..]
        .split(']')
        .next()
        .and_then(|n| n.trim().parse().ok())
        .expect("array length");
    let items: Vec<String> = body[open..close]
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect();
    assert_eq!(items.len(), declared, "`{name}` literal count");
    items
}

#[test]
fn the_xtask_string_mirrors_equal_the_typed_property_sets() {
    let t = Instant::now();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(MIRROR);
    let src = std::fs::read_to_string(&path).expect("read the xtask mirror");
    let owned = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let cases: Vec<(&str, Vec<String>)> = vec![
        (
            "NUMERICAL_SEMANTICS",
            NumericalSemantics::ALL
                .iter()
                .map(|v| v.token().to_owned())
                .collect(),
        ),
        (
            "BOUND_PROVENANCE",
            BoundProvenance::ALL
                .iter()
                .map(|v| v.token().to_owned())
                .collect(),
        ),
        (
            "SOUND_PROVENANCE",
            BoundProvenance::ALL
                .iter()
                .filter(|v| v.is_sound())
                .map(|v| v.token().to_owned())
                .collect(),
        ),
        ("NO_BOUND", owned(&BoundProvenance::NO_BOUND)),
        (
            "REPLAY_SCOPES",
            ReplayScope::ALL
                .iter()
                .map(|v| v.token().to_owned())
                .collect(),
        ),
        ("ESTIMAND_NONE", owned(&StochasticEstimand::NONE)),
        (
            "ESTIMAND_KEYS",
            owned(&StochasticEstimand::DECLARATION_KEYS),
        ),
    ];
    let mut lines = Vec::new();
    for (name, typed) in &cases {
        let mirror = mirrored(&src, name);
        let ok = &mirror == typed;
        lines.push(
            Line::check(
                "BD-604.03",
                format!("check-contracts/mirror-parity/{name}"),
                t,
            )
            .input("mirror", b3(mirror.join("\n").as_bytes()))
            .input("typed", b3(typed.join("\n").as_bytes()))
            .outcome(if ok { "PASS" } else { "FAIL" })
            .render(),
        );
        assert!(ok, "{name}: xtask mirror {mirror:?} != typed {typed:?}");
    }
    // The class names: every typed class is mirrored; the mirror may add FrankenSim's `Fast` (a crate-level class the
    // reader must also recognise), nothing else.
    let classes = mirrored(&src, "CLASS_NAMES");
    let typed: Vec<String> = DeterminismClass::ALL
        .iter()
        .map(|c| format!("{c:?}"))
        .collect();
    let extra: Vec<&String> = classes.iter().filter(|c| !typed.contains(c)).collect();
    let ok = typed.iter().all(|c| classes.contains(c)) && extra == [&"Fast".to_owned()];
    lines.push(
        Line::check("BD-604.03", "check-contracts/mirror-parity/CLASS_NAMES", t)
            .input("mirror", b3(classes.join("\n").as_bytes()))
            .input("typed", b3(typed.join("\n").as_bytes()))
            .outcome(if ok { "PASS" } else { "FAIL" })
            .render(),
    );
    assert!(ok, "CLASS_NAMES: mirror {classes:?}, typed {typed:?}");
    support::emit("bd-604.03-mirror-parity.jsonl", &lines);
}

#[test]
fn a_drifted_mirror_is_detected() {
    // Planted: a mirror with one token renamed, one dropped, and one reordered each differ from the typed set.
    let typed: Vec<String> = ReplayScope::ALL
        .iter()
        .map(|v| v.token().to_owned())
        .collect();
    for planted in [
        "pub const REPLAY_SCOPES: [&str; 4] = [\"none\", \"one-host\", \"same-isa\", \"cross_isa\"];",
        "pub const REPLAY_SCOPES: [&str; 3] = [\"none\", \"one-host\", \"same-isa\"];",
        "pub const REPLAY_SCOPES: [&str; 4] = [\"one-host\", \"none\", \"same-isa\", \"cross-isa\"];",
    ] {
        assert_ne!(mirrored(planted, "REPLAY_SCOPES"), typed, "{planted}");
    }
    let honest = "pub const REPLAY_SCOPES: [&str; 4] = [\"none\", \"one-host\", \"same-isa\", \"cross-isa\"];";
    assert_eq!(mirrored(honest, "REPLAY_SCOPES"), typed);
}
