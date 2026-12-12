//! BD-020 (G-SUB-03, G-SUB-10, G-SUB-105): `xtask check-stack-lock` planted and honest arms.

use std::collections::BTreeMap;
use std::path::PathBuf;

use xtask::check_stack_lock::eval::{Rule, evaluate};
use xtask::check_stack_lock::{StackLockInput, WorkspaceLockInput};
use xtask::check_substrate::meta::SubMeta;

const STACK_TOML: &str = r#"
schema_version = 1
taken_on = "2026-12-03"
toolchain = "nightly-2026-08-31"

[[foundation]]
id = "FD-01"
name = "frankensim"
crates = ["fs-qty", "fs-blake3"]
posture = "consume"
tier = "A"
workspaces = ["main"]
source = "git+https://github.com/Dicklesworthstone/frankensim"
rev = "aaaa1111"
confined_to = ["fchem-elements", "fchem-formula", "fchem-admit"]
crate_confinement = { "fs-qty" = ["fchem-elements", "fchem-formula"] }

[[foundation]]
id = "FD-04"
name = "frankensim"
crates = ["fs-thermochem"]
posture = "consume"
tier = "A-volatile"
workspaces = []
confined_to = ["fchem-thermo-bridge"]

[[foundation]]
id = "FD-15"
name = "frankensim"
crates = ["fs-mms"]
posture = "oracle"
tier = "dev"
workspaces = ["main"]
source = "git+https://github.com/Dicklesworthstone/frankensim"
rev = "aaaa1111"
confined_to = ["fchem-vv"]
dev_only = true

[[foundation]]
id = "FD-16"
name = "asupersync"
crates = ["asupersync"]
posture = "consume"
tier = "runtime"
workspaces = ["main", "worker"]
source = "git+https://github.com/Dicklesworthstone/asupersync"
worker_source = "path:.deps/asupersync"
rev = "bbbb2222"
confined_to = ["fchem-runtime"]
worker_confined_to = ["fchem-fsim-worker"]

[[foundation]]
id = "FD-19"
name = "frankenscipy"
crates = ["fsci-integrate"]
posture = "consume"
tier = "suite"
workspaces = ["main"]
source = "git+https://github.com/Dicklesworthstone/frankenscipy"
rev = "cccc3333"
confined_to = ["fchem-rung-md", "fchem-process"]
dev_confined_to = { "fsci-integrate" = ["fchem-process"] }

[[foundation]]
id = "FD-20"
name = "franken_networkx"
crates = ["fnx-algorithms"]
posture = "consume"
tier = "suite"
workspaces = ["main"]
source = "git+https://github.com/Dicklesworthstone/franken_networkx"
rev = "dddd4444"
confined_to = ["fchem-molgraph"]

[production_gate]
forbidden_packages = ["tokio"]
"#;

fn mk_pkg(id: &str, name: &str, src: Option<&str>) -> String {
    let src_json = match src {
        Some(s) => format!("\"{s}\""),
        None => "null".to_owned(),
    };
    format!(
        r#"{{"id":"{id}","name":"{name}","version":"0.1.0","source":{src_json},"manifest_path":"/repo/{name}/Cargo.toml","dependencies":[],"targets":[{{"name":"{name}","kind":["lib"],"src_path":"/repo/{name}/src/lib.rs"}}]}}"#
    )
}

