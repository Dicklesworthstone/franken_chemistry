//! BD-055.05: G-ID-02 and KILL-ID-01 both ways (§50.1, §51.1, §54.0 rule 7, §54.2; CGR-06; PD-57).
//!
//! | Gate | Planted (must fail) | Honest (must pass) |
//! |---|---|---|
//! | G-ID-02 | the row-3 record without `heating_rate_known [0,0]`; an apply path that omits added axes | all five rows re-key, inverse byte-identical, claim ids reproduced, zero anchors |
//! | KILL-ID-01 | rows 3 and 4 with the source label dropped (two triples, one image); `anchor_eligible = true` on method-unstated row 1 | the five honest records |
//!
//! Green proves: the §30.6 axis oracle (typed in `rekey_oracle`, not read from the records) catches both axis plants
//! and passes the honest records and the honest apply path; the non-invertible plant fails BD-055.04's injectivity
//! check and fires KILL-ID-01's first arm; the anchor plant is refused before it applies, fires the second arm and
//! creates no anchor; a fired kill blocks the re-key and serves only the rows the source already keys
//! `glass_transition_temperature`, recording `CriterionNotMet`, `Inconclusive`, `Stop` and the §51.1 fallback verbatim
//! (UA-03 push included); the honest run records `CriterionMet`, `Inconclusive`, `Continue`; and a status record that
//! merges the three fields, drops, repeats or crosses one, or pairs them inconsistently, is rejected. No arm is ignored.
//! Green does NOT prove: that UA-03 was pushed upstream (the fallback text records the push; filing it with FrankenSim
//! is the owner's, OPEN), the BD-053 harness over the view (not run: a view is not a pack), or FrankenSim parity
//! (OPEN-DATA-10).

mod rekey_oracle;
mod support;

use fchem_packs::Rule;
use fchem_packs::import::rekey::{
    KILL_ID_01_FALLBACK, KeyedRow, KillStatus, PortfolioAction, RekeyOutcome, Rekeyer,
    ScientificConclusion, SourcePack, TestDisposition, evaluate_kill_id_01, injectivity_collisions,
    rekey_gated,
};
use fchem_registry::{KeyRegistry, LEGACY_TG, LEGACY_TG_COMPILED, Rekey};
use rekey_oracle::{ROWS, axis_disagreements, committed_records, scan_row, seed_packs};
use std::time::Instant;
use support::{Line, b3, json_str};

const BEAD: &str = "BD-055.05";

fn records_input(records: &[Rekey]) -> String {
    b3(records
        .iter()
        .map(Rekey::to_text)
        .collect::<String>()
        .as_bytes())
}

fn status_extra(line: Line, status: &KillStatus) -> Line {
    line.extra("test_disposition", json_str(status.disposition.as_str()))
        .extra(
            "scientific_conclusion",
            json_str(status.conclusion.as_str()),
        )
        .extra("portfolio_action", json_str(status.action.as_str()))
        .extra(
            "fallback",
            status
                .fallback
                .as_deref()
                .map_or("null".to_owned(), json_str),
        )
}

/// The G-ID-02 honest checks on a record set: every row re-keys, the inverse is byte-identical with its claim id,
/// zero anchors, and every claim passes the §30.6 axis oracle. Returns the failures (empty when the arm passes).
fn g_id_02_failures(records: &[Rekey], packs: &[SourcePack], keys: &KeyRegistry) -> Vec<String> {
    let rekeyer = match Rekeyer::new(records.to_vec(), keys) {
        Ok(r) => r,
        Err(e) => return vec![format!("refused: {e}")],
    };
    let view = match rekeyer.read(packs) {
        Ok(v) => v,
        Err(e) => return vec![format!("refused: {e}")],
    };
    let mut out = Vec::new();
    if view.claims().len() != ROWS.len() {
        out.push(format!("{} rows re-keyed, not five", view.claims().len()));
    }
    if view.anchors_created() != 0 {
        out.push(format!("{} anchors created", view.anchors_created()));
    }
    for claim in view.claims() {
        out.extend(axis_disagreements(
            claim.pack().pack_id(),
            claim.claim_id(),
            claim.added_axes(),
        ));
        match rekeyer.inverse_row(&claim.image(), packs) {
            Ok((pre, back)) => {
                let pack = packs
                    .iter()
                    .find(|p| p.reference() == &pre.pack)
                    .expect("pack");
                if pre.claim_id != claim.claim_id()
                    || back.lines() != &scan_row(pack.source_bytes(), &pre.claim_id)[..]
                {
                    out.push(format!(
                        "{}/{}: inverse differs",
                        pre.pack.pack_id(),
                        pre.claim_id
                    ));
                }
            }
            Err(e) => out.push(format!("inverse refused: {e}")),
        }
    }
    out
}

