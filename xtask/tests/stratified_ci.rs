#![forbid(unsafe_code)]
//! BD-027.29: Planted 1-byte cache-invalidation, tampered-cache rejection, Salsa early-cutoff,
//! S3-FIFO byte-cap eviction, Tier A/B/C execution order, and Tropical Max-Plus latency envelope
//! tests for Stratified CI (BD-027.28).

#[path = "ci_support/mod.rs"]
mod ci_support;

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use xtask::check_color::cache::{
    CacheConfig, CacheError, CacheHitKind, S3FifoIndex, compute_closure_keys, disk_cache_bytes,
    materialize_rustdoc_dir, pub_api_color_sig_b3, remove_rustdoc_dir, resolve_docs_with, store_cached_artifact,
    verify_cached_file,
};
use xtask::check_color::handle::{self, HandleRule};
use xtask::check_color::rustdoc::{Doc, Universe};
use xtask::check_color::{Options, Package, Rule, run_with_meta};
use xtask::check_schedule::{MetadataDep, MetadataPackage, ResolveDep, ResolveNode, WorkspaceMetadata};
use xtask::ci::lanes::{LANE_TIMEOUT_S, Lane};
use xtask::ci::registry::{Arm, Dirs, Entry, Kind, REGISTRY};
use xtask::ci::run::{LaneCachePolicy, run_lane_with_cache};
use xtask::ci::tiers::{
    MergeTier, StageDuration, TIER_B_CHECKS, TIER_C_CHECKS, classify, compute_tropical_certificate, prepare_metadata,
};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;

fn clean_rustdoc_json(crate_name: &str, id_offset: u64, with_bare_admitted_color: bool) -> String {
    let root_id = id_offset;
    let struct_id = id_offset + 10;
    let field_id = id_offset + 11;
    let color_path_id = id_offset + 90;
    let field_ty = if with_bare_admitted_color {
        format!("{{\"resolved_path\":{{\"path\":\"fs_evidence::AdmittedColor\",\"id\":{color_path_id},\"args\":null}}}}")
    } else {
        "{\"primitive\":\"u64\"}".to_owned()
    };
    let field_name = if with_bare_admitted_color { "leaked_color" } else { "count" };
    format!(
        "{{\
          \"root\":{root_id},\
          \"crate_version\":\"0.1.0\",\
          \"includes_private\":true,\
          \"index\":{{\
            \"{root_id}\":{{\"id\":{root_id},\"crate_id\":0,\"name\":\"{crate_name}\",\"visibility\":\"public\",\"inner\":{{\"module\":{{\"is_crate\":true,\"items\":[{struct_id}]}}}}}},\
            \"{struct_id}\":{{\"id\":{struct_id},\"crate_id\":0,\"name\":\"Summary\",\"visibility\":\"public\",\"inner\":{{\"struct\":{{\"kind\":{{\"plain\":{{\"fields\":[{field_id}],\"has_stripped_fields\":false}}}}}}}}}},\
            \"{field_id}\":{{\"id\":{field_id},\"crate_id\":0,\"name\":\"{field_name}\",\"visibility\":\"crate\",\"inner\":{{\"struct_field\":{field_ty}}}}}\
          }},\
          \"paths\":{{\
            \"{root_id}\":{{\"crate_id\":0,\"path\":[\"{crate_name}\"],\"kind\":\"module\"}},\
            \"{struct_id}\":{{\"crate_id\":0,\"path\":[\"{crate_name}\",\"Summary\"],\"kind\":\"struct\"}},\
            \"{color_path_id}\":{{\"crate_id\":1,\"path\":[\"fs_evidence\",\"admitted\",\"AdmittedColor\"],\"kind\":\"struct\"}}\
          }},\
          \"external_crates\":{{\"1\":{{\"name\":\"fs_evidence\"}}}},\
          \"format_version\":61\
        }}"
    )
}

