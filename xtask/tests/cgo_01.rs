//! G-VV-CGO-01, dev-only Franken oracles (plan §48.11; INV-VV-03; FD-15; OPEN-VV-02, OPEN-VV-11; BD-061.01, BD-061.02,
//! BD-061.06): `cargo xtask check-oracles` over dependency data and `registries/oracles.toml`.
//!
//! Planted PD-60: a crate that links franken_networkx's `fnx-algorithms` at runtime names it as the oracle of its own
//! canonical-identity path (directly, and through another member), and the check flags it. Honest: frankenscipy's
//! `fsci-integrate` and franken_networkx's `fnx-algorithms` as noted dev-dependencies of crates that never link them at
//! runtime pass. Unit cases: an external dev-dependency without its note fails, a stale note fails, an FD-15 crate in
//! `[dependencies]` fails, frankensympy as an oracle fails (OPEN-VV-02). The real workspace passes from its manifests,
//! every external dev-dependency is noted, and the FD-15 crates sit at the pinned FrankenSim rev.
//!
//! Synthetic workspaces are `cargo metadata` JSON written here; the real one is read from its manifests (tests never
//! run cargo or git). What green does NOT prove: that an oracle test agrees with its path (each gate's own arm), reach
//! through packages outside the workspace (G-SUB-03), or any licence verdict (`check-licenses`, BD-026, is not built:
//! the BD-061.01 lines record `Unavailable`).

mod ratchet_support;

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use ratchet_support::{case_line, cli, js, scratch, write_log, ws_root, ws_text};
use xtask::check_oracles::{DepGraph, Inventory, check, rule};
use xtask::check_schedule::WorkspaceMetadata;
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;
use xtask::registry_toml::{TomlValue, parse_toml};

/// `(member, [(package, kind)])` with kind `None` (normal), `Some("dev")` or `Some("build")`.
type Spec<'a> = &'a [(&'a str, &'a [(&'a str, Option<&'a str>)])];

/// `cargo metadata --format-version 1 --no-deps` JSON for `spec`, rooted at `root`.
fn meta_json(root: &str, spec: Spec<'_>) -> String {
    let id = |n: &str| format!("path+file://{root}/{n}#0.1.0");
    let pkgs: Vec<String> = spec
        .iter()
        .map(|(name, deps)| {
            let ds: Vec<String> = deps
                .iter()
                .map(|(d, k)| {
                    format!(
                        "{{\"name\":{},\"kind\":{},\"rename\":null,\"path\":null}}",
                        js(d),
                        k.map_or_else(|| "null".to_owned(), js)
                    )
                })
                .collect();
            format!(
                "{{\"id\":{},\"name\":{},\"manifest_path\":{},\"dependencies\":[{}]}}",
                js(&id(name)),
                js(name),
                js(&format!("{root}/{name}/Cargo.toml")),
                ds.join(",")
            )
        })
        .collect();
    let members: Vec<String> = spec.iter().map(|(n, _)| js(&id(n))).collect();
    format!(
        "{{\"workspace_root\":{},\"workspace_members\":[{}],\"packages\":[{}],\"resolve\":null}}",
        js(root),
        members.join(","),
        pkgs.join(",")
    )
}

fn graph(spec: Spec<'_>) -> DepGraph {
    let meta = WorkspaceMetadata::parse_json(&meta_json("/ws", spec)).expect("metadata");
    DepGraph::from_metadata(&meta).expect("graph")
}

fn inventory(body: &str) -> Inventory {
    Inventory::parse(&format!(
        "schema = \"franken-chemistry-oracles-v1\"\n{body}"
    ))
    .unwrap_or_else(|e| panic!("inventory: {e}"))
}

fn note(krate: &str, package: &str) -> String {
    format!(
        "[[dev_dependency]]\ncrate = \"{krate}\"\npackage = \"{package}\"\nnote = \"oracle use\"\n"
    )
}

