//! CGR-07 rule tests (BD-060.03; plan §48.10 G-VV-CGR-07, D21): a deleted row, a deleted gate id, a row removed from a
//! later non-seed registry, a whole removed registry and a protected registry without coverage each fail; a contract
//! cut below 80 % without a verbatim move fails; a moved text and a superseded row pass. Property: over at least 256
//! seeded trees, adding rows never fails and removing any one always does. Trees are injected and no case calls git,
//! except the `--base REV` CLI case, which builds its own scratch repository under `CARGO_TARGET_TMPDIR`.

mod ratchet_support;

use std::collections::BTreeSet;
use std::time::Instant;

use ratchet_support::{
    DEMO_CONTRACT, FIXTURE_REGISTRY, Rng, Tree, add_claims_row, case_line, claims_row_spans, cli,
    corpus_tsv, demo_contract, exact_entry, fixture_registry, js, remove_claims_row, scratch,
    seed_tree, swap, tolerance_blocks, write_log, write_tree, ws_text,
};
use xtask::journey::b3::digest;
use xtask::ratchet::cli::{candidate_tree, fill_from_disk};
use xtask::ratchet::non_deletion::{
    Extractor, NdVerdict, check_non_deletion, covers, extract, is_protected, parse_inventory,
};

const CLAIMS: &str = "fchem-claims.json";
const TOL: &str = "crates/fchem-vv/fchem-gate-tolerances.toml";
const GATES: &str = "crates/fchem-vv/registers/gates.txt";
const PDS: &str = "crates/fchem-vv/registers/planted_defects.txt";
const CORPUS: &str = "data/corpus/chem-v1.tsv";
const INV: &str = "registries/non_deletion.toml";

fn check(base: &Tree, now: &Tree) -> NdVerdict {
    check_non_deletion(base, now, "base")
}

fn rules_on(v: &NdVerdict, subject: &str) -> BTreeSet<&'static str> {
    v.findings()
        .filter(|f| f.subject == subject)
        .map(|f| f.rule)
        .collect()
}

fn all(v: &NdVerdict) -> Vec<String> {
    v.findings().map(ToString::to_string).collect()
}

fn edit(t: &Tree, path: &str, f: impl FnOnce(&str) -> String) -> Tree {
    let mut n = t.clone();
    let new = f(&t[path]);
    n.insert(path.to_owned(), new);
    n
}

#[test]
fn the_seed_tree_passes_against_itself() {
    let t = seed_tree();
    let v = check(&t, &t);
    assert!(v.is_ok(), "{:#?}", all(&v));
    for p in [CLAIMS, TOL, GATES, PDS, CORPUS, FIXTURE_REGISTRY, INV] {
        let r = v
            .registries
            .iter()
            .find(|r| r.path == p)
            .unwrap_or_else(|| panic!("{p} reported"));
        assert!(r.base_ids.unwrap_or(0) > 0, "{p} has identities");
    }
    assert_eq!(v.contracts.len(), 1);
}

#[test]
fn budget_debt_survives_repayment_and_cannot_be_hidden_by_an_inventory_edit() {
    let path = "registries/loc_budget.toml";
    let mut base = seed_tree();
    base.insert(path.into(), ws_text(path));
    let inventory = parse_inventory(&base[INV]).unwrap();
    let extracted = extract(&inventory[path].extractor, &base[path]).unwrap();
    assert!(extracted.uncovered_tables.is_empty());
    assert!(extracted.ids.contains("debt:DEBT-001"));

    // Changing a debt's disposition preserves its identity. Substituting a
    // different debt must be caught even if the candidate stops keying debts.
    let open = edit(&base, path, |s| {
        format!("{s}\n[[debt]]\nid = \"DEBT-998\"\nstatus = \"open\"\n")
    });
    let paid = edit(&open, path, |s| {
        s.replace("status = \"open\"", "status = \"repaid\"")
    });
    assert_ne!(open[path], paid[path]);
    assert!(check(&open, &paid).is_ok());
    let changed = edit(&base, path, |s| s.replacen("DEBT-001", "DEBT-999", 1));
    let unkeyed = edit(&changed, INV, |s| swap(s, ", \"debt:id\"", ""));
    for candidate in [&changed, &unkeyed] {
        let result = check(&base, candidate);
        assert!(
            result
                .registries
                .iter()
                .any(|r| r.path == path && r.removed == ["debt:DEBT-001"])
        );
        assert!(rules_on(&result, path).contains("cgr-07/id-deleted"));
    }
    assert!(rules_on(&check(&base, &unkeyed), path).contains("cgr-07/uncovered-table"));
}

