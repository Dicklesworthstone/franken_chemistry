//! Read-back of `CONTRACT.md` (BD-049.02; BD-050.05, .06, .07 conformance entries).
//!
//! Green proves: the ten FrankenSim headings appear verbatim and in order; the journey and module-family lines are
//! present and the families equal `registries/loc_budget.toml`'s row; every test the contract names exists, is a
//! `#[test]` and is not `#[ignore]`d; every refusal code it names is one this crate (or the recomputing crates) spells;
//! the owned-gate rows equal BD-049.02's table row by row. Green does NOT replace `cargo xtask check-contracts` (run
//! separately) or prove the tests pass (they run in their own files).

mod support;

use fchem_admit::{NoAdmissionCause, RefusalCode};
use std::time::Instant;
use support::*;

const HEADINGS: [&str; 10] = [
    "## Purpose and layer",
    "## Public types and semantics",
    "## Invariants",
    "## Error model",
    "## Determinism class",
    "## Cancellation behavior",
    "## Unsafe boundary",
    "## Feature flags",
    "## Conformance tests",
    "## No-claim boundaries",
];

/// BD-049.02's owned-gate table (the corrected form), row by row.
const OWNED_GATES: [&str; 7] = [
    "| G-CLM-04 admission liveness | `fchem-admit` | Forgeries L2–L7; L12 handle reuse; a source-reported ν_e as an anchor (`FCHEM-CLM-MISSING-ANCHOR`) | M0 K-VER and refusals (BD-050); M2 K-OBS (BD-151); M4 K-PROMO |",
    "| G-ID-92 isotope-conditional mass | `fchem-elements`, `fchem-admit` | A K-VER index printed as a verified batch value | M0 (BD-551) |",
    "| G-GYM-09 late-ingest attack, acquisition witness (A-1) | `fchem-gym`, `fchem-ledger`, `fchem-admit` | A measurement acquired before the seal but ingested after | M0 `fchem-admit` refusal fixture (BD-050, A-1); M1 ledger-order refusal fixture (BD-104); M2 both arms (BD-157) |",
    "| G-CLM-05 ER-V promotion per regime | `fchem-admit` | — | M4 |",
    "| G-CLM-72 endpoint scope | `fchem-claim`, `fchem-admit` | PD-172 | M2 fixture (BD-459); M4 |",
    "| G-CLM-100 authority boundary | `fchem-cli` (`fchemd`), `fchem-admit` | Unauthorised ingest (`FCHEM-SUB-PRINCIPAL-DENIED`); stale capability (`FCHEM-SUB-CAPABILITY-STALE`) | M1 (BD-608); the OS arm only after OPEN-OWN-100 chooses strong separation |",
    "| G-VV-CG5-01; G-VV-CGO-01 | every crate | PD-39; PD-60 | M0 |",
];

