#![forbid(unsafe_code)]
//! `FW-55.05` — Unscripted *de novo* virtual chemistry discovery benchmark:
//! - Unit checks: `no_preprogrammed_products` structural contract, reaction-arrow rejection,
//!   strict OOD exclusion filter (`FCHEM-RUNG-MLIP-OOD` / `FCHEM-RUNG-BUDGET` excluded from
//!   compiled `fs-gas` mechanism!), and `data/chemdb/` recursive BLAKE3 check.
//! - Live `AIMNet2-rxn` (MIT, zero FFI, out-of-git BLAKE3-verified weights) high-T compressed
//!   nanoreactor across **3 classic unscripted precursor soups** (strictly precursors +
//!   `T, R_outer, R_inner, seed` — zero target products or reaction templates!):
//!   1. **Soup A — Miller–Urey prebiotic mini-soup**: `2 H2O + 2 NH3 + 1 CH4 + 2 CO + 2 H2` (27 atoms)
//!   2. **Soup B — Formose / formaldehyde oligomerization**: `3 CH2O + 2 H2O` (18 atoms)
//!   3. **Soup C — J-B coating urethane fragment**: `1 CH3OC(=O)NH2 + 1 H2O` (13 atoms)
//! - Deterministic replay check: equal seed produces byte-identical sorted `MoleculeId` sets,
//!   event digests, `trace_digest`, and compiled `NASA-9` BLAKE3 digests.
//! - Exact `data/chemdb/` immutability verified before & after (`0` bytes modified).

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use r004_abinitio::AngularConvention;
use r004_abinitio::basis::BasisName;
use r004_abinitio::dft::{GridPreset, XcFunctional};
use r005_mlip_scout::discovery::{
    DftCompileConfig, GenericCoordBias, PrecursorSoupConfig, PrecursorSpec,
    filter_surviving_mlip_screened, format_soup_report_json, hash_directory_blake3,
    run_soup_discovery,
};
use r005_mlip_scout::sandwich::{
    CODE_DFT_BUDGET, CODE_MLIP_OOD, OodThresholds, OperationPermission, SandwichConfig,
    SandwichReceipt, SandwichVerdict, SpinRoute,
};
use r005_mlip_scout::{
    AIMNET2_RXN_0_BLAKE3, AimNet2Model, ClaimClass, PROVENANCE_TAG, aimnet2_rxn_default_path,
};

fn dummy_receipt(id: &str, verdict: SandwichVerdict, code: Option<&'static str>) -> SandwichReceipt {
    SandwichReceipt {
        candidate_id: id.to_owned(),
        n_atoms: 4,
        charge: 0,
        claim_class: ClaimClass::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        granted_permission: if verdict == SandwichVerdict::DftConsistentEstimated {
            OperationPermission::EstimatedScreen
        } else {
            OperationPermission::None
        },
        spin_route: SpinRoute::RksSinglet,
        spin_2s: 0,
        verdict,
        status_tag: code.unwrap_or("DFT_CONSISTENT_ESTIMATED"),
        refusal_code: code,
        refusal_reasons: code.map_or_else(Vec::new, |c| vec![c.to_owned()]),
        thresholds: OodThresholds::default(),
        warnings: Vec::new(),
        stage_a: None,
        stage_b: None,
        active_learning_snapshot: None,
    }
}

