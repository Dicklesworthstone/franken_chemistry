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

#[path = "support/nulls.rs"]
mod nulls;

/// FW-60.02b: G-VV-CG5-01's null run over 1,024 seeded respellings of the honest arm's two inputs: fchem-packs'
/// `CONTRACT.md` with the one-host fs-thermochem row appended, and `registries/determinism_ceilings.toml`.
/// - Contract: the `## Determinism class` table's data rows move (each row is judged alone, its owners read from its
///   own line), every cell gets 0 to 3 spaces of padding and the separator 3 to 6 dashes per cell (`split_cells` trims
///   cells and the reader skips dash rows).
/// - Registry: the `[[owner]]` rows move (the reader keys them by name and refuses a repeat), keys move and are quoted,
///   and padding, indentation, blank and comment lines, trailing comments, `\uXXXX` escapes and CRLF line ends change.
///   The registry holds no number to respell.
///
/// A false alarm is a registry that reads back unequal, or a crate verdict, or a multiset of row verdicts (line
/// numbers aside), that differs from the committed inputs'. The planted checks depend on format: one pinned to the two
/// texts' bytes (the arm's §56.0 inputs), and a positional one that pairs each row verdict with the committed one at
/// its index. Both must alarm on the same variants.
#[test]
fn fw60_02b_cg5_01_null_variants_over_respelled_contract_and_ceilings() {
    use fchem_vv::gauntlet::det::cg5_01::RowVerdict;
    use fchem_vv::gauntlet::toml;
    const VARIANTS: u64 = 1_024;
    const HEADING: &str = "## Determinism class";
    let seed = support::master_seed(600_245);
    let contract = with_row(
        &ws_text(SUBJECT),
        &ROW.replace("{scope}", "one-host (FrankenSim ceiling)"),
    );
    let ceilings_text = ws_text(CEILINGS);
    let ceilings = Ceilings::parse(&ceilings_text).expect("ceilings");
    let doc = toml::parse(&ceilings_text).expect("the registry parses");
    let unlined = |v: &CrateVerdict| -> Vec<String> {
        v.rows
            .iter()
            .map(|r| {
                format!(
                    "{:?}",
                    RowVerdict {
                        line: 0,
                        ..r.clone()
                    }
                )
            })
            .collect()
    };
    let view = |v: &CrateVerdict| {
        let mut rows = unlined(v);
        rows.sort();
        (v.ok(), v.has_table, rows)
    };
    let want = check_crate("fchem-packs", &rows::parse(&contract), &ceilings);
    assert!(want.ok(), "{:?}", want.rows);
    let operation = |c: &[String]| c.first().is_some_and(|c| c == "Operation");
    let same = |_: usize, c: &str, _: &mut support::Rng| c.to_owned();
    let opts = nulls::TomlOpts {
        tables: nulls::Tables::Free,
        int_as_float: &[],
    };
    let (mut variants, mut false_alarms, mut first) = (0usize, 0usize, Vec::new());
    let (mut planted_text, mut planted_order) = (0usize, 0usize);
    for i in 0..VARIANTS {
        let mut rng = support::Rng::new(support::case_seed(seed, i));
        let text =
            nulls::table_variant(&contract, &mut rng, Some(HEADING), &operation, true, &same);
        let ceil = nulls::toml_variant(&doc, &mut rng, &opts);
        variants += 1;
        let got = Ceilings::parse(&ceil).map(|c| {
            (
                c == ceilings,
                check_crate("fchem-packs", &rows::parse(&text), &c),
            )
        });
        let ok = matches!(&got, Ok((true, v)) if view(v) == view(&want));
        if !ok {
            false_alarms += 1;
            if first.len() < 3 {
                first.push(format!(
                    "case {i}: {got:?}\n--- ceilings\n{ceil}\n--- contract\n{text}"
                ));
            }
        }
        planted_text += usize::from(text != contract || ceil != ceilings_text);
        planted_order += usize::from(
            got.as_ref()
                .is_ok_and(|(_, v)| unlined(v) != unlined(&want)),
        );
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CG5-01\"],\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_text_alarms\":{planted_text},\
         \"planted_order_alarms\":{planted_order},\"rows\":{}}}",
        want.rows.len()
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert!(
        planted_text > 0 && planted_order > 0,
        "a planted check raised no alarm"
    );
}