fn read(rel: &str) -> String {
    std::fs::read_to_string(format!("{}/{rel}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// Whether `file` defines `fn name` directly under `#[test]` (attributes between allowed) and not `#[ignore]`d.
fn is_live_test(file: &str, name: &str) -> Result<(), String> {
    let text = read(file);
    let at = text
        .find(&format!("fn {name}("))
        .ok_or_else(|| format!("{file} has no fn {name}"))?;
    // The lines above the one holding `fn name(`, nearest first.
    let line_start = text[..at].rfind('\n').map_or(0, |n| n + 1);
    let head: Vec<&str> = text[..line_start]
        .lines()
        .rev()
        .take_while(|l| {
            let l = l.trim();
            l.starts_with("#[") || l.starts_with("///")
        })
        .collect();
    if !head.iter().any(|l| l.trim() == "#[test]") {
        return Err(format!("{file}::{name} is not a #[test]"));
    }
    if head.iter().any(|l| l.trim().starts_with("#[ignore")) {
        return Err(format!("{file}::{name} is ignored"));
    }
    Ok(())
}

#[test]
fn contract_names_existing_tests_codes_and_gates() {
    let started = Instant::now();
    let contract = read("CONTRACT.md");
    let mut failures = Vec::new();

    let positions: Vec<Option<usize>> = HEADINGS
        .iter()
        .map(|h| contract.lines().position(|l| l == *h))
        .collect();
    if positions.iter().any(Option::is_none) || !positions.windows(2).all(|w| w[0] < w[1]) {
        failures.push(format!("headings missing or out of order: {positions:?}"));
    }
    if !contract.contains("\nJourney step served: all journeys") {
        failures.push("no `Journey step served:` line naming all journeys".into());
    }
    let budget = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../registries/loc_budget.toml"
    ))
    .expect("loc budget");
    let row = budget
        .split("name = \"fchem-admit\"")
        .nth(1)
        .expect("fchem-admit loc row");
    let families = row
        .split("families = [")
        .nth(1)
        .and_then(|r| r.split(']').next())
        .expect("families");
    let families: Vec<&str> = families
        .split(',')
        .map(|f| f.trim().trim_matches('"'))
        .filter(|f| !f.is_empty())
        .collect();
    let line = format!("Module families: [{}].", families.join(", "));
    if !contract.lines().any(|l| l == line) {
        failures.push(format!(
            "module families line differs from loc_budget: expected {line:?}"
        ));
    }

    // Every `tests/x.rs::f` or `src/…::f` the contract names.
    let mut named = Vec::new();
    for (i, _) in contract.match_indices(".rs::") {
        let start = contract[..i].rfind('`').map_or(0, |s| s + 1);
        let end = i
            + 5
            + contract[i + 5..]
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(0);
        let (file, name) = contract[start..end].split_once("::").expect("path::name");
        named.push((file.to_owned(), name.to_owned()));
    }
    named.sort();
    named.dedup();
    assert!(named.len() >= 18, "the contract names its tests: {named:?}");
    for (file, name) in &named {
        if let Err(e) = is_live_test(file, name) {
            failures.push(e);
        }
    }

    // Every FCHEM code in the contract is spelled by this crate or the recomputing crates, or is listed as not raised.
    let spelled: Vec<&str> = [
        RefusalCode::NoAdmission(NoAdmissionCause::Revoked),
        RefusalCode::VerifierDeny,
        RefusalCode::PolicyMismatch,
        RefusalCode::SealAfterAcquisition,
        RefusalCode::NoncePreseal,
        RefusalCode::NoAcquisitionCommitment,
        RefusalCode::VvregCap,
        RefusalCode::SyntheticProvenance,
        RefusalCode::RunDerivedAnchor,
        RefusalCode::MissingAnchor,
        RefusalCode::PooledMethod,
        RefusalCode::BoundUnproven,
        RefusalCode::WitnessScope,
        RefusalCode::Claim(fchem_claim::RefusalCode::RawColor),
        RefusalCode::Claim(fchem_claim::RefusalCode::UnstatedUncertainty),
        // BD-551.04: raised through the recomputing crate's predicate check and nuclide table.
        RefusalCode::Input(fchem_elements::RefusalCode::IsotopeConvention),
        RefusalCode::Input(fchem_elements::RefusalCode::UnknownElement),
    ]
    .map(RefusalCode::as_str)
    .into();
    let error_model = contract
        .split("## Error model")
        .nth(1)
        .and_then(|s| s.split("## Determinism class").next())
        .expect("error model");
    let not_raised = error_model.split("Not raised at M0").nth(1).unwrap_or("");
    for (i, _) in contract.match_indices("FCHEM-") {
        if contract[..i].ends_with("P-") {
            continue; // the policy id P-FCHEM-ADMIT-1, not a refusal code
        }
        let code: String = contract[i..]
            .chars()
            .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '-')
            .collect();
        let code = code.trim_end_matches('-');
        let other_owner =
            code.starts_with("FCHEM-SUB-") || code == "FCHEM-ID-" || code.ends_with("-*");
        if !spelled.contains(&code)
            && !not_raised.contains(code)
            && !other_owner
            && code != "FCHEM-ID"
            && code != "FCHEM-NUM"
        {
            failures.push(format!(
                "code {code} is neither raised by fchem-admit nor listed as not raised"
            ));
        }
    }

    // Owned gates, row by row against BD-049.02.
    let owned = contract
        .split("| Owned gate | Owner(s) | Planted defect | Live (bead) |")
        .nth(1)
        .expect("owned-gate table");
    let rows: Vec<&str> = owned
        .lines()
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .collect();
    if rows != OWNED_GATES {
        for (i, (got, want)) in rows.iter().zip(OWNED_GATES.iter()).enumerate() {
            if got != want {
                failures.push(format!(
                    "owned-gate row {i}: contract {got:?} != BD-049.02 {want:?}"
                ));
            }
        }
        if rows.len() != OWNED_GATES.len() {
            failures.push(format!(
                "owned-gate rows: {} in contract, {} in BD-049.02",
                rows.len(),
                OWNED_GATES.len()
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "CONTRACT.md read-back:\n{}",
        failures.join("\n")
    );

    let digest = b3(contract.as_bytes());
    let mut lines = Vec::new();
    for (bead, stage) in [
        ("BD-049.02", "contract-readback"),
        ("BD-049.02", "contract-readback/owned-gates"),
        ("BD-050.05", "contract-readback/g-clm-04"),
        ("BD-050.06", "contract-readback/g-clm-04-l12"),
        ("BD-050.07", "contract-readback/g-gym-09-g-clm-02"),
    ] {
        lines.push(
            Line::check(bead, stage, started)
                .input("contract", digest.clone())
                .extra("tests_named", named.len().to_string())
                .render(),
        );
    }
    emit("contract_readback.jsonl", &lines);
}
