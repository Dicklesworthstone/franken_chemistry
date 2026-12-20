#![forbid(unsafe_code)]
//! FW-72.12: Golden-render, Artifact-Graph integrity, tamper sensitivity, and std-only `xtask` wire-schema
//! conformance tests for `fchem-claim::passport` (FW-72.11).

use fchem_claim::passport::{
    ARTIFACT_GRAPH_SCHEMA, ArtifactGraph, ArtifactNode, CardInputs, DisclosureLevel,
    GALAXY_BRAIN_SCHEMA, GalaxyBrainCard, SubstitutedTerm, TrafficLight,
};

fn sample_card(title: &str, light: TrafficLight, eq_u: &str, eq_l: &str, flip: &str) -> GalaxyBrainCard {
    GalaxyBrainCard::new(CardInputs {
        light,
        title: title.to_owned(),
        summary: format!("Plain-English explanation for {title}"),
        equation_unicode: eq_u.to_owned(),
        equation_latex: eq_l.to_owned(),
        substitutions: vec![
            SubstitutedTerm::new("alpha", "0.05", "1", "family-wise risk budget"),
            SubstitutedTerm::new("delta", "0", "1", "deficiency / margin witness"),
        ],
        assumptions: vec![
            "Purely display-only transparency card; mints zero epistemic authority.".to_owned(),
            "Inputs hashed deterministically under BLAKE3.".to_owned(),
        ],
        flip_condition: flip.to_owned(),
        claim_id: format!("fchem:claim:{title}"),
        evidence_id: format!("fchem:ev:{title}"),
        policy_id: "P-FCHEM-ADMIT-1".to_owned(),
        trace_id: format!("trace:{title}:001"),
    })
}

#[test]
fn four_engine_cards_render_all_levels_and_roundtrip_json() {
    let cards = [
        sample_card(
            "farkas_infeasible",
            TrafficLight::Red,
            "y^T A >= 0  and  y^T b < 0",
            r"y^\top A \ge 0 \land y^\top b < 0",
            "Relax lower-bound constraint on polyol mass fraction or add higher-OH resin.",
        ),
        sample_card(
            "eprocess_bocpd",
            TrafficLight::Amber,
            "E_t = prod_{i=1}^t (1 + lambda_i (X_i - mu_0))",
            r"E_t = \prod_{i=1}^t (1 + \lambda_i (X_i - \mu_0))",
            "Collect 2 independent blinded holdout replicates to push E_t >= 1/alpha.",
        ),
        sample_card(
            "tpd_instability",
            TrafficLight::Red,
            "TPD(w) = sum_i w_i (mu_i(w) - mu_i(z)) < 0",
            r"\mathrm{TPD}(w) = \sum_i w_i (\mu_i(w) - \mu_i(z)) < 0",
            "Lower PCM loading below spinodal boundary or verify DSC two-phase peak.",
        ),
        sample_card(
            "crnt_deficiency_zero",
            TrafficLight::Green,
            "delta = n - l - s = 0",
            r"\delta = n - \ell - s = 0",
            "Any non-weakly-reversible side reaction invalidates deficiency-zero uniqueness.",
        ),
    ];

    for card in &cards {
        // Level 0: Traffic Light + Title only
        let l0 = card.render_tui(DisclosureLevel::Level0TrafficLight);
        assert!(l0.starts_with(card.light().badge()), "L0 badge: {l0}");
        assert!(l0.contains(card.title()));
        assert!(!l0.contains("Eq:"));

        // Level 1: adds plain-English summary + flip condition
        let l1 = card.render_tui(DisclosureLevel::Level1PlainEnglish);
        assert!(l1.contains("Summary:"));
        assert!(l1.contains("Flip:"));
        assert!(l1.contains(card.flip_condition()));
        assert!(!l1.contains("Eq:"));

        // Level 2: all 5 mandatory Galaxy-Brain fields in TUI & Markdown
        let l2_tui = card.render_tui(DisclosureLevel::Level2MathCard);
        for needle in ["Summary:", "Flip:", "Eq:", "alpha = 0.05", "Assumptions", card.ledger_digest()] {
            if needle == "Assumptions" {
                assert!(l2_tui.contains("Purely display-only"), "missing assumption in TUI: {l2_tui}");
            } else {
                assert!(l2_tui.contains(needle), "missing `{needle}` in TUI: {l2_tui}");
            }
        }
        let l2_md = card.render_markdown(DisclosureLevel::Level2MathCard);
        for needle in ["$$", "**Flip condition:**", "| Symbol |", "**Assumptions:**", card.claim_id(), card.trace_id()] {
            assert!(l2_md.contains(needle), "missing `{needle}` in Markdown: {l2_md}");
        }

        // Level 3: canonical JSON ledger & deterministic round-trip
        let json = card.render_json();
        assert_eq!(card.render_tui(DisclosureLevel::Level3JsonLedger), json);
        assert!(json.contains(GALAXY_BRAIN_SCHEMA));
        assert!(json.contains("\"display_only\":true"));
        let decoded = GalaxyBrainCard::from_json(&json).expect("round-trip galaxy-brain JSON");
        assert_eq!(&decoded, card);

        // Tamper 1 byte in JSON -> digest check rejects cleanly
        let tampered = json.replacen("P-FCHEM-ADMIT-1", "P-FCHEM-ADMIT-2", 1);
        assert!(
            GalaxyBrainCard::from_json(&tampered).is_err(),
            "tampered policy_id must fail ledger_digest verification"
        );
    }
}

