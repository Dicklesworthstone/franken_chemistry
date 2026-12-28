//! `fchem network cure-tg` through the binary. Every value here is made up.
#![forbid(unsafe_code)]

mod run;

use fchem_cli::json::Value;
use fchem_cli::verbs::VERBS;
use run::{Ran, assert_valid, fchem};

/// fc-bd-001-90x16: the envelope stated the premises of the network model, an infinite ideal network of random A-B bonds
/// without loops, for DiBenedetto's relation between two declared glass transitions, which assumes no network at all.
#[test]
fn the_explicits_are_those_of_dibenedetto_and_not_of_the_network_model() {
    let verb = VERBS
        .iter()
        .find(|verb| verb.path == ["network", "cure-tg"])
        .unwrap();
    let ran: Ran = fchem(&[verb.path, verb.example].concat());
    let context = format!("{} ms: {}", ran.elapsed_ms, ran.line);
    assert_eq!((ran.exit, ran.code()), (0, "none"), "{context}");
    assert_valid(std::slice::from_ref(&ran.line));
    assert_eq!(
        ran.payload().get("model").and_then(Value::as_str),
        Some("DiBenedetto"),
        "{context}"
    );
    let explicit = |key: &str| {
        ran.text(&format!("five_explicits.{key}"))
            .unwrap_or_default()
            .to_owned()
    };
    assert!(
        explicit("regime")
            .starts_with("DiBenedetto's relation between the declared uncured and fully cured"),
        "{context}"
    );
    assert_eq!(
        explicit("population"),
        "one declared single-phase thermoset during cure",
        "{context}"
    );
    assert_eq!(
        explicit("protocol"),
        "a declared conversion, not a measured one",
        "{context}"
    );
    for key in ["population", "protocol", "regime", "uncertainty"] {
        for premise in ["network", "random A-B bonds", "loops", "equal reactivity"] {
            assert!(!explicit(key).contains(premise), "{key}: {context}");
        }
    }
}
