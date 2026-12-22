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
    let mut worker_meta = mk_meta(
        &["p-w"],
        &[
            mk_pkg("p-w", "fchem-fsim-worker", None),
            mk_pkg_at("p-wa", "asupersync", "/repo/.deps/asupersync/Cargo.toml"),
        ],
        &[
            ("p-w", vec![mk_edge("asupersync", "p-wa", &[None])]),
            ("p-wa", vec![]),
        ],
    );
    worker_meta.workspace_root = "/repo/workers/fsim-worker".to_owned();
    let mut deps_heads = BTreeMap::new();
    deps_heads.insert("asupersync".to_owned(), "bbbb2222".to_owned());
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
    let mut missing_worker_pin = input.clone();
    missing_worker_pin.workspaces[1]
        .deps_heads
        .remove("asupersync");
    assert!(
        evaluate(&missing_worker_pin)
            .findings
            .iter()
            .any(|f| f.rule == Rule::LockRevMismatch && f.subject == "asupersync")
    );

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
    let version = match name {
        "asupersync" => "0.7.0",
        "fsci-integrate" => "0.5.2",
        _ => "0.1.0",
    };
    format!(
        r#"{{"id":"{id}","name":"{name}","version":"{version}","source":null,"manifest_path":"{manifest_path}","dependencies":[],"targets":[{{"name":"{name}","kind":["lib"],"src_path":"{dir}/src/lib.rs"}}]}}"#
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
    let input = StackLockInput {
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
    };
    let honest = evaluate(&input);
    assert!(honest.is_ok(), "honest probe failed: {:?}", honest.findings);
    for fault in ["version", "duplicate", "other probe", "filename"] {
        let mut bad = input.clone();
        let meta = bad.workspaces[0].meta.as_mut().unwrap();
        let qty = meta.packages.get_mut("p-qty").unwrap();
        match fault {
            "version" => qty.version = "0.1.1".to_owned(),
            "duplicate" => {
                let duplicate = qty.clone();
                meta.packages.insert("p-other".to_owned(), duplicate);
            }
            "other probe" => meta.workspace_root = "/repo/probes/r003-thermochem".to_owned(),
            _ => qty.manifest_path.push_str(".bak"),
        }
        assert!(
            evaluate(&bad)
                .findings
                .iter()
                .any(|f| f.rule == Rule::LockRevMismatch && f.subject == "fs-qty"),
            "{fault}"
        );
    }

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

// Claim a fresh directory atomically. Even if a name repeats, never reuse
// another run's candidate history, local Cargo settings or probe records.
fn lock_fixture(label: &str) -> PathBuf {
    use std::{fs, time::SystemTime};
    let parent = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&parent).unwrap();
    let started = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = parent.join(format!("{label}-lock-{}-{started}", std::process::id()));
    fs::create_dir(&root).expect("exclusive lock fixture directory");
    root
}