#[test]
fn g_id_02_honest_five_rows_rekey_invert_and_create_no_anchor() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let packs = seed_packs();
    let records = committed_records(&packs);
    let failures = g_id_02_failures(&records, &packs, &keys);
    assert!(
        failures.is_empty(),
        "honest G-ID-02 arm failed: {failures:?}"
    );
    // The honest apply path carries every axis too.
    let rekeyer = Rekeyer::new(records.clone(), &keys).expect("valid");
    let rows: Vec<KeyedRow> = packs
        .iter()
        .flat_map(|p| p.rows().iter().map(|r| KeyedRow::source(p.reference(), r)))
        .collect();
    for (src, out) in rows.iter().zip(rekeyer.apply_rows(&rows)) {
        if ROWS
            .iter()
            .any(|r| r.pack_id == src.pack.pack_id() && r.claim_id == src.claim_id)
        {
            let d = axis_disagreements(src.pack.pack_id(), &src.claim_id, &out.axes);
            assert!(d.is_empty(), "honest apply path: {d:?}");
        }
    }
    let kill = evaluate_kill_id_01(&records, &keys, &packs);
    assert!(kill.non_invertible.is_empty() && kill.unstated_anchors.is_empty());
    assert_eq!(kill.status.disposition, TestDisposition::CriterionMet);
    assert_eq!(kill.status.conclusion, ScientificConclusion::Inconclusive);
    assert_eq!(kill.status.action, PortfolioAction::Continue);
    assert_eq!(kill.status.fallback, None);
    let RekeyOutcome::Applied { view, .. } =
        rekey_gated(records.clone(), &keys, &packs).expect("gated")
    else {
        panic!("the honest records were blocked");
    };
    assert_eq!(view.claims().len(), 5);
    assert_eq!(view.anchors_created(), 0);
    // The re-key receipt draft (§50.1 "Re-key receipt"): the five record addresses under their store seal.
    let sealed =
        fchem_packs::import::rekey::SealedRekeys::seal(records.clone(), &keys).expect("seals");
    let addresses: Vec<String> = records
        .iter()
        .map(|r| json_str(&r.id().display()))
        .collect();
    let lines = vec![
        Line::check(BEAD, "g-id-02/honest", started)
            .input("records", records_input(&records))
            .extra("rows_rekeyed", "5".to_owned())
            .extra("anchors_created", "0".to_owned())
            .extra("inverse", json_str("byte-identical; claim ids reproduced"))
            .render(),
        status_extra(
            Line::check(BEAD, "kill-id-01/honest", started)
                .input("records", records_input(&records)),
            &kill.status,
        )
        .render(),
        Line::check(BEAD, "g-id-02/receipt", started)
            .input("records", records_input(&records))
            .input(
                "store_seal",
                format!("b3:{}", sealed.store_seal().to_hex()),
            )
            .extra("draft", "true".to_owned())
            .extra("records", format!("[{}]", addresses.join(",")))
            .extra("rows_rekeyed", "5".to_owned())
            .extra("anchors_created", "0".to_owned())
            .extra(
                "status",
                json_str(
                    "draft: parity-unverified (OPEN-DATA-10, G-DATA-05 red); BD-053 harness not run over the view; UA-03 not filed",
                ),
            )
            .render(),
    ];
    support::emit("bd055_05_honest.jsonl", &lines);
}