fn mk_edge(name: &str, pkg_id: &str, kinds: &[Option<&str>]) -> String {
    let ks: Vec<String> = kinds
        .iter()
        .map(|k| match k {
            Some(s) => format!(r#"{{"kind":"{s}","target":null}}"#),
            None => r#"{"kind":null,"target":null}"#.to_owned(),
        })
        .collect();
    format!(
        r#"{{"name":"{name}","pkg":"{pkg_id}","dep_kinds":[{}]}}"#,
        ks.join(",")
    )
}

fn mk_meta(members: &[&str], pkgs: &[String], nodes: &[(&str, Vec<String>)]) -> SubMeta {
    let ms: Vec<String> = members.iter().map(|m| format!("\"{m}\"")).collect();
    let ns: Vec<String> = nodes
        .iter()
        .map(|(id, es)| format!(r#"{{"id":"{id}","deps":[{}]}}"#, es.join(",")))
        .collect();
    let json = format!(
        r#"{{"workspace_root":"/repo","target_directory":"/repo/target","workspace_members":[{}],"packages":[{}],"resolve":{{"nodes":[{}]}}"#,
        ms.join(","),
        pkgs.join(","),
        ns.join(",")
    );
    let full = format!("{json}}}");
    SubMeta::parse(&full).expect("valid synthetic SubMeta")
}

#[test]
fn g_sub_03_honest_transitive_chains_and_live_repo_pass() {
    let lock = r#"
version = 4
[[package]]
name = "fs-qty"
version = "0.1.0"
source = "git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa1111#aaaa1111"
[[package]]
name = "fs-mms"
version = "0.1.0"
source = "git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa1111#aaaa1111"
[[package]]
name = "asupersync"
version = "0.7.0"
source = "git+https://github.com/Dicklesworthstone/asupersync?rev=bbbb2222#bbbb2222"
[[package]]
name = "fsci-integrate"
version = "0.5.2"
source = "git+https://github.com/Dicklesworthstone/frankenscipy?rev=cccc3333#cccc3333"
[[package]]
name = "fnx-algorithms"
version = "0.4.1"
source = "git+https://github.com/Dicklesworthstone/franken_networkx?rev=dddd4444#dddd4444"
"#;
    let worker_lock = r#"
version = 4
[[package]]
name = "asupersync"
version = "0.7.0"
"#;
    // Transitive chains:
    // - fchem-polymer -> fchem-molgraph -> fnx-algorithms
    // - fchem-vv -> fchem-runtime -> asupersync
    // - fchem-vv -> fs-mms (dev), fchem-process -> fsci-integrate (dev)
    let pkgs = vec![
        mk_pkg("p-poly", "fchem-polymer", None),
        mk_pkg("p-mol", "fchem-molgraph", None),
        mk_pkg("p-vv", "fchem-vv", None),
        mk_pkg("p-rt", "fchem-runtime", None),
        mk_pkg("p-proc", "fchem-process", None),
        mk_pkg("p-form", "fchem-formula", None),
        mk_pkg(
            "p-qty",
            "fs-qty",
            Some("git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa1111#aaaa1111"),
        ),
        mk_pkg(
            "p-mms",
            "fs-mms",
            Some("git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa1111#aaaa1111"),
        ),
        mk_pkg(
            "p-asu",
            "asupersync",
            Some("git+https://github.com/Dicklesworthstone/asupersync?rev=bbbb2222#bbbb2222"),
        ),
        mk_pkg(
            "p-fsci",
            "fsci-integrate",
            Some("git+https://github.com/Dicklesworthstone/frankenscipy?rev=cccc3333#cccc3333"),
        ),
        mk_pkg(
            "p-fnx",
            "fnx-algorithms",
            Some("git+https://github.com/Dicklesworthstone/franken_networkx?rev=dddd4444#dddd4444"),
        ),
    ];
    let nodes = vec![
        ("p-poly", vec![mk_edge("fchem_molgraph", "p-mol", &[None])]),
        ("p-mol", vec![mk_edge("fnx_algorithms", "p-fnx", &[None])]),
        (
            "p-vv",
            vec![
                mk_edge("fchem_runtime", "p-rt", &[None]),
                mk_edge("fs_mms", "p-mms", &[Some("dev")]),
            ],
        ),
        ("p-rt", vec![mk_edge("asupersync", "p-asu", &[None])]),
        (
            "p-proc",
            vec![mk_edge("fsci_integrate", "p-fsci", &[Some("dev")])],
        ),
        ("p-form", vec![mk_edge("fs_qty", "p-qty", &[None])]),
        ("p-qty", vec![]),
        ("p-mms", vec![]),
        ("p-asu", vec![]),
        ("p-fsci", vec![]),
        ("p-fnx", vec![]),
    ];
    let main_meta = mk_meta(
        &["p-poly", "p-mol", "p-vv", "p-rt", "p-proc", "p-form"],
        &pkgs,
        &nodes,
    );
    let worker_meta = mk_meta(
        &["p-w"],
        &[
            mk_pkg("p-w", "fchem-fsim-worker", None),
            mk_pkg("p-wa", "asupersync", None),
        ],
        &[
            ("p-w", vec![mk_edge("asupersync", "p-wa", &[None])]),
            ("p-wa", vec![]),
        ],
    );
    let mut deps_heads = BTreeMap::new();
    deps_heads.insert("frankensim".to_owned(), "aaaa1111".to_owned());

    let input = StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: Some(STACK_TOML.to_owned()),
        bump_pr: false,
        upstream_lock: Some("frankensim_rev\taaaa1111\n".to_owned()),
        workspaces: vec![
            WorkspaceLockInput {
                name: "main".to_owned(),
                meta: Ok(main_meta),
                lock_before: Some(lock.as_bytes().to_vec()),
                lock_after: Some(lock.as_bytes().to_vec()),
                base_lock: Some(lock.as_bytes().to_vec()),
                deps_heads: deps_heads.clone(),
            },
            WorkspaceLockInput {
                name: "worker".to_owned(),
                meta: Ok(worker_meta),
                lock_before: Some(worker_lock.as_bytes().to_vec()),
                lock_after: Some(worker_lock.as_bytes().to_vec()),
                base_lock: Some(worker_lock.as_bytes().to_vec()),
                deps_heads,
            },
        ],
    };
    let v = evaluate(&input);
    assert!(v.is_ok(), "unexpected findings: {:?}", v.findings);

    // Also verify committed root franken-stack.lock + upstream.lock + Cargo.lock parse cleanly.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let live_stack = std::fs::read_to_string(root.join("franken-stack.lock")).unwrap();
    let live_lock = std::fs::read(root.join("Cargo.lock")).unwrap();
    let live_up = std::fs::read_to_string(root.join("upstream.lock")).unwrap();
    let live_meta = xtask::check_stack_lock::parse_stack_manifest(&live_stack).unwrap();
    assert!(!live_meta.rows.is_empty());
    let live_v = evaluate(&StackLockInput {
        stack_text: Ok(live_stack.clone()),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: Some(live_up),
        workspaces: vec![WorkspaceLockInput {
            name: "main".to_owned(),
            meta: Ok(mk_meta(&[], &[], &[])),
            lock_before: Some(live_lock.clone()),
            lock_after: Some(live_lock),
            base_lock: None,
            deps_heads: BTreeMap::new(),
        }],
    });
    assert!(live_v.is_ok(), "live files failed: {:?}", live_v.findings);

    // Also confirm committed franken-stack.lock FD-19 dev_confined_to rejects normal fchem-process -> fsci-integrate.
    let bad_fd19_meta = mk_meta(
        &["p-proc"],
        &[
            mk_pkg("p-proc", "fchem-process", None),
            mk_pkg("p-fsci", "fsci-integrate", None),
        ],
        &[
            ("p-proc", vec![mk_edge("fsci_integrate", "p-fsci", &[None])]),
            ("p-fsci", vec![]),
        ],
    );
    let fd19_v = evaluate(&StackLockInput {
        stack_text: Ok(live_stack),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: None,
        workspaces: vec![WorkspaceLockInput {
            name: "main".to_owned(),
            meta: Ok(bad_fd19_meta),
            lock_before: Some(
                b"version = 4\n[[package]]\nname = \"root\"\nversion = \"0.1.0\"\n".to_vec(),
            ),
            lock_after: Some(
                b"version = 4\n[[package]]\nname = \"root\"\nversion = \"0.1.0\"\n".to_vec(),
            ),
            base_lock: None,
            deps_heads: BTreeMap::new(),
        }],
    });
    assert!(
        fd19_v.findings.iter().any(|f| f.rule == Rule::Confinement),
        "FD-19 normal edge must fail confinement: {:?}",
        fd19_v.findings
    );
}

#[test]
fn g_sub_03_planted_rev_mismatch_confinement_and_revless_fail() {
    // 1. Planted confinement breach: fchem-admit directly naming fs-qty, plus PD-143 (normal fsci-integrate in fchem-process),
    // plus FD-15 normal dependency, plus rev-less FD-04 source, plus worker git-sourced asupersync,
    // plus shared-rev drift & upstream.lock & .deps head mismatch & --locked rewrite & unpinned lock drift.
    let bad_lock = r#"
version = 4
[[package]]
name = "fs-qty"
version = "0.1.0"
source = "git+https://github.com/Dicklesworthstone/frankensim?rev=deadbee#deadbee"
[[package]]
name = "fs-obs"
version = "0.1.0"
source = "git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa11110#aaaa11110"
[[package]]
name = "fs-thermochem"
version = "0.1.0"
source = "git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa1111#aaaa1111"
"#;
    let bad_worker_lock = r#"
version = 4
[[package]]
name = "asupersync"
version = "0.7.0"
source = "git+https://github.com/Dicklesworthstone/asupersync?rev=99999999#99999999"
"#;
    let main_meta = mk_meta(
        &["p-adm", "p-proc", "p-vv"],
        &[
            mk_pkg("p-adm", "fchem-admit", None),
            mk_pkg("p-proc", "fchem-process", None),
            mk_pkg("p-vv", "fchem-vv", None),
            mk_pkg(
                "p-qty",
                "fs-qty",
                Some("git+https://github.com/Dicklesworthstone/frankensim?rev=deadbeef#deadbeef"),
            ),
            mk_pkg(
                "p-fsci",
                "fsci-integrate",
                Some("git+https://github.com/Dicklesworthstone/frankenscipy?rev=cccc3333#cccc3333"),
            ),
            mk_pkg(
                "p-mms",
                "fs-mms",
                Some("git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa1111#aaaa1111"),
            ),
        ],
        &[
            ("p-adm", vec![mk_edge("fs_qty", "p-qty", &[None])]),
            ("p-proc", vec![mk_edge("fsci_integrate", "p-fsci", &[None])]),
            ("p-vv", vec![mk_edge("fs_mms", "p-mms", &[None])]),
            ("p-qty", vec![]),
            ("p-fsci", vec![]),
            ("p-mms", vec![]),
        ],
    );
    let mut deps_heads = BTreeMap::new();
    deps_heads.insert("frankensim".to_owned(), "badhead".to_owned());
    let base_lock = r#"
version = 4
[[package]]
name = "fs-qty"
version = "0.1.0"
source = "git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa1111#aaaa1111"
"#;
    let v = evaluate(&StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: Some(STACK_TOML.to_owned()),
        bump_pr: false,
        upstream_lock: Some("frankensim_rev\twrongrev\n".to_owned()),
        workspaces: vec![
            WorkspaceLockInput {
                name: "main".to_owned(),
                meta: Ok(main_meta),
                lock_before: Some(bad_lock.as_bytes().to_vec()),
                lock_after: Some(bad_lock.as_bytes().to_vec()),
                base_lock: Some(base_lock.as_bytes().to_vec()),
                deps_heads,
            },
            WorkspaceLockInput {
                name: "worker".to_owned(),
                meta: Ok(mk_meta(&[], &[], &[])),
                lock_before: Some(bad_worker_lock.as_bytes().to_vec()),
                lock_after: Some(bad_worker_lock.as_bytes().to_vec()),
                base_lock: None,
                deps_heads: BTreeMap::new(),
            },
            WorkspaceLockInput {
                name: "harness".to_owned(),
                meta: Ok(mk_meta(&[], &[], &[])),
                lock_before: Some(b"a".to_vec()),
                lock_after: Some(b"b".to_vec()),
                base_lock: None,
                deps_heads: BTreeMap::new(),
            },
        ],
    });
    for expected_rule in [
        Rule::LockRevMismatch,
        Rule::RevLessSource,
        Rule::SharedRevDrift,
        Rule::Confinement,
        Rule::LockDrift,
        Rule::LockChanged,
        Rule::UpstreamLock,
        Rule::DepsHead,
    ] {
        assert!(
            v.findings.iter().any(|f| f.rule == expected_rule),
            "missing planted rule {expected_rule:?} in {:?}",
            v.findings
        );
    }
}

fn mk_pkg_at(id: &str, name: &str, manifest_path: &str) -> String {
    let dir = manifest_path.rsplit_once('/').map_or("", |(d, _)| d);
    format!(
        r#"{{"id":"{id}","name":"{name}","version":"0.1.0","source":null,"manifest_path":"{manifest_path}","dependencies":[],"targets":[{{"name":"{name}","kind":["lib"],"src_path":"{dir}/src/lib.rs"}}]}}"#
    )
}

fn mk_meta_at(ws_root: &str, pkgs: &[String]) -> SubMeta {
    let json = format!(
        r#"{{"workspace_root":"{ws_root}","target_directory":"{ws_root}/target","workspace_members":[],"packages":[{}],"resolve":{{"nodes":[]}}}}"#,
        pkgs.join(","),
    );
    SubMeta::parse(&json).expect("valid synthetic SubMeta")
}

#[test]
fn g_sub_03_probe_deps_path_honest_and_planted_arms() {
    let probe_lock = br#"
version = 4
[[package]]
name = "fs-qty"
version = "0.1.0"
[[package]]
name = "asupersync"
version = "0.7.0"
"#;
    let honest_pkgs = vec![
        mk_pkg_at(
            "p-qty",
            "fs-qty",
            "/repo/.deps/frankensim/crates/fs-qty/Cargo.toml",
        ),
        mk_pkg_at("p-asu", "asupersync", "/repo/.deps/asupersync/Cargo.toml"),
    ];
    let mut good_heads = BTreeMap::new();
    good_heads.insert("frankensim".to_owned(), "aaaa1111".to_owned());
    good_heads.insert("asupersync".to_owned(), "bbbb2222".to_owned());

    // 1. Honest probe resolving via pinned .deps/ clones passes.
    let honest = evaluate(&StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: Some("frankensim_rev\taaaa1111\n".to_owned()),
        workspaces: vec![WorkspaceLockInput {
            name: "probe:r002-tierb".to_owned(),
            meta: Ok(mk_meta_at("/repo/probes/r002-tierb", &honest_pkgs)),
            lock_before: Some(probe_lock.to_vec()),
            lock_after: Some(probe_lock.to_vec()),
            base_lock: None,
            deps_heads: good_heads.clone(),
        }],
    });
    assert!(honest.is_ok(), "honest probe failed: {:?}", honest.findings);

    // 2. Planted: missing .deps HEAD fails closed with LockRevMismatch.
    let missing_head = evaluate(&StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: None,
        workspaces: vec![WorkspaceLockInput {
            name: "probe:r002-tierb".to_owned(),
            meta: Ok(mk_meta_at("/repo/probes/r002-tierb", &honest_pkgs)),
            lock_before: Some(probe_lock.to_vec()),
            lock_after: Some(probe_lock.to_vec()),
            base_lock: None,
            deps_heads: BTreeMap::new(),
        }],
    });
    assert!(
        missing_head
            .findings
            .iter()
            .any(|f| f.rule == Rule::LockRevMismatch),
        "missing .deps HEAD must fail: {:?}",
        missing_head.findings
    );

    // 3. Planted: wrong .deps HEAD fails with both DepsHead and LockRevMismatch.
    let mut bad_heads = good_heads.clone();
    bad_heads.insert("frankensim".to_owned(), "deadbeef".to_owned());
    let wrong_head = evaluate(&StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: None,
        workspaces: vec![WorkspaceLockInput {
            name: "probe:r002-tierb".to_owned(),
            meta: Ok(mk_meta_at("/repo/probes/r002-tierb", &honest_pkgs)),
            lock_before: Some(probe_lock.to_vec()),
            lock_after: Some(probe_lock.to_vec()),
            base_lock: None,
            deps_heads: bad_heads,
        }],
    });
    assert!(
        wrong_head.findings.iter().any(|f| f.rule == Rule::DepsHead)
            && wrong_head
                .findings
                .iter()
                .any(|f| f.rule == Rule::LockRevMismatch),
        "wrong .deps HEAD must emit DepsHead + LockRevMismatch: {:?}",
        wrong_head.findings
    );

    // 4. Planted: spoofed path outside .deps/<repo> (and `..` traversal) rejected despite valid HEADs.
    for spoof_path in [
        "/repo/evil/asupersync/Cargo.toml",
        "/repo/.deps/asupersync/../evil/Cargo.toml",
    ] {
        let spoof_pkgs = vec![
            mk_pkg_at(
                "p-qty",
                "fs-qty",
                "/repo/.deps/frankensim/crates/fs-qty/Cargo.toml",
            ),
            mk_pkg_at("p-asu", "asupersync", spoof_path),
        ];
        let spoof = evaluate(&StackLockInput {
            stack_text: Ok(STACK_TOML.to_owned()),
            base_stack_text: None,
            bump_pr: false,
            upstream_lock: None,
            workspaces: vec![WorkspaceLockInput {
                name: "probe:r002-tierb".to_owned(),
                meta: Ok(mk_meta_at("/repo/probes/r002-tierb", &spoof_pkgs)),
                lock_before: Some(probe_lock.to_vec()),
                lock_after: Some(probe_lock.to_vec()),
                base_lock: None,
                deps_heads: good_heads.clone(),
            }],
        });
        assert!(
            spoof
                .findings
                .iter()
                .any(|f| f.rule == Rule::LockRevMismatch && f.subject == "asupersync"),
            "spoofed path `{spoof_path}` must fail LockRevMismatch: {:?}",
            spoof.findings
        );
    }

    // 5. Planted: `main` workspace must NEVER accept path-sourced pinned crates even with matching .deps HEADs.
    let main_path = evaluate(&StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: None,
        workspaces: vec![WorkspaceLockInput {
            name: "main".to_owned(),
            meta: Ok(mk_meta_at("/repo", &honest_pkgs)),
            lock_before: Some(probe_lock.to_vec()),
            lock_after: Some(probe_lock.to_vec()),
            base_lock: None,
            deps_heads: good_heads,
        }],
    });
    assert!(
        main_path
            .findings
            .iter()
            .any(|f| f.rule == Rule::LockRevMismatch),
        "`main` path-sourced FD row must still fail: {:?}",
        main_path.findings
    );
}