#[test]
fn admission_aliases_share_one_check_and_annex_pins_are_enforced() {
    use std::fs;

    let root = lock_fixture("annex");
    let pin = "a".repeat(40);
    for dir in ["tests/admission-smoke", "annex"] {
        let ws = root.join(dir);
        fs::create_dir_all(&ws).unwrap();
        fs::write(ws.join("Cargo.toml"), "[workspace]\n").unwrap();
        fs::write(
            ws.join("Cargo.lock"),
            "version = 4\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        fs::write(ws.join("meta.json"), format!(r#"{{"workspace_root":"{}","target_directory":"target","workspace_members":[],"packages":[],"resolve":{{"nodes":[]}}}}"#, ws.display())).unwrap();
    }
    fs::write(
        root.join("franken-stack.lock"),
        STACK_TOML.replace("aaaa1111", &pin),
    )
    .unwrap();
    let check = |alias: &str| {
        let smoke = root.join("tests/admission-smoke/meta.json");
        let annex = root.join("annex/meta.json");
        let args = vec![
            "--json".into(),
            "--repo-root".into(),
            root.display().to_string(),
            "--metadata".into(),
            format!("{alias}={}", smoke.display()),
            "--metadata".into(),
            format!("annex={}", annex.display()),
        ];
        let mut out = Vec::new();
        let code = xtask::check_stack_lock::run_cli(&args, &mut out, &mut Vec::new()).unwrap();
        (code, String::from_utf8(out).unwrap())
    };
    let (code, honest) = check("harness");
    assert_eq!(code, 0, "{honest}");
    assert!(honest.contains(r#""workspaces":2"#), "{honest}");
    assert_eq!(check("smoke:admission"), (code, honest));
    let missing = xtask::check_stack_lock::run_cli(
        &[
            "--repo-root".into(),
            root.display().to_string(),
            "--base".into(),
            "0".repeat(40),
        ],
        &mut Vec::new(),
        &mut Vec::new(),
    )
    .unwrap_err();
    assert!(missing.contains("cannot compare"), "{missing}");
    let stale = "b".repeat(40);
    fs::write(
        root.join("annex/Cargo.lock"),
        format!(
            r#"version = 4
[[package]]
name = "fs-qty"
version = "0.1.0"
source = "git+https://github.com/Dicklesworthstone/frankensim?rev={stale}#{stale}"
"#
        ),
    )
    .unwrap();
    let (code, bad) = check("harness");
    assert_ne!(code, 0);
    assert!(bad.contains("annex") && bad.contains("fs-qty"), "{bad}");
}

#[test]
fn merge_checks_the_real_baseline_and_the_exported_lock_bytes() {
    use std::{fs, process::Command};

    let root = lock_fixture("merge");
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .current_dir(&root)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q", "-b", "main"]);
    let record = || {
        git(&["add", "--", "."]);
        git(&["commit", "--allow-empty", "-qm", "fixture"]);
        git(&["rev-parse", "HEAD"])
    };
    fs::write(root.join("franken-stack.lock"), STACK_TOML).unwrap();
    fs::write(root.join("upstream.lock"), "frankensim_rev\taaaa1111\n").unwrap();
    // Resolve a real locked registry dependency offline. Changing just the patch
    // version below still resolves, so only the comparison can detect the drift.
    let config = root.join(".cargo/config.toml");
    let settings = r#"[net]
offline = true
[source.crates-io]
replace-with = "fixture"
[source.fixture]
directory = "vendor"
"#;
    fs::create_dir_all(root.join(".cargo")).unwrap();
    fs::write(&config, settings).unwrap();
    for version in ["1.0.0", "1.0.1"] {
        let dep = root.join(format!("vendor/ordinary-{version}"));
        fs::create_dir_all(dep.join("src")).unwrap();
        fs::write(dep.join("src/lib.rs"), "").unwrap();
        fs::write(
            dep.join("Cargo.toml"),
            format!(
                "[package]\nname = \"ordinary\"\nversion = \"{version}\"\nedition = \"2024\"\n"
            ),
        )
        .unwrap();
        fs::write(
            dep.join(".cargo-checksum.json"),
            r#"{"files":{},"package":null}"#,
        )
        .unwrap();
    }
    let original = r#"version = 4
[[package]]
name = "app"
version = "0.1.0"
dependencies = ["ordinary"]
[[package]]
name = "ordinary"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#;
    let probe = root.join("probes/local");
    for ws in [&root, &probe] {
        fs::create_dir_all(ws.join("src")).unwrap();
        fs::write(ws.join("src/lib.rs"), "").unwrap();
        fs::write(
            ws.join("Cargo.toml"),
            "[workspace]\n[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nordinary = \"1\"\n",
        )
        .unwrap();
    }
    fs::write(probe.join("Cargo.lock"), original).unwrap();
    let incomplete = record();
    let lock = root.join("Cargo.lock");
    fs::write(&lock, original).unwrap();
    let base = record();
    let head = record();
    let run = |before: &str, candidate: &str, extra: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(&root)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .args(["check-stack-lock", "--base", before, "--git-rev", candidate])
            .args(extra)
            .output()
            .unwrap();
        (
            out.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        )
    };
    let check = |before: &str, candidate: &str| run(before, candidate, &[]);
    let (ok, message) = check(&base, &head);
    assert!(ok && message.contains("2 workspace(s)"), "{message}");
    let (ok, message) = run(&base, &head, &["--metadata", "main=meta.json"]);
    assert!(
        !ok && message.contains("requires live cargo metadata"),
        "{message}"
    );
    let (ok, message) = run(
        &base,
        &head,
        &["--hash-normal-inputs", ".", "--crates", "app"],
    );
    assert!(
        !ok && message.contains("cannot run a --git-rev"),
        "{message}"
    );
    for (before, candidate) in [(&base, &base), (&head, &base), (&"0".repeat(40), &head)] {
        assert!(!check(before, candidate).0);
    }
    assert!(
        check(&incomplete, &head)
            .1
            .contains("missing baseline Cargo.lock")
    );
    fs::write(&config, format!("{settings}# drift\n")).unwrap();
    assert!(
        check(&base, &head)
            .1
            .contains("changed candidate input .cargo/config.toml")
    );
    fs::write(&config, settings).unwrap();
    fs::write(&lock, original.replace("1.0.0", "1.0.1")).unwrap();
    assert!(check(&base, &head).1.contains("changed candidate input"));
    let changed = record();
    let (ok, message) = check(&base, &changed);
    assert!(
        !ok && message.contains("stack-lock/lock-drift") && !message.contains("stack-lock/format"),
        "{message}"
    );
    // Local-only files must not change the set of checks or the graph they see.
    fs::create_dir_all(root.join("probes/.cargo")).unwrap();
    fs::write(root.join("probes/.cargo/config"), "# inherited\n").unwrap();
    let (ok, message) = check(&base, &changed);
    assert!(
        !ok && message.contains("changed candidate input probes/.cargo/config"),
        "{message}"
    );
    let inherited = record();
    let (ok, message) = check(&changed, &inherited);
    assert!(ok && message.contains("2 workspace(s)"), "{message}");
    fs::write(probe.join("RETIRED.toml"), "retired = true\n").unwrap();
    let (ok, message) = check(&changed, &inherited);
    assert!(
        !ok && message.contains("changed candidate input probes/local/RETIRED.toml"),
        "{message}"
    );
    let retired = record();
    let (ok, message) = check(&inherited, &retired);
    assert!(ok && message.contains("1 workspace(s)"), "{message}");
}

#[test]
fn probe_manifest_must_belong_to_the_locked_package_in_the_actual_clone() {
    use std::{fs, process::Command};

    let root = lock_fixture("path").canonicalize().unwrap();
    let probe = root.join("probes/path-test");
    let clone = root.join(".deps/frankensim");
    fs::create_dir_all(&probe).unwrap();
    for name in ["fs-qty", "fs-ivl"] {
        let dir = clone.join("crates").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n"),
        )
        .unwrap();
    }
    let git = |args: &[&str]| {
        let result = Command::new("git")
            .current_dir(&clone)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        String::from_utf8(result.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-b", "main"]);
    git(&["add", "crates"]);
    git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "-m",
        "fixture",
    ]);
    let head = git(&["rev-parse", "HEAD"]);
    fs::write(
        root.join("franken-stack.lock"),
        STACK_TOML.replace("aaaa1111", &head),
    )
    .unwrap();
    fs::write(
        probe.join("Cargo.lock"),
        "version = 4\n[[package]]\nname = \"fs-qty\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    let check = |slot: &str, expected: Option<&str>| {
        let path = clone.join("crates").join(slot).join("Cargo.toml");
        let pkg = mk_pkg_at("qty", "fs-qty", path.to_str().unwrap());
        let meta = format!(
            r#"{{"workspace_root":"{}","target_directory":"target","workspace_members":[],"packages":[{pkg}],"resolve":{{"nodes":[]}}}}"#,
            probe.display()
        );
        fs::write(root.join("meta.json"), meta).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(&root)
            .env("GIT_DIR", root.join("outer-git"))
            .env("GIT_WORK_TREE", &root)
            .env("GIT_INDEX_FILE", root.join("outer-index"))
            .args([
                "check-stack-lock",
                "--metadata",
                "probe:path-test=meta.json",
                "--json",
            ])
            .output()
            .unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        assert_eq!(
            out.status.success(),
            expected.is_none(),
            "{text} {:?}",
            out.stderr
        );
        assert!(
            text.contains(expected.unwrap_or(r#""workspaces":1"#)),
            "{text}"
        );
    };
    check("fs-qty", None);
    check("fs-ivl", Some("tracked manifest"));
    // The pin and the genuine manifest still match in both dirty cases.
    fs::write(clone.join("extra"), "untracked").unwrap();
    check("fs-qty", Some("dirty working tree"));
    git(&["add", "extra"]);
    check("fs-qty", Some("dirty working tree"));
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

/// BD-027.19: stale lockfiles / failed `cargo metadata --locked` loads report their root cause
/// FIRST (before cascading path findings) while keeping all fail-closed findings visible and
/// clearly distinguishing metadata failure from a wrong `.deps/` HEAD or spoofed path.
#[test]
fn bd_027_19_stale_lock_metadata_error_reported_before_cascading_path_findings() {
    let probe_lock = br#"
version = 4
[[package]]
name = "fs-qty"
version = "0.1.0"
[[package]]
name = "asupersync"
version = "0.7.0"
"#;
    let mut good_heads = BTreeMap::new();
    good_heads.insert("frankensim".to_owned(), "aaaa1111".to_owned());
    good_heads.insert("asupersync".to_owned(), "bbbb2222".to_owned());

    // 1. Stale lockfile metadata failure: root-cause Rule::Format ("metadata") comes FIRST with
    //    explicit stale Cargo.lock attribution; cascading LockRevMismatch remains fail-closed AND
    //    cites "metadata load failed" rather than falsely blaming `.deps` HEAD.
    let stale_err =
        "cargo metadata --locked failed: the lock file Cargo.lock needs to be updated but --locked was passed";
    let stale_v = evaluate(&StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: Some("frankensim_rev\taaaa1111\n".to_owned()),
        workspaces: vec![WorkspaceLockInput {
            name: "probe:r003-thermochem".to_owned(),
            meta: Err(stale_err.to_owned()),
            lock_before: Some(probe_lock.to_vec()),
            lock_after: Some(probe_lock.to_vec()),
            base_lock: None,
            deps_heads: good_heads.clone(),
        }],
    });
    assert!(!stale_v.is_ok());
    let first = &stale_v.findings[0];
    assert_eq!(first.rule, Rule::Format);
    assert_eq!(first.subject, "metadata");
    assert!(
        first.detail.contains("stale Cargo.lock prevents locked metadata load"),
        "expected stale lock explanation first, got: {}",
        first.detail
    );
    let path_findings: Vec<_> = stale_v
        .findings
        .iter()
        .filter(|f| f.rule == Rule::LockRevMismatch)
        .collect();
    assert!(
        !path_findings.is_empty(),
        "fail-closed path findings must remain visible when metadata fails"
    );
    for pf in &path_findings {
        assert!(
            pf.detail.contains("metadata load failed") && pf.detail.contains("HEAD matches"),
            "cascading path finding should cite metadata root cause: {}",
            pf.detail
        );
    }

    // 2. Non-stale generic missing-graph metadata error gets distinct "metadata unavailable" wording.
    let missing_v = evaluate(&StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: Some("frankensim_rev\taaaa1111\n".to_owned()),
        workspaces: vec![WorkspaceLockInput {
            name: "probe:r004-abinitio".to_owned(),
            meta: Err("missing resolve graph".to_owned()),
            lock_before: Some(probe_lock.to_vec()),
            lock_after: Some(probe_lock.to_vec()),
            base_lock: None,
            deps_heads: good_heads.clone(),
        }],
    });
    assert_eq!(missing_v.findings[0].rule, Rule::Format);
    assert!(
        missing_v.findings[0]
            .detail
            .contains("metadata unavailable"),
        "expected distinct missing-graph explanation: {}",
        missing_v.findings[0].detail
    );

    // 3. Separate wrong pin alongside failed metadata STILL reports DepsHead + mismatch wording!
    let mut wrong_heads = good_heads.clone();
    wrong_heads.insert("frankensim".to_owned(), "deadbeef".to_owned());
    let wrong_pin_v = evaluate(&StackLockInput {
        stack_text: Ok(STACK_TOML.to_owned()),
        base_stack_text: None,
        bump_pr: false,
        upstream_lock: Some("frankensim_rev\taaaa1111\n".to_owned()),
        workspaces: vec![WorkspaceLockInput {
            name: "probe:r003-thermochem".to_owned(),
            meta: Err(stale_err.to_owned()),
            lock_before: Some(probe_lock.to_vec()),
            lock_after: Some(probe_lock.to_vec()),
            base_lock: None,
            deps_heads: wrong_heads,
        }],
    });
    assert!(wrong_pin_v.findings.iter().any(|f| f.rule == Rule::DepsHead));
    assert!(wrong_pin_v.findings.iter().any(|f| {
        f.rule == Rule::LockRevMismatch
            && f.subject == "fs-qty"
            && f.detail.contains("did not match the pin")
    }));
}

/// BD-027.19 property: permuting workspace discovery order keeps the failed workspace set and
/// finding keys invariant, and a single shared dependency change invalidates every consumer lock
/// missing that edge.
#[test]
fn bd_027_19_workspace_order_permutation_and_shared_edge_invalidation() {
    use std::collections::BTreeSet;

    let probe_lock = br#"
version = 4
[[package]]
name = "fs-qty"
version = "0.1.0"
[[package]]
name = "asupersync"
version = "0.7.0"
"#;
    let mut good_heads = BTreeMap::new();
    good_heads.insert("frankensim".to_owned(), "aaaa1111".to_owned());
    good_heads.insert("asupersync".to_owned(), "bbbb2222".to_owned());
    let mut bad_heads = good_heads.clone();
    bad_heads.insert("frankensim".to_owned(), "deadbeef".to_owned());

    let clean_meta = mk_meta(
        &["p-elem"],
        &[
            mk_pkg("p-elem", "fchem-elements", None),
            mk_pkg(
                "p-qty",
                "fs-qty",
                Some("git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa1111#aaaa1111"),
            ),
        ],
        &[
            ("p-elem", vec![mk_edge("fs_qty", "p-qty", &[None])]),
            ("p-qty", vec![]),
        ],
    );
    let clean_lock = br#"
version = 4
[[package]]
name = "fs-qty"
version = "0.1.0"
source = "git+https://github.com/Dicklesworthstone/frankensim?rev=aaaa1111#aaaa1111"
"#;

    let stale_err =
        "cargo metadata --locked failed: the lock file Cargo.lock needs to be updated but --locked was passed";
    let base_workspaces = vec![
        WorkspaceLockInput {
            name: "main".to_owned(),
            meta: Ok(clean_meta.clone()),
            lock_before: Some(clean_lock.to_vec()),
            lock_after: Some(clean_lock.to_vec()),
            base_lock: None,
            deps_heads: good_heads.clone(),
        },
        WorkspaceLockInput {
            name: "probe:r003-thermochem".to_owned(),
            meta: Err(stale_err.to_owned()),
            lock_before: Some(probe_lock.to_vec()),
            lock_after: Some(probe_lock.to_vec()),
            base_lock: None,
            deps_heads: good_heads.clone(),
        },
        WorkspaceLockInput {
            name: "probe:r004-abinitio".to_owned(),
            meta: Err(stale_err.to_owned()),
            lock_before: Some(probe_lock.to_vec()),
            lock_after: Some(probe_lock.to_vec()),
            base_lock: None,
            deps_heads: bad_heads,
        },
        WorkspaceLockInput {
            name: "annex".to_owned(),
            meta: Err("missing resolve graph".to_owned()),
            lock_before: Some(clean_lock.to_vec()),
            lock_after: Some(clean_lock.to_vec()),
            base_lock: None,
            deps_heads: good_heads.clone(),
        },
    ];

    let keys_of = |ws: Vec<WorkspaceLockInput>| -> BTreeSet<(String, String, String)> {
        let v = evaluate(&StackLockInput {
            stack_text: Ok(STACK_TOML.to_owned()),
            base_stack_text: None,
            bump_pr: false,
            upstream_lock: Some("frankensim_rev\taaaa1111\n".to_owned()),
            workspaces: ws,
        });
        assert!(!v.is_ok());
        v.findings
            .into_iter()
            .map(|f| (format!("{:?}", f.rule), f.workspace, f.subject))
            .collect()
    };

    let expected = keys_of(base_workspaces.clone());
    // All 3 broken consumers must appear in the failed workspace set, and `main` must not.
    let failed_ws: BTreeSet<&str> = expected.iter().map(|(_, w, _)| w.as_str()).collect();
    assert!(failed_ws.contains("probe:r003-thermochem"));
    assert!(failed_ws.contains("probe:r004-abinitio"));
    assert!(failed_ws.contains("annex"));
    assert!(!failed_ws.contains("main"));

    // All 24 permutations of the 4 workspaces produce the exact same finding-key set.
    let perms: [[usize; 4]; 24] = [
        [0, 1, 2, 3], [0, 1, 3, 2], [0, 2, 1, 3], [0, 2, 3, 1], [0, 3, 1, 2], [0, 3, 2, 1],
        [1, 0, 2, 3], [1, 0, 3, 2], [1, 2, 0, 3], [1, 2, 3, 0], [1, 3, 0, 2], [1, 3, 2, 0],
        [2, 0, 1, 3], [2, 0, 3, 1], [2, 1, 0, 3], [2, 1, 3, 0], [2, 3, 0, 1], [2, 3, 1, 0],
        [3, 0, 1, 2], [3, 0, 2, 1], [3, 1, 0, 2], [3, 1, 2, 0], [3, 2, 0, 1], [3, 2, 1, 0],
    ];
    for p in perms {
        let permuted = p.iter().map(|&i| base_workspaces[i].clone()).collect();
        assert_eq!(
            keys_of(permuted),
            expected,
            "workspace discovery order permutation {p:?} changed finding set"
        );
    }
}

/// BD-027.19 unit: verify probe config salt (`FRANKENSIM_DEPGRAPH_SALT`) and exact workspace-root
/// selection across all five active probes, plus nonzero CLI exit with stale-lock root cause
/// reported before cascading path findings on a scratch stale-lock fixture.
#[test]
fn bd_027_19_probe_config_salt_and_workspace_root_selection() {
    use std::collections::BTreeSet;
    use std::fs;
    use xtask::check_stack_lock::shared_rev::discover_admission_and_active_probes;
    use xtask::registry_toml::{TomlValue, parse_toml};

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let discovered = discover_admission_and_active_probes(&root);
    let by_name: BTreeMap<String, PathBuf> = discovered.into_iter().collect();

    let expected_salts = [
        ("r002-tierb", "franken-chemistry-r002-probe-v1"),
        ("r003-thermochem", "franken-chemistry-r003-thermochem-v1"),
        ("r004-abinitio", "franken-chemistry-r004-abinitio-v1"),
        ("r005-mlip-scout", "franken-chemistry-r005-mlip-scout-v1"),
    ];
    let mut seen_salts = BTreeSet::new();
    for (probe, expected_salt) in expected_salts {
        let key = format!("probe:{probe}");
        let ws_root = by_name
            .get(&key)
            .unwrap_or_else(|| panic!("missing discovered probe `{key}`"));
        assert_eq!(
            ws_root,
            &root.join("probes").join(probe),
            "unexpected workspace root for `{key}`"
        );
        let cfg_text = fs::read_to_string(ws_root.join(".cargo/config.toml"))
            .unwrap_or_else(|e| panic!("{probe}: missing .cargo/config.toml: {e}"));
        let parsed = parse_toml(&cfg_text).expect("valid probe .cargo/config.toml");
        let salt = parsed
            .get("env")
            .and_then(TomlValue::as_table)
            .and_then(|t| t.get("FRANKENSIM_DEPGRAPH_SALT"))
            .and_then(TomlValue::as_str)
            .unwrap_or_else(|| panic!("{probe}: missing env.FRANKENSIM_DEPGRAPH_SALT"));
        assert_eq!(salt, expected_salt, "{probe}: unexpected depgraph salt");
        assert!(
            seen_salts.insert(salt.to_owned()),
            "duplicate FRANKENSIM_DEPGRAPH_SALT `{salt}`"
        );
    }

    // Std-only W7 pilot is discovered at its own root and has no frankensim path dependency.
    let w7_root = by_name
        .get("probe:w7-md-pilot")
        .expect("missing discovered probe:w7-md-pilot");
    assert_eq!(w7_root, &root.join("probes/w7-md-pilot"));
    let w7_manifest = fs::read_to_string(w7_root.join("Cargo.toml")).unwrap();
    assert!(
        !w7_manifest.contains(".deps/frankensim"),
        "std-only w7-md-pilot must not depend on .deps/frankensim"
    );
    assert_eq!(
        by_name.get("smoke:admission"),
        Some(&root.join("tests/admission-smoke"))
    );

    // Scratch CLI run with an actually stale Cargo.lock must exit nonzero and print the
    // root-cause `stack-lock/format` finding BEFORE any cascading `stack-lock/lock-rev-mismatch`.
    let scratch = lock_fixture("bd027-19-stale-cli");
    fs::write(scratch.join("franken-stack.lock"), STACK_TOML).unwrap();
    fs::create_dir_all(scratch.join("src")).unwrap();
    fs::write(scratch.join("src/lib.rs"), "").unwrap();
    fs::create_dir_all(scratch.join("dep/src")).unwrap();
    fs::write(scratch.join("dep/src/lib.rs"), "").unwrap();
    fs::write(
        scratch.join("dep/Cargo.toml"),
        "[package]\nname = \"extra-dep\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(
        scratch.join("Cargo.toml"),
        "[workspace]\n[package]\nname = \"stale-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nextra-dep = { path = \"dep\" }\n",
    )
    .unwrap();
    // Stale lock omits `extra-dep` and carries a path-only `fs-qty` entry that would otherwise cascade.
    fs::write(
        scratch.join("Cargo.lock"),
        "version = 4\n[[package]]\nname = \"stale-root\"\nversion = \"0.1.0\"\n[[package]]\nname = \"fs-qty\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    let mut out = Vec::new();
    let code = xtask::check_stack_lock::run_cli(
        &[
            "--json".into(),
            "--repo-root".into(),
            scratch.display().to_string(),
        ],
        &mut out,
        &mut Vec::new(),
    )
    .expect("run_cli returns exit code on findings");
    let json_out = String::from_utf8(out).unwrap();
    assert_ne!(code, 0, "stale Cargo.lock CLI check must exit nonzero: {json_out}");
    let fmt_pos = json_out
        .find("stack-lock/format")
        .unwrap_or_else(|| panic!("missing root-cause stack-lock/format: {json_out}"));
    let rev_pos = json_out
        .find("stack-lock/lock-rev-mismatch")
        .unwrap_or_else(|| panic!("missing fail-closed cascading lock-rev-mismatch: {json_out}"));
    assert!(
        fmt_pos < rev_pos,
        "stale-lock root cause must appear before cascading path finding: {json_out}"
    );
    assert!(
        json_out.contains("stale Cargo.lock prevents locked metadata load"),
        "expected stale Cargo.lock explanation in JSON output: {json_out}"
    );
}