fn synthetic_workspace(root: &Path) -> (WorkspaceMetadata, Vec<Package>) {
    std::fs::create_dir_all(root.join("crates/fchem-leaf/src")).unwrap();
    std::fs::create_dir_all(root.join("crates/fchem-top/src")).unwrap();
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::create_dir_all(root.join("web")).unwrap();
    std::fs::create_dir_all(root.join("registries")).unwrap();

    std::fs::write(root.join("rust-toolchain.toml"), "[toolchain]\nchannel = \"nightly-2026-08-31\"\n").unwrap();
    std::fs::write(root.join("Cargo.lock"), "version = 4\n").unwrap();
    std::fs::write(root.join("docs/notes.md"), "initial doc\n").unwrap();
    std::fs::write(root.join("web/index.html"), "<html>ok</html>\n").unwrap();
    std::fs::write(
        root.join("crates/fchem-leaf/Cargo.toml"),
        "[package]\nname = \"fchem-leaf\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::write(
        root.join("crates/fchem-leaf/src/lib.rs"),
        "pub struct Summary { count: u64 }\npub fn ok() -> u64 { 1 }\n",
    )
    .unwrap();
    std::fs::write(
        root.join("crates/fchem-top/Cargo.toml"),
        "[package]\nname = \"fchem-top\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nfchem-leaf = { path = \"../fchem-leaf\" }\n",
    )
    .unwrap();
    std::fs::write(
        root.join("crates/fchem-top/src/lib.rs"),
        "pub struct Summary { count: u64 }\npub fn top() -> u64 { fchem_leaf::ok() }\n",
    )
    .unwrap();

    let leaf_manifest = root.join("crates/fchem-leaf/Cargo.toml");
    let top_manifest = root.join("crates/fchem-top/Cargo.toml");
    let meta = WorkspaceMetadata {
        workspace_root: root.display().to_string(),
        workspace_members: vec!["leaf-id".to_owned(), "top-id".to_owned()],
        packages: vec![
            MetadataPackage {
                id: "leaf-id".to_owned(),
                name: "fchem-leaf".to_owned(),
                manifest_path: leaf_manifest.display().to_string(),
                dependencies: Vec::new(),
            },
            MetadataPackage {
                id: "top-id".to_owned(),
                name: "fchem-top".to_owned(),
                manifest_path: top_manifest.display().to_string(),
                dependencies: vec![MetadataDep {
                    name: "fchem-leaf".to_owned(),
                    rename: None,
                    kind: None,
                    path: Some(root.join("crates/fchem-leaf").display().to_string()),
                }],
            },
        ],
        resolve_nodes: vec![
            ResolveNode {
                id: "leaf-id".to_owned(),
                deps: Vec::new(),
            },
            ResolveNode {
                id: "top-id".to_owned(),
                deps: vec![ResolveDep {
                    name: "fchem_leaf".to_owned(),
                    pkg: "leaf-id".to_owned(),
                }],
            },
        ],
    };
    let pkgs = vec![
        Package {
            name: "fchem-leaf".to_owned(),
            dir: root.join("crates/fchem-leaf"),
            manifest: leaf_manifest,
        },
        Package {
            name: "fchem-top".to_owned(),
            dir: root.join("crates/fchem-top"),
            manifest: top_manifest,
        },
    ];
    (meta, pkgs)
}

