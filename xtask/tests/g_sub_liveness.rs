//! The registered liveness arms of G-SUB-02 (ONE-CX) and G-SUB-04 (check-substrate) (BD-019.06, BD-006; plan §50.1,
//! §42.2, §42.7, §47.5): one `#[test]` per planted arm, so a run capture tells `fchem-liveness` which arm caught its
//! defect, and one honest test per gate. Every plant is the honest four-workspace fixture of `substrate_support` with
//! one change, the same change `g_sub_04.rs`'s plant table makes; `g_sub_02.rs`'s harness arms (`^0.6`, tier-a
//! closure, fs-* split) are registered as they stand. The fixtures are `cargo metadata`-shaped JSON and in-memory
//! sources parsed by the real readers; tests never call git or cargo.
//!
//! Each arm writes one §56.0 line (`bead` BD-019.06 or BD-006, `stage` `liveness/<gate>/<arm>/<planted|honest>`,
//! outcome the gate's verdict). What green does NOT prove: that the real repository passes (the real
//! `cargo xtask check-substrate` and `check-runtime-identity` runs are reported separately), or anything about a
//! resolution cargo would produce (the planted graphs are written, not resolved).

mod substrate_support;

use std::time::Instant;

use substrate_support::*;
use xtask::check_runtime_identity as ident;
use xtask::check_substrate::{Finding, Rule, evaluate, singleton};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    Substrate,
    Identity,
}

fn append(fx: &mut Fx, ws: &str, krate: &str, rel: &str, text: &str) {
    let w = fx.ws(ws);
    let old = w
        .src
        .get(krate)
        .and_then(|fs| fs.iter().find(|(r, _)| r == rel))
        .map(|(_, t)| t.clone())
        .unwrap_or_default();
    w.set(krate, rel, &format!("{old}{text}"));
}

fn edge(
    fx: &mut Fx,
    ws: &str,
    from: &str,
    to: (&str, &str, Option<&str>),
    kinds: &[(Option<&str>, Option<&str>)],
) {
    let b = &mut fx.ws(ws).b;
    let to_id = b.ext(to.0, to.1, to.2, None);
    let from_id = b.id_of(from);
    b.dep(&from_id, &to_id, kinds);
}

fn findings_of(check: Check, fx: &Fx) -> Vec<Finding> {
    match check {
        Check::Substrate => evaluate(&fx.input()).findings,
        Check::Identity => ident::evaluate(&fx.input()).findings,
    }
}