/// Exercise the directory transport and the actual check's per-path log, not
/// just its exit code. Each command sees a fresh pair of additive fixtures.
fn oc_command(
    name: &str,
    base: Option<&Tree>,
    candidate: &Tree,
    path: &str,
    rule: &str,
    gate: Option<&str>,
) -> String {
    let started = Instant::now();
    let dir = scratch(&format!("cgr07-oc-{name}"));
    let (bd, nd, log) = (
        dir.join("base"),
        dir.join("candidate"),
        dir.join("oc.jsonl"),
    );
    if let Some(old) = base {
        write_tree(&bd, old);
    }
    write_tree(&nd, candidate);
    let (code, out, err) = cli(&[
        "check-non-deletion",
        "--base-dir",
        bd.to_str().unwrap(),
        "--workspace-root",
        nd.to_str().unwrap(),
        "--log",
        log.to_str().unwrap(),
    ]);
    println!("OC {name} exit={code}\nstdout: {out}\nstderr: {err}");
    let expected = if base.is_none() {
        2
    } else {
        i32::from(!rule.is_empty())
    };
    assert_eq!(code, expected, "{name}: {out}{err}");
    let trace = if base.is_some() {
        ratchet_support::assert_log_valid(&log, name);
        let bytes = std::fs::read_to_string(&log).unwrap();
        let stage = format!("\"stage\":\"cgr-07/{path}\"");
        let line = bytes
            .lines()
            .find(|l| l.contains(&stage))
            .expect("path logged");
        if !rule.is_empty() {
            assert!(err.contains(&format!("[cgr-07/{rule}] {path}:")), "{err}");
            assert!(
                line.contains("\"outcome\":\"FAIL\"") && line.contains(&format!("cgr-07/{rule}")),
                "{line}"
            );
            if let Some(id) = gate {
                assert!(line.contains(&format!("\"removed\":[\"{id}\"]")), "{line}");
                assert!(
                    err.contains(&format!("[cgr-07/id-deleted] {path}: `{id}` was deleted")),
                    "{err}"
                );
            }
        } else {
            assert!(line.contains("\"outcome\":\"PASS\""), "{line}");
        }
        bytes
    } else {
        assert!(err.contains("--base-dir") && err.contains(rule), "{err}");
        assert!(!log.exists());
        String::new()
    };
    case_line(
        "BD-027.17",
        &format!("cgr-07/{name}"),
        started,
        code == 0,
        &[
            ("stdout", out.as_bytes()),
            ("stderr", err.as_bytes()),
            ("cli_log", trace.as_bytes()),
        ],
        &[
            (
                "expected",
                js(if rule.is_empty() { "PASS" } else { "FAIL" }),
            ),
            ("reason", js(rule)),
            ("path", js(path)),
            ("exit", code.to_string()),
        ],
    )
}

#[test]
fn operating_characteristics_are_bound_to_the_registered_gate_and_path() {
    let mut base = seed_tree();
    let records = [
        ("g_clm_07", "G-CLM-07"),
        ("g_clm_71", "G-CLM-71"),
        ("g_dur_02", "G-DUR-02"),
        ("g_gym_43", "G-GYM-43"),
        ("g_gym_62", "G-GYM-62"),
        ("g_gym_80", "G-GYM-80"),
        ("g_vv_cg2_61", "G-VV-CG2-61"),
        ("g_vv_cg3_09", "G-VV-CG3-09"),
        ("g_vv_cg3_60", "G-VV-CG3-60"),
        ("g_vv_cg5_05", "G-VV-CG5-05"),
        ("g_vv_cgr_80", "G-VV-CGR-80"),
    ];
    let pattern = "registries/oc/*.toml";
    let inventory = parse_inventory(&base[INV]).unwrap();
    let extractor = &inventory[pattern].extractor;
    assert_eq!(*extractor, Extractor::OcRecord);
    assert!(!covers(pattern, INV));
    let mut lines = Vec::new();
    for (stem, gate) in records {
        let path = format!("registries/oc/{stem}.toml");
        let text = ws_text(&path);
        assert!(covers(pattern, &path));
        let ids = extract(extractor, &text).unwrap().ids;
        assert_eq!(ids, BTreeSet::from([gate.to_owned()]), "{path}");
        base.insert(path, text);
    }
    let honest = check(&base, &base);
    assert!(honest.is_ok(), "{:?}", all(&honest));
    assert_eq!(
        honest
            .registries
            .iter()
            .filter(|r| covers(pattern, &r.path) && r.base_ids == Some(1) && r.now_ids == Some(1))
            .count(),
        records.len()
    );

    // A new file can be legitimate. Swapping its gate with a shipped one keeps
    // both file and identity counts constant, even for a global set comparison.
    let cp = "registries/oc/zz_extra.toml";
    let new_gate = "gate = \"G-CLM-99\"";
    let mut full = base.clone();
    full.insert(
        cp.into(),
        swap(
            &base["registries/oc/g_clm_07.toml"],
            "gate = \"G-CLM-07\"",
            new_gate,
        ),
    );
    assert!(check(&base, &full).is_ok());
    for (stem, gate) in records {
        let path = format!("registries/oc/{stem}.toml");
        let key = format!("gate = \"{gate}\"");
        let clean = edit(&base, &path, |s| {
            format!("{}\n{key} # moved\n", swap(s, &key, "# reordered"))
        });
        let other = edit(&base, &path, |s| swap(s, &key, new_gate));
        let mut omitted = base.clone();
        omitted.remove(&path);
        let mut moved = edit(&full, &path, |s| swap(s, &key, new_gate));
        moved.insert(cp.into(), swap(&full[cp], new_gate, &key));
        for (name, old, candidate, rule) in [
            ("clean", &base, &clean, ""),
            ("omit", &base, &omitted, "registry-removed"),
            ("replace", &base, &other, "id-deleted"),
            ("swap", &full, &moved, "id-deleted"),
        ] {
            let report = check(old, candidate);
            let row = report.registries.iter().find(|r| r.path == path).unwrap();
            assert_eq!(row.base_ids, Some(1));
            assert_eq!(row.now_ids, (name != "omit").then_some(1));
            if !rule.is_empty() {
                assert_eq!(row.removed, [gate]);
            }
            lines.push(oc_command(
                &format!("{name}-{stem}"),
                Some(old),
                candidate,
                &path,
                rule,
                Some(gate),
            ));
        }
    }
    let p = "registries/oc/g_clm_07.toml";
    let gate = "gate = \"G-CLM-07\"";
    let other = "gate = \"G-CLM-99\"";
    lines.push(oc_command("new", Some(&base), &full, cp, "", None));
    for (arm, replacement) in [
        ("malformed", "gate = ["),
        ("repeated", "gate = \"G-CLM-07\"\ngate = \"G-CLM-07\""),
    ] {
        let bad = edit(&base, p, |s| swap(s, gate, replacement));
        lines.push(oc_command(arm, Some(&base), &bad, p, "unresolvable", None));
    }
    let decoy = edit(&base, p, |s| {
        format!(
            "{}\n[decoy]\n{gate}\n",
            swap(s, gate, "# no top-level gate")
        )
    });
    lines.push(oc_command(
        "nested",
        Some(&base),
        &decoy,
        p,
        "unresolvable",
        None,
    ));
    let mut duplicate = full.clone();
    duplicate.insert(cp.into(), base[p].clone());
    lines.push(oc_command(
        "duplicate",
        Some(&base),
        &duplicate,
        cp,
        "duplicate-oc",
        None,
    ));
    let mut miss = base.clone();
    let nested = "registries/oc/deeper/record.toml";
    miss.insert(nested.into(), full[cp].clone());
    lines.push(oc_command(
        "glob",
        Some(&base),
        &miss,
        nested,
        "uncovered-registry",
        None,
    ));
    lines.push(oc_command(
        "missing-base",
        None,
        &base,
        p,
        "no comparison inputs",
        None,
    ));
    write_log("cgr_07_oc.jsonl", &lines);
    let changed = edit(&base, p, |text| swap(text, gate, other));
    let report = check(&base, &changed);
    assert!(
        report
            .registries
            .iter()
            .any(|r| r.path == p && r.removed == ["G-CLM-07"])
    );
    let changed_extractor = edit(&changed, INV, |s| swap(s, "oc-record\"", "id-lines\""));
    assert!(rules_on(&check(&base, &changed_extractor), p).contains("cgr-07/id-deleted"));
    for replacement in [
        "",
        "gate = 1",
        "gate = \"\"",
        "gate = \"G--\"",
        "gate = \"G-CLM-07\"\ngate = \"G-CLM-07\"",
    ] {
        let damaged = edit(&base, p, |s| swap(s, gate, replacement));
        assert!(
            rules_on(&check(&base, &damaged), p).contains("cgr-07/unresolvable"),
            "{replacement}"
        );
    }
    let reordered = edit(&base, p, |text| {
        format!("{}\n{gate} # moved\n", text.replace(gate, "# field moved"))
    });
    assert!(check(&base, &reordered).is_ok());
    let mut extra = base.clone();
    let new_path = "registries/oc/new.toml";
    extra.insert(new_path.to_owned(), changed[p].clone());
    assert!(check(&base, &extra).is_ok());
    extra.insert(new_path.to_owned(), base[p].clone());
    assert!(check(&base, &extra).has_rule("cgr-07/duplicate-oc"));
    extra.remove(p);
    assert!(rules_on(&check(&base, &extra), p).contains("cgr-07/registry-removed"));
    extra.retain(|path, _| !covers(pattern, path));
    let gone = check(&base, &extra);
    assert_eq!(
        gone.findings()
            .filter(|f| f.rule == "cgr-07/registry-removed")
            .count(),
        records.len()
    );
}