#[test]
fn artifact_graph_integrity_tamper_rejection_and_xtask_wire_conformance() {
    let mut g = ArtifactGraph::new();
    let root = ArtifactNode::new(
        "fchem:claim:root",
        "fchem:ev:b3:aaaaaaaaaaaaaaaa",
        "P-FCHEM-ADMIT-1",
        "trace:001",
        vec![],
    );
    let root_digest = root.node_digest().to_owned();
    g.push(root).expect("push root");

    let child = ArtifactNode::new(
        "fchem:claim:child",
        "fchem:ev:b3:bbbbbbbbbbbbbbbb",
        "P-FCHEM-ADMIT-1",
        "trace:002",
        vec![root_digest.clone()],
    );
    g.push(child).expect("push child");
    g.check_integrity().expect("honest graph integrity");

    let wire = g.render_json();
    assert!(wire.contains(ARTIFACT_GRAPH_SCHEMA));
    let decoded = ArtifactGraph::from_json(&wire).expect("round-trip artifact graph");
    assert_eq!(decoded, g);

    // Planted tamper 1: alter 1 byte of evidence_id digest -> rejected cleanly
    let tampered_ev = wire.replacen("aaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaab", 1);
    assert!(
        ArtifactGraph::from_json(&tampered_ev).is_err(),
        "1-byte tamper in evidence_id must fail integrity verification"
    );

    // Planted tamper 2: empty trace_id -> rejected cleanly
    let empty_trace = ArtifactNode::new("fchem:claim:x", "fchem:ev:x", "P-1", "   ", vec![]);
    assert!(g.push(empty_trace).is_err(), "blank trace_id must be refused");

    // Planted tamper 3: unknown / cyclic parent digest -> rejected cleanly
    let orphan = ArtifactNode::new(
        "fchem:claim:orphan",
        "fchem:ev:orphan",
        "P-1",
        "trace:003",
        vec!["b3:0000000000000000000000000000000000000000000000000000000000000000".to_owned()],
    );
    assert!(g.push(orphan).is_err(), "missing parent digest must be refused");

    // Std-only `xtask` wire-schema conformance: hand-assembled JSON without digest is parsed and bound cleanly
    let xtask_card_json = concat!(
        r#"{"schema":"fchem.galaxy-brain.v1","display_only":true,"traffic_light":"amber","#,
        r#""title":"doctor-preflight","summary":"Advisory disk headroom warning","#,
        r#""equation_unicode":"free_gib >= 100.0","equation_latex":"\\text{free} \\ge 100","#,
        r#""substitutions":[{"symbol":"free","value":"52.0","unit":"GiB","note":"BUILD_SSD"}],"#,
        r#""assumptions":["read-only probe"],"flip_condition":"Free 48 GiB on BUILD_SSD","#,
        r#""artifact_links":{"claim_id":"fchem:claim:xtask","evidence_id":"b3:1111","policy_id":"RULE-1.1","trace_id":"xtask:doctor:1"}}"#
    );
    let parsed_card = GalaxyBrainCard::from_json(xtask_card_json)
        .expect("std-only xtask galaxy-brain JSON must parse cleanly");
    assert_eq!(parsed_card.light(), TrafficLight::Amber);
    assert!(parsed_card.ledger_digest().starts_with("b3:"));

    let xtask_graph_json = concat!(
        r#"{"schema":"fchem.artifact-graph.v1","nodes":[{"#,
        r#""claim_id":"fchem:claim:xtask","evidence_id":"b3:1111","#,
        r#""policy_id":"RULE-1.1","trace_id":"xtask:doctor:1","parent_digests":[]}]}"#
    );
    let parsed_graph = ArtifactGraph::from_json(xtask_graph_json)
        .expect("std-only xtask artifact-graph JSON must parse cleanly");
    assert_eq!(parsed_graph.nodes().len(), 1);
    assert!(parsed_graph.root_digest().starts_with("b3:"));
}

/// Every string a card can hold is read back: quotes, backslashes, non-ASCII text and control characters.
#[test]
fn every_string_round_trips() {
    let title = "T\u{2091} \"soft\" C:\\pads\t\u{1}\u{1f} end\n\u{1d6fc}";
    let card = sample_card(title, TrafficLight::Grey, "a", "b", "c");
    let decoded = GalaxyBrainCard::from_json(&card.render_json()).expect("round trip");
    assert_eq!(decoded, card);
    assert_eq!(decoded.title(), title);
    for bad in ["\\u00", "\\uzzzz", "\\ud800"] {
        let json = card.render_json().replacen("\\u0001", bad, 1);
        assert!(GalaxyBrainCard::from_json(&json).is_err(), "{bad}");
    }
}