fn oracle(id: &str, pkg: &str, consumer: &str, verifies: &str) -> String {
    format!(
        "[[oracle]]\nid = \"{id}\"\noracle = \"{pkg}\"\nkind = \"library\"\nconsumer = \"{consumer}\"\n\
         verifies = \"{verifies}\"\nnote = \"test row\"\n"
    )
}

fn never(_: &str) -> bool {
    false
}

/// PD-60's workspace: `fchem-molgraph` links `fnx-algorithms` at runtime and also declares it for its tests;
/// `fchem-polymer` reaches it through `fchem-molgraph`.
const PD60: Spec<'static> = &[
    (
        "fchem-molgraph",
        &[("fnx-algorithms", None), ("fnx-algorithms", Some("dev"))],
    ),
    (
        "fchem-polymer",
        &[("fchem-molgraph", None), ("fnx-algorithms", Some("dev"))],
    ),
];

fn pd60_inventory() -> Inventory {
    inventory(&format!(
        "{}{}{}{}",
        note("fchem-molgraph", "fnx-algorithms"),
        note("fchem-polymer", "fnx-algorithms"),
        oracle(
            "fnx-identity",
            "fnx-algorithms",
            "fchem-molgraph",
            "fchem-molgraph::canonical_identity"
        ),
        oracle(
            "fnx-rings",
            "fnx-algorithms",
            "fchem-polymer",
            "fchem-polymer::ring_perception"
        ),
    ))
}

/// The honest workspace: frankenscipy and franken_networkx as noted dev-dependencies, never linked at runtime.
const HONEST: Spec<'static> = &[
    (
        "fchem-process",
        &[("fchem-formula", None), ("fsci-integrate", Some("dev"))],
    ),
    ("fchem-formula", &[("fs-qty", None)]),
    (
        "fchem-polymer",
        &[("fchem-formula", None), ("fnx-algorithms", Some("dev"))],
    ),
];

fn honest_inventory() -> Inventory {
    inventory(&format!(
        "{}{}{}{}",
        note("fchem-process", "fsci-integrate"),
        note("fchem-polymer", "fnx-algorithms"),
        oracle(
            "fsci-stiff",
            "fsci-integrate",
            "fchem-process",
            "fchem-process::stiff_integrator"
        ),
        oracle(
            "fnx-rings",
            "fnx-algorithms",
            "fchem-polymer",
            "fchem-polymer::ring_perception"
        ),
    ))
}

fn arm_line(
    stage: &str,
    pass: bool,
    spec_json: &str,
    inv: &str,
    extra: &[(&str, String)],
) -> String {
    case_line(
        "BD-061.06",
        stage,
        Instant::now(),
        pass,
        &[
            ("metadata", spec_json.as_bytes()),
            ("inventory", inv.as_bytes()),
        ],
        extra,
    )
}

#[test]
fn cgo_01_planted_pd60_runtime_library_used_as_its_own_paths_oracle_is_flagged() {
    let v = check(&graph(PD60), &pd60_inventory(), &never);
    let on_path: BTreeSet<&str> = v
        .findings
        .iter()
        .filter(|f| f.rule == rule::ON_RUNTIME_PATH)
        .map(|f| f.subject.as_str())
        .collect();
    // Direct (molgraph links fnx itself) and transitive (polymer reaches fnx through molgraph) are both flagged.
    assert_eq!(
        on_path,
        BTreeSet::from(["fnx-identity", "fnx-rings"]),
        "{v}"
    );
    assert_eq!(
        v.rules(),
        BTreeSet::from([rule::ON_RUNTIME_PATH, rule::NOT_DEV_ONLY]),
        "{v}"
    );
    assert!(!v.is_ok());
    let line = arm_line(
        "cgo-01/planted",
        false,
        &meta_json("/ws", PD60),
        "pd60",
        &[("findings", js(&format!("{:?}", v.rules())))],
    );
    write_log("bd061_06_cgo01_planted.jsonl", &[line]);
}