#[test]
fn tier_a_runs_before_tier_b_and_c_and_surfaces_every_tier_a_failure() {
    // 1. Live REGISTRY Merge classification covers all 10 Tier-B and 9 Tier-C checks cleanly.
    let merge_entries: Vec<&Entry> = REGISTRY.iter().filter(|e| e.lane == Lane::Merge).collect();
    let tier_a_count = merge_entries.iter().filter(|e| classify(e) == MergeTier::TierA).count();
    let tier_b_count = merge_entries.iter().filter(|e| classify(e) == MergeTier::TierB).count();
    let tier_c_count = merge_entries.iter().filter(|e| classify(e) == MergeTier::TierC).count();
    assert_eq!(tier_b_count, TIER_B_CHECKS.len(), "exact 10 Tier-B checks");
    assert_eq!(tier_c_count, TIER_C_CHECKS.len(), "exact 9 Tier-C checks");
    assert!(tier_a_count >= 20, "at least the 20 baseline Tier-A zero-cargo checks");

    // 2. Execute synthetic Merge lane with 2 failing Tier-A checks + 1 Tier-B + 1 Tier-C check.
    let dir = ci_support::scratch("stratified-tiers");
    std::fs::create_dir_all(dir.join(".cargo")).unwrap();
    std::fs::write(
        dir.join(".cargo/config.toml"),
        "[build]\njobs = 8\n[env]\nRAYON_NUM_THREADS = \"8\"\nRUST_TEST_THREADS = \"8\"\n",
    )
    .unwrap();
    let fake_xtask = ci_support::script(
        &dir,
        "fake-xtask.sh",
        "case \"$1\" in\n  loc|plan-check) echo \"planted fail $1\" >&2; exit 1 ;;\n  *) echo \"ok $1\"; exit 0 ;;\nesac",
    );
    static ARMS: &[Arm] = &[
        Arm {
            package: "xtask",
            target: "stratified_ci",
            test: "tier_a_runs_before_tier_b_and_c_and_surfaces_every_tier_a_failure",
            dirs: Dirs::Both,
        },
    ];
    let registry = vec![
        // Intentionally list Tier C before Tier B before Tier A to prove orchestrator stratifies.
        Entry {
            name: "check-color",
            lane: Lane::Merge,
            kind: Kind::Xtask(&["check-color"]),
            bead: "BD-023",
            ids: "G-VV-CGR-03",
            timeout_s: 60,
            arms: ARMS,
        },
        Entry {
            name: "check-schedule",
            lane: Lane::Merge,
            kind: Kind::Xtask(&["check-schedule"]),
            bead: "BD-017",
            ids: "G-SUB-05",
            timeout_s: 60,
            arms: ARMS,
        },
        Entry {
            name: "loc",
            lane: Lane::Merge,
            kind: Kind::Xtask(&["loc"]),
            bead: "BD-027",
            ids: "KILL-SUB-04",
            timeout_s: 60,
            arms: ARMS,
        },
        Entry {
            name: "plan-check",
            lane: Lane::Merge,
            kind: Kind::Xtask(&["plan-check"]),
            bead: "BD-027",
            ids: "G-SUB-01",
            timeout_s: 60,
            arms: ARMS,
        },
    ];
    let cargo = ci_support::fake_cargo(&dir, "fake-cargo.sh", &ci_support::all_ok(&registry), 0);
    let sbh = ci_support::script(&dir, "fake-sbh.sh", "exit 0");
    let mut cfg = ci_support::lane(Lane::Merge, &dir, &dir, &registry, &fake_xtask, &cargo, &sbh);
    cfg.jobs = 1;
    // Use repo root only for arm-source lookup? No, point root at dir? Wait: check_arm_sources
    // checks cfg.root/xtask/tests/stratified_ci.rs, so copy this test file stub or check order.
    std::fs::create_dir_all(dir.join("xtask/tests")).unwrap();
    std::fs::write(
        dir.join("xtask/tests/stratified_ci.rs"),
        "#[test]\nfn tier_a_runs_before_tier_b_and_c_and_surfaces_every_tier_a_failure() {}\n",
    )
    .unwrap();

    let report = run_lane_with_cache(&cfg, &LaneCachePolicy::default());
    assert_eq!(report.exit, 1);
    let failed = report.failed();
    assert!(failed.contains("loc"), "first Tier-A failure must surface");
    assert!(
        failed.contains("plan-check"),
        "second Tier-A failure must surface without early masking"
    );
    let pos = |name: &str| {
        report
            .execution_order
            .iter()
            .position(|x| x == name)
            .unwrap_or_else(|| panic!("{name} missing from {:?}", report.execution_order))
    };
    assert!(pos("loc") < pos("check-schedule"), "Tier A before Tier B");
    assert!(pos("plan-check") < pos("check-schedule"), "Tier A before Tier B");
    assert!(pos("check-schedule") < pos("check-color"), "Tier B before Tier C");

    let cert = report.tropical_latency.as_ref().expect("tropical certificate");
    assert!(cert.within_budget());
    assert!(report.lines.iter().any(|l| l.contains("fchem.tropical-latency.v1")));
    ci_support::assert_report_lines(&report);
}