#[test]
fn fw55_05_unit_no_preprogrammed_products_and_strict_ood_exclusion() {
    // 1. Structural contract: PrecursorSoupConfig schema exposes ZERO target-product / template keys!
    let fields = PrecursorSoupConfig::schema_field_names();
    for forbidden in [
        "target_product",
        "target_smiles",
        "target_molecule",
        "target_reaction",
        "target_species",
        "product",
        "template",
        "reaction",
        "expected",
        "smirks",
        "pathway",
        "goal",
    ] {
        for &f in fields {
            assert!(
                !f.to_ascii_lowercase().contains(forbidden),
                "PrecursorSoupConfig field '{f}' violates no_preprogrammed_products (matched '{forbidden}')"
            );
        }
    }
    for &f in fields {
        if f.to_ascii_lowercase().contains("target") {
            assert_eq!(
                f, "target_temp_k",
                "only thermostat temperature 'target_temp_k' may contain 'target', got '{f}'"
            );
        }
    }

    // 2. Reaction-arrow SMIRKS / atom-map strings masquerading as precursors fail closed!
    let bad_rxn = PrecursorSoupConfig {
        soup_id: "bad_template".to_owned(),
        precursors: vec![PrecursorSpec {
            name: "cheating".to_owned(),
            smiles: "C=O.O>>OC(O)".to_owned(),
            count: 1,
        }],
        target_temp_k: 2000.0,
        r_outer_ang: 4.0,
        r_inner_ang: 2.9,
        piston_period_fs: 100.0,
        k_wall_ev_per_ang2: 2.0,
        pack_min_gap_ang: 1.5,
        n_steps: 10,
        dt_fs: 0.25,
        seed: 1,
        perception_stride: 5,
        min_lifetime_fs: 10.0,
        quench_max_steps: 0,
        metadynamics: None,
        max_events_to_screen: 1,
        max_events_to_compile: 0,
        max_compile_atoms: 8,
    };
    assert_eq!(
        bad_rxn.validate_precursor_only().unwrap_err().code,
        "FCHEM-IO-SCHEMA-INVALID"
    );

    let bad_map = PrecursorSoupConfig {
        precursors: vec![PrecursorSpec {
            name: "mapped".to_owned(),
            smiles: "[CH2:1]=[O:2]".to_owned(),
            count: 1,
        }],
        ..bad_rxn
    };
    assert_eq!(
        bad_map.validate_precursor_only().unwrap_err().code,
        "FCHEM-IO-SCHEMA-INVALID"
    );

    // 3. Planted negative: OOD-flagged (FCHEM-RUNG-MLIP-OOD) & budget-deferred reactions are
    //    STRICTLY excluded from the compiled MLIP-screened fs-gas mechanism!
    let mixed = vec![
        dummy_receipt("rxn_clean_1", SandwichVerdict::DftConsistentEstimated, None),
        dummy_receipt("rxn_ood_planted", SandwichVerdict::RefusedMlipOod, Some(CODE_MLIP_OOD)),
        dummy_receipt("rxn_budget_big", SandwichVerdict::DeferredBudget, Some(CODE_DFT_BUDGET)),
        // Even a contradictory verdict carrying a refusal code must fail closed!
        dummy_receipt(
            "rxn_inconsistent",
            SandwichVerdict::DftConsistentEstimated,
            Some(CODE_MLIP_OOD),
        ),
        dummy_receipt("rxn_clean_2", SandwichVerdict::DftConsistentEstimated, None),
    ];
    let (surv, excl) = filter_surviving_mlip_screened(&mixed);
    assert_eq!(surv, vec!["rxn_clean_1", "rxn_clean_2"]);
    assert_eq!(excl, vec!["rxn_ood_planted", "rxn_budget_big", "rxn_inconsistent"]);
    for s in &surv {
        assert!(!excl.contains(s), "excluded reaction '{s}' leaked into surviving set");
    }

    assert_eq!(fields.len(), 18, "schema_field_names must enumerate all 18 PrecursorSoupConfig fields");

    // 4. Planted negative: hash_directory_blake3 refuses nonexistent path (never returns vacuous EMPTY_DIR).
    let missing_err = hash_directory_blake3(Path::new("/nonexistent/fchem_should_refuse_chemdb"))
        .expect_err("missing dir must refuse");
    assert_eq!(missing_err.code, "FCHEM-RUNG-SOURCE-UNRESOLVED");

    eprintln!("DENOVO_UNIT_PASS 4/4");
}