#[test]
fn cgo_01_honest_noted_dev_only_franken_oracles_pass() {
    let v = check(&graph(HONEST), &honest_inventory(), &never);
    assert!(v.is_ok(), "{v}");
    let noted: BTreeSet<(&str, &str)> = v
        .notes
        .iter()
        .map(|n| (n.krate.as_str(), n.package.as_str()))
        .collect();
    assert_eq!(
        noted,
        BTreeSet::from([
            ("fchem-polymer", "fnx-algorithms"),
            ("fchem-process", "fsci-integrate")
        ])
    );
    assert!(v.oracles.iter().all(|o| o.state == "dev-linked"), "{v}");
    // The note is visible: printed on a passing run.
    let text = v.to_string();
    assert!(
        text.contains("note: fchem-process dev-dependency fsci-integrate: oracle use"),
        "{text}"
    );
    let line = arm_line(
        "cgo-01/honest",
        true,
        &meta_json("/ws", HONEST),
        "honest",
        &[("notes", v.notes.len().to_string())],
    );
    write_log("bd061_06_cgo01_honest.jsonl", &[line]);
}

#[test]
fn cgo_01_an_external_dev_dependency_without_its_note_fails_and_a_stale_note_fails() {
    let mut inv = honest_inventory();
    inv.notes.retain(|n| n.package != "fsci-integrate");
    let v = check(&graph(HONEST), &inv, &never);
    assert_eq!(v.rules(), BTreeSet::from([rule::NO_NOTE]), "{v}");
    assert_eq!(v.findings[0].subject, "fchem-process / fsci-integrate");

    // The dev-dependency removed from the data while its note stays: the note is stale.
    let without: Spec<'_> = &[
        ("fchem-process", &[("fchem-formula", None)]),
        ("fchem-formula", &[("fs-qty", None)]),
        (
            "fchem-polymer",
            &[("fchem-formula", None), ("fnx-algorithms", Some("dev"))],
        ),
    ];
    let mut inv = honest_inventory();
    inv.oracles.retain(|o| o.oracle != "fsci-integrate");
    let v = check(&graph(without), &inv, &never);
    assert_eq!(v.rules(), BTreeSet::from([rule::STALE_NOTE]), "{v}");

    // A dev-dependency on another member is not external and needs no note.
    let internal: Spec<'_> = &[("fchem-a", &[("fchem-b", Some("dev"))]), ("fchem-b", &[])];
    assert!(check(&graph(internal), &inventory(""), &never).is_ok());
}

/// CGR-07 never deletes a keyed row, so a note whose dev-dependency is removed is retired in place: it stays in the
/// file and is neither a note nor stale. A retired note never covers a dev-dependency that comes back.
#[test]
fn cgo_01_a_retired_note_stays_and_is_neither_a_note_nor_stale() {
    let without: Spec<'_> = &[
        ("fchem-process", &[("fchem-formula", None)]),
        ("fchem-formula", &[("fs-qty", None)]),
        (
            "fchem-polymer",
            &[("fchem-formula", None), ("fnx-algorithms", Some("dev"))],
        ),
    ];
    let retired = format!(
        "{}retired = \"fsci-integrate removed from fchem-process\"\n{}",
        note("fchem-process", "fsci-integrate"),
        note("fchem-polymer", "fnx-algorithms")
    );
    let inv = inventory(&retired);
    assert_eq!(inv.notes.len(), 2);
    let v = check(&graph(without), &inv, &never);
    assert!(v.is_ok(), "{v}");
    assert_eq!(v.notes.len(), 1);
    // The dev-dependency back with only the retired row: unnoted.
    let v = check(&graph(HONEST), &inv, &never);
    assert_eq!(v.rules(), BTreeSet::from([rule::NO_NOTE]), "{v}");
    // A new active note beside the retired one is allowed; two active notes are not.
    let both = format!("{retired}{}", note("fchem-process", "fsci-integrate"));
    assert!(check(&graph(HONEST), &inventory(&both), &never).is_ok());
    let twice = format!("{both}{}", note("fchem-process", "fsci-integrate"));
    assert!(
        Inventory::parse(&format!(
            "schema = \"franken-chemistry-oracles-v1\"\n{twice}"
        ))
        .is_err()
    );
}

