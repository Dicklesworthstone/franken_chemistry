#![forbid(unsafe_code)]
//! FW-71.02: Read-only invariance, 5 planted fault fixtures, and Cech 1-cocycle obstruction
//! localization tests for `cargo xtask doctor --json` (FW-71.01).

#[path = "ci_support/mod.rs"]
mod ci_support;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use xtask::ci::doctor::{DOCTOR_SCHEMA, DoctorOptions, run_doctor, wasm_closure};
use xtask::ci::infra_preflight::{PreflightInputs, RchReading, SbhReading, VolumeReading};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;
use xtask::loc::records::UtcDate;

fn hash_tree(root: &Path) -> BTreeMap<String, String> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            if p.is_dir() {
                walk(base, &p, out);
            } else if p.is_file() {
                let rel = p
                    .strip_prefix(base)
                    .unwrap_or(&p)
                    .to_string_lossy()
                    .replace('\\', "/");
                let bytes = std::fs::read(&p).unwrap();
                out.insert(rel, digest(&bytes));
            }
        }
    }
    let mut map = BTreeMap::new();
    walk(root, root, &mut map);
    map
}

fn clean_infra() -> PreflightInputs {
    PreflightInputs {
        local: VolumeReading {
            path: "/".to_owned(),
            free_gib: Some(64.0),
            capacity_pct: Some(50),
            note: "ok".to_owned(),
        },
        build_ssd: Some(VolumeReading {
            path: "/Volumes/SANDISK_SSD".to_owned(),
            free_gib: Some(250.0),
            capacity_pct: Some(40),
            note: "ok".to_owned(),
        }),
        sbh: SbhReading {
            checked: true,
            passed: true,
            detail: "ok".to_owned(),
        },
        rch: RchReading {
            checked: true,
            available: true,
            workers_healthy: 12,
            workers_total: 16,
            posture: "remote-only".to_owned(),
            note: "ok".to_owned(),
        },
    }
}

/// A receipt in its journey's folder, dated only by the run log beside it, as `xtask journey run` writes them.
fn write_receipt(dir: &Path, name: &str, day: &str) {
    let path = dir.join("ledger/journeys/J-A-01").join(name);
    std::fs::write(
        path.with_extension("json"),
        r#"{"crates_linked":["fchem-elements"],"crates_exercised":["fchem-elements"],
            "stages":[{"produced":[{"key":"mass"}],"consumed":[
                {"crate":"fchem-elements","operation":"weigh","into":"quantity","target":"mass"}
            ]}]}"#,
    )
    .unwrap();
    std::fs::write(path.with_extension("jsonl"), format!("{{\"ts\":\"{day}T12:00:00.000Z\"}}\n")).unwrap();
}

