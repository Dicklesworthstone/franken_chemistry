//! BD-062.01: CG5-01 over the per-operation rows every crate declares today (plan §45.5, §48.8 CG5-01, INV-SUB-12;
//! PD-39). BD-604's per-operation property product is not built, so the rows are read from each `CONTRACT.md` table as
//! written (`gauntlet::det::rows`) and owners are the FrankenSim crates a row names; ceilings come from
//! `registries/determinism_ceilings.toml`.
//!
//! Unit: a row above its weakest owner's ceiling fails; a `cross-isa` row over fs-thermochem fails (PD-39); a
//! `one-host` fs-thermochem row passes; an unrecorded owner has ceiling `none`; the registry reader refuses
//! fs-thermochem above `one-host`. Property: 200 seeded rows; lowering a row's scope never makes CG5-01 fail.
//! Real tree: every crate's rows pass, one §56.0 line per crate and row.
//!
//! What green does NOT prove: that a row names every owner it depends on, or that a declared scope is achieved
//! (CG5-02 and CG5-03 check that).

mod support;

use std::path::{Path, PathBuf};
use std::time::Instant;

use fchem_vv::gauntlet::det::cg5_01::{Ceilings, THERMOCHEM, check_crate};
use fchem_vv::gauntlet::det::rows::{self, Scope};
use fchem_vv::harness::log::{LogLine, b3, json_str};
use support::{Log, Rng, base_seed, case_seed, seed_input};

const CEILINGS: &str = "registries/determinism_ceilings.toml";

