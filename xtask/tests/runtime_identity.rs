//! `check-runtime-identity` (BD-019.05; BD-006.02's registry; plan §42.7, ADR-110, G-SUB-02, G-SUB-106 static arm):
//! the registry parser, each workspace rule in both directions, the main workspace before and after BD-029, the static
//! cross-workspace `Cx` arm, the exhaustive presence-only property over the 16 subsets of the four workspaces, the
//! committed registry's main row against the committed root lock, and the CLI with its §56.0 log.
//!
//! What green does NOT prove: that the harness row matches BD-005's lock and patch (neither exists: OPEN on BD-005), or
//! that the main row matches `franken-stack.lock`'s FD-16 row (the file does not exist: OPEN on BD-004); the main row
//! is checked against the committed root `Cargo.lock` only.

mod substrate_support;

use std::time::Instant;

use substrate_support::*;
use xtask::check_runtime_identity::{self as ident, Mode, Registry};
use xtask::check_substrate::{Rule, evaluate};

fn identity_rules(fx: &Fx) -> Vec<Rule> {
    rules(&ident::evaluate(&fx.input()).findings)
}

#[test]
fn parser_rejects_missing_rows_duplicates_and_malformed_sources() {
    let g = approved_git();
    assert!(Registry::parse(&honest_registry()).is_ok());
    let dup = registry_text(&[
        ("main", "exactly-one", "0.7.0", &g, &[]),
        ("main", "exactly-one", "0.7.0", &g, &[]),
    ]);
    assert!(
        Registry::parse(&dup)
            .unwrap_err()
            .contains("two approved ids for workspace `main`")
    );
    for (bad, why) in [
        (
            registry_text(&[(
                "main",
                "exactly-one",
                "0.7.0",
                "git+https://github.com/Dicklesworthstone/asupersync?branch=main",
                &[],
            )]),
            "rev=",
        ),
        (
            registry_text(&[(
                "main",
                "exactly-one",
                "0.7.0",
                "git+https://github.com/Dicklesworthstone/asupersync?rev=9c64d5d89",
                &[],
            )]),
            "rev=",
        ),
        (
            registry_text(&[("main", "exactly-one", "0.7.0", "path:../frankensim", &[])]),
            "without `..`",
        ),
        (
            registry_text(&[("main", "exactly-one", "0.7.0", "crates.io", &[])]),
            "is not `git+",
        ),
        (
            registry_text(&[("main", "exactly-one", "zero", &g, &[])]),
            "`version`",
        ),
        (
            registry_text(&[("harness", "at-most-one", "0.7.0", &g, &[])]),
            "pre-BD-029 mode",
        ),
        (
            registry_text(&[("elsewhere", "exactly-one", "0.7.0", &g, &[])]),
            "unknown workspace",
        ),
        (
            honest_registry().replace("path = \"adapters/mcp\"", "path = \"mcp\""),
            "lives at `adapters/mcp`",
        ),
        (
            honest_registry().replace("basis = \"fixture\"", "basiz = \"fixture\""),
            "unknown key `basiz`",
        ),
        (
            honest_registry().replace("franken-chemistry-runtime-identity-v1", "v0"),
            "`schema` must be",
        ),
    ] {
        let e = Registry::parse(&bad).expect_err(why);
        assert!(e.contains(why), "{why}: {e}");
    }
    // A present workspace without a row has no approved id.
    let mut fx = Fx::all(ROOT);
    fx.registry = Some(registry_text(&[("main", "exactly-one", "0.7.0", &g, &[])]));
    let v = ident::evaluate(&fx.input());
    let missing: Vec<&str> = v
        .findings
        .iter()
        .filter(|f| f.rule == Rule::IdentityMissingRow)
        .map(|f| f.workspace.as_str())
        .collect();
    assert_eq!(
        missing,
        vec!["harness", "worker", "mcp"],
        "{:?}",
        hits(&v.findings)
    );
}