fn build_coherent_fixture(name: &str) -> PathBuf {
    let dir = ci_support::scratch(name);
    std::fs::create_dir_all(dir.join("registries")).unwrap();
    std::fs::create_dir_all(dir.join("formal")).unwrap();
    std::fs::create_dir_all(dir.join("crates/fchem-elements/src")).unwrap();
    std::fs::create_dir_all(dir.join("crates/fchem-xcheck/src")).unwrap();
    std::fs::create_dir_all(dir.join("web/src")).unwrap();
    std::fs::create_dir_all(dir.join("web/wasm/src")).unwrap();
    std::fs::create_dir_all(dir.join("ledger/journeys/J-A-01")).unwrap();
    std::fs::create_dir_all(dir.join(".beads")).unwrap();

    // 1. Clean Rust files
    let elem_src = "pub const ATOMIC: u64 = 12;\n";
    let xcheck_src = "pub fn xcheck() -> u64 { 42 }\n";
    std::fs::write(dir.join("crates/fchem-elements/src/lib.rs"), elem_src).unwrap();
    std::fs::write(dir.join("crates/fchem-xcheck/src/lib.rs"), xcheck_src).unwrap();

    // 2. Coherent registries/non_deletion.toml covering registries/sample.toml
    std::fs::write(
        dir.join("registries/sample.toml"),
        "[[item]]\nid = \"ok\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("registries/non_deletion.toml"),
        "schema = \"franken-chemistry-non-deletion-v1\"\n\
         [[registry]]\n\
         path = \"registries/sample.toml\"\n\
         extractor = \"toml-rows\"\n\
         rows = [\"item:id\"]\n\
         producer = \"xtask/src/ci/doctor/mod.rs\"\n",
    )
    .unwrap();

    // 3. Coherent formal/rust_source_pins.toml
    std::fs::create_dir_all(dir.join("formal/FChem")).unwrap();
    std::fs::write(dir.join("formal/FChem/Simplex.lean"), "-- lean stub\n").unwrap();
    std::fs::write(dir.join("formal/REVIEW.md"), "# review\n").unwrap();
    let elem_b3 = digest(elem_src.as_bytes());
    std::fs::write(
        dir.join("formal/rust_source_pins.toml"),
        format!(
            "schema = \"fchem.formal-pins.v1\"\n\
             [[pin]]\n\
             rust_path = \"crates/fchem-elements/src/lib.rs\"\n\
             lean_module = \"formal/FChem/Simplex.lean\"\n\
             review_doc = \"formal/REVIEW.md\"\n\
             comparison_command = \"./formal/check.sh\"\n\
             blake3 = \"{elem_b3}\"\n"
        ),
    )
    .unwrap();

    // 4. The engine manifest in the form `bun run wasm` writes: one closure digest over the sources.
    let mut lock = String::from("version = 4\n");
    for name in ["fchem-elements", "fchem-web", "fchem-xcheck"] {
        let pkg = format!("name = \"{name}\"\nversion = \"0.1.0\"\n");
        let base = if name == "fchem-web" {
            dir.join("web/wasm")
        } else {
            dir.join("crates").join(name)
        };
        std::fs::write(base.join("Cargo.toml"), format!("[package]\n{pkg}")).unwrap();
        lock.push_str(&format!("\n[[package]]\n{pkg}"));
    }
    std::fs::write(dir.join("web/wasm/Cargo.lock"), lock).unwrap();
    let example = "crates/fchem-formula/examples/formula.rs";
    std::fs::create_dir_all(dir.join("crates/fchem-formula/examples")).unwrap();
    std::fs::write(dir.join(example), "fn main() {}\n").unwrap();
    std::fs::write(dir.join("web/wasm/src/lib.rs"), "pub fn engine() {}\n").unwrap();
    std::fs::write(
        dir.join("web/wasm/build.rs"),
        format!(
            "const CONSUMED_CRATES: [&str; 2] = [\n    \"fchem-elements\",\n    \"fchem-xcheck\",\n];\n\
             const INCLUDED_EXAMPLES: [&str; 1] = [\"{example}\"];\n"
        ),
    )
    .unwrap();
    let (closure, files) = wasm_closure(&dir).unwrap();
    std::fs::write(
        dir.join("web/src/wasm-manifest.json"),
        format!(
            "{{\"schema\":\"fchem.wasm-manifest.v1\",\"closure_b3\":\"{closure}\",\"crates\":[],\"file_count\":{files},\"wasm_sha256\":\"\"}}\n"
        ),
    )
    .unwrap();

    // 5. Fresh journey receipt (< 14d old), in a journey's own folder as in the repository.
    write_receipt(&dir, "known-answer", "2026-12-18");

    // 6. Clean .beads/issues.jsonl (unique CGR-08 close evidence, no dangling deps)
    std::fs::write(
        dir.join(".beads/issues.jsonl"),
        "{\"id\":\"fc-1\",\"issue_type\":\"task\",\"status\":\"closed\",\"close_reason\":\"Verified via cargo test -p fchem-elements --test table (12 passed, 0 failed) b3:1111111111111111111111111111111111111111111111111111111111111111\",\"dependencies\":[]}\n",
    )
    .unwrap();

    dir
}