#[test]
fn g_sub_03_probe_fchem_member_exempt_from_main_confinement_not_rev_pin() {
    let probe_lock = br#"
version = 4
[[package]]
name = "fs-qty"
version = "0.1.0"
[[package]]
name = "fsci-integrate"
version = "0.5.2"
"#;
    let probe_pkgs = [
        mk_pkg_at(
            "p-oed",
            "fchem-oed-probe",
            "/repo/probes/r003-thermochem/crates/fchem-oed-probe/Cargo.toml",
        ),
        mk_pkg_at(
            "p-qty",
            "fs-qty",
            "/repo/.deps/frankensim/crates/fs-qty/Cargo.toml",
        ),
        mk_pkg_at(
            "p-fsci",
            "fsci-integrate",
            "/repo/.deps/frankenscipy/crates/fsci-integrate/Cargo.toml",
        ),
    ];
    let probe_nodes = [
        (
            "p-oed",
            vec![
                mk_edge("fs_qty", "p-qty", &[None]),
                mk_edge("fsci_integrate", "p-fsci", &[None]),
            ],
        ),
        ("p-qty", vec![]),
        ("p-fsci", vec![]),
    ];
    let probe_meta = SubMeta::parse(&format!(
        r#"{{"workspace_root":"/repo/probes/r003-thermochem","target_directory":"/repo/probes/r003-thermochem/target","workspace_members":["p-oed"],"packages":[{}],"resolve":{{"nodes":[{}]}}}}"#,
        probe_pkgs.join(","),
        probe_nodes
            .iter()
            .map(|(id, es)| format!(r#"{{"id":"{id}","deps":[{}]}}"#, es.join(",")))
            .collect::<Vec<_>>()
            .join(",")
    ))
    .expect("valid probe SubMeta");

    let mut good_heads = BTreeMap::new();
    good_heads.insert("frankensim".to_owned(), "aaaa1111".to_owned());
    good_heads.insert("frankenscipy".to_owned(), "cccc3333".to_owned());

    // 1. Honest: off-graph probe member named `fchem-oed-probe` is exempt from `main` confinement
    // when its `.deps/` path pins match `franken-stack.lock`.
    let honest = evaluate(&StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: Some("frankensim_rev\taaaa1111\n".to_owned()),
        workspaces: vec![WorkspaceLockInput {
            name: "probe:r003-thermochem".to_owned(),
            meta: Ok(probe_meta.clone()),
            lock_before: Some(probe_lock.to_vec()),
            lock_after: Some(probe_lock.to_vec()),
            base_lock: None,
            deps_heads: good_heads.clone(),
        }],
    });
    assert!(
        honest.is_ok(),
        "off-graph probe `fchem-oed-probe` with valid .deps pins must pass: {:?}",
        honest.findings
    );

    // 2. Planted: the same `fchem-oed-probe -> fs-qty` edge inside `main` MUST still fail Confinement.
    let main_meta = mk_meta(
        &["p-oed"],
        &[
            mk_pkg("p-oed", "fchem-oed-probe", None),
            mk_pkg(
                "p-qty",
                "fs-qty",
                Some("git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa1111#aaaa1111"),
            ),
        ],
        &[
            ("p-oed", vec![mk_edge("fs_qty", "p-qty", &[None])]),
            ("p-qty", vec![]),
        ],
    );
    let main_lock = br#"
version = 4
[[package]]
name = "fs-qty"
version = "0.1.0"
source = "git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa1111#aaaa1111"
"#;
    let main_breach = evaluate(&StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: None,
        workspaces: vec![WorkspaceLockInput {
            name: "main".to_owned(),
            meta: Ok(main_meta),
            lock_before: Some(main_lock.to_vec()),
            lock_after: Some(main_lock.to_vec()),
            base_lock: None,
            deps_heads: good_heads,
        }],
    });
    assert!(
        main_breach
            .findings
            .iter()
            .any(|f| f.rule == Rule::Confinement && f.subject == "fchem-oed-probe -> fs-qty"),
        "`main` workspace crate `fchem-oed-probe` must still fail confinement: {:?}",
        main_breach.findings
    );

    // 3. Planted: rev mismatch on `probe:r003-thermochem` still fails DepsHead + LockRevMismatch.
    let mut bad_heads = BTreeMap::new();
    bad_heads.insert("frankensim".to_owned(), "deadbeef".to_owned());
    bad_heads.insert("frankenscipy".to_owned(), "cccc3333".to_owned());
    let rev_breach = evaluate(&StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: None,
        workspaces: vec![WorkspaceLockInput {
            name: "probe:r003-thermochem".to_owned(),
            meta: Ok(probe_meta),
            lock_before: Some(probe_lock.to_vec()),
            lock_after: Some(probe_lock.to_vec()),
            base_lock: None,
            deps_heads: bad_heads,
        }],
    });
    assert!(
        rev_breach.findings.iter().any(|f| f.rule == Rule::DepsHead)
            && rev_breach
                .findings
                .iter()
                .any(|f| f.rule == Rule::LockRevMismatch),
        "probe rev mismatch must still fail closed: {:?}",
        rev_breach.findings
    );
}