#[test]
fn each_workspace_rule_both_ways_including_unapproved_version_and_source() {
    let started = Instant::now();
    let mut lines = Vec::new();
    let honest = Fx::all(ROOT);
    let v = ident::evaluate(&honest.input());
    assert!(v.is_ok(), "{:?}", hits(&v.findings));
    for r in &v.reports {
        assert_eq!(r.found.len(), 1, "{}: {:?}", r.workspace, r.found);
        assert!(
            r.approved
                .as_deref()
                .is_some_and(|a| a.starts_with("0.7.0 from git+https://")),
            "{r:?}"
        );
    }
    lines.push(arm_line(
        "BD-019.05",
        "runtime-identity/unit/all/honest",
        &honest.digests(),
        true,
        &[],
        started,
    ));

    // MCP lock at 0.6.3: the version differs.
    let mut mcp = Fx::all(ROOT);
    {
        let b = &mut mcp.ws("mcp").b;
        b.remove("asupersync");
        let to = b.ext("asupersync", "0.6.3", Some(&asupersync_git()), None);
        let from = b.id_of("fchem-mcp");
        b.dep(&from, &to, &[]);
    }
    let v = ident::evaluate(&mcp.input());
    assert_eq!(
        hits(&v.findings),
        vec![(Rule::IdentityId, "mcp".to_owned())]
    );
    assert!(
        v.findings[0].detail.contains("(version differs)")
            && !v.findings[0].detail.contains("source differs")
    );
    lines.push(arm_line(
        "BD-019.05",
        "runtime-identity/unit/mcp-0.6.3/planted",
        &mcp.digests(),
        false,
        &v.findings,
        started,
    ));

    // Main lock at registry 0.7.0 (§42.7): the source differs.
    let mut reg = Fx::all(ROOT);
    reg.ws("main")
        .b
        .set_source("asupersync", Some(CRATES_IO), None);
    let v = ident::evaluate(&reg.input());
    assert_eq!(
        hits(&v.findings),
        vec![(Rule::IdentityId, "main".to_owned())]
    );
    assert!(
        v.findings[0].detail.contains("(source differs)")
            && !v.findings[0].detail.contains("version differs")
    );
    lines.push(arm_line(
        "BD-019.05",
        "runtime-identity/unit/main-registry-0.7.0/planted",
        &reg.digests(),
        false,
        &v.findings,
        started,
    ));

    // A second id in the harness: the count and the stray id.
    let mut two = Fx::all(ROOT);
    {
        let b = &mut two.ws("harness").b;
        let to = b.ext("asupersync", "0.6.3", Some(CRATES_IO), None);
        let from = b.id_of("runtime-smoke");
        b.dep(&from, &to, &[]);
    }
    assert_eq!(
        identity_rules(&two),
        vec![Rule::IdentityCount, Rule::IdentityId]
    );

    // A version requirement row admits a compatible patch release; a path source matches only its own directory.
    let mut caret = Fx::all(ROOT);
    let g = approved_git();
    caret.registry =
        Some(honest_registry().replacen("version = \"0.7.0\"", "version = \"^0.7\"", 1));
    assert!(ident::evaluate(&caret.input()).is_ok());
    let mut path = Fx::all(ROOT);
    path.registry = Some(registry_text(&[
        ("harness", "exactly-one", "0.7.0", &g, &["tier-a-smoke"]),
        ("main", "exactly-one", "0.7.0", "path:.deps/asupersync", &[]),
        ("worker", "exactly-one", "0.7.0", &g, &[]),
        ("mcp", "exactly-one", "0.7.0", &g, &[]),
    ]));
    assert_eq!(identity_rules(&path), vec![Rule::IdentityId]);
    path.ws("main").b.set_source(
        "asupersync",
        None,
        Some(&format!("{ROOT}/.deps/asupersync")),
    );
    assert!(
        ident::evaluate(&path.input()).is_ok(),
        "{:?}",
        hits(&ident::evaluate(&path.input()).findings)
    );
    write_log("runtime_identity_unit.jsonl", &lines);
}

#[test]
fn main_workspace_before_and_after_bd_029() {
    let g = approved_git();
    let at_most = registry_text(&[("main", "at-most-one", "0.7.0", &g, &[])]);
    let exactly = registry_text(&[("main", "exactly-one", "0.7.0", &g, &[])]);
    // Before BD-029: no member declares asupersync. Zero ids and one transitive id pass under `at-most-one`.
    let mut before = Fx::main_only(ROOT);
    before.ws("main").b.remove("asupersync");
    before.registry = Some(at_most.clone());
    assert!(ident::evaluate(&before.input()).is_ok());
    assert_eq!(
        ident::derived_mode("main", &before.ws("main").b.meta()),
        Mode::AtMostOne
    );
    let mut transitive = before.clone();
    {
        let b = &mut transitive.ws("main").b;
        let to = b.ext("asupersync", "0.7.0", Some(&asupersync_git()), None);
        let from = b.id_of("fs-ivl");
        b.dep(&from, &to, &[]);
    }
    assert!(ident::evaluate(&transitive.input()).is_ok());
    // A row still saying `exactly-one` before BD-029 is a mode mismatch; zero ids fail it as well.
    before.registry = Some(exactly.clone());
    assert_eq!(identity_rules(&before), vec![Rule::IdentityMode]);
    // After BD-029 (fchem-runtime declares asupersync): `exactly-one`; an `at-most-one` row is stale.
    let mut after = Fx::main_only(ROOT);
    assert_eq!(
        ident::derived_mode("main", &after.ws("main").b.meta()),
        Mode::ExactlyOne
    );
    after.registry = Some(at_most);
    assert_eq!(identity_rules(&after), vec![Rule::IdentityMode]);
    after.registry = Some(exactly);
    assert!(ident::evaluate(&after.input()).is_ok());
}