#[test]
fn clean_fixture_passes_readonly_under_10s_with_zero_obstructions() {
    let dir = build_coherent_fixture("doctor-clean");
    let before = hash_tree(&dir);
    let eval_date = UtcDate {
        year: 2026,
        month: 12,
        day: 19,
    };
    let opts = DoctorOptions::live(dir.clone())
        .with_eval_date(eval_date, 1_797_650_000)
        .with_infra_override(clean_infra());
    let started = Instant::now();
    let rep = run_doctor(&opts);
    let after = hash_tree(&dir);

    assert_eq!(before, after, "xtask doctor MUST be strictly read-only (0 file mutations)");
    assert!(rep.is_ok(), "coherent fixture must pass: {}", rep.to_text(true));
    assert_eq!(rep.exit_code(), 0);
    assert!(rep.obstructions().is_empty(), "H^1 must be 0 when cover agrees");
    assert!(rep.wall_ms() < 10_000, "doctor must finish in < 10 s");

    let json = rep.to_json();
    assert!(json.contains(DOCTOR_SCHEMA));
    assert!(json.contains("\"h1_zero\":true"));
    assert!(json.contains("\"fchem.galaxy-brain.v1\""));
    assert!(json.contains("\"fchem.artifact-graph.v1\""));
    assert!(json.contains("\"level_0_traffic_light\":\"green\""));

    let line = RunLine::check("BD-001", "FW-71.02/doctor-clean-readonly", started)
        .input("doctor_json", digest(json.as_bytes()))
        .outcome("PASS")
        .extra("fw_bead", "\"FW-71.02\"".to_owned())
        .render()
        .unwrap();
    ci_support::assert_lines_validate(&[line]);
}