/// Run one planted arm: the honest fixture passes `check`, the planted one fails it with `named` (and nothing outside
/// `also`), and the arm's line is logged.
/// `id` is `(bead, gate, arm)`, `shape` `(all four workspaces, check)`, `want` `(named rule, also-allowed rules)`.
fn planted(
    (bead, gate, arm): (&str, &str, &str),
    (all, check): (bool, Check),
    (named, also): (Rule, &[Rule]),
    mutate: impl FnOnce(&mut Fx),
) {
    let started = Instant::now();
    let base = || {
        if all {
            Fx::all(ROOT)
        } else {
            Fx::main_only(ROOT)
        }
    };
    let honest = base();
    let hf = findings_of(check, &honest);
    assert!(
        hf.is_empty(),
        "{gate}/{arm}: honest base fails: {:?}",
        hits(&hf)
    );
    let mut fx = base();
    mutate(&mut fx);
    let f = findings_of(check, &fx);
    let rs = rules(&f);
    assert!(
        rs.contains(&named),
        "{gate}/{arm}: plant not detected (want {}): {:?}",
        named.name(),
        hits(&f)
    );
    assert!(
        rs.iter().all(|r| *r == named || also.contains(r)),
        "{gate}/{arm}: unexpected rules: {:?}",
        hits(&f)
    );
    write_log(
        &format!(
            "liveness_{}_{}.jsonl",
            gate.to_lowercase().replace('-', "_"),
            arm.replace('-', "_")
        ),
        &[arm_line(
            bead,
            &format!("liveness/{gate}/{arm}/planted"),
            &fx.digests(),
            false,
            &f,
            started,
        )],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// G-SUB-04: check-substrate.
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn g_sub_04_planted_cx_import_in_fchem_rung_network_fails() {
    // The plan's named plant (§50.1 G-SUB-04 evidence column).
    planted(
        ("BD-019.06", "G-SUB-04", "rung-cx-import"),
        (false, Check::Substrate),
        (Rule::CxNaming, &[]),
        |fx| {
            append(
                fx,
                "main",
                "fchem-rung-network",
                "src/lib.rs",
                "use asupersync::Cx;\n",
            )
        },
    );
}

#[test]
fn g_sub_04_planted_runtime_construction_outside_fchem_runtime_fails() {
    planted(
        ("BD-019.06", "G-SUB-04", "cx-construction"),
        (false, Check::Substrate),
        (Rule::CxConstruction, &[]),
        |fx| {
            fx.ws("main").set(
                "fchem-vv",
                "src/rt.rs",
                "pub fn spin() {\n    let rt = asupersync::runtime::RuntimeBuilder::new().build();\n    let _ = rt;\n}\n",
            );
        },
    );
}

#[test]
fn g_sub_04_planted_test_helper_minting_cx_outside_runtime_fails() {
    // §45 risk row: "A test helper mints `Cx` outside runtime | G-SUB-04".
    planted(
        ("BD-019.06", "G-SUB-04", "test-helper-construction"),
        (false, Check::Substrate),
        (Rule::CxConstruction, &[Rule::CxNaming]),
        |fx| {
            fx.ws("main").set(
                "fchem-vv",
                "tests/helper.rs",
                "pub fn mint() {\n    let _ = asupersync::Cx::for_testing();\n}\n",
            );
        },
    );
}

#[test]
fn g_sub_04_planted_franken_kernel_cx_fails() {
    planted(
        ("BD-019.06", "G-SUB-04", "franken-kernel-cx"),
        (false, Check::Substrate),
        (Rule::CxForeign, &[]),
        |fx| {
            append(
                fx,
                "main",
                "fchem-runtime",
                "src/lib.rs",
                "pub use franken_kernel::Cx as KernelCx;\n",
            );
        },
    );
}

#[test]
fn g_sub_04_planted_fs_exec_cx_in_the_main_workspace_fails() {
    planted(
        ("BD-019.06", "G-SUB-04", "fs-exec-cx-in-main"),
        (false, Check::Substrate),
        (Rule::CxFsExec, &[]),
        |fx| {
            append(
                fx,
                "main",
                "fchem-runtime",
                "src/enter.rs",
                "use fs_exec::{Budget, Cx as FsCx};\n",
            );
        },
    );
}

#[test]
fn g_sub_04_planted_tokio_edge_fails() {
    planted(
        ("BD-019.06", "G-SUB-04", "tokio-edge"),
        (false, Check::Substrate),
        (Rule::Forbidden, &[]),
        |fx| {
            let b = &mut fx.ws("main").b;
            let (a, t) = (b.id_of("asupersync"), b.id_of("tokio"));
            b.retarget(&a, &t, &[(None, None)]);
        },
    );
}

#[test]
fn g_sub_04_planted_unsafe_block_fails() {
    planted(
        ("BD-019.06", "G-SUB-04", "unsafe-block"),
        (false, Check::Substrate),
        (Rule::Unsafe, &[]),
        |fx| {
            append(
                fx,
                "main",
                "fchem-elements",
                "src/lib.rs",
                "pub fn first(p: *const u8) -> u8 {\n    unsafe { *p }\n}\n",
            );
        },
    );
}

#[test]
fn g_sub_04_planted_shared_tree_path_fails() {
    planted(
        ("BD-019.06", "G-SUB-04", "shared-tree-path"),
        (false, Check::Substrate),
        (Rule::SharedTree, &[Rule::DirectDep]),
        |fx| {
            fx.ws("main")
                .b
                .set_source("fs-ivl", None, Some("/shared/frankensim/crates/fs-ivl"));
        },
    );
}

#[test]
fn g_sub_04_planted_non_franken_direct_dependency_fails() {
    planted(
        ("BD-019.06", "G-SUB-04", "non-franken-direct-dep"),
        (false, Check::Substrate),
        (Rule::DirectDep, &[]),
        |fx| {
            edge(
                fx,
                "main",
                "fchem-elements",
                ("serde", "1.0.228", Some(CRATES_IO)),
                &[],
            );
        },
    );
}

#[test]
fn g_sub_04_honest_fixtures_pass_check_substrate() {
    let started = Instant::now();
    let mut lines = Vec::new();
    for (name, fx) in [
        ("main-only", Fx::main_only(ROOT)),
        ("all-workspaces", Fx::all(ROOT)),
    ] {
        let v = evaluate(&fx.input());
        assert!(v.is_ok(), "{name}: {:?}", hits(&v.findings));
        lines.push(arm_line(
            "BD-019.06",
            &format!("liveness/G-SUB-04/{name}/honest"),
            &fx.digests(),
            true,
            &[],
            started,
        ));
    }
    write_log("liveness_g_sub_04_honest.jsonl", &lines);
}

// ---------------------------------------------------------------------------------------------------------------
// G-SUB-02: one asupersync id per workspace, equal to the approved one; none in tier-a-smoke's closure; no fs-* name
// twice. The harness arms are `g_sub_02.rs`'s.
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn g_sub_02_planted_second_asupersync_in_main_fails() {
    planted(
        ("BD-006.03", "G-SUB-02", "second-asupersync"),
        (false, Check::Substrate),
        (Rule::SingletonCount, &[]),
        |fx| {
            edge(
                fx,
                "main",
                "fs-ivl",
                ("asupersync", "0.6.3", Some(CRATES_IO)),
                &[],
            );
        },
    );
}

#[test]
fn g_sub_02_planted_unapproved_asupersync_id_in_main_fails() {
    // §42.7: the main lock on registry 0.7.0 (the root patch lost) is not the approved FD-16 git id.
    planted(
        ("BD-019.05", "G-SUB-02", "identity-differs"),
        (false, Check::Identity),
        (Rule::IdentityId, &[]),
        |fx| {
            fx.ws("main")
                .b
                .set_source("asupersync", Some(CRATES_IO), None);
        },
    );
}

#[test]
fn g_sub_02_planted_mcp_on_an_unapproved_version_fails() {
    planted(
        ("BD-019.05", "G-SUB-02", "mcp-unapproved-version"),
        (true, Check::Identity),
        (Rule::IdentityId, &[]),
        |fx| {
            let b = &mut fx.ws("mcp").b;
            b.remove("asupersync");
            let to = b.ext("asupersync", "0.6.3", Some(CRATES_IO), None);
            let from = b.id_of("fchem-mcp");
            b.dep(&from, &to, &[]);
        },
    );
}

#[test]
fn g_sub_02_honest_workspaces_hold_one_approved_asupersync_id() {
    let started = Instant::now();
    let mut lines = Vec::new();
    let mut harness = Fx::all(ROOT);
    harness.only(&["harness"]);
    for (name, fx) in [
        ("main-only", Fx::main_only(ROOT)),
        ("all-workspaces", Fx::all(ROOT)),
        ("harness", harness),
    ] {
        let v = evaluate(&fx.input());
        let singleton_rules = [
            Rule::SingletonCount,
            Rule::SingletonClosure,
            Rule::FsDuplicate,
        ];
        assert!(
            v.is_ok() && !v.findings.iter().any(|f| singleton_rules.contains(&f.rule)),
            "{name}: {:?}",
            hits(&v.findings)
        );
        let iv = ident::evaluate(&fx.input());
        assert!(iv.is_ok(), "{name}: {:?}", hits(&iv.findings));
        for w in &fx.wss {
            assert!(
                singleton::fs_duplicates(&w.name, &w.b.meta()).is_empty(),
                "{name}/{}: an fs-* name twice",
                w.name
            );
        }
        lines.push(arm_line(
            "BD-006.05",
            &format!("liveness/G-SUB-02/{name}/honest"),
            &fx.digests(),
            true,
            &[],
            started,
        ));
    }
    write_log("liveness_g_sub_02_honest.jsonl", &lines);
}