#[test]
fn cgo_01_an_fd15_crate_in_dependencies_fails() {
    let inv = inventory(&format!(
        "[[dev_only]]\npackage = \"fs-mms\"\nfd = \"FD-15\"\n{}",
        note("fchem-vv", "fs-mms")
    ));
    let honest: Spec<'_> = &[("fchem-vv", &[("fs-mms", Some("dev"))])];
    assert!(check(&graph(honest), &inv, &never).is_ok());
    for kind in [None, Some("build")] {
        let planted: Spec<'_> = &[("fchem-vv", &[("fs-mms", Some("dev")), ("fs-mms", kind)])];
        let v = check(&graph(planted), &inv, &never);
        assert_eq!(
            v.rules(),
            BTreeSet::from([rule::DEV_ONLY_LINKED]),
            "{kind:?}: {v}"
        );
    }
}

#[test]
fn cgo_01_frankensympy_is_not_an_oracle_here() {
    let inv = inventory(&format!(
        "{}{}[[not_oracle]]\nprefix = \"fsym-\"\nreason = \"OPEN-VV-02\"\n",
        note("fchem-process", "fsym-calculus"),
        oracle(
            "sym",
            "fsym-calculus",
            "fchem-process",
            "fchem-process::gel_point"
        )
    ));
    let spec: Spec<'_> = &[("fchem-process", &[("fsym-calculus", Some("dev"))])];
    let v = check(&graph(spec), &inv, &never);
    assert_eq!(v.rules(), BTreeSet::from([rule::NOT_AN_ORACLE]), "{v}");
}

#[test]
fn cgo_01_inventory_truth_unknown_crate_missing_dev_dependency_and_missing_evidence_fail() {
    let spec: Spec<'_> = &[("fchem-vv", &[])];
    // A linked row whose consumer is not a member; the same row `planned` is a state, not a finding.
    let row = oracle(
        "x",
        "fsci-opt",
        "fchem-thermo-bridge",
        "fchem-thermo-bridge::gibbs",
    );
    let v = check(&graph(spec), &inventory(&row), &never);
    assert_eq!(v.rules(), BTreeSet::from([rule::UNKNOWN_CRATE]), "{v}");
    let planned = row.replace("note = ", "planned = true\nnote = ");
    let v = check(&graph(spec), &inventory(&planned), &never);
    assert!(v.is_ok(), "{v}");
    assert_eq!(v.oracles[0].state, "planned");
    // A linked row whose consumer is a member that never declares the package.
    let v = check(
        &graph(spec),
        &inventory(&oracle("y", "fs-mms", "fchem-vv", "fchem-vv::fit")),
        &never,
    );
    assert_eq!(v.rules(), BTreeSet::from([rule::NOT_A_DEV_DEP]), "{v}");
    // Missing evidence fails; present evidence passes.
    let inc = "[[oracle]]\nid = \"z\"\noracle = \"exhaustive\"\nkind = \"in-crate\"\nconsumer = \"fchem-vv\"\n\
               verifies = \"fchem-vv::id\"\nevidence = \"crates/fchem-vv/tests/x.rs\"\nnote = \"n\"\n";
    let v = check(&graph(spec), &inventory(inc), &never);
    assert_eq!(v.rules(), BTreeSet::from([rule::MISSING_EVIDENCE]), "{v}");
    assert!(check(&graph(spec), &inventory(inc), &|_| true).is_ok());
}

