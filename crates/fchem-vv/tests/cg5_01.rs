//! G-VV-CG5-01 both ways (BD-062.05; plan §48.8 CG5-01, §45.5, INV-SUB-12; PD-39). The subject is a real contract,
//! fchem-packs' `CONTRACT.md` (its NASA-9 species card rows are the workspace's closest neighbour to a thermochemistry
//! owner): planted, one row is appended claiming `cross-isa` over fs-thermochem and CG5-01 fails it; honest, the same
//! row at `one-host` (FrankenSim's ceiling) passes, as do all the contract's own rows.
//!
//! What green does NOT prove: that any real row names every owner it depends on, or that the declared scopes are
//! achieved (CG5-02, CG5-03).

mod support;

use std::path::Path;
use std::time::Instant;

use fchem_vv::gauntlet::det::cg5_01::{Ceilings, CrateVerdict, check_crate};
use fchem_vv::gauntlet::det::rows;
use fchem_vv::harness::log::{LogLine, b3, json_str};
use support::Log;

const SUBJECT: &str = "crates/fchem-packs/CONTRACT.md";
const CEILINGS: &str = "registries/determinism_ceilings.toml";
/// The appended row; `{scope}` is the replay scope under test.
const ROW: &str = "| `card::thermo_from_fs_thermochem` (illustrative: NASA-9 G(T) evaluated by fs-thermochem) | \
                   BoundedApproximation | EmpiricalBenchmark (fs-thermochem tables) | {scope} | none | shown: rch \
                   worker ISA |";

fn ws_text(rel: &str) -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(rel),
    )
    .unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// The subject with `row` appended as the last line of its `## Determinism class` table.
fn with_row(contract: &str, row: &str) -> String {
    let lines: Vec<&str> = contract.lines().collect();
    let head = lines
        .iter()
        .position(|l| l.trim_end() == "## Determinism class")
        .expect("determinism section");
    let last = (head..lines.len())
        .take_while(|i| *i == head || !lines[*i].starts_with("## "))
        .filter(|i| lines[*i].starts_with('|'))
        .last()
        .expect("a table row");
    let mut out: Vec<String> = lines.iter().map(|l| (*l).to_owned()).collect();
    out.insert(last + 1, row.to_owned());
    out.join("\n") + "\n"
}

fn run_arm(arm: &str, scope: &str) -> CrateVerdict {
    let t = Instant::now();
    let base = ws_text(SUBJECT);
    let ceilings_text = ws_text(CEILINGS);
    let c = Ceilings::parse(&ceilings_text).expect("ceilings");
    let text = with_row(&base, &ROW.replace("{scope}", scope));
    let section = rows::parse(&text);
    assert_eq!(
        section.rows.len(),
        rows::parse(&base).rows.len() + 1,
        "{arm}: the row is in the table"
    );
    let v = check_crate("fchem-packs", &section, &c);
    let failing: Vec<String> = v
        .rows
        .iter()
        .filter(|r| !r.ok())
        .map(ToString::to_string)
        .collect();
    for f in &failing {
        println!("{arm}: {f}");
    }
    let mut log = Log::new(if arm == "pd39-planted" {
        "bd062_05_planted.jsonl"
    } else {
        "bd062_05_honest.jsonl"
    });
    log.push(
        LogLine::check("BD-062.05", format!("cg5-01/{arm}"), t)
            .input(SUBJECT, b3(text.as_bytes()))
            .input(CEILINGS, b3(ceilings_text.as_bytes()))
            .outcome(if v.ok() { "PASS" } else { "FAIL" })
            .extra(
                "failing_rows",
                format!(
                    "[{}]",
                    failing
                        .iter()
                        .map(|f| json_str(f))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
            ),
    );
    log.finish();
    v
}

#[test]
fn cg5_01_planted_pd39_cross_isa_row_over_fs_thermochem_fails() {
    let v = run_arm("pd39-planted", "cross-isa");
    assert!(!v.ok(), "PD-39 accepted: CG5-01 is red");
    let bad: Vec<_> = v.rows.iter().filter(|r| !r.ok()).collect();
    assert_eq!(bad.len(), 1, "only the planted row fails: {bad:?}");
    assert_eq!(bad[0].operation, "card::thermo_from_fs_thermochem");
    assert!(
        bad[0]
            .to_string()
            .contains("exceeds the weakest owner's ceiling one-host"),
        "{}",
        bad[0]
    );
}

#[test]
fn cg5_01_honest_one_host_thermochem_row_and_real_rows_pass() {
    let v = run_arm("honest", "one-host (FrankenSim ceiling)");
    assert!(
        v.ok(),
        "{:?}",
        v.rows.iter().filter(|r| !r.ok()).collect::<Vec<_>>()
    );
    let row = v.rows.last().expect("the appended row");
    assert_eq!(row.owners.len(), 1);
    assert_eq!(row.owners[0].0, "fs-thermochem");
}
