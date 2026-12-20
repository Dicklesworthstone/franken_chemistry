#![forbid(unsafe_code)]
//! BD-027.30: Planted and honest CGR-06 arms for `cargo xtask check-probe-sync`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use xtask::check_stack_lock::probe_sync::{
    EXPECTED_PROBES, EXTRA_WORKSPACES, OVERLAY_REGISTRY, REQUIRED_OVERLAY_PATHS, SCHEMA,
    check_rchignore, check_workspace,
};
use xtask::journey::b3::digest;
use xtask::json::{JsonValue, parse_json};

const REV_PIN: &str = "dca8bbb841e4f1303660983800cd6b8f6343fa16";
const SHA256_SYNTH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn unique_tmp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("probe_sync_{tag}_{}_{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_file(root: &Path, rel: &str, content: &[u8]) {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(p, content).expect("write file");
}

struct SynthOpts<'a> {
    include_constellation: bool,
    include_target_rs: bool,
    tamper_constellation: bool,
    rchignore_extra: &'a str,
    overlay_rev: &'a str,
    include_salt: bool,
}

fn build_synthetic_workspace(tag: &str, opts: &SynthOpts<'_>) -> PathBuf {
    let root = unique_tmp_dir(tag);
    write_file(
        &root,
        ".rchignore",
        format!(".ee\n/cache\nevidence\n{}\n", opts.rchignore_extra).as_bytes(),
    );
    write_file(
        &root,
        "franken-stack.lock",
        format!(
            "schema_version = 1\ntaken_on = \"2026-12-03\"\ntoolchain = \"nightly-2026-08-31\"\n\n\
             [production_gate]\nrequired_singletons = [\"asupersync\"]\nat_most_one_per_name = [\"fs-*\"]\nforbidden_packages = [\"tokio\"]\nfeature_ceilings = {{}}\n\n\
             [[foundation]]\nid = \"FD-01\"\nname = \"frankensim\"\ncrates = [\"fs-qty\"]\n\
             posture = \"consume\"\ntier = \"A\"\nworkspaces = [\"main\"]\n\
             source = \"git+https://github.com/Dicklesworthstone/frankensim\"\n\
             rev = \"{REV_PIN}\"\nconfined_to = [\"fchem-elements\"]\n"
        )
        .as_bytes(),
    );
    write_file(
        &root,
        ".deps/frankensim/crates/fs-thermochem/Cargo.toml",
        b"[package]\nname = \"fs-thermochem\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    write_file(
        &root,
        "crates/fchem-elements/Cargo.toml",
        b"[package]\nname = \"fchem-elements\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );

    let payloads: [(&str, &[u8]); 4] = [
        (REQUIRED_OVERLAY_PATHS[0], b"constellation = 1\n"),
        (REQUIRED_OVERLAY_PATHS[1], b"id\tname\n1\texhaled\n"),
        (REQUIRED_OVERLAY_PATHS[2], b"k\tv\nT\t310\n"),
        (REQUIRED_OVERLAY_PATHS[3], b"#[test] fn ok() {}\n"),
    ];
    let mut overlay_toml = format!(
        "schema = \"fchem.probe-sync-overlay.v1\"\nfoundation = \"FD-01\"\nfrankensim_rev = \"{}\"\n",
        opts.overlay_rev
    );
    for (idx, (rel, bytes)) in payloads.iter().enumerate() {
        let b3 = digest(bytes);
        overlay_toml.push_str(&format!(
            "\n[[overlay]]\npath = \"{rel}\"\nbytes = {}\nsha256 = \"{SHA256_SYNTH}\"\nblake3 = \"{b3}\"\n\
             reason = \"synthetic\"\nreader = \"synthetic\"\n",
            bytes.len()
        ));
        let should_write = match idx {
            0 => opts.include_constellation,
            3 => opts.include_target_rs,
            _ => true,
        };
        if should_write {
            let written: &[u8] = if idx == 0 && opts.tamper_constellation {
                b"constellation = 2\n"
            } else {
                bytes
            };
            write_file(&root, rel, written);
        }
    }
    write_file(&root, OVERLAY_REGISTRY, overlay_toml.as_bytes());

    for &ws in EXPECTED_PROBES.iter().chain(EXTRA_WORKSPACES.iter()) {
        let manifest = if ws == "probes/r003-thermochem" {
            "[workspace]\nmembers = [\".\"]\n[package]\nname = \"r003\"\nversion = \"0.1.0\"\n\
             [dependencies]\nfs-thermochem = { path = \"../../.deps/frankensim/crates/fs-thermochem\" }\n"
        } else if ws == "annex" {
            "[workspace]\nmembers = []\n[workspace.dependencies]\n\
             fchem-elements = { path = \"../crates/fchem-elements\" }\n"
        } else {
            "[workspace]\nmembers = [\".\"]\n[package]\nname = \"ws\"\nversion = \"0.1.0\"\n"
        };
        write_file(&root, &format!("{ws}/Cargo.toml"), manifest.as_bytes());
        write_file(&root, &format!("{ws}/Cargo.lock"), b"version = 4\n");
        if ws == "probes/r003-thermochem" && opts.include_salt {
            write_file(
                &root,
                &format!("{ws}/.cargo/config.toml"),
                b"[env]\nFRANKENSIM_DEPGRAPH_SALT = \"synth\"\n",
            );
        }
    }
    root
}

#[test]
fn planted_missing_overlay_and_rchignore_exclusion_fail() {
    // Planted 1: `.rchignore` excludes `.deps` / `constellation.lock`
    assert!(
        !check_rchignore(".deps\n").is_empty(),
        "`.deps` in .rchignore must fail"
    );
    assert!(
        !check_rchignore("constellation.lock\n").is_empty(),
        "`constellation.lock` in .rchignore must fail"
    );
    let ws_ignore = build_synthetic_workspace(
        "planted_rchignore",
        &SynthOpts {
            include_constellation: true,
            include_target_rs: true,
            tamper_constellation: false,
            rchignore_extra: ".deps",
            overlay_rev: REV_PIN,
            include_salt: true,
        },
    );
    let rep_ignore = check_workspace(&ws_ignore, &ws_ignore.join(OVERLAY_REGISTRY), true, None)
        .expect("check_workspace");
    assert!(!rep_ignore.is_ok());
    assert!(
        rep_ignore
            .findings()
            .iter()
            .any(|f| f.rule() == "probe-sync/rchignore-excludes-required"),
        "findings={:?}",
        rep_ignore.findings()
    );

    // Planted 2: simulated remote rch worker missing `.deps/frankensim/constellation.lock` (exact BD-027.18 failure)
    let ws_no_lock = build_synthetic_workspace(
        "planted_no_constellation",
        &SynthOpts {
            include_constellation: false,
            include_target_rs: true,
            tamper_constellation: false,
            rchignore_extra: "",
            overlay_rev: REV_PIN,
            include_salt: true,
        },
    );
    let rep_no_lock =
        check_workspace(&ws_no_lock, &ws_no_lock.join(OVERLAY_REGISTRY), true, None)
            .expect("check_workspace");
    assert!(!rep_no_lock.is_ok());
    assert!(rep_no_lock.findings().iter().any(|f| {
        f.rule() == "probe-sync/overlay-missing" && f.subject() == REQUIRED_OVERLAY_PATHS[0]
    }));

    // Planted 3: simulated rch `--exclude=target` dropping `.../target/tests.rs`
    let ws_no_target = build_synthetic_workspace(
        "planted_no_target_rs",
        &SynthOpts {
            include_constellation: true,
            include_target_rs: false,
            tamper_constellation: false,
            rchignore_extra: "",
            overlay_rev: REV_PIN,
            include_salt: true,
        },
    );
    let rep_no_target =
        check_workspace(&ws_no_target, &ws_no_target.join(OVERLAY_REGISTRY), true, None)
            .expect("check_workspace");
    assert!(!rep_no_target.is_ok());
    assert!(rep_no_target.findings().iter().any(|f| {
        f.rule() == "probe-sync/overlay-missing" && f.subject() == REQUIRED_OVERLAY_PATHS[3]
    }));

    // Planted 4: tampered overlay bytes
    let ws_tamper = build_synthetic_workspace(
        "planted_tamper",
        &SynthOpts {
            include_constellation: true,
            include_target_rs: true,
            tamper_constellation: true,
            rchignore_extra: "",
            overlay_rev: REV_PIN,
            include_salt: true,
        },
    );
    let rep_tamper =
        check_workspace(&ws_tamper, &ws_tamper.join(OVERLAY_REGISTRY), true, None)
            .expect("check_workspace");
    assert!(!rep_tamper.is_ok());
    assert!(
        rep_tamper
            .findings()
            .iter()
            .any(|f| f.rule() == "probe-sync/overlay-digest-mismatch")
    );

    // Planted 5: `frankensim_rev` drift vs `franken-stack.lock` + missing depgraph salt
    let ws_drift = build_synthetic_workspace(
        "planted_drift",
        &SynthOpts {
            include_constellation: true,
            include_target_rs: true,
            tamper_constellation: false,
            rchignore_extra: "",
            overlay_rev: "ffffffffffffffffffffffffffffffffffffffff",
            include_salt: false,
        },
    );
    let rep_drift = check_workspace(&ws_drift, &ws_drift.join(OVERLAY_REGISTRY), true, None)
        .expect("check_workspace");
    assert!(!rep_drift.is_ok());
    assert!(
        rep_drift
            .findings()
            .iter()
            .any(|f| f.rule() == "probe-sync/frankensim-rev-drift")
    );
    assert!(
        rep_drift
            .findings()
            .iter()
            .any(|f| f.rule() == "probe-sync/missing-probe-cargo-config")
    );

    // Planted 6 (BD-027.32 arm d): omitting `constellation.lock` or `.../target/tests.rs` from
    // `registries/probe_sync_overlay.toml` itself fails with `probe-sync/overlay-manifest-incomplete`.
    for omitted in [REQUIRED_OVERLAY_PATHS[0], REQUIRED_OVERLAY_PATHS[3]] {
        let ws_omit = build_synthetic_workspace(
            "planted_omit_manifest_entry",
            &SynthOpts {
                include_constellation: true,
                include_target_rs: true,
                tamper_constellation: false,
                rchignore_extra: "",
                overlay_rev: REV_PIN,
                include_salt: true,
            },
        );
        let manifest_path = ws_omit.join(OVERLAY_REGISTRY);
        let orig = fs::read_to_string(&manifest_path).expect("read overlay manifest");
        let blocks: Vec<&str> = orig.split("\n[[overlay]]\n").collect();
        let kept: Vec<&str> = blocks
            .into_iter()
            .filter(|b| !b.contains(&format!("path = \"{omitted}\"")))
            .collect();
        fs::write(&manifest_path, kept.join("\n[[overlay]]\n")).expect("write stripped manifest");
        let rep_omit =
            check_workspace(&ws_omit, &manifest_path, true, None).expect("check_workspace");
        assert!(!rep_omit.is_ok(), "omitting {omitted} from manifest must fail");
        assert!(
            rep_omit.findings().iter().any(|f| {
                f.rule() == "probe-sync/overlay-manifest-incomplete" && f.subject() == omitted
            }),
            "expected overlay-manifest-incomplete for {omitted}, got {:?}",
            rep_omit.findings()
        );
    }
}

#[test]
fn honest_workspace_and_overlay_mirror_pass() {
    // 1. Live repo passes `xtask check-probe-sync --json --log <path>`
    let root = repo_root();
    let log_dir = unique_tmp_dir("live_log");
    let log_path = log_dir.join("probe_sync.jsonl");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(
        [
            "check-probe-sync",
            "--workspace-root",
            root.to_str().expect("utf8"),
            "--json",
            "--log",
            log_path.to_str().expect("utf8"),
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(
        code,
        0,
        "live repo check-probe-sync must pass; out={} err={}",
        String::from_utf8_lossy(&out),
        String::from_utf8_lossy(&err)
    );
    let parsed = parse_json(&String::from_utf8(out).expect("utf8")).expect("valid json");
    let obj = parsed.as_object().expect("json object");
    assert_eq!(obj.get("schema").and_then(JsonValue::as_str), Some(SCHEMA));
    assert_eq!(obj.get("ok"), Some(&JsonValue::Bool(true)));
    assert_eq!(
        obj.get("workspaces_checked").and_then(JsonValue::as_u64),
        Some((EXPECTED_PROBES.len() + EXTRA_WORKSPACES.len()) as u64)
    );

    // Validate §56.0 log line
    let recorded = std::env::var("FCHEM_GIT_REV").is_ok_and(|r| r.len() == 40);
    if recorded {
        let (mut lout, mut lerr) = (Vec::new(), Vec::new());
        let lcode = xtask::run_cli(
            ["check-log", log_path.to_str().expect("utf8")],
            &mut lout,
            &mut lerr,
        );
        assert_eq!(lcode, 0, "check-log failed: {}", String::from_utf8_lossy(&lerr));
    }
    let body = fs::read_to_string(&log_path).expect("read log");
    let lines: Vec<&str> = body.lines().collect();
    assert_eq!(lines.len(), 1);
    for (idx, line) in lines.iter().enumerate() {
        let findings: Vec<_> = xtask::journey::log::validate_log_line(idx + 1, line)
            .into_iter()
            .filter(|f| {
                recorded || !(f.field == "git_rev" && line.contains("\"git_rev\":\"unrecorded\""))
            })
            .collect();
        assert!(findings.is_empty(), "log findings: {findings:?}");
    }

    // 2. Deterministic `--mirror-to` restores all 4 omitted files into a stripped worker copy so re-verification passes
    let source = build_synthetic_workspace(
        "honest_source",
        &SynthOpts {
            include_constellation: true,
            include_target_rs: true,
            tamper_constellation: false,
            rchignore_extra: "",
            overlay_rev: REV_PIN,
            include_salt: true,
        },
    );
    let stripped_worker = build_synthetic_workspace(
        "honest_stripped_worker",
        &SynthOpts {
            include_constellation: false,
            include_target_rs: false,
            tamper_constellation: false,
            rchignore_extra: "",
            overlay_rev: REV_PIN,
            include_salt: true,
        },
    );
    let before = check_workspace(
        &stripped_worker,
        &stripped_worker.join(OVERLAY_REGISTRY),
        true,
        None,
    )
    .expect("pre-mirror check");
    assert!(!before.is_ok(), "stripped worker must fail before overlay mirror");

    let mirror_rep = check_workspace(
        &source,
        &source.join(OVERLAY_REGISTRY),
        true,
        Some(&stripped_worker),
    )
    .expect("mirror overlay");
    assert!(mirror_rep.is_ok(), "source mirror failed: {:?}", mirror_rep.findings());
    assert_eq!(mirror_rep.mirrored_files(), 4);

    let after = check_workspace(
        &stripped_worker,
        &stripped_worker.join(OVERLAY_REGISTRY),
        true,
        None,
    )
    .expect("post-mirror check");
    assert!(
        after.is_ok(),
        "worker must pass after deterministic overlay mirror: {:?}",
        after.findings()
    );
}