#[test]
fn g_id_02_planted_axis_dropping_rekey_fails() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let packs = seed_packs();
    let honest = committed_records(&packs);
    let mut lines = Vec::new();
    // Plant 1: the row-3 record without heating_rate_known [0,0] (§30.6 row 3).
    let row_3 = honest
        .iter()
        .position(|r| r.claim_id() == ROWS[2].claim_id)
        .expect("row 3");
    let mut fields = honest[row_3].to_fields();
    fields
        .added_axes
        .retain(|a| a.name() != "heating_rate_known");
    let dropped = Rekey::new(fields).expect("still a structurally valid record");
    let mut planted = honest.clone();
    planted[row_3] = dropped.clone();
    let failures = g_id_02_failures(&planted, &packs, &keys);
    assert!(
        failures
            .iter()
            .any(|f| f.contains("row 3: heating_rate_known dropped")),
        "the axis-dropping record passed G-ID-02: {failures:?}\n{}",
        dropped.to_text()
    );
    lines.push(
        Line::check(BEAD, "g-id-02/planted-record-drops-axis", started)
            .input("record", b3(dropped.to_text().as_bytes()))
            .extra("planted_failed", "true".to_owned())
            .extra("failures", format!("{}", failures.len()))
            .render(),
    );
    // Plant 2: an apply path that omits added axes (the honest records, the axes cleared on the way out).
    let rekeyer = Rekeyer::new(honest.clone(), &keys).expect("valid");
    let rows: Vec<KeyedRow> = packs
        .iter()
        .flat_map(|p| p.rows().iter().map(|r| KeyedRow::source(p.reference(), r)))
        .collect();
    let lossy: Vec<KeyedRow> = rekeyer
        .apply_rows(&rows)
        .into_iter()
        .map(|mut r| {
            r.axes.clear();
            r
        })
        .collect();
    let mut caught = 0;
    for out in &lossy {
        if ROWS
            .iter()
            .any(|r| r.pack_id == out.pack.pack_id() && r.claim_id == out.claim_id)
        {
            let d = axis_disagreements(out.pack.pack_id(), &out.claim_id, &out.axes);
            assert!(
                !d.is_empty(),
                "the axis-omitting apply path passed for {}/{}",
                out.pack.pack_id(),
                out.claim_id
            );
            caught += 1;
        }
    }
    assert_eq!(caught, 5, "every row caught");
    lines.push(
        Line::check(BEAD, "g-id-02/planted-apply-omits-axes", started)
            .input("records", records_input(&honest))
            .extra("planted_failed", "true".to_owned())
            .extra("rows_caught", caught.to_string())
            .render(),
    );
    support::emit("bd055_05_axis.jsonl", &lines);
}

#[test]
fn kill_id_01_planted_non_invertible_rekey_fires_and_blocks() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let packs = seed_packs();
    let honest = committed_records(&packs);
    // Rows 3 and 4 with the source label dropped: both legacy, both {dsc,heating_rate}_known [0,0], no label.
    let mut planted = honest.clone();
    for row in [&ROWS[2], &ROWS[3]] {
        let i = planted
            .iter()
            .position(|r| r.claim_id() == row.claim_id)
            .expect("row");
        let mut fields = planted[i].to_fields();
        fields.source_label = None;
        planted[i] = Rekey::new(fields).expect("shape");
    }
    // BD-055.04's injectivity check reruns on the planted set and fails.
    assert_eq!(injectivity_collisions(&planted).len(), 1);
    assert!(injectivity_collisions(&honest).is_empty());
    let refusal = Rekeyer::new(planted.clone(), &keys).expect_err("non-injective set accepted");
    assert_eq!(refusal.rule, Rule::Rekey);
    assert!(refusal.reason.contains("not injective"), "{refusal}");
    let kill = evaluate_kill_id_01(&planted, &keys, &packs);
    assert!(!kill.non_invertible.is_empty(), "first arm did not fire");
    assert!(kill.unstated_anchors.is_empty());
    assert_fired(&kill.status);
    let legacy = assert_blocked(rekey_gated(planted.clone(), &keys, &packs));
    let line = status_extra(
        Line::check(BEAD, "kill-id-01/planted-non-invertible", started)
            .input("records", records_input(&planted))
            .refused(&refusal),
        &kill.status,
    )
    .extra("planted_failed", "true".to_owned())
    .extra("legacy_rows_served", legacy.to_string())
    .render();
    support::emit("bd055_05_non_invertible.jsonl", &[line]);
}

#[test]
fn kill_id_01_planted_anchor_from_method_unstated_row_fires_and_creates_no_anchor() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let packs = seed_packs();
    let honest = committed_records(&packs);
    let mut planted = honest.clone();
    let i = planted
        .iter()
        .position(|r| r.pack().pack_id() == ROWS[0].pack_id)
        .expect("row 1");
    let mut fields = planted[i].to_fields();
    fields.anchor_eligible = true;
    planted[i] = Rekey::new(fields).expect("shape");
    let refusal =
        Rekeyer::new(planted.clone(), &keys).expect_err("an anchor on row 1 was admitted");
    assert_eq!(refusal.rule, Rule::Rekey);
    assert!(
        refusal.reason.contains("anchor_eligible on the legacy key"),
        "refused for another reason than the anchor: {refusal}"
    );
    let kill = evaluate_kill_id_01(&planted, &keys, &packs);
    assert!(kill.non_invertible.is_empty());
    assert_eq!(kill.unstated_anchors.len(), 1, "second arm did not fire");
    assert_fired(&kill.status);
    let legacy = assert_blocked(rekey_gated(planted.clone(), &keys, &packs));
    let line = status_extra(
        Line::check(BEAD, "kill-id-01/planted-unstated-anchor", started)
            .input("records", records_input(&planted))
            .refused(&refusal),
        &kill.status,
    )
    .extra("planted_failed", "true".to_owned())
    .extra("anchors_created", "0".to_owned())
    .extra("legacy_rows_served", legacy.to_string())
    .render();
    support::emit("bd055_05_anchor.jsonl", &[line]);
}