#[test]
fn static_cross_workspace_arm_both_ways() {
    let honest = Fx::all(ROOT);
    let v = ident::evaluate(&honest.input());
    assert!(v.is_ok(), "{:?}", hits(&v.findings));
    for (doc, want) in [
        (Some(cx_doc("asupersync")), Rule::IdentityCxInterface),
        (Some(cx_doc("fs_exec")), Rule::IdentityCxInterface),
        (Some(cx_doc("franken_kernel")), Rule::IdentityCxInterface),
        (None, Rule::IdentityRustdocUnavailable),
        (
            Some("{\"index\":[]}".to_owned()),
            Rule::IdentityRustdocUnavailable,
        ),
    ] {
        let mut fx = Fx::all(ROOT);
        fx.ws("worker").docs.insert("fchem-wire".to_owned(), doc);
        let v = ident::evaluate(&fx.input());
        assert_eq!(rules(&v.findings), vec![want], "{:?}", hits(&v.findings));
        assert_eq!(v.findings[0].krate.as_deref(), Some("fchem-wire"));
    }
    // Without the worker no interface crate is present: the arm says so instead of passing silently.
    let main = Fx::main_only(ROOT);
    let v = ident::evaluate(&main.input());
    assert!(
        v.notes
            .iter()
            .any(|n| n.contains("no cross-workspace interface crate")),
        "{:?}",
        v.notes
    );
    assert!(
        v.notes.iter().any(|n| n.contains("OPEN BD-016")),
        "{:?}",
        v.notes
    );
}

#[test]
fn presence_only_over_all_sixteen_subsets() {
    // Exhaustive, not sampled: every subset of {harness, main, worker, mcp}. Removing a workspace removes its check and
    // never turns absence into a failure; a planted MCP fails exactly the subsets that hold it.
    let started = Instant::now();
    let names = ["harness", "main", "worker", "mcp"];
    let mut lines = Vec::new();
    for mask in 0u8..16 {
        let present: Vec<&str> = names
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, n)| *n)
            .collect();
        let absent: Vec<&str> = names
            .iter()
            .filter(|n| !present.contains(n))
            .copied()
            .collect();
        let mut fx = Fx::all(ROOT);
        fx.only(&present);
        let v = ident::evaluate(&fx.input());
        assert!(v.is_ok(), "subset {present:?}: {:?}", hits(&v.findings));
        let reported: Vec<&str> = v.reports.iter().map(|r| r.workspace.as_str()).collect();
        assert_eq!(reported, present, "subset {present:?}");
        assert_eq!(v.absent, absent, "subset {present:?}");
        for a in &absent {
            assert!(
                v.notes
                    .iter()
                    .any(|n| n.starts_with(&format!("`{a}`")) && n.contains("never a failure")),
                "{a}: {:?}",
                v.notes
            );
        }
        let sv = evaluate(&fx.input());
        assert!(
            sv.is_ok(),
            "check-substrate, subset {present:?}: {:?}",
            hits(&sv.findings)
        );

        let mut planted = fx.clone();
        if present.contains(&"mcp") {
            let b = &mut planted.ws("mcp").b;
            b.remove("asupersync");
            let to = b.ext("asupersync", "0.6.3", Some(CRATES_IO), None);
            let from = b.id_of("fchem-mcp");
            b.dep(&from, &to, &[]);
        }
        let pv = ident::evaluate(&planted.input());
        let failing: Vec<&str> = pv.findings.iter().map(|f| f.workspace.as_str()).collect();
        if present.contains(&"mcp") {
            assert_eq!(
                failing,
                vec!["mcp"],
                "subset {present:?}: {:?}",
                hits(&pv.findings)
            );
        } else {
            assert!(pv.is_ok(), "subset {present:?}");
        }
        lines.push(arm_line(
            "BD-019.05",
            &format!(
                "runtime-identity/presence/{}",
                if present.is_empty() {
                    "none".to_owned()
                } else {
                    present.join("+")
                }
            ),
            &fx.digests(),
            v.is_ok(),
            &v.findings,
            started,
        ));
    }
    write_log("runtime_identity_presence.jsonl", &lines);
}