#[test]
fn closure_b3_1byte_invalidation_docs_web_invariance_and_salsa_early_cutoff() {
    let dir = ci_support::scratch("closure-salsa");
    let (meta, pkgs) = synthetic_workspace(&dir);

    let k0 = compute_closure_keys(&dir, &meta, &pkgs).unwrap();

    // 1. Editing docs/ and web/ leaves closure_b3 bit-identical.
    std::fs::write(dir.join("docs/notes.md"), "edited doc 1 byte!\n").unwrap();
    std::fs::write(dir.join("web/index.html"), "<html>edited</html>\n").unwrap();
    let k_docs = compute_closure_keys(&dir, &meta, &pkgs).unwrap();
    assert_eq!(k0["fchem-leaf"].closure_b3(), k_docs["fchem-leaf"].closure_b3());
    assert_eq!(k0["fchem-top"].closure_b3(), k_docs["fchem-top"].closure_b3());

    // 2. 1-byte edit to transitive dep fchem-leaf/src/lib.rs changes BOTH leaf and top closure_b3.
    std::fs::write(
        dir.join("crates/fchem-leaf/src/lib.rs"),
        "// private comment\npub struct Summary { count: u64 }\npub fn ok() -> u64 { 1 }\n",
    )
    .unwrap();
    let k_leaf_edit = compute_closure_keys(&dir, &meta, &pkgs).unwrap();
    assert_ne!(k0["fchem-leaf"].closure_b3(), k_leaf_edit["fchem-leaf"].closure_b3());
    assert_ne!(k0["fchem-top"].closure_b3(), k_leaf_edit["fchem-top"].closure_b3());

    // 3. 1-byte edit to Cargo.lock and rust-toolchain.toml each invalidate closure_b3.
    std::fs::write(dir.join("Cargo.lock"), "version = 4\n# bump\n").unwrap();
    let k_lock = compute_closure_keys(&dir, &meta, &pkgs).unwrap();
    assert_ne!(k_leaf_edit["fchem-leaf"].closure_b3(), k_lock["fchem-leaf"].closure_b3());
    std::fs::write(
        dir.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"nightly-2026-09-01\"\n",
    )
    .unwrap();
    let k_tc = compute_closure_keys(&dir, &meta, &pkgs).unwrap();
    assert_ne!(k_lock["fchem-leaf"].closure_b3(), k_tc["fchem-leaf"].closure_b3());

    // 4. Populate rustdoc cache -> second run gets 100% closure hits (0 generator calls).
    let cache_dir = dir.join("rustdoc-cache");
    let cfg = CacheConfig::new(cache_dir.clone(), 64, false);
    let mut gen_calls: Vec<String> = Vec::new();
    let t_cold = Instant::now();
    let (docs1, stats1) = resolve_docs_with(&dir, &meta, &pkgs, &cfg, |p| {
        gen_calls.push(p.name.clone());
        Ok(clean_rustdoc_json(&p.name.replace('-', "_"), 0, false))
    })
    .unwrap();
    let cold_ms = t_cold.elapsed().as_millis();
    assert_eq!(docs1.len(), 2);
    assert_eq!(gen_calls, vec!["fchem-leaf", "fchem-top"]);
    assert_eq!(stats1.cold_generations(), 2);

    gen_calls.clear();
    let t_warm = Instant::now();
    let (_docs2, stats2) = resolve_docs_with(&dir, &meta, &pkgs, &cfg, |p| {
        gen_calls.push(p.name.clone());
        Ok(clean_rustdoc_json(&p.name.replace('-', "_"), 0, false))
    })
    .unwrap();
    let warm_ms = t_warm.elapsed().as_millis();
    assert!(gen_calls.is_empty(), "warm run must skip regeneration");
    assert_eq!(stats2.closure_hits(), 2);

    // 5. Private-only edit in leaf (even with rustdoc numeric IDs shifted by +100!) triggers
    //    rebuild of fchem-leaf ONLY and Salsa early-cutoff hit for downstream fchem-top!
    std::fs::write(
        dir.join("crates/fchem-leaf/src/lib.rs"),
        "// another private edit\npub struct Summary { count: u64 }\nfn helper() -> u64 { 2 }\npub fn ok() -> u64 { helper() }\n",
    )
    .unwrap();
    gen_calls.clear();
    let (_docs3, stats3) = resolve_docs_with(&dir, &meta, &pkgs, &cfg, |p| {
        gen_calls.push(p.name.clone());
        Ok(clean_rustdoc_json(&p.name.replace('-', "_"), 100, false))
    })
    .unwrap();
    assert_eq!(gen_calls, vec!["fchem-leaf"], "downstream fchem-top must hit Salsa early cutoff");
    assert_eq!(stats3.per_crate()["fchem-leaf"], CacheHitKind::ColdGenerated);
    assert_eq!(stats3.per_crate()["fchem-top"], CacheHitKind::EarlyCutoffHit);

    // 6. Planted public-API bare AdmittedColor field in fchem-leaf changes pub_api_color_sig_b3,
    //    defeats early cutoff for downstream fchem-top, and FAILS cgr-03/handle!
    let clean_doc = Doc::parse("fchem-leaf", &clean_rustdoc_json("fchem_leaf", 0, false)).unwrap();
    let bad_json = clean_rustdoc_json("fchem_leaf", 0, true);
    let bad_doc = Doc::parse("fchem-leaf", &bad_json).unwrap();
    assert_ne!(
        pub_api_color_sig_b3(&clean_doc),
        pub_api_color_sig_b3(&bad_doc),
        "bare AdmittedColor field must change pub_api_color_sig_b3"
    );
    std::fs::write(
        dir.join("crates/fchem-leaf/src/lib.rs"),
        "pub struct Summary { leaked_color: fs_evidence::AdmittedColor }\n",
    )
    .unwrap();
    gen_calls.clear();
    let (docs_bad, stats_bad) = resolve_docs_with(&dir, &meta, &pkgs, &cfg, |p| {
        gen_calls.push(p.name.clone());
        Ok(clean_rustdoc_json(&p.name.replace('-', "_"), 200, p.name == "fchem-leaf"))
    })
    .unwrap();
    assert_eq!(
        gen_calls,
        vec!["fchem-leaf", "fchem-top"],
        "public API colour change must force downstream recomputation (no stale early cutoff)"
    );
    assert_eq!(stats_bad.early_cutoff_hits(), 0);
    let universe = Universe::new(docs_bad.into_iter().map(|(d, _)| d).collect());
    let findings = handle::check_package(&universe, 0).expect("handle check");
    assert!(
        findings.iter().any(|f| f.rule == HandleRule::BareAdmittedColor),
        "planted bare AdmittedColor field must fail cgr-03/handle"
    );

    // 7. Planted raw Color::Validated literal in cached crate fails BOTH cached and --no-cache runs!
    std::fs::write(
        dir.join("crates/fchem-leaf/src/lib.rs"),
        "pub fn cheat() { let _ = Color::Validated; }\n",
    )
    .unwrap();
    let mut opts_cached = Options::all(&dir);
    opts_cached.handle = false;
    opts_cached.promotion = false;
    opts_cached.verifier = false;
    opts_cached.cache_dir = Some(cache_dir.clone());
    opts_cached.no_cache = false;
    let mut opts_cold = opts_cached.clone();
    opts_cold.no_cache = true;
    let rep_cached = run_with_meta(&dir, Some(&meta), &pkgs, &opts_cached).unwrap();
    let rep_cold = run_with_meta(&dir, Some(&meta), &pkgs, &opts_cold).unwrap();
    assert_eq!(rep_cached.findings, rep_cold.findings);
    assert!(
        rep_cached.findings.iter().any(|f| f.rule == Rule::Literal),
        "raw Color::Validated literal must fail check-color regardless of cache"
    );

    // Emit and validate §56.0 timing log line via check-log reader.
    let line = RunLine::check("BD-027.29", "stratified-ci/warm-vs-cold", t_cold)
        .input("cache_dir", digest(cache_dir.display().to_string().as_bytes()))
        .outcome("PASS")
        .extra("cold_ms", cold_ms.to_string())
        .extra("warm_ms", warm_ms.to_string())
        .render()
        .unwrap();
    ci_support::assert_lines_validate(&[line]);
}