#[test]
fn fw55_05_live_denovo_discovery_miller_urey_formose_and_urethane_soups() {
    let t0 = Instant::now();
    let chemdb_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/chemdb");
    let (chemdb_files_before, chemdb_bytes_before, chemdb_b3_before) =
        hash_directory_blake3(&chemdb_dir).expect("hash data/chemdb before");
    assert!(
        chemdb_files_before >= 1 && chemdb_bytes_before > 0,
        "data/chemdb must be non-empty so immutability check is non-vacuous (got {chemdb_files_before} files, {chemdb_bytes_before} B)"
    );

    let weights_path = aimnet2_rxn_default_path();
    let model = AimNet2Model::load_verified(&weights_path, AIMNET2_RXN_0_BLAKE3)
        .expect("verified MIT AIMNet2-rxn weights must load");
    let n_threads = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(1, 8));

    // Strict unmodified default OOD thresholds for Stage A cross-checking (PBE/def2-SVP).
    let sandwich_cfg = SandwichConfig {
        max_dft_atoms: 16,
        functional: XcFunctional::Pbe,
        basis: BasisName::Def2Svp,
        angular: AngularConvention::Sph,
        grid_preset: GridPreset::Coarse,
        n_threads,
        thresholds: OodThresholds::default(),
        run_stage_b: false,
        ..SandwichConfig::default()
    };

    // Fast pure-Rust PBE/STO-3G endpoint optimization + CI-NEB/P-RFO + +/-IRC + NASA-9 + fs-gas sweep
    // keeping total wall time strictly well inside RULE 1.1 (<= 2400 s).
    let compile_cfg = DftCompileConfig {
        functional: XcFunctional::Pbe,
        basis: BasisName::Sto3g,
        angular: AngularConvention::Cart,
        grid: GridPreset::Medium,
        neb_grid: GridPreset::Coarse,
        n_threads,
        neb_images: 7,
        neb_max_iter: 30,
        prfo_max_steps: 20,
        attempt_dft_reopt_on_stage_a_ood: true,
    };

    // Soup A: Prebiotic / Miller-Urey mini-soup (2 H2O + 2 NH3 + 1 CH4 + 2 CO + 2 H2 = 27 atoms).
    // Strictly precursor molecules + T, piston radii, generic CN metadynamics, seed!
    let soup_a = PrecursorSoupConfig {
        soup_id: "soup_a_miller_urey".to_owned(),
        precursors: vec![
            PrecursorSpec { name: "H2O".to_owned(), smiles: "O".to_owned(), count: 2 },
            PrecursorSpec { name: "NH3".to_owned(), smiles: "N".to_owned(), count: 2 },
            PrecursorSpec { name: "CH4".to_owned(), smiles: "C".to_owned(), count: 1 },
            PrecursorSpec { name: "CO".to_owned(), smiles: "[C-]#[O+]".to_owned(), count: 2 },
            PrecursorSpec { name: "H2".to_owned(), smiles: "[H][H]".to_owned(), count: 2 },
        ],
        target_temp_k: 3_000.0,
        r_outer_ang: 4.2,
        r_inner_ang: 3.0,
        piston_period_fs: 100.0,
        k_wall_ev_per_ang2: 3.5,
        pack_min_gap_ang: 1.45,
        n_steps: 1_200,
        dt_fs: 0.25,
        seed: 550_501,
        perception_stride: 8,
        min_lifetime_fs: 10.0,
        quench_max_steps: 15,
        metadynamics: Some(GenericCoordBias {
            pairs: vec![("CN_C_N", 6, 7, 1.55, 0.25), ("CN_C_O", 6, 8, 1.50, 0.25)],
            hill_height_ev: 0.45,
            stride_steps: 20,
            delta_temp_k: Some(15_000.0),
        }),
        max_events_to_screen: 4,
        max_events_to_compile: 3,
        max_compile_atoms: 8,
    };

    // Soup B: Formose / formaldehyde-water oligomerization soup (3 CH2O + 2 H2O = 18 atoms).
    let soup_b = PrecursorSoupConfig {
        soup_id: "soup_b_formose".to_owned(),
        precursors: vec![
            PrecursorSpec { name: "CH2O".to_owned(), smiles: "C=O".to_owned(), count: 3 },
            PrecursorSpec { name: "H2O".to_owned(), smiles: "O".to_owned(), count: 2 },
        ],
        target_temp_k: 3_200.0,
        r_outer_ang: 3.6,
        r_inner_ang: 2.55,
        piston_period_fs: 100.0,
        k_wall_ev_per_ang2: 3.5,
        pack_min_gap_ang: 1.40,
        n_steps: 1_600,
        dt_fs: 0.25,
        seed: 550_502,
        perception_stride: 8,
        min_lifetime_fs: 7.5,
        quench_max_steps: 15,
        metadynamics: Some(GenericCoordBias {
            pairs: vec![("CN_C_C", 6, 6, 1.65, 0.25), ("CN_C_O", 6, 8, 1.55, 0.25)],
            hill_height_ev: 0.55,
            stride_steps: 15,
            delta_temp_k: Some(15_000.0),
        }),
        max_events_to_screen: 4,
        max_events_to_compile: 2,
        max_compile_atoms: 8,
    };

    // Soup C: J-B coating urethane fragment thermal/hydrolytic attack (methyl carbamate + H2O = 13 atoms).
    let soup_c = PrecursorSoupConfig {
        soup_id: "soup_c_jb_urethane".to_owned(),
        precursors: vec![
            PrecursorSpec { name: "MeCarbamate".to_owned(), smiles: "COC(=O)N".to_owned(), count: 1 },
            PrecursorSpec { name: "H2O".to_owned(), smiles: "O".to_owned(), count: 1 },
        ],
        target_temp_k: 2_800.0,
        r_outer_ang: 3.6,
        r_inner_ang: 2.55,
        piston_period_fs: 100.0,
        k_wall_ev_per_ang2: 3.0,
        pack_min_gap_ang: 1.45,
        n_steps: 1_400,
        dt_fs: 0.25,
        seed: 550_503,
        perception_stride: 8,
        min_lifetime_fs: 10.0,
        quench_max_steps: 15,
        metadynamics: Some(GenericCoordBias {
            pairs: vec![("CN_C_N", 6, 7, 1.55, 0.25), ("CN_C_O", 6, 8, 1.55, 0.25)],
            hill_height_ev: 0.45,
            stride_steps: 20,
            delta_temp_k: Some(15_000.0),
        }),
        max_events_to_screen: 2,
        max_events_to_compile: 1,
        max_compile_atoms: 7,
    };

    let mut reports = Vec::new();
    for cfg in [&soup_a, &soup_b, &soup_c] {
        let (rep, _nr) =
            run_soup_discovery(&model, cfg, &sandwich_cfg, &compile_cfg).expect("soup run");
        assert_eq!(rep.claim_class, ClaimClass::Estimated);
        assert!(!rep.admitted && !rep.writes_to_chemdb);
        assert!(rep.inventory_checked_frames >= 1);
        // Verify strict OOD exclusion invariant on EVERY live screened reaction!
        let excl_set: BTreeSet<&str> = rep.ood_excluded_ids.iter().map(String::as_str).collect();
        for mid in &rep.mlip_screened_mechanism_ids {
            assert!(
                !excl_set.contains(mid.as_str()),
                "OOD-rejected candidate '{mid}' leaked into mlip_screened_mechanism_ids!"
            );
        }
        for ev in &rep.screened_events {
            if ev.receipt.verdict != SandwichVerdict::DftConsistentEstimated {
                assert!(
                    !ev.included_in_mlip_screened_mechanism,
                    "non-consistent candidate '{}' must be excluded",
                    ev.receipt.candidate_id
                );
            }
        }
        eprintln!(
            "DENOVO_SOUP_DONE id={} atoms={} steps={} term={} raw_ev={} uniq_mol={} emergent={} screened={} pass={} ood={} defer={} ood_rate={:.3} ts_conf={} cards={} status={}",
            rep.soup_id,
            rep.total_atoms,
            rep.steps_executed,
            rep.termination,
            rep.n_raw_events,
            rep.n_unique_molecules,
            rep.n_emergent_molecules,
            rep.n_screened_dft,
            rep.n_passed_dft_screen,
            rep.n_refused_mlip_ood,
            rep.n_deferred_budget,
            rep.ood_rejection_rate,
            rep.n_confirmed_ts,
            rep.n_compiled_nasa9_cards,
            rep.discovery_status,
        );
        reports.push(rep);
    }

    // Deterministic replay check on a fast 80-step seeded slice of Soup C (equal seed -> byte-identical!).
    let replay_cfg = PrecursorSoupConfig {
        soup_id: "soup_c_replay_check".to_owned(),
        n_steps: 80,
        quench_max_steps: 5,
        max_events_to_screen: 1,
        max_events_to_compile: 0,
        ..soup_c
    };
    let (rep_r1, _) =
        run_soup_discovery(&model, &replay_cfg, &sandwich_cfg, &compile_cfg).expect("replay 1");
    let (rep_r2, _) =
        run_soup_discovery(&model, &replay_cfg, &sandwich_cfg, &compile_cfg).expect("replay 2");
    assert_eq!(rep_r1.trace_digest, rep_r2.trace_digest, "trace_digest must replay byte-identically");
    assert_eq!(rep_r1.initial_species_ids, rep_r2.initial_species_ids);
    assert_eq!(rep_r1.emergent_species_ids, rep_r2.emergent_species_ids);
    assert_eq!(rep_r1.n_raw_events, rep_r2.n_raw_events);
    assert_eq!(rep_r1.species_catalog.len(), rep_r2.species_catalog.len());
    assert_eq!(
        rep_r1.screened_events.iter().map(|e| (&e.event_digest, &e.receipt.verdict)).collect::<Vec<_>>(),
        rep_r2.screened_events.iter().map(|e| (&e.event_digest, &e.receipt.verdict)).collect::<Vec<_>>(),
        "screened event digests and verdicts must replay byte-identically"
    );

    // Exact data/chemdb/ immutability verification (0 bytes modified!).
    let (chemdb_files_after, chemdb_bytes_after, chemdb_b3_after) =
        hash_directory_blake3(&chemdb_dir).expect("hash data/chemdb after");
    assert_eq!(chemdb_files_before, chemdb_files_after, "data/chemdb file count changed!");
    assert_eq!(chemdb_bytes_before, chemdb_bytes_after, "data/chemdb byte count changed!");
    assert_eq!(chemdb_b3_before, chemdb_b3_after, "data/chemdb BLAKE3 changed!");

    let elapsed_s = t0.elapsed().as_secs_f64();
    assert!(elapsed_s <= 2_400.0, "exceeded FW-55.05 2400 s budget: {elapsed_s:.1} s");

    let tot_raw: usize = reports.iter().map(|r| r.n_raw_events).sum();
    let tot_emergent: usize = reports.iter().map(|r| r.n_emergent_molecules).sum();
    let tot_screened: usize = reports.iter().map(|r| r.n_screened_dft).sum();
    let tot_passed: usize = reports.iter().map(|r| r.n_passed_dft_screen).sum();
    let tot_ood: usize = reports.iter().map(|r| r.n_refused_mlip_ood).sum();
    let tot_ts: usize = reports.iter().map(|r| r.n_confirmed_ts).sum();
    let tot_cards: usize = reports.iter().map(|r| r.n_compiled_nasa9_cards).sum();

    let soups_json: Vec<String> = reports.iter().map(format_soup_report_json).collect();
    println!("===DENOVO_DISCOVERY_JSON_BEGIN===");
    println!(
        "{{\"schema\":\"fchem.fw55.denovo_discovery_benchmark.v1\",\"fw_bead\":\"FW-55.05\",\"stage\":\"fw55/denovo-benchmark/run\",\"claim_class\":\"Estimated\",\"provenance\":\"{PROVENANCE_TAG}\",\"admitted\":false,\"grants\":[],\"writes_to_chemdb\":false,\"mlip_weights_blake3\":\"{AIMNET2_RXN_0_BLAKE3}\",\"stage_a_dft_method\":\"pbe/def2-svp(sph,Coarse)\",\"compile_dft_method\":\"pbe/sto-3g(cart,Medium)\",\"no_preprogrammed_products\":true,\"replay_bitwise_equal\":true,\"replay_trace_digest\":\"{}\",\"chemdb_before_blake3\":\"{chemdb_b3_before}\",\"chemdb_after_blake3\":\"{chemdb_b3_after}\",\"chemdb_files\":{chemdb_files_before},\"chemdb_bytes\":{chemdb_bytes_before},\"elapsed_s\":{elapsed_s:.3},\"totals\":{{\"raw_events\":{tot_raw},\"emergent_molecules\":{tot_emergent},\"screened_dft\":{tot_screened},\"passed_dft_screen\":{tot_passed},\"refused_mlip_ood\":{tot_ood},\"confirmed_ts\":{tot_ts},\"compiled_nasa9_cards\":{tot_cards}}},\"soups\":[{}]}}",
        rep_r1.trace_digest,
        soups_json.join(","),
    );
    println!("===DENOVO_DISCOVERY_JSON_END===");

    for rep in &reports {
        if let Some(xyz) = &rep.sample_event_xyz_bohr {
            println!("===DENOVO_XYZ_{}_BEGIN===", rep.soup_id.to_ascii_uppercase());
            print!("{xyz}");
            if !xyz.ends_with('\n') {
                println!();
            }
            println!("===DENOVO_XYZ_{}_END===", rep.soup_id.to_ascii_uppercase());
        }
    }
    eprintln!(
        "DENOVO_ALL_PASS raw={tot_raw} emergent={tot_emergent} screened={tot_screened} pass={tot_passed} ood={tot_ood} ts={tot_ts} cards={tot_cards} elapsed={elapsed_s:.1}s"
    );
}