#[test]
fn cgo_01_inventory_refuses_malformed_rows() {
    for (case, text) in [
        ("schema", "schema = \"other\"\n".to_owned()),
        ("top-level key", "schema = \"franken-chemistry-oracles-v1\"\nextra = 1\n".to_owned()),
        (
            "verifies",
            format!(
                "schema = \"franken-chemistry-oracles-v1\"\n{}",
                oracle("a", "p", "c", "no-path")
            ),
        ),
        (
            "duplicate id",
            format!(
                "schema = \"franken-chemistry-oracles-v1\"\n{}{}",
                oracle("a", "p", "c", "c::x"),
                oracle("a", "q", "c", "c::y")
            ),
        ),
        (
            "blank note",
            "schema = \"franken-chemistry-oracles-v1\"\n[[dev_dependency]]\ncrate = \"c\"\npackage = \"p\"\nnote = \" \"\n"
                .to_owned(),
        ),
        (
            "kind",
            format!(
                "schema = \"franken-chemistry-oracles-v1\"\n{}",
                oracle("a", "p", "c", "c::x").replace("\"library\"", "\"runtime\"")
            ),
        ),
    ] {
        assert!(Inventory::parse(&text).is_err(), "{case} accepted");
    }
}

/// The two real-data readers agree: a manifest workspace (dotted `.workspace = true` keys, inline tables, a
/// `package` rename at both levels, a target table, a build dependency) and its `cargo metadata` form give one graph.
#[test]
fn cgo_01_manifest_and_metadata_readers_agree() {
    let root = scratch("cgo01-manifests");
    let write = |rel: &str, text: &str| {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        std::fs::write(p, text).expect("write");
    };
    write(
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\n  \"crates/a\",\n  \"crates/b\",\n]\n\n\
         [workspace.dependencies]\nb = { path = \"crates/b\" }\nnx = { git = \"https://example.invalid/x\", rev = \"1\", package = \"fnx-algorithms\" }\n",
    );
    write(
        "crates/a/Cargo.toml",
        "[package]\nname = \"a\"\nversion.workspace = true\n\n[dependencies]\nb.workspace = true\n\
         fs-qty = { git = \"https://example.invalid/fs\", rev = \"1\" }\n\n[build-dependencies]\ncc-shim = \"1\"\n\n\
         [dev-dependencies]\nnx = { workspace = true, features = [\"x\"] }\nmms = { git = \"https://example.invalid/fs\", rev = \"1\", package = \"fs-mms\" }\n\n\
         [target.'cfg(unix)'.dev-dependencies]\nfs-casebook = { git = \"https://example.invalid/fs\", rev = \"1\" }\n",
    );
    write(
        "crates/b/Cargo.toml",
        "[package]\nname = \"b\"\n\n[dependencies]\n\n[dev-dependencies]\na = { path = \"../a\" }\n",
    );
    let from_manifests = DepGraph::from_manifests(&root).expect("manifests");
    let spec: Spec<'_> = &[
        (
            "a",
            &[
                ("b", None),
                ("fs-qty", None),
                ("cc-shim", Some("build")),
                ("fnx-algorithms", Some("dev")),
                ("fs-mms", Some("dev")),
                ("fs-casebook", Some("dev")),
            ],
        ),
        ("b", &[("a", Some("dev"))]),
    ];
    assert_eq!(from_manifests, graph(spec));
    let ext = from_manifests.external_dev_deps();
    assert_eq!(ext.len(), 3, "{ext:?}");
    // A glob member is refused rather than guessed.
    write("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    assert!(DepGraph::from_manifests(&root).is_err());
}

/// The string at `path` in a parsed manifest (e.g. a dependency entry's pinned `rev`).
fn rev_of(doc: &std::collections::BTreeMap<String, TomlValue>, path: &[&str]) -> String {
    let (last, tables) = path.split_last().expect("a non-empty path");
    let mut t = doc;
    for k in tables {
        t = t
            .get(*k)
            .and_then(TomlValue::as_table)
            .unwrap_or_else(|| panic!("no table {k} on the way to {}", path.join(".")));
    }
    t.get(*last)
        .and_then(TomlValue::as_str)
        .unwrap_or_else(|| panic!("no string {}", path.join(".")))
        .to_owned()
}