#[test]
fn tampered_cache_rejected_s3fifo_cap_enforced_and_tropical_overrun_flagged() {
    let dir = ci_support::scratch("tamper-s3fifo-tropical");
    let (meta, pkgs) = synthetic_workspace(&dir);
    let cache_dir = dir.join("rustdoc-cache");
    let cfg = CacheConfig::new(cache_dir.clone(), 64, false);

    // Populate clean cache.
    let (_docs, _stats) = resolve_docs_with(&dir, &meta, &pkgs, &cfg, |p| {
        Ok(clean_rustdoc_json(&p.name.replace('-', "_"), 0, false))
    })
    .unwrap();

    // Planted 1: Corrupt 1 byte of the cached fchem-leaf .json on disk.
    let idx = S3FifoIndex::load(&cache_dir, cfg.max_bytes());
    let leaf_ent = idx
        .small_entries()
        .iter()
        .chain(idx.main_entries().iter())
        .find(|e| e.crate_name() == "fchem-leaf")
        .expect("leaf cached")
        .clone();
    let json_path = cache_dir.join(leaf_ent.file_name());
    let mut raw = std::fs::read(&json_path).unwrap();
    raw[0] ^= 0x20; // 1-byte tamper
    std::fs::write(&json_path, &raw).unwrap();

    let err = verify_cached_file(&cache_dir, leaf_ent.file_name(), Some(leaf_ent.sidecar_b3()))
        .expect_err("1-byte tampered cache file MUST fail sidecar verification");
    assert!(matches!(err, CacheError::Tampered { .. }), "got {err:?}");

    // Resolving after tamper MUST reject corrupted bytes and regenerate cleanly.
    let (_docs2, stats2) = resolve_docs_with(&dir, &meta, &pkgs, &cfg, |p| {
        Ok(clean_rustdoc_json(&p.name.replace('-', "_"), 0, false))
    })
    .unwrap();
    assert_eq!(stats2.tamper_rejections(), 1);
    assert_eq!(stats2.per_crate()["fchem-leaf"], CacheHitKind::TamperRegenerated);

    // Planted 2: Corrupt S3-FIFO index falls back deterministically (never silently trusts).
    std::fs::write(cache_dir.join("s3fifo_index.tsv"), "CORRUPTED_HEADER\ngarbage\n").unwrap();
    let reset_idx = S3FifoIndex::load(&cache_dir, cfg.max_bytes());
    assert!(reset_idx.corrupt_reset());
    assert_eq!(reset_idx.total_bytes(), 0);

    // Planted 3: S3-FIFO bounded byte cap — insert 20 synthetic entries under tight cap;
    // hot touched entry promotes small -> main while cold one-hit entries evict first.
    let cap_dir = dir.join("s3fifo-cap");
    let max_bytes: u64 = 16 * 1024; // 16 KiB tight cap
    let mut cap_idx = S3FifoIndex::empty(max_bytes);
    let payload = "x".repeat(2048); // ~2.1 KiB per entry -> cap holds ~7 entries

    // Insert hot entry 0 and touch it twice so S3-FIFO promotes it to `main`.
    let hot_key = digest(b"hot-entry-0");
    let _ = store_cached_artifact(
        &cap_dir,
        &mut cap_idx,
        "fchem-hot",
        &hot_key,
        &hot_key,
        &hot_key,
        &payload,
    )
    .unwrap();
    assert!(cap_idx.touch(&hot_key));
    assert!(cap_idx.touch(&hot_key));

    // Insert 19 one-hit cold entries (never touched).
    for i in 1..20_u32 {
        let k = digest(format!("cold-entry-{i}").as_bytes());
        let _ = store_cached_artifact(
            &cap_dir,
            &mut cap_idx,
            &format!("fchem-cold-{i}"),
            &k,
            &k,
            &k,
            &payload,
        )
        .unwrap();
        let on_disk = disk_cache_bytes(&cap_dir).unwrap();
        assert!(
            on_disk <= max_bytes,
            "on-disk cache bytes {on_disk} exceeded S3-FIFO cap {max_bytes} at insert {i}"
        );
        assert!(cap_idx.total_bytes() <= max_bytes);
    }
    assert!(
        cap_idx.main_entries().iter().any(|e| e.closure_b3() == hot_key),
        "hot touched entry must survive in S3-FIFO main queue while cold one-hit entries evict"
    );
    assert!(
        !cap_idx.ghost_keys().is_empty(),
        "evicted one-hit small-queue entries must populate S3-FIFO ghost queue"
    );

    // Planted 4: Tropical / Max-Plus latency envelope — honest DAG fits RULE 1.1;
    // planted synthetic bottleneck exceeding 3,600 s flips within_budget to false naming bottleneck.
    let budget_ms = LANE_TIMEOUT_S * 1000;
    let honest_dag = vec![
        StageDuration::new("tier-a:loc", vec![], 800),
        StageDuration::new("tier-a:check-gates", vec![], 1_200),
        StageDuration::new(
            "tier-b:metadata",
            vec!["tier-a:loc".into(), "tier-a:check-gates".into()],
            2_500,
        ),
        StageDuration::new("tier-b:check-schedule", vec!["tier-b:metadata".into()], 3_000),
        StageDuration::new("tier-c:check-color", vec!["tier-b:check-schedule".into()], 28_000),
        StageDuration::new("tier-c:journeys", vec!["tier-c:check-color".into()], 40_000),
    ];
    let ok_cert = compute_tropical_certificate(&honest_dag, budget_ms).unwrap();
    assert!(ok_cert.within_budget());
    assert_eq!(ok_cert.critical_path_ms(), 1_200 + 2_500 + 3_000 + 28_000 + 40_000);
    assert_eq!(ok_cert.bottleneck_stage(), "tier-c:journeys");

    let overrun_dag = vec![
        StageDuration::new("tier-a:loc", vec![], 1_000),
        StageDuration::new("tier-b:metadata", vec!["tier-a:loc".into()], 2_000),
        StageDuration::new(
            "tier-c:runaway-check-color",
            vec!["tier-b:metadata".into()],
            3_650_000,
        ),
    ];
    let bad_cert = compute_tropical_certificate(&overrun_dag, budget_ms).unwrap();
    assert!(!bad_cert.within_budget(), "over-budget DAG must fail RULE 1.1 envelope");
    assert!(bad_cert.headroom_ms() < 0);
    assert_eq!(bad_cert.bottleneck_stage(), "tier-c:runaway-check-color");

    // Verify metadata-key map helper compiles cleanly with BTreeMap.
    let mut dummy: BTreeMap<String, String> = BTreeMap::new();
    dummy.insert("ok".into(), ok_cert.to_json());
    assert!(dummy["ok"].contains("fchem.tropical-latency.v1"));
}