fn ws() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn ws_text(rel: &str) -> String {
    std::fs::read_to_string(ws().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn ceilings() -> Ceilings {
    Ceilings::parse(&ws_text(CEILINGS)).unwrap_or_else(|e| panic!("{CEILINGS}: {e}"))
}

fn contract(rows: &[(&str, &str, &str)]) -> String {
    let mut s = String::from(
        "# c\n\n## Determinism class\n\n| Operation | Numerical semantics | Bound provenance | Replay scope | \
         Stochastic estimand | Portability |\n|---|---|---|---|---|---|\n",
    );
    for (op, prov, r) in rows {
        s.push_str(&format!(
            "| {op} | ExactValue | {prov} | {r} | none | shown: rch x86_64 |\n"
        ));
    }
    s
}

fn verdicts(rows: &[(&str, &str, &str)]) -> Vec<bool> {
    check_crate("fchem-demo", &rows::parse(&contract(rows)), &ceilings())
        .rows
        .iter()
        .map(fchem_vv::gauntlet::det::cg5_01::RowVerdict::ok)
        .collect()
}

#[test]
fn rows_above_their_weakest_owner_fail_and_thermochem_is_one_host() {
    let c = ceilings();
    assert_eq!(c.ceiling(THERMOCHEM), Scope::OneHost);
    assert_eq!(c.ceiling("fs-math"), Scope::CrossIsa);
    assert_eq!(
        c.ceiling("fs-unrecorded"),
        Scope::None,
        "an unrecorded owner is fail-closed"
    );
    assert_eq!(c.pin.len(), 40);
    let got = verdicts(&[
        // PD-39: a cross-isa row over fs-thermochem.
        (
            "`gibbs::g_of_t`",
            "Proof over fs-thermochem NASA-9",
            "cross-isa",
        ),
        // Honest: the same row at one-host.
        (
            "`gibbs::g_of_t`",
            "Proof over fs-thermochem NASA-9",
            "one-host (FrankenSim ceiling)",
        ),
        // The weakest owner rules: fs-ivl is cross-isa, fs-thermochem one-host.
        (
            "`mix`",
            "fs-ivl enclosure of fs-thermochem values",
            "same-isa",
        ),
        // An unrecorded owner caps at none.
        ("`odd`", "fs-unrecorded", "one-host"),
        ("`odd`", "fs-unrecorded", "none"),
        // No owner named: nothing caps the row.
        ("`exact::sum`", "Proof", "cross-isa"),
        // A would-be cross-isa row is judged as cross-isa (the stricter reading).
        (
            "`w`",
            "fs-thermochem",
            "cross-isa (fails closed to same-isa until OPEN-SUB-102)",
        ),
        // An unreadable cell reads as none and never exceeds a ceiling.
        ("`e`", "fs-thermochem", "as fs-evidence declares"),
    ]);
    assert_eq!(
        got,
        vec![false, true, false, false, true, true, false, true]
    );
}

#[test]
fn the_ceiling_registry_refuses_thermochem_above_one_host_and_malformed_entries() {
    let text = ws_text(CEILINGS);
    let raised = text.replacen(
        "name = \"fs-thermochem\"\nceiling = \"one-host\"",
        "name = \"fs-thermochem\"\nceiling = \"same-isa\"",
        1,
    );
    assert_ne!(raised, text);
    let e = Ceilings::parse(&raised).expect_err("fs-thermochem above one-host");
    assert!(e.contains("capped at one-host"), "{e}");
    for (from, to) in [
        ("ceiling = \"cross-isa\"", "ceiling = \"cross_isa\""),
        (
            "schema = \"fchem-determinism-ceilings-v1\"",
            "schema = \"v0\"",
        ),
        ("name = \"fs-math\"", "name = \"math\""),
        ("[[owner]]\nname = \"fs-ivl\"", "[owner]\nname = \"fs-ivl\""),
        (
            "[[owner]]\nname = \"fs-qty\"",
            "[[owner]]\nkey = \"fs-qty\"",
        ),
    ] {
        let bad = text.replacen(from, to, 1);
        assert_ne!(bad, text, "{from}");
        assert!(Ceilings::parse(&bad).is_err(), "{from} -> {to} parsed");
    }
}

/// Property (200 seeded rows, §56.0 rule 3): lowering any row's replay scope never makes CG5-01 fail, over random
/// owner sets (fs-thermochem among them) and random recorded ceilings.
#[test]
fn lowering_a_rows_scope_never_makes_cg5_01_fail() {
    const POOL: [&str; 6] = [
        "fs-thermochem",
        "fs-ivl",
        "fs-math",
        "fs-x1",
        "fs-x2",
        "fs-x3",
    ];
    let base = base_seed();
    let mut log = Log::new("bd062_01_property.jsonl");
    for i in 0..200 {
        let seed = case_seed(base, i);
        let mut rng = Rng::new(seed);
        let t = Instant::now();
        // Random recorded ceilings for the synthetic owners; the real file's values for the real ones.
        let mut text = ws_text(CEILINGS);
        for o in ["fs-x1", "fs-x2", "fs-x3"] {
            if rng.below(4) > 0 {
                let s = Scope::ALL[usize::try_from(rng.below(4)).expect("small")];
                text.push_str(&format!(
                    "\n[[owner]]\nname = \"{o}\"\nceiling = \"{}\"\nsource = \"seeded\"\n",
                    s.token()
                ));
            }
        }
        let c = Ceilings::parse(&text).expect("seeded ceilings");
        let mut owners: Vec<&str> = POOL.iter().copied().filter(|_| rng.below(2) == 0).collect();
        if owners.is_empty() {
            owners.push(POOL[usize::try_from(rng.below(6)).expect("small")]);
        }
        let start = usize::try_from(rng.below(4)).expect("small");
        let prov = owners.join(" and ");
        let mut prev_ok = None;
        let mut ok = true;
        // From the drawn scope down to none: once a row passes, every lower scope passes.
        for s in Scope::ALL[..=start].iter().rev() {
            let v = check_crate(
                "fchem-prop",
                &rows::parse(&contract(&[("`op`", &prov, s.token())])),
                &c,
            );
            let pass = v.rows[0].ok();
            if prev_ok == Some(true) && !pass {
                ok = false;
            }
            prev_ok = Some(pass);
        }
        log.push(
            LogLine::check("BD-062.01", format!("cg5-01/property/{i}"), t)
                .input("seed", seed_input(seed))
                .input("ceilings", b3(text.as_bytes()))
                .outcome(if ok { "PASS" } else { "FAIL" }),
        );
        assert!(
            ok,
            "seed {seed} (case {i}): owners {owners:?}, start {}",
            Scope::ALL[start].token()
        );
    }
    log.finish();
}

#[test]
fn every_crates_rows_pass_cg5_01_on_the_real_tree() {
    let c = ceilings();
    let ceil_text = ws_text(CEILINGS);
    let mut log = Log::new("bd062_01_real_tree.jsonl");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(ws().join("crates"))
        .expect("crates")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("Cargo.toml").is_file())
        .collect();
    dirs.sort();
    let mut subjects: Vec<(String, String)> = dirs
        .iter()
        .map(|d| {
            let n = d
                .file_name()
                .and_then(|n| n.to_str())
                .expect("utf-8")
                .to_owned();
            (n.clone(), format!("crates/{n}/CONTRACT.md"))
        })
        .collect();
    subjects.push(("xtask".to_owned(), "xtask/CONTRACT.md".to_owned()));
    let mut failures = Vec::new();
    let mut unreadable = Vec::new();
    for (krate, rel) in &subjects {
        let text = ws_text(rel);
        let v = check_crate(krate, &rows::parse(&text), &c);
        if !v.has_table {
            failures.push(format!(
                "{krate}: no per-operation `## Determinism class` table (§45.5)"
            ));
        }
        for r in &v.rows {
            let t = Instant::now();
            if !r.ok() {
                failures.push(r.to_string());
            }
            if r.unreadable {
                unreadable.push(r.to_string());
            }
            log.push(
                LogLine::check("BD-062.01", format!("cg5-01/{krate}/{}", r.operation), t)
                    .input(rel, b3(text.as_bytes()))
                    .input(CEILINGS, b3(ceil_text.as_bytes()))
                    .outcome(if r.ok() { "PASS" } else { "FAIL" })
                    .extra("scope", json_str(r.scope.token()))
                    .extra("unreadable", r.unreadable.to_string())
                    .extra(
                        "weakest_owner_ceiling",
                        r.weakest
                            .map_or_else(|| "null".to_owned(), |w| json_str(w.token())),
                    ),
            );
        }
    }
    log.finish();
    for u in &unreadable {
        println!("unreadable replay cell (read as none; BD-604.03): {u}");
    }
    assert!(
        failures.is_empty(),
        "CG5-01 fails on the real tree:\n{}",
        failures.join("\n")
    );
}