#[test]
fn cgo_01_real_workspace_passes_with_a_note_per_external_dev_dependency() {
    let started = Instant::now();
    let root = ws_root();
    let graph = DepGraph::from_manifests(&root).expect("the workspace manifests");
    let inv_text = ws_text("registries/oracles.toml");
    let inv = Inventory::parse(&inv_text).expect("the committed inventory");
    let exists = |rel: &str| root.join(rel).is_file();
    let v = check(&graph, &inv, &exists);
    println!("{v}");
    assert!(v.is_ok(), "{v}");
    // Every external dev-dependency the manifests declare is noted, and only those.
    let ext = graph.external_dev_deps();
    let noted: BTreeSet<(String, String)> = v
        .notes
        .iter()
        .map(|n| (n.krate.clone(), n.package.clone()))
        .collect();
    assert_eq!(noted, ext);
    // BD-061.01: the three FD-15 crates are dev-dependencies of fchem-vv and nowhere a normal or build dependency.
    for pkg in ["fs-mms", "fs-casebook", "fs-detaudit"] {
        for (m, deps) in &graph.members {
            let kinds = deps.get(pkg).cloned().unwrap_or_default();
            if m == "fchem-vv" {
                assert_eq!(kinds.len(), 1, "{pkg}: {kinds:?}");
                assert!(kinds.contains(&xtask::check_oracles::DepKind::Dev), "{pkg}");
            } else {
                assert!(kinds.is_empty(), "{m} declares {pkg}");
            }
        }
    }
    let state = |id: &str| v.oracles.iter().find(|o| o.id == id).map(|o| o.state);
    assert_eq!(state("fs-mms-asymptotic-range"), Some("dev-linked"));
    assert_eq!(state("fsci-special"), Some("unassigned-path"));
    assert_eq!(state("direct-ewald-pme"), Some("planned"));
    assert_eq!(
        state("exhaustive-permutation-graph-identity"),
        Some("in-crate")
    );

    // The FD-15 entries use the workspace's pinned FrankenSim rev (OPEN-VV-11: same rev as every FrankenSim crate).
    let root_doc = parse_toml(&ws_text("Cargo.toml")).expect("root manifest");
    let pinned = rev_of(
        &root_doc,
        &["workspace", "dependencies", "fs-blake3", "rev"],
    );
    let vv_text = ws_text("crates/fchem-vv/Cargo.toml");
    let vv = parse_toml(&vv_text).expect("fchem-vv manifest");
    let mut lines = Vec::new();
    for pkg in ["fs-mms", "fs-casebook", "fs-detaudit"] {
        let rev = rev_of(&vv, &["dev-dependencies", pkg, "rev"]);
        assert_eq!(rev, pinned, "{pkg} is not at the pinned FrankenSim rev");
        let n = v
            .notes
            .iter()
            .find(|n| n.krate == "fchem-vv" && n.package == pkg)
            .expect("noted");
        lines.push(
            RunLine::check("BD-061.01", format!("fd-15/{pkg}"), started)
                .outcome("Unavailable")
                .input("rev", digest(rev.as_bytes()))
                .input("manifest", digest(vv_text.as_bytes()))
                .extra("dev_only", "true".into())
                .extra("note", js(&n.note))
                .extra(
                    "licence_verdict",
                    js("unavailable: check-licenses (BD-026) is not built"),
                )
                .render()
                .unwrap_or_else(|e| panic!("{e}")),
        );
    }
    write_log("bd061_01_fd15.jsonl", &lines);

    let mut lines = Vec::new();
    for (m, deps) in &graph.members {
        let manifest =
            std::fs::read(root.join(member_dir(m)).join("Cargo.toml")).unwrap_or_default();
        let ext: Vec<&String> = deps
            .keys()
            .filter(|p| ext.contains(&(m.clone(), (*p).clone())))
            .collect();
        lines.push(case_line(
            "BD-061.02",
            &format!("cgo-01/{m}"),
            started,
            true,
            &[
                ("manifest", manifest.as_slice()),
                ("inventory", inv_text.as_bytes()),
            ],
            &[("external_dev_dependencies", js(&format!("{ext:?}")))],
        ));
    }
    for o in &v.oracles {
        let row = inv.oracles.iter().find(|r| r.id == o.id).expect("row");
        let verifies = row
            .verifies
            .as_ref()
            .map_or_else(|| "unassigned".to_owned(), |(c, op)| format!("{c}::{op}"));
        lines.push(
            RunLine::check("BD-061.02", format!("cgo-01/{}", o.id), started)
                .outcome(if o.state == "dev-linked" || o.state == "in-crate" {
                    "PASS"
                } else {
                    "PENDING"
                })
                .input("inventory", digest(inv_text.as_bytes()))
                .input("oracle", digest(row.oracle.as_bytes()))
                .input("path", digest(verifies.as_bytes()))
                .extra("state", js(o.state))
                .render()
                .unwrap_or_else(|e| panic!("{e}")),
        );
    }
    write_log("bd061_02_cgo01.jsonl", &lines);
}