/// A member manifest can change the dependency graph and leave the root `Cargo.toml` and `Cargo.lock` as they were, so
/// the next lane must ask cargo again.
#[test]
fn a_later_lane_sees_a_member_manifest_edit() {
    let dir = ci_support::scratch("metadata-refresh");
    synthetic_workspace(&dir);
    std::fs::write(dir.join("Cargo.toml"), "[workspace]\nmembers = [\"crates/*\"]\n").unwrap();
    let cargo = ci_support::script(&dir, "fake-cargo.sh", "cat crates/fchem-top/Cargo.toml");
    let read = || {
        let set = prepare_metadata(&dir, &cargo, &dir.join("metadata")).unwrap();
        std::fs::read_to_string(set.main_path().unwrap()).unwrap()
    };
    let before = read();
    assert!(before.contains("[dependencies]"));
    std::fs::write(
        dir.join("crates/fchem-top/Cargo.toml"),
        before.replace("[dependencies]", "[dev-dependencies]"),
    )
    .unwrap();
    assert!(read().contains("[dev-dependencies]"));
}

/// Two changes that alter a crate's rustdoc without touching its own sources: workspace-level settings, and the body of
/// a macro it expands from another crate. The public signature shows neither.
#[test]
fn rustdoc_reuse_sees_workspace_settings_and_exported_macros() {
    let dir = ci_support::scratch("rustdoc-keys");
    let (meta, pkgs) = synthetic_workspace(&dir);
    let base = compute_closure_keys(&dir, &meta, &pkgs).unwrap();
    std::fs::create_dir_all(dir.join(".cargo")).unwrap();
    for (file, text) in [
        ("Cargo.toml", "[workspace.dependencies]\nfs-evidence = { version = \"1\", features = [\"x\"] }\n"),
        (".cargo/config.toml", "[build]\nrustflags = [\"--cfg\", \"x\"]\n"),
    ] {
        let before = compute_closure_keys(&dir, &meta, &pkgs).unwrap();
        std::fs::write(dir.join(file), text).unwrap();
        let after = compute_closure_keys(&dir, &meta, &pkgs).unwrap();
        for crate_name in base.keys() {
            assert_ne!(before[crate_name].closure_b3(), after[crate_name].closure_b3(), "{file}: {crate_name}");
            assert_ne!(before[crate_name].self_b3(), after[crate_name].self_b3(), "{file}: {crate_name}");
        }
    }

    let cfg = CacheConfig::new(dir.join("rustdoc-cache"), 64, false);
    let leaf = dir.join("crates/fchem-leaf/src/lib.rs");
    let generated = |source: &str| {
        std::fs::write(&leaf, source).unwrap();
        let mut calls: Vec<String> = Vec::new();
        resolve_docs_with(&dir, &meta, &pkgs, &cfg, |p| {
            calls.push(p.name.clone());
            Ok(clean_rustdoc_json(&p.name.replace('-', "_"), 0, false))
        })
        .unwrap();
        calls
    };
    let source = |body: &str| format!("#[macro_export]\nmacro_rules! handle {{ () => {{ {body} }} }}\n");
    assert_eq!(generated(&source("pub struct H(u64);")), ["fchem-leaf", "fchem-top"]);
    assert_eq!(generated(&source("pub struct H(u64);")), Vec::<String>::new());
    assert_eq!(
        generated(&source("pub struct H(fs_evidence::AdmittedColor);")),
        ["fchem-leaf", "fchem-top"],
        "the macro now expands to a bare AdmittedColor in fchem-top"
    );
}

/// A lane's staged rustdoc copies go when it is done with them. Anything else in the directory stays.
#[test]
fn staged_rustdoc_copies_are_removed_and_nothing_else_is() {
    let dir = ci_support::scratch("rustdoc-stage");
    let (_, pkgs) = synthetic_workspace(&dir);
    let texts: BTreeMap<String, String> = pkgs.iter().map(|p| (p.name.clone(), "{}".to_owned())).collect();
    let stage = dir.join("stage");
    materialize_rustdoc_dir(&pkgs, &texts, &stage).unwrap();
    assert!(stage.join("fchem_leaf.json").is_file() && stage.join("fchem_top.json").is_file());
    remove_rustdoc_dir(&stage);
    assert!(!stage.exists());

    materialize_rustdoc_dir(&pkgs, &texts, &stage).unwrap();
    std::fs::write(stage.join("notes.txt"), "not a copy").unwrap();
    remove_rustdoc_dir(&stage);
    let left: Vec<_> = std::fs::read_dir(&stage).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left, ["notes.txt"]);
}