#[test]
fn five_planted_faults_and_three_cech_overlap_corruptions_localize_and_fail() {
    let eval_date = UtcDate {
        year: 2026,
        month: 12,
        day: 19,
    };

    // Planted 1: 14-day stale journey receipt -> exit 1 + ledger/journeys obstruction + action.
    let d1 = build_coherent_fixture("doctor-stale-journey");
    write_receipt(&d1, "known-answer", "2026-12-01");
    let r1 = run_doctor(
        &DoctorOptions::live(d1)
            .with_eval_date(eval_date, 1_797_650_000)
            .with_infra_override(clean_infra()),
    );
    assert_eq!(r1.exit_code(), 1);
    assert!(r1.obstructions().iter().any(|o| o.cover_edge() == "ledger/journeys <-> crates"));
    assert!(r1.top_unblock_actions().iter().any(|a| a.check_id() == "check-journey-coverage"));

    // Planted 2 (Cech edge c): uncovered file under registries/ -> localized obstruction.
    let d2 = build_coherent_fixture("doctor-uncovered-reg");
    std::fs::write(d2.join("registries/rogue.toml"), "x = 1\n").unwrap();
    let r2 = run_doctor(
        &DoctorOptions::live(d2)
            .with_eval_date(eval_date, 1_797_650_000)
            .with_infra_override(clean_infra()),
    );
    assert_eq!(r2.exit_code(), 1);
    assert_eq!(r2.obstructions().len(), 1);
    assert_eq!(
        r2.obstructions()[0].cover_edge(),
        "registries/non_deletion.toml <-> registries/"
    );
    assert!(r2.top_unblock_actions().iter().any(|a| a.check_id() == "check-non-deletion"));

    // Planted 3: CGR-08 generic close reason -> exit 1 + .beads obstruction + action.
    let d3 = build_coherent_fixture("doctor-generic-close");
    std::fs::write(
        d3.join(".beads/issues.jsonl"),
        "{\"id\":\"fc-9\",\"issue_type\":\"task\",\"status\":\"closed\",\"close_reason\":\"Done\",\"dependencies\":[]}\n",
    )
    .unwrap();
    let r3 = run_doctor(
        &DoctorOptions::live(d3)
            .with_eval_date(eval_date, 1_797_650_000)
            .with_infra_override(clean_infra()),
    );
    assert_eq!(r3.exit_code(), 1);
    assert!(r3.obstructions().iter().any(|o| o.cover_edge() == ".beads <-> fchem-claims/CGR-08"));
    assert!(r3.top_unblock_actions().iter().any(|a| a.check_id() == "check-closures"));

    // Planted 4 (Cech edge a): web/wasm <-> crates drift -> localized obstruction.
    let d4 = build_coherent_fixture("doctor-wasm-drift");
    std::fs::write(d4.join("crates/fchem-xcheck/src/lib.rs"), "pub fn xcheck() -> u64 { 99 }\n")
        .unwrap();
    let r4 = run_doctor(
        &DoctorOptions::live(d4)
            .with_eval_date(eval_date, 1_797_650_000)
            .with_infra_override(clean_infra()),
    );
    assert_eq!(r4.exit_code(), 1);
    assert_eq!(r4.obstructions().len(), 1);
    assert_eq!(r4.obstructions()[0].cover_edge(), "web/wasm <-> crates");
    assert!(r4.top_unblock_actions().iter().any(|a| a.check_id() == "wasm-manifest-sync"));

    // Planted 5: synthetic low-disk override -> exit 1 + P1 infra action.
    let d5 = build_coherent_fixture("doctor-low-disk");
    let low_disk = PreflightInputs {
        local: VolumeReading {
            path: "/".to_owned(),
            free_gib: Some(5.0),
            capacity_pct: Some(98),
            note: "low".to_owned(),
        },
        build_ssd: Some(VolumeReading {
            path: "/Volumes/SANDISK_SSD".to_owned(),
            free_gib: Some(1.0),
            capacity_pct: Some(99),
            note: "full".to_owned(),
        }),
        sbh: SbhReading {
            checked: true,
            passed: false,
            detail: "disk full".to_owned(),
        },
        rch: RchReading {
            checked: true,
            available: false,
            workers_healthy: 0,
            workers_total: 4,
            posture: "none".to_owned(),
            note: "no workers".to_owned(),
        },
    };
    let r5 = run_doctor(
        &DoctorOptions::live(d5)
            .with_eval_date(eval_date, 1_797_650_000)
            .with_infra_override(low_disk),
    );
    assert_eq!(r5.exit_code(), 1);
    assert_eq!(r5.top_unblock_actions()[0].check_id(), "check-infra-preflight");

    // Planted 6 (Cech edge b): formal/rust_source_pins.toml <-> crates/fchem-elements drift. The engine is built from the
    // same crate, so it is stale too: exactly these two edges fail.
    let d6 = build_coherent_fixture("doctor-formal-drift");
    std::fs::write(
        d6.join("crates/fchem-elements/src/lib.rs"),
        "pub const ATOMIC: u64 = 13;\n",
    )
    .unwrap();
    let r6 = run_doctor(
        &DoctorOptions::live(d6)
            .with_eval_date(eval_date, 1_797_650_000)
            .with_infra_override(clean_infra()),
    );
    assert_eq!(r6.exit_code(), 1);
    let mut edges: Vec<&str> = r6.obstructions().iter().map(|o| o.cover_edge()).collect();
    edges.sort_unstable();
    assert_eq!(
        edges,
        ["formal/rust_source_pins.toml <-> crates/fchem-elements", "web/wasm <-> crates"]
    );
    assert!(r6.top_unblock_actions().iter().any(|a| a.check_id() == "check-formal-pins"));
    assert!(r6.top_unblock_actions().iter().any(|a| a.check_id() == "wasm-manifest-sync"));
}

/// A fixed closure, worked out outside this repository's code with `b3sum`, so a change to the rule cannot hide in a
/// fixture that uses the rule itself. The rule must stay equal to `web/wasm/build.rs`.
#[test]
fn engine_closure_matches_an_independent_calculation() {
    let dir = build_coherent_fixture("doctor-closure-known");
    // Keep the original five input bytes fixed. The bridge also requires three manifests and the lock.
    let mut subset = b"org.franken-chemistry.web.wasm-closure.v1\n".to_vec();
    for rel in [
        "crates/fchem-elements/src/lib.rs",
        "crates/fchem-formula/examples/formula.rs",
        "crates/fchem-xcheck/src/lib.rs",
        "web/wasm/build.rs",
        "web/wasm/src/lib.rs",
    ] {
        let hash = digest(&std::fs::read(dir.join(rel)).unwrap());
        subset.extend_from_slice(format!("{rel}\0{}\n", &hash[3..]).as_bytes());
    }
    assert_eq!(
        digest(&subset),
        "b3:0268c94e6b2e936daee5795c778ec39179e3d3e7663f173eb0f87260fa8c0886"
    );
    assert_eq!(
        wasm_closure(&dir).unwrap(),
        (
            "b3:9775cdf47272a0ede0122cd23664116ebb6a3a85f71fd3d3b9cb00ceee549659".to_owned(),
            9
        )
    );
}