#[test]
fn a_deleted_claims_row_fails() {
    let t = seed_tree();
    let v = check(&t, &edit(&t, CLAIMS, |c| remove_claims_row(c, 0)));
    assert_eq!(rules_on(&v, CLAIMS), BTreeSet::from(["cgr-07/id-deleted"]));
    let r = v
        .registries
        .iter()
        .find(|r| r.path == CLAIMS)
        .expect("claims");
    assert!(
        r.removed.iter().any(|id| id.starts_with("row ")),
        "{:?}",
        r.removed
    );
}

#[test]
fn a_superseded_row_with_superseded_by_passes() {
    let t = seed_tree();
    let now = edit(&t, CLAIMS, |c| {
        let added = add_claims_row(c, "sr0-ciaaw-pack-v2");
        let (s, e) = claims_row_spans(&added)[1];
        let row = &added[s..e];
        let replaced = swap(
            row,
            "\"superseded_by\": null",
            "\"superseded_by\": {\"subject_family\": \"elements\", \"numerical_image\": \"sr0-ciaaw-pack-v2\", \"qoi\": \"standard-atomic-weight-interval\"}",
        );
        format!("{}{replaced}{}", &added[..s], &added[e..])
    });
    let v = check(&t, &now);
    assert!(v.is_ok(), "{:#?}", all(&v));
}

#[test]
fn a_deleted_gate_id_fails_and_a_corrected_kind_passes() {
    let t = seed_tree();
    let gates = t[GATES].clone();
    let line = gates
        .lines()
        .find(|l| l.starts_with("G-VV-CGR-07"))
        .expect("CGR-07 line")
        .to_owned();
    let v = check(&t, &edit(&t, GATES, |g| swap(g, &format!("{line}\n"), "")));
    assert_eq!(rules_on(&v, GATES), BTreeSet::from(["cgr-07/id-deleted"]));
    assert!(
        v.registries
            .iter()
            .any(|r| r.removed == vec!["G-VV-CGR-07".to_owned()])
    );
    let corrected = edit(&t, GATES, |g| {
        swap(
            g,
            &format!("{line}\n"),
            "G-VV-CGR-07 DeterministicInvariant\n",
        )
    });
    assert!(check(&t, &corrected).is_ok());
}