fn assert_fired(status: &KillStatus) {
    assert_eq!(status.disposition, TestDisposition::CriterionNotMet);
    assert_eq!(status.conclusion, ScientificConclusion::Inconclusive);
    assert_eq!(status.action, PortfolioAction::Stop);
    assert_eq!(status.fallback.as_deref(), Some(KILL_ID_01_FALLBACK));
    assert_eq!(
        KILL_ID_01_FALLBACK,
        "Block the re-key; legacy rows only through `glass_transition_temperature`; push UA-03"
    );
}

/// The fallback ships: no re-keyed view, and only rows the source keys `glass_transition_temperature` (rows 1–2).
fn assert_blocked(outcome: fchem_packs::Result<RekeyOutcome>) -> usize {
    match outcome.expect("gated") {
        RekeyOutcome::Applied { .. } => panic!("KILL-ID-01 fired but the re-key applied"),
        RekeyOutcome::Blocked { kill, legacy_rows } => {
            assert!(kill.status.fired());
            let served: Vec<(&str, &str)> = legacy_rows
                .iter()
                .map(|(p, r)| (p.pack_id(), r.claim_id()))
                .collect();
            assert_eq!(
                served,
                [
                    (ROWS[0].pack_id, ROWS[0].claim_id),
                    (ROWS[1].pack_id, ROWS[1].claim_id)
                ],
                "legacy rows only"
            );
            assert!(
                legacy_rows
                    .iter()
                    .all(|(_, r)| r.key() == LEGACY_TG || r.key() == LEGACY_TG_COMPILED)
            );
            legacy_rows.len()
        }
    }
}

#[test]
fn kill_id_01_status_record_keeps_three_separate_fields() {
    let started = Instant::now();
    let fired = KillStatus::measured(true);
    let unfired = KillStatus::measured(false);
    for status in [&fired, &unfired] {
        assert_eq!(
            &KillStatus::parse(&status.encode()).expect("round trip"),
            status
        );
    }
    assert!(fired.encode().contains("push UA-03"));
    let text = fired.encode();
    let merged = "fchem.kill-status.v1\nkill\tKILL-ID-01\nstatus\tCriterionNotMet/Inconclusive/Stop\nfallback\t\
                  Block the re-key; legacy rows only through `glass_transition_temperature`; push UA-03\n";
    let plants: Vec<(&str, String)> = vec![
        ("merged-status", merged.to_owned()),
        (
            "merged-alongside",
            text.replace("kill\tKILL-ID-01\n", "kill\tKILL-ID-01\nstatus\tStop\n"),
        ),
        (
            "missing-conclusion",
            text.replace("scientific_conclusion\tInconclusive\n", ""),
        ),
        (
            "repeated-field",
            text.replace(
                "portfolio_action\tStop\n",
                "portfolio_action\tStop\nportfolio_action\tStop\n",
            ),
        ),
        (
            "action-in-disposition",
            text.replace(
                "test_disposition\tCriterionNotMet",
                "test_disposition\tStop",
            ),
        ),
        (
            "fired-but-continue",
            text.replace("portfolio_action\tStop", "portfolio_action\tContinue"),
        ),
        (
            "fired-without-fallback",
            text.replace(KILL_ID_01_FALLBACK, "-"),
        ),
        ("fallback-reworded", text.replace("push UA-03", "push UA-3")),
        (
            "unfired-with-stop",
            unfired.encode().replace("Continue", "Stop"),
        ),
        ("other-kill", text.replace("KILL-ID-01", "KILL-ID-02")),
        ("unknown-field", format!("{text}note\tx\n")),
        ("no-schema", text.replacen("fchem.kill-status.v1\n", "", 1)),
        ("crlf", text.replace('\n', "\r\n")),
    ];
    let mut lines = Vec::new();
    for (case, bad) in &plants {
        let Err(refusal) = KillStatus::parse(bad) else {
            panic!("status record {case} accepted:\n{bad}");
        };
        assert_eq!(refusal.rule, Rule::Rekey, "{case}");
        lines.push(
            Line::check(BEAD, format!("kill-id-01/status/{case}"), started)
                .input("record", b3(bad.as_bytes()))
                .refused(&refusal)
                .extra("planted_failed", "true".to_owned())
                .render(),
        );
    }
    lines.push(
        status_extra(
            Line::check(BEAD, "kill-id-01/status/fired", started)
                .input("record", b3(fired.encode().as_bytes())),
            &fired,
        )
        .render(),
    );
    support::emit("bd055_05_status.jsonl", &lines);
}