/// BD-027.18. These consumers live outside the main workspace, so a root
/// build can stay green after a dependency was added to a shared crate.
#[test]
fn standalone_locks_follow_shared_production_edges() {
    use std::path::Path;
    use std::time::Instant;
    use xtask::check_stack_lock::parse_upstream_frankensim_rev;
    use xtask::journey::{
        b3::digest,
        run_log::{RunLine, emit},
    };
    use xtask::registry_toml::{TomlValue, parse_toml};

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let pin = std::fs::read_to_string(root.join("upstream.lock")).unwrap();
    let rev = parse_upstream_frankensim_rev(&pin).unwrap();
    let git = format!("git+https://github.com/Dicklesworthstone/frankensim?rev={rev}#{rev}");
    let mut lines = Vec::new();
    for dir in ["annex", "probes/r003-thermochem", "probes/r004-abinitio"] {
        let started = Instant::now();
        let lock = std::fs::read_to_string(root.join(dir).join("Cargo.lock")).unwrap();
        let parsed = parse_toml(&lock).unwrap();
        let packages = parsed["package"].as_array().unwrap();
        let package = |name: &str| {
            let mut hits = packages
                .iter()
                .filter_map(TomlValue::as_table)
                .filter(|p| p["name"].as_str() == Some(name));
            let p = hits
                .next()
                .unwrap_or_else(|| panic!("{dir}: missing {name}"));
            assert!(hits.next().is_none(), "{dir}: ambiguous {name}");
            p
        };
        let mut line = RunLine::check("BD-027.18", format!("shared-edges/{dir}"), started)
            .input("lock", digest(lock.as_bytes()))
            .input("pins", digest(pin.as_bytes()));
        for (krate, deps) in [
            ("fchem-claim", &["fs-math"][..]),
            ("fchem-registry", &["fs-evidence", "fs-qty"][..]),
        ] {
            let manifest =
                std::fs::read_to_string(root.join("crates").join(krate).join("Cargo.toml"))
                    .unwrap();
            line = line.input(krate, digest(manifest.as_bytes()));
            let source = parse_toml(&manifest).unwrap();
            let normal = source["dependencies"].as_table().unwrap();
            let edges = package(krate)["dependencies"].as_array().unwrap();
            for &dep in deps {
                assert!(
                    normal.contains_key(dep),
                    "{krate}: {dep} not a production dependency"
                );
                assert!(
                    edges.iter().any(|d| d.as_str() == Some(dep)),
                    "{dir}: {krate} missing {dep}"
                );
                // Only the probes patch these packages to the verified .deps checkout.
                assert_eq!(
                    package(dep).get("source").and_then(TomlValue::as_str),
                    (dir == "annex").then_some(git.as_str()),
                    "{dir}: wrong source for {dep}"
                );
            }
        }
        lines.push(line.outcome("PASS").render().unwrap());
    }
    emit(
        Path::new(env!("CARGO_TARGET_TMPDIR")),
        "standalone_edges.jsonl",
        &lines,
    )
    .unwrap();
}