#[test]
fn missing_inputs_and_unlisted_dependencies_cannot_disappear_from_the_engine_digest() {
    use std::io::Write;

    let dir = build_coherent_fixture("doctor-missing-input");
    let build = dir.join("web/wasm/build.rs");
    let source = std::fs::read_to_string(&build).unwrap();
    std::fs::write(build, source.replace("formula.rs", "absent.rs")).unwrap();
    assert!(wasm_closure(&dir).unwrap_err().contains("absent.rs"));

    let dir = build_coherent_fixture("doctor-unlisted-script");
    std::fs::write(dir.join("crates/fchem-xcheck/build.rs"), "fn main() {}\n").unwrap();
    assert!(
        wasm_closure(&dir)
            .unwrap_err()
            .contains("unlisted build script")
    );

    let dir = build_coherent_fixture("doctor-local-dependency");
    let mut lock = std::fs::OpenOptions::new()
        .append(true)
        .open(dir.join("web/wasm/Cargo.lock"))
        .unwrap();
    writeln!(
        lock,
        "\n[[package]]\nname = \"fchem-registry\"\nversion = \"0.1.0\""
    )
    .unwrap();
    assert!(wasm_closure(&dir).unwrap_err().contains("local packages"));
}

#[cfg(unix)]
#[test]
fn linked_source_directories_are_refused_before_recursion() {
    let dir = build_coherent_fixture("doctor-linked-input");
    let src = dir.join("web/wasm/src");
    std::os::unix::fs::symlink(dir.join("crates/fchem-xcheck/src"), src.join("alias")).unwrap();
    assert!(wasm_closure(&dir).unwrap_err().contains("symlink"));
}

#[cfg(unix)]
#[test]
fn a_fresh_receipt_outside_the_ledger_cannot_thaw_a_crate() {
    use std::fs;
    use std::os::unix::fs::symlink;

    for kind in ["receipt", "directory", "log"] {
        let dir = build_coherent_fixture(&format!("doctor-linked-{kind}"));
        let folder = dir.join("ledger/journeys/J-A-01");
        let outside = dir.join("elsewhere");
        fs::create_dir(&outside).unwrap();
        for ext in ["json", "jsonl"] {
            fs::copy(
                folder.join(format!("known-answer.{ext}")),
                outside.join(format!("fresh.{ext}")),
            )
            .unwrap();
        }
        write_receipt(&dir, "known-answer", "2026-12-01");
        let name = match kind {
            "directory" => {
                symlink(&outside, folder.join("borrowed")).unwrap();
                "borrowed"
            }
            "receipt" => {
                symlink(outside.join("fresh.json"), folder.join("added.json")).unwrap();
                fs::copy(outside.join("fresh.jsonl"), folder.join("added.jsonl")).unwrap();
                "added.json"
            }
            _ => {
                fs::copy(outside.join("fresh.json"), folder.join("added.json")).unwrap();
                symlink(outside.join("fresh.jsonl"), folder.join("added.jsonl")).unwrap();
                "added.jsonl"
            }
        };
        let date = UtcDate {
            year: 2026,
            month: 12,
            day: 19,
        };
        let opts = DoctorOptions::live(dir)
            .with_eval_date(date, 1_797_650_000)
            .with_infra_override(clean_infra());
        let rep = run_doctor(&opts);
        assert_eq!(rep.exit_code(), 1, "{kind}");
        assert!(
            rep.top_unblock_actions().iter().any(|action| {
                action.check_id() == "check-journey-coverage" && action.reason().contains(name)
            }),
            "{}",
            rep.to_text(true)
        );
    }
}

#[test]
fn actual_engine_sources_match_the_local_lock() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let (closure, files) = wasm_closure(root).unwrap();
    println!("FW-71.03 checkout {closure} files={files}");
    assert!(files > 0 && closure.starts_with("b3:"));
}