fn member_dir(name: &str) -> String {
    if name == "xtask" {
        "xtask".into()
    } else {
        format!("crates/{name}")
    }
}

#[test]
fn cgo_01_cli_prints_the_notes_and_exits_by_verdict() {
    let dir = scratch("cgo01-cli");
    let p = |n: &str| dir.join(n).to_str().expect("utf-8").to_owned();
    std::fs::write(
        dir.join("honest.json"),
        meta_json(dir.to_str().expect("utf-8"), HONEST),
    )
    .expect("write");
    std::fs::write(
        dir.join("pd60.json"),
        meta_json(dir.to_str().expect("utf-8"), PD60),
    )
    .expect("write");
    let inv = |name: &str, i: &Inventory| {
        // Re-render the parsed rows as TOML through the same builders.
        let mut s = String::from("schema = \"franken-chemistry-oracles-v1\"\n");
        for n in &i.notes {
            s.push_str(&note(&n.krate, &n.package));
        }
        for o in &i.oracles {
            let (c, op) = o.verifies.clone().expect("assigned");
            s.push_str(&oracle(
                &o.id,
                &o.oracle,
                &o.consumer,
                &format!("{c}::{op}"),
            ));
        }
        std::fs::write(dir.join(name), s).expect("write");
    };
    inv("honest.toml", &honest_inventory());
    inv("pd60.toml", &pd60_inventory());
    let (code, out, err) = cli(&[
        "check-oracles",
        "--metadata",
        &p("honest.json"),
        "--inventory",
        &p("honest.toml"),
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains("PASS") && out.contains("note: fchem-polymer dev-dependency fnx-algorithms"),
        "{out}"
    );
    let (code, out, err) = cli(&[
        "check-oracles",
        "--metadata",
        &p("pd60.json"),
        "--inventory",
        &p("pd60.toml"),
        "--json",
    ]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(rule::ON_RUNTIME_PATH) && out.contains("\"ok\":false"),
        "{out}"
    );
    // The real workspace, read from its manifests.
    let ws = ws_root();
    let (code, out, err) = cli(&[
        "check-oracles",
        "--manifests",
        "--workspace-root",
        ws.to_str().expect("utf-8"),
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains("note: fchem-vv dev-dependency fs-mms (FD-15)"),
        "{out}"
    );
    // Usage errors exit 2.
    let (code, _, err) = cli(&["check-oracles", "--manifests", "--metadata", "x"]);
    assert_eq!(code, 2, "{err}");
    assert!(Path::new(&p("honest.json")).is_file());
}

mod null_support;

#[test]
fn fw60_null_oracle_graph() {
    let original = meta_json("/ws", HONEST);
    let expected = graph(HONEST);
    let inv = honest_inventory();
    let mut order = HONEST.to_vec();
    order.reverse();
    let reversed = meta_json("/ws", &order);
    null_support::check(
        "G-VV-CGO-01",
        include_bytes!("cgo_01.rs"),
        &original,
        |i| null_support::json(if i % 2 == 0 { &original } else { &reversed }, i),
        |text| {
            let Ok(meta) = WorkspaceMetadata::parse_json(text) else {
                return false;
            };
            let Ok(graph) = DepGraph::from_metadata(&meta) else {
                return false;
            };
            let v = check(&graph, &inv, &never);
            graph == expected
                && v.is_ok()
                && v.notes.len() == 2
                && v.oracles.iter().all(|o| o.state == "dev-linked")
        },
    );
}

/// BD-027.19: test both dev-to-normal (reproducing the two stale `fchem-registry` `fs-evidence` /
/// `fs-qty` notes when promoted to `[dependencies]`) and normal-to-dev transitions against the
/// production oracle checker without adding spurious dev-dependencies.
#[test]
fn bd_027_19_normal_to_dev_and_dev_to_normal_transitions_and_stale_fchem_registry_notes() {
    // 1. Dev-to-normal transition reproducing the two stale fchem-registry notes:
    //    `fchem-registry` moved `fs-evidence` and `fs-qty` to normal `[dependencies]`, leaving
    //    their old `[[dev_dependency]]` notes stale -> checker flags BOTH stale notes.
    let reg_normal: Spec<'static> = &[
        (
            "fchem-registry",
            &[("fs-evidence", None), ("fs-qty", None)],
        ),
    ];
    let stale_inv = inventory(&format!(
        "{}{}",
        note("fchem-registry", "fs-evidence"),
        note("fchem-registry", "fs-qty"),
    ));
    let v_stale = check(&graph(reg_normal), &stale_inv, &never);
    assert!(!v_stale.is_ok(), "stale fchem-registry dev notes must fail");
    let stale_hits: Vec<_> = v_stale
        .findings
        .iter()
        .filter(|f| f.rule == rule::STALE_NOTE)
        .collect();
    assert_eq!(
        stale_hits.len(),
        2,
        "expected exactly 2 stale notes (fs-evidence, fs-qty): {:?}",
        v_stale.findings
    );

    // Retiring both notes (no spurious dev-dependencies added) makes the normal-only graph pass.
    let retired_inv = inventory(
        r#"
[[dev_dependency]]
crate = "fchem-registry"
package = "fs-evidence"
note = "promoted to normal dependency"
retired = "promoted to normal dependency"

[[dev_dependency]]
crate = "fchem-registry"
package = "fs-qty"
note = "promoted to normal dependency"
retired = "promoted to normal dependency"
"#,
    );
    let v_retired = check(&graph(reg_normal), &retired_inv, &never);
    assert!(
        v_retired.is_ok(),
        "retired dev notes on normal-only crate must pass: {:?}",
        v_retired.findings
    );

    // 2. Normal-to-dev transition: moving `fsci-integrate` from normal to `[dev-dependencies]`
    //    requires an explicit `[[dev_dependency]]` note; unnoted fails, noted passes.
    let reg_dev: Spec<'static> = &[("fchem-registry", &[("fsci-integrate", Some("dev"))])];
    let v_unnoted = check(&graph(reg_dev), &inventory(""), &never);
    assert!(
        v_unnoted
            .findings
            .iter()
            .any(|f| f.rule == rule::NO_NOTE),
        "unnoted dev-dep after normal->dev transition must fail: {:?}",
        v_unnoted.findings
    );
    let v_noted = check(
        &graph(reg_dev),
        &inventory(&note("fchem-registry", "fsci-integrate")),
        &never,
    );
    assert!(
        v_noted.is_ok(),
        "noted dev-dep after normal->dev transition must pass: {:?}",
        v_noted.findings
    );
}