#[test]
fn a_row_removed_from_a_later_non_seed_registry_fails() {
    let t = seed_tree();
    let fewer: Vec<String> = ["item-0", "item-2"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let mut now = t.clone();
    now.insert(FIXTURE_REGISTRY.to_owned(), fixture_registry(&fewer));
    let v = check(&t, &now);
    assert_eq!(
        rules_on(&v, FIXTURE_REGISTRY),
        BTreeSet::from(["cgr-07/id-deleted"])
    );
    let r = v
        .registries
        .iter()
        .find(|r| r.path == FIXTURE_REGISTRY)
        .expect("fixture");
    assert_eq!(r.removed, vec!["item:item-1".to_owned()]);
}

#[test]
fn a_whole_removed_registry_fails() {
    let t = seed_tree();
    let mut now = t.clone();
    now.remove(PDS);
    let v = check(&t, &now);
    assert_eq!(
        rules_on(&v, PDS),
        BTreeSet::from(["cgr-07/registry-removed"])
    );
    let mut no_corpus = t.clone();
    no_corpus.remove(CORPUS);
    assert_eq!(
        rules_on(&check(&t, &no_corpus), CORPUS),
        BTreeSet::from(["cgr-07/registry-removed"])
    );
}

#[test]
fn a_protected_registry_without_coverage_fails_closed() {
    let t = seed_tree();
    let mut now = t.clone();
    now.insert(
        "registries/new_rows.toml".to_owned(),
        "schema = \"x\"\n".to_owned(),
    );
    now.insert(
        "crates/fchem-demo/registers/kinds.txt".to_owned(),
        "K-1\n".to_owned(),
    );
    let v = check(&t, &now);
    assert_eq!(
        rules_on(&v, "registries/new_rows.toml"),
        BTreeSet::from(["cgr-07/uncovered-registry"])
    );
    assert_eq!(
        rules_on(&v, "crates/fchem-demo/registers/kinds.txt"),
        BTreeSet::from(["cgr-07/uncovered-registry"])
    );
}

#[test]
fn coverage_removed_while_the_registry_exists_fails_closed() {
    let t = seed_tree();
    let row = format!(
        "\n[[registry]]\npath = \"{FIXTURE_REGISTRY}\"\nextractor = \"toml-rows\"\nrows = [\"item:id\"]\n"
    );
    let v = check(&t, &edit(&t, INV, |i| swap(i, &row, "")));
    assert_eq!(
        rules_on(&v, FIXTURE_REGISTRY),
        BTreeSet::from(["cgr-07/coverage-removed"])
    );
    assert_eq!(rules_on(&v, INV), BTreeSet::from(["cgr-07/id-deleted"]));
}

#[test]
fn producer_extractor_and_inventory_failures_fail_closed() {
    let t = seed_tree();
    let v = check(
        &t,
        &edit(&t, "crates/fchem-vv/build.rs", |b| {
            b.replace("planted_defects.txt", "pds.txt")
        }),
    );
    assert_eq!(
        rules_on(&v, PDS),
        BTreeSet::from(["cgr-07/producer-unresolved"])
    );
    let v = check(
        &t,
        &edit(&t, TOL, |x| {
            x.replacen(
                "schema = \"franken-chemistry-gate-tolerances-v1\"",
                "schema = \"other-v9\"",
                1,
            )
        }),
    );
    assert_eq!(rules_on(&v, TOL), BTreeSet::from(["cgr-07/unresolvable"]));
    let v = check(
        &t,
        &edit(&t, FIXTURE_REGISTRY, |x| {
            format!("{x}\n[[other]]\nid = \"o-1\"\n")
        }),
    );
    assert_eq!(
        rules_on(&v, FIXTURE_REGISTRY),
        BTreeSet::from(["cgr-07/uncovered-table"])
    );
    let v = check(
        &t,
        &edit(&t, INV, |x| {
            x.replacen("extractor = \"id-lines\"", "extractor = \"lines\"", 1)
        }),
    );
    assert!(v.has_rule("cgr-07/inventory-malformed"));
    assert!(
        !rules_on(&v, GATES).is_empty(),
        "a malformed inventory leaves no registry covered"
    );
}

#[test]
fn inventory_parsing_globs_and_discovery() {
    let inv = parse_inventory(&ratchet_support::nd_inventory()).expect("inventory parses");
    assert_eq!(inv[GATES].extractor, Extractor::IdLines);
    assert_eq!(
        inv[GATES].producer.as_deref(),
        Some("crates/fchem-vv/build.rs")
    );
    assert!(parse_inventory("schema = \"franken-chemistry-non-deletion-v1\"\n[[registry]]\npath = \"a\"\nextractor = \"id-lines\"\n\n[[registry]]\npath = \"a\"\nextractor = \"id-lines\"\n").is_err());
    assert!(parse_inventory("schema = \"franken-chemistry-non-deletion-v1\"\n[[registry]]\npath = \"a\"\nextractor = \"id-lines\"\nrows = [\"x:y\"]\n").is_err());
    assert!(covers(
        "data/chemreg/rekey/fchem.rekey.*.tsv",
        "data/chemreg/rekey/fchem.rekey.abc.tsv"
    ));
    assert!(!covers(
        "data/chemreg/rekey/fchem.rekey.*.tsv",
        "data/chemreg/rekey/sub/fchem.rekey.abc.tsv"
    ));
    assert!(!covers(
        "data/chemreg/rekey/fchem.rekey.*.tsv",
        "data/chemreg/rekey/other.tsv"
    ));
    for p in [
        "registries/x.toml",
        "data/chemreg/asks.toml",
        "crates/fchem-vv/registers/gates.txt",
        "crates/fchem-elements/data/ciaaw-2024.tsv",
        CLAIMS,
        TOL,
        CORPUS,
    ] {
        assert!(is_protected(p), "{p}");
    }
    assert!(!is_protected("crates/fchem-vv/src/lib.rs"));
    let keyed = extract(
        &Extractor::TsvKeys(vec!["weight:1".to_owned()]),
        "# c\nweight\t1\tH\nweight\t2\tHe\nmeta\tschema\tx\n",
    )
    .expect("tsv-keys");
    assert_eq!(
        keyed.ids,
        BTreeSet::from(["weight:1".to_owned(), "weight:2".to_owned()])
    );
    assert_eq!(keyed.uncovered_tables, vec!["meta".to_owned()]);
}

#[test]
fn a_contract_cut_below_80_percent_fails_unless_the_text_moved() {
    let t = seed_tree();
    let full = demo_contract();
    let cut: String = full
        .lines()
        .filter(|l| !l.starts_with("- Invariants") && !l.starts_with("- Purpose line 1"))
        .map(|l| format!("{l}\n"))
        .collect();
    let mut now = t.clone();
    now.insert(DEMO_CONTRACT.to_owned(), cut.clone());
    let v = check(&t, &now);
    assert_eq!(
        rules_on(&v, DEMO_CONTRACT),
        BTreeSet::from(["cgr-07/contract-shrink"])
    );
    let moved: String = full
        .lines()
        .filter(|l| l.starts_with("- Invariants") || l.starts_with("- Purpose line 1"))
        .map(|l| format!("{l}\n"))
        .collect();
    let mut to_doc = now.clone();
    to_doc.insert(
        "docs/demo/invariants.md".to_owned(),
        format!("# Moved invariants\n\n{moved}"),
    );
    assert!(
        check(&t, &to_doc).is_ok(),
        "{:#?}",
        all(&check(&t, &to_doc))
    );
    let mut to_contract = now.clone();
    to_contract.insert(
        "crates/fchem-other/CONTRACT.md".to_owned(),
        format!("# other\n\n## Invariants\n\n{moved}"),
    );
    assert!(check(&t, &to_contract).is_ok());
    let mut deleted = t.clone();
    deleted.remove(DEMO_CONTRACT);
    assert_eq!(
        rules_on(&check(&t, &deleted), DEMO_CONTRACT),
        BTreeSet::from(["cgr-07/contract-shrink"])
    );
}

/// One seeded mutation: what was removed, or `None` for additions only.
fn mutate(t: &Tree, r: &mut Rng, remove: bool) -> (Tree, Option<(&'static str, String)>) {
    let mut now = t.clone();
    let adds = 1 + r.below(3);
    for a in 0..adds {
        match r.below(5) {
            0 => {
                let c = add_claims_row(
                    &now[CLAIMS],
                    &format!("gen-image-{a}-{}", r.below(1_000_000)),
                );
                now.insert(CLAIMS.to_owned(), c);
            }
            1 => {
                let x = format!(
                    "{}{}",
                    now[TOL],
                    exact_entry(&format!("G-GEN-{a}-{}", r.below(1_000_000)))
                );
                now.insert(TOL.to_owned(), x);
            }
            2 => {
                let x = format!("{}G-GEN-{a}-{}\n", now[GATES], r.below(1_000_000));
                now.insert(GATES.to_owned(), x);
            }
            3 => {
                let x = format!("{}vvreg:gen-{a}-{}\tgen\n", now[CORPUS], r.below(1_000_000));
                now.insert(CORPUS.to_owned(), x);
            }
            _ => {
                let x = format!(
                    "{}\n[[item]]\nid = \"gen-{a}-{}\"\n",
                    now[FIXTURE_REGISTRY],
                    r.below(1_000_000)
                );
                now.insert(FIXTURE_REGISTRY.to_owned(), x);
            }
        }
    }
    if !remove {
        return (now, None);
    }
    let removed = match r.below(6) {
        0 => {
            let n = claims_row_spans(&t[CLAIMS]).len() as u64;
            let i = usize::try_from(r.below(n)).expect("fits");
            // Remove the base's row i: in `now` it sits after the added rows, which are inserted first.
            let added = claims_row_spans(&now[CLAIMS]).len() - claims_row_spans(&t[CLAIMS]).len();
            now.insert(
                CLAIMS.to_owned(),
                remove_claims_row(&now[CLAIMS], added + i),
            );
            (CLAIMS, format!("row {i}"))
        }
        1 => {
            let blocks = tolerance_blocks(&t[TOL]);
            let (s, e) = *r.pick(&blocks);
            let block = t[TOL][s..e].to_owned();
            now.insert(TOL.to_owned(), swap(&now[TOL], &block, ""));
            (TOL, block.lines().next().unwrap_or("").to_owned())
        }
        2 => {
            let ids: Vec<&str> = t[GATES].lines().filter(|l| l.starts_with("G-")).collect();
            let line = (*r.pick(&ids)).to_owned();
            now.insert(
                GATES.to_owned(),
                swap(&now[GATES], &format!("\n{line}\n"), "\n"),
            );
            (GATES, line)
        }
        3 => {
            let i = r.below(3);
            let x = now[CORPUS].replace(&format!("vvreg:fixture-{i}\tfixture\n"), "");
            now.insert(CORPUS.to_owned(), x);
            (CORPUS, format!("vvreg:fixture-{i}"))
        }
        4 => {
            let i = r.below(3);
            let x = now[FIXTURE_REGISTRY].replace(
                &format!("[[item]]\nid = \"item-{i}\"\nnote = \"fixture row\"\n"),
                "",
            );
            now.insert(FIXTURE_REGISTRY.to_owned(), x);
            (FIXTURE_REGISTRY, format!("item-{i}"))
        }
        _ => {
            let p = *r.pick(&[CLAIMS, TOL, GATES, PDS, CORPUS, FIXTURE_REGISTRY]);
            now.remove(p);
            (p, "whole registry".to_owned())
        }
    };
    (now, Some(removed))
}

#[test]
fn adding_rows_never_fails_and_removing_any_one_always_does() {
    let base = seed_tree();
    let mut rng = Rng(0x0BD0_6003);
    let mut lines = Vec::new();
    let cases = 288;
    for case in 0..cases {
        let seed = rng.next();
        let mut r = Rng(seed);
        let started = Instant::now();
        let remove = case % 2 == 1;
        let (now, removed) = mutate(&base, &mut r, remove);
        let v = check(&base, &now);
        match &removed {
            None => assert!(
                v.is_ok(),
                "case {case} seed {seed:#x}: additions failed: {:#?}",
                all(&v)
            ),
            Some((path, what)) => {
                let on = rules_on(&v, path);
                assert!(
                    on.contains("cgr-07/id-deleted") || on.contains("cgr-07/registry-removed"),
                    "case {case} seed {seed:#x}: removing {what} from {path} passed: {:#?}",
                    all(&v)
                );
                assert!(
                    v.findings().all(|f| f.subject == *path),
                    "case {case} seed {seed:#x}: findings outside {path}: {:#?}",
                    all(&v)
                );
            }
        }
        let tree_digest: String = now
            .iter()
            .map(|(k, t)| format!("{k}={}\n", digest(t.as_bytes())))
            .collect();
        lines.push(case_line(
            "BD-060.03",
            &format!("cgr-07/property/{case}"),
            started,
            v.is_ok(),
            &[
                ("seed", &seed.to_le_bytes()),
                ("candidate_tree", tree_digest.as_bytes()),
            ],
            &[
                ("seed", seed.to_string()),
                (
                    "removed",
                    removed.as_ref().map_or_else(
                        || "null".to_owned(),
                        |(p, w)| ratchet_support::js(&format!("{p}: {w}")),
                    ),
                ),
            ],
        ));
    }
    assert!(lines.len() >= 256);
    write_log("cgr_07_property.jsonl", &lines);
}

const REKEY: &str = "data/chemreg/rekey/fchem.rekey.128d2df8f87210635932441bb6395b21a0577027682f6bd6b5fb0bb59de327bd.tsv";

#[test]
fn a_deleted_row_whose_key_repeats_still_fails() {
    // The committed rekey table carries three `added_axis` lines; `id-lines` keys each by its first token.
    let mut t = seed_tree();
    let text = ws_text(REKEY);
    assert_eq!(
        text.lines()
            .filter(|l| l.starts_with("added_axis\t"))
            .count(),
        3,
        "the fixture premise: a repeated first token"
    );
    t.insert(REKEY.to_owned(), text.clone());
    assert!(check(&t, &t).is_ok(), "{:#?}", all(&check(&t, &t)));
    let gone = text
        .lines()
        .filter(|l| !l.contains("heating_rate_known"))
        .map(|l| format!("{l}\n"))
        .collect::<String>();
    let v = check(&t, &edit(&t, REKEY, |_| gone));
    assert_eq!(rules_on(&v, REKEY), BTreeSet::from(["cgr-07/id-deleted"]));
    let r = v
        .registries
        .iter()
        .find(|r| r.path == REKEY)
        .expect("rekey");
    assert_eq!(r.removed, vec!["added_axis #3".to_owned()]);
    // Each line is one identity, so the counts are the line counts.
    let x = extract(&Extractor::IdLines, &text).expect("id-lines");
    assert_eq!(
        x.ids.len(),
        text.lines().filter(|l| !l.trim().is_empty()).count()
    );
    // The other keyed extractors count repeats too.
    let toml = "[[item]]\nid = \"a\"\n[[item]]\nid = \"a\"\n";
    let one = "[[item]]\nid = \"a\"\n";
    let spec = Extractor::TomlRows(vec!["item:id".to_owned()]);
    let (two_x, one_x) = (
        extract(&spec, toml).expect("two"),
        extract(&spec, one).expect("one"),
    );
    assert_eq!(
        two_x
            .ids
            .difference(&one_x.ids)
            .cloned()
            .collect::<Vec<_>>(),
        vec!["item:a #2".to_owned()]
    );
    let tsv =
        extract(&Extractor::TsvKeys(vec!["w:1".to_owned()]), "w\tH\nw\tH\n").expect("tsv-keys");
    assert_eq!(tsv.ids.len(), 2);
    let corpus = extract(
        &Extractor::TsvFirstColumn,
        "vvreg:a\tx\nvvreg:a\ty\nid\tz\n",
    )
    .expect("corpus");
    assert_eq!(corpus.ids.len(), 2);
}

/// A `json-keys` registry is read as strict JSON: a repeated object key is unresolvable, never collapsed. Read
/// last-wins, a base holding a key twice and a candidate dropping one occurrence both had one identity per key, so the
/// dropped row passed unseen (keyed rows are otherwise counted per row; `check-log` and the journey receipt refuse a
/// repeated key the same way).
#[test]
fn a_json_keys_registry_with_a_repeated_key_is_unresolvable() {
    const COUNTS: &str = "registries/cgr08_counts.json";
    let spec = Extractor::JsonKeys(vec!["families".to_owned()]);
    let once = "{\"families\":{\"G-A\":{\"n\":0},\"G-B\":{\"n\":0}}}\n";
    let twice = "{\"families\":{\"G-A\":{\"n\":0},\"G-A\":{\"n\":1},\"G-B\":{\"n\":0}}}\n";
    assert_eq!(extract(&spec, once).expect("json-keys").ids.len(), 2);
    assert!(extract(&spec, twice).is_err(), "a repeated key is refused");
    let mut t = seed_tree();
    t.insert(COUNTS.to_owned(), once.to_owned());
    assert!(check(&t, &t).is_ok(), "{:#?}", all(&check(&t, &t)));
    let mut base = t.clone();
    base.insert(COUNTS.to_owned(), twice.to_owned());
    assert_eq!(
        rules_on(&check(&base, &t), COUNTS),
        BTreeSet::from(["cgr-07/unresolvable"])
    );
}

#[test]
fn a_weaker_extractor_swapped_into_the_inventory_cannot_hide_a_deletion() {
    // PD-58 with a coverage swap: `gates.txt` re-declared `tsv-first-column` (which reads only `vvreg:` lines, so
    // nothing) in the same change that deletes a gate id.
    let t = seed_tree();
    let swapped = edit(&t, INV, |i| {
        swap(
            i,
            "path = \"crates/fchem-vv/registers/gates.txt\"\nextractor = \"id-lines\"",
            "path = \"crates/fchem-vv/registers/gates.txt\"\nextractor = \"tsv-first-column\"",
        )
    });
    assert!(
        check(&t, &swapped).is_ok(),
        "the swap alone deletes nothing"
    );
    let line = t[GATES]
        .lines()
        .find(|l| l.starts_with("G-VV-CGR-07"))
        .expect("CGR-07 line")
        .to_owned();
    let planted = edit(&swapped, GATES, |g| swap(g, &format!("{line}\n"), ""));
    let v = check(&t, &planted);
    assert_eq!(rules_on(&v, GATES), BTreeSet::from(["cgr-07/id-deleted"]));
    assert!(
        v.registries
            .iter()
            .any(|r| r.path == GATES && r.removed == vec!["G-VV-CGR-07".to_owned()])
    );
    // A coverage refinement that adds a keyed table passes, and still sees a deletion under the old keying.
    let refined = edit(&t, INV, |i| {
        swap(
            i,
            "rows = [\"item:id\"]",
            "rows = [\"item:id\", \"other:id\"]",
        )
    });
    let refined = edit(&refined, FIXTURE_REGISTRY, |x| {
        format!("{x}\n[[other]]\nid = \"o-1\"\n")
    });
    assert!(
        check(&t, &refined).is_ok(),
        "{:#?}",
        all(&check(&t, &refined))
    );
    let fewer: Vec<String> = ["item-0", "item-2"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let mut refined_cut = refined.clone();
    refined_cut.insert(
        FIXTURE_REGISTRY.to_owned(),
        format!("{}\n[[other]]\nid = \"o-1\"\n", fixture_registry(&fewer)),
    );
    assert_eq!(
        rules_on(&check(&t, &refined_cut), FIXTURE_REGISTRY),
        BTreeSet::from(["cgr-07/id-deleted"])
    );
}

const OUTSIDE: &str = "workers/fsim-worker/CONTRACT.md";

#[test]
fn directory_bases_must_see_the_annex_even_when_the_candidate_is_missing_it() {
    let dir = scratch("cgr07-annex");
    let mut base = seed_tree();
    base.insert("annex/Cargo.lock".into(), ws_text("annex/Cargo.lock"));
    let name = "annex/fchem-rung-network/CONTRACT.md";
    let mut candidate = base.clone();
    candidate.remove(DEMO_CONTRACT);
    base.remove(DEMO_CONTRACT);
    base.insert(name.into(), demo_contract());
    write_tree(&dir.join("base"), &base);
    write_tree(&dir.join("candidate"), &candidate);
    let walked = candidate_tree(&dir.join("base")).expect("read annex");
    assert_eq!(walked.get(name), base.get(name));
    let (code, out, err) = cli(&[
        "check-non-deletion",
        "--base-dir",
        dir.join("base").to_str().unwrap(),
        "--workspace-root",
        dir.join("candidate").to_str().unwrap(),
    ]);
    assert_eq!(code, 1, "{out} {err}");
    assert!(
        err.contains(&format!("[cgr-07/contract-shrink] {name}")),
        "{out} {err}"
    );
}

#[test]
fn a_contract_outside_the_candidate_walk_is_read_from_disk_not_called_deleted() {
    // `base_tree` takes every tracked `CONTRACT.md`; the candidate walk visits `crates/`, `annex/`, `xtask/` and
    // `docs/`. A contract elsewhere (the out-of-process worker's) must be compared with its own bytes on disk.
    let dir = scratch("cgr07-outside-contract");
    let mut base = Tree::new();
    base.insert(OUTSIDE.to_owned(), demo_contract());
    write_tree(&dir, &base);
    let walked = candidate_tree(&dir).expect("candidate tree");
    assert!(!walked.contains_key(OUTSIDE), "the walk alone misses it");
    let mut now = walked.clone();
    fill_from_disk(&dir, &base, &mut now).expect("fill");
    assert_eq!(now.get(OUTSIDE), base.get(OUTSIDE));
    assert!(
        check(&base, &now).is_ok(),
        "{:#?}",
        all(&check(&base, &now))
    );
    // A contract deleted on disk stays absent, and is still a shrink.
    let gone = scratch("cgr07-outside-contract-gone");
    let mut deleted = candidate_tree(&gone).expect("candidate tree");
    fill_from_disk(&gone, &base, &mut deleted).expect("fill");
    assert!(!deleted.contains_key(OUTSIDE));
    assert_eq!(
        rules_on(&check(&base, &deleted), OUTSIDE),
        BTreeSet::from(["cgr-07/contract-shrink"])
    );
}

fn git_in(dir: &std::path::Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env("GIT_AUTHOR_NAME", "xtask-test")
        .env("GIT_AUTHOR_EMAIL", "xtask-test@local")
        .env("GIT_COMMITTER_NAME", "xtask-test")
        .env("GIT_COMMITTER_EMAIL", "xtask-test@local")
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cli_base_rev_compares_a_contract_outside_the_walk_with_its_bytes_on_disk() {
    let repo = scratch("cgr07-git-outside");
    git_in(&repo, &["init", "-q"]);
    let mut tree = Tree::new();
    tree.insert(OUTSIDE.to_owned(), demo_contract());
    write_tree(&repo, &tree);
    git_in(&repo, &["add", "-A"]);
    git_in(&repo, &["commit", "-q", "-m", "base"]);
    let root = repo.to_str().expect("utf-8");
    let args = [
        "check-non-deletion",
        "--workspace-root",
        root,
        "--base",
        "HEAD",
    ];
    let (code, out, err) = xtask_git_env(&args, None);
    assert_eq!(code, 0, "an unchanged tree passes\n{out}\n{err}");
    assert!(out.contains("contracts=1"), "{out}");
    let cut: String = demo_contract()
        .lines()
        .take(5)
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(repo.join(OUTSIDE), cut).expect("write");
    let (code, out, err) = xtask_git_env(&args, None);
    assert_eq!(code, 1, "a real cut still fails\n{out}\n{err}");
    assert!(
        err.contains("[cgr-07/contract-shrink] workers/fsim-worker/CONTRACT.md"),
        "{err}"
    );
}

/// Plan §48.5's path for the chemistry corpus seed.
const VV_CORPUS: &str = "data/vv-corpus/chem/chem-v1.tsv";

#[test]
fn the_plan_corpus_path_is_a_covered_seed_and_a_deleted_row_fails() {
    assert!(is_protected(VV_CORPUS) && is_protected(CORPUS));
    let mut t = seed_tree();
    assert!(
        !t.contains_key(VV_CORPUS),
        "absent by default, which is harmless"
    );
    let ids: Vec<String> = (0..3).map(|i| format!("vvreg:plan-{i}")).collect();
    t.insert(VV_CORPUS.to_owned(), corpus_tsv(&ids));
    assert!(check(&t, &t).is_ok(), "{:#?}", all(&check(&t, &t)));
    let cut = edit(&t, VV_CORPUS, |x| swap(x, "vvreg:plan-1\tfixture\n", ""));
    let v = check(&t, &cut);
    assert_eq!(
        rules_on(&v, VV_CORPUS),
        BTreeSet::from(["cgr-07/id-deleted"])
    );
    let r = v
        .registries
        .iter()
        .find(|r| r.path == VV_CORPUS)
        .expect("vv-corpus registry");
    assert_eq!(r.removed, vec!["vvreg:plan-1".to_owned()]);
    let mut gone = t.clone();
    gone.remove(VV_CORPUS);
    assert_eq!(
        rules_on(&check(&t, &gone), VV_CORPUS),
        BTreeSet::from(["cgr-07/registry-removed"])
    );
    // As a seed it is protected even under an inventory that never had its row: uncovered, never unprotected.
    let row = "[[registry]]\npath = \"data/vv-corpus/chem/chem-v1.tsv\"\nextractor = \"tsv-first-column\"\n";
    let no_row = edit(&t, INV, |i| swap(i, row, ""));
    assert_eq!(
        rules_on(&check(&no_row, &no_row), VV_CORPUS),
        BTreeSet::from(["cgr-07/uncovered-registry"])
    );
}

/// Run the built binary with `GIT_DIR` and `GIT_WORK_TREE` set, or both cleared; an in-process run would share one
/// environment with every other test.
fn xtask_git_env(
    args: &[&str],
    git: Option<(&std::path::Path, &std::path::Path)>,
) -> (i32, String, String) {
    let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_xtask"));
    c.args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE");
    if let Some((dir, tree)) = git {
        c.env("GIT_DIR", dir).env("GIT_WORK_TREE", tree);
    }
    let o = c.output().expect("run xtask");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn a_workspace_root_below_its_git_root_is_refused_not_compared_with_nothing() {
    // An exported copy of the repository under its own `target/`, carrying a planted PD-58 deletion. From there
    // `git ls-tree` lists only the export's part of the tree, so every registry looked absent at the base.
    let repo = scratch("cgr07-nested-root");
    git_in(&repo, &["init", "-q"]);
    let t = seed_tree();
    write_tree(&repo, &t);
    git_in(&repo, &["add", "-A"]);
    git_in(&repo, &["commit", "-q", "-m", "base"]);
    let export = repo.join("target/export");
    let line = t[GATES]
        .lines()
        .find(|l| l.starts_with("G-VV-CGR-07"))
        .expect("CGR-07 line")
        .to_owned();
    write_tree(
        &export,
        &edit(&t, GATES, |g| swap(g, &format!("{line}\n"), "")),
    );
    let ex = export.to_str().expect("utf-8");
    let args = [
        "check-non-deletion",
        "--workspace-root",
        ex,
        "--base",
        "HEAD",
    ];
    for a in [&args[..], &args[..3]] {
        let (code, out, err) = xtask_git_env(a, None);
        assert_eq!(
            code, 2,
            "{a:?}: refused, never a vacuous pass\n{out}\n{err}"
        );
        assert!(
            err.contains("is `target/export/` below its git root"),
            "{err}"
        );
    }
    // Naming the export as the work tree compares it with the committed tree, and the deletion is caught.
    let git_dir = repo.join(".git");
    let (code, out, err) = xtask_git_env(&args, Some((&git_dir, &export)));
    assert_eq!(code, 1, "{out}\n{err}");
    assert!(
        err.contains(
            "[cgr-07/id-deleted] crates/fchem-vv/registers/gates.txt: `G-VV-CGR-07` was deleted"
        ),
        "{err}"
    );
    write_tree(&export, &t);
    let (code, out, err) = xtask_git_env(&args, Some((&git_dir, &export)));
    assert_eq!(code, 0, "{out}\n{err}");
    assert!(out.contains("removed ids=0"), "{out}");
    // `--base-dir` reads no git and is unaffected by the nesting.
    let (code, out, err) = cli(&[
        "check-non-deletion",
        "--workspace-root",
        ex,
        "--base-dir",
        repo.to_str().expect("utf-8"),
    ]);
    assert_eq!(code, 0, "{out}\n{err}");
}