#[test]
fn committed_registry_main_row_matches_the_committed_root_lock() {
    // BD-006.02's record check, for the one workspace that exists: the main row against the root Cargo.lock. The
    // harness row is the plan's approved id, OPEN on BD-005 (no harness lock or patch to compare with).
    let started = Instant::now();
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root");
    let reg_text =
        std::fs::read_to_string(repo.join("registries/runtime-identity.toml")).expect("registry");
    let reg = Registry::parse(&reg_text).expect("the committed registry parses");
    assert_eq!(
        reg.rows.keys().map(String::as_str).collect::<Vec<_>>(),
        vec!["harness", "main"]
    );
    let harness = &reg.rows["harness"];
    assert_eq!(harness.asupersync_free, vec!["tier-a-smoke".to_owned()]);
    assert!(
        harness
            .open
            .as_deref()
            .is_some_and(|o| o.contains("BD-005")),
        "{harness:?}"
    );
    let main = &reg.rows["main"];
    assert_eq!(main.mode, Mode::ExactlyOne);
    let lock = std::fs::read_to_string(repo.join("Cargo.lock")).expect("root lock");
    let mut found = Vec::new();
    for block in lock.split("[[package]]").skip(1) {
        let field = |k: &str| {
            block
                .lines()
                .find_map(|l| l.strip_prefix(&format!("{k} = \"")))
                .map(|v| v.trim_end_matches('"').to_owned())
        };
        if field("name").as_deref() == Some("asupersync") {
            found.push((
                field("version").unwrap_or_default(),
                field("source").unwrap_or_default(),
            ));
        }
    }
    assert_eq!(
        found.len(),
        1,
        "the root lock holds one asupersync: {found:?}"
    );
    let (version, source) = &found[0];
    assert!(
        ident::version_matches(&main.version, version).expect("version"),
        "{version} vs {}",
        main.version
    );
    let rev = source.rsplit('#').next().unwrap_or("");
    assert_eq!(
        source,
        &format!("{}#{rev}", main.source),
        "lock source vs the approved row"
    );
    write_log(
        "runtime_identity_record.jsonl",
        &[arm_line(
            "BD-006.02",
            "runtime-identity/main-row",
            &[
                (
                    "runtime-identity.toml".to_owned(),
                    xtask::journey::b3::digest(reg_text.as_bytes()),
                ),
                (
                    "Cargo.lock".to_owned(),
                    xtask::journey::b3::digest(lock.as_bytes()),
                ),
            ],
            true,
            &[],
            started,
        )],
    );
}

#[test]
fn cli_over_the_present_workspaces_with_its_log() {
    for (arm, all) in [("all", true), ("main-only", false)] {
        let root = scratch(&format!("ri-{arm}"));
        let fx = if all {
            Fx::all(&root)
        } else {
            Fx::main_only(&root)
        };
        let log = format!("{root}/runtime-identity.jsonl");
        let mut args = vec!["check-runtime-identity".to_owned()];
        args.extend(fx.write());
        args.extend(["--log".to_owned(), log.clone(), "--json".to_owned()]);
        let (code, out, err) = cli(&args);
        assert_eq!(code, 0, "{arm}\n{out}\n{err}");
        assert!(
            out.starts_with("{\"check\":\"check-runtime-identity\",\"ok\":true"),
            "{out}"
        );
        assert_log_valid(std::path::Path::new(&log), arm);
        let text = std::fs::read_to_string(&log).expect("log");
        let main = text
            .lines()
            .find(|l| l.contains("\"stage\":\"check-runtime-identity/main\""))
            .expect("main line");
        assert!(
            main.contains("\"bead\":\"BD-019.05\"")
                && main.contains("\"approved\":\"0.7.0 from git+https://"),
            "{main}"
        );
        assert!(
            main.contains("\"found\":[\"asupersync 0.7.0 (git+https://"),
            "{main}"
        );
        assert!(
            main.contains("\"Cargo.lock\""),
            "the lock digest is an input: {main}"
        );
        let pending = text
            .lines()
            .filter(|l| l.contains("\"outcome\":\"PENDING\""))
            .count();
        assert_eq!(pending, if all { 0 } else { 3 }, "{text}");
    }
}