/// An input that cannot be read must fail the run, and an old receipt is fine once a newer one exercises its crate.
#[test]
fn unreadable_inputs_fail_and_superseded_receipts_pass() {
    let eval_date = UtcDate { year: 2026, month: 12, day: 19 };
    let run = |dir: PathBuf| {
        run_doctor(&DoctorOptions::live(dir).with_eval_date(eval_date, 1_797_650_000).with_infra_override(clean_infra()))
    };
    let old = build_coherent_fixture("doctor-superseded");
    write_receipt(&old, "older", "2026-11-01");
    assert!(run(old).is_ok(), "the newest receipt of each crate decides");

    let future = build_coherent_fixture("doctor-future");
    write_receipt(&future, "known-answer", "2026-12-20");
    for other in [None, Some("2026-12-05")] {
        if let Some(day) = other {
            write_receipt(&future, "older", day);
        }
        let rep = run(future.clone());
        assert_eq!(rep.exit_code(), 1);
        assert!(
            rep.top_unblock_actions()
                .iter()
                .any(|a| a.check_id() == "check-journey-coverage")
        );
    }
    write_receipt(&future, "known-answer", "2026-12-19");
    assert!(run(future).is_ok(), "same-day receipts count");

    for (name, file, text, check) in [
        ("doctor-bad-receipt", "ledger/journeys/J-A-01/known-answer.json", "not json", "check-journey-coverage"),
        ("doctor-bad-manifest", "web/src/wasm-manifest.json", "{\"schema\":\"fchem.wasm-manifest.v1\"}", "wasm-manifest-sync"),
        ("doctor-bad-tracker", ".beads/issues.jsonl", "not json\n", "check-beads-hygiene"),
    ] {
        let dir = build_coherent_fixture(name);
        std::fs::write(dir.join(file), text).unwrap();
        let rep = run(dir);
        assert_eq!(rep.exit_code(), 1, "{file}");
        assert_eq!(rep.tier_a_gates().get(check).map(String::as_str), Some("FAIL"), "{file}");
        assert!(rep.top_unblock_actions().iter().any(|a| a.check_id() == check), "{file}");
    }
}

/// A broken companion run log after an older stale receipt must report the unreadable log path,
/// never an age-based `H1-JOURNEY-STALE` obstruction derived from the partial prefix before the error.
#[test]
fn broken_journey_log_reports_unreadable_without_prefix_staleness() {
    let eval_date = UtcDate {
        year: 2026,
        month: 12,
        day: 19,
    };
    for (tag, bad_log) in [("empty", ""), ("malformed", "not json\n")] {
        let dir = build_coherent_fixture(&format!("doctor-broken-log-{tag}"));
        write_receipt(&dir, "a-stale", "2026-11-01");
        write_receipt(&dir, "b-broken", "2026-12-18");
        std::fs::write(dir.join("ledger/journeys/J-A-01/b-broken.jsonl"), bad_log).unwrap();
        write_receipt(&dir, "z-fresh", "2026-12-18");
        let rep = run_doctor(
            &DoctorOptions::live(dir)
                .with_eval_date(eval_date, 1_797_650_000)
                .with_infra_override(clean_infra()),
        );
        assert_eq!(rep.exit_code(), 1, "{tag}");
        assert_eq!(
            rep.tier_a_gates()
                .get("check-journey-coverage")
                .map(String::as_str),
            Some("FAIL"),
            "{tag}"
        );
        assert!(
            rep.obstructions().iter().any(|o| {
                o.cover_edge() == "ledger/journeys <-> crates"
                    && o.left_digest() == "unreadable"
                    && o.detail().contains("b-broken.jsonl")
            }),
            "{tag}: {:?}",
            rep.obstructions()
        );
        assert!(
            !rep.obstructions().iter().any(|o| {
                o.obstruction_id() == "H1-JOURNEY-STALE"
                    && (o.left_digest().starts_with("age:")
                        || o.detail().contains("days ago")
                        || o.left_view().contains("a-stale.json"))
            }),
            "{tag}: {:?}",
            rep.obstructions()
        );
        assert!(
            rep.top_unblock_actions().iter().any(|a| {
                a.check_id() == "check-journey-coverage" && a.reason().contains("b-broken.jsonl")
            }),
            "{tag}: {:?}",
            rep.top_unblock_actions()
        );
    }
}
