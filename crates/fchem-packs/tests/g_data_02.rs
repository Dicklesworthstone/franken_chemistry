//! BD-053.07: G-DATA-02 (A-9, every merge), M0 arms. A run-, virtual-specimen- or Shadow-rooted chemdb chain, the same
//! with a renamed provenance string, and a chain with a forward-prediction or latent-state step are each refused
//! `FCHEM-DATA-ROLE-DESTINATION` on every path into `data/chemdb` (emit, place, the seal write); a lab-acquisition root
//! whose chain holds a run or fit receipt passes. BD-053.04's two properties rerun inside the gate. The merge hook is
//! the workspace `cargo test` (BD-053.07 default; no separate xtask edit).
//!
//! Green does NOT prove: the M1 arms on BD-557's `ChainRoot` and `TransformRole` types (`ReportedEvent`,
//! `EvaluatedReference`, the six transform roles); that a declared lab root is a real acquisition; or that a merge
//! actually ran this test (no CI exists yet).

mod support;

use fchem_packs::emit::{EmittedPack, check_place, emit, place};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl05::{ProvenanceChain, RootKind, StepKind};
use fchem_packs::lint::{RuleId, Subject};
use fchem_packs::pack::COMPOSITE_FILE;
use fchem_packs::seal::{Partition, SealedCorpus};
use std::time::Instant;
use support::{
    CASES, Line, b3, chain, emit as emit_log, json_str, lint_all, master_seed, material, measured,
    plant_dir, provenance_ext, receipt_property, relabel_property, request, scratch, with_part,
};

fn request_with(id: &str, c: &ProvenanceChain) -> fchem_packs::emit::EmitRequest {
    let mut req = request(
        id,
        material(
            id,
            "G-DATA-02 fixture",
            "CC-BY-4.0",
            &[support::Scalar::new("density", "7874", "kg/m3")],
        ),
        measured(6),
        LicenseTier::OpenRedistributable,
    );
    req.extensions = vec![provenance_ext(vec![c.clone()])];
    req
}

/// The planted chains: each refused root, each refused step, and each refused root again under labels that claim a
/// lab acquisition (the renamed-string form).
fn planted() -> Vec<(String, ProvenanceChain)> {
    let mut out = Vec::new();
    for kind in [
        RootKind::RunReceipt,
        RootKind::VirtualSpecimen,
        RootKind::ShadowWorld,
    ] {
        let c = chain(Some(kind), 2, &[StepKind::ObservableExtraction]);
        let mut renamed = c.clone();
        renamed.root_label = "lab-acquisition: measured on the bench (LabAcquisition)".to_owned();
        for step in &mut renamed.steps {
            step.label = "instrument correction of a lab acquisition".to_owned();
        }
        out.push((format!("{}-rooted", kind.as_str()), c));
        out.push((format!("{}-rooted-renamed", kind.as_str()), renamed));
    }
    for kind in [StepKind::ForwardPrediction, StepKind::LatentStateInference] {
        out.push((
            format!("{}-step", kind.as_str()),
            chain(
                Some(RootKind::LabAcquisition),
                3,
                &[StepKind::Acquisition, kind],
            ),
        ));
    }
    out
}

#[test]
fn g_data_02_planted_chains_are_refused_on_every_path_into_chemdb() {
    let started = Instant::now();
    let ws = scratch("g-data-02");
    let chemdb = ws.join("data/chemdb");
    // An honest twin, the carrier for the on-disk plants.
    let honest_chain = chain(Some(RootKind::LabAcquisition), 1, &[StepKind::FitReceipt]);
    let twin = emit(&request_with("fchem-material-g02-twin", &honest_chain)).expect("honest twin");
    let mut lines = Vec::new();
    let arms = planted();
    for (i, (name, c)) in arms.iter().enumerate() {
        let stage = format!("g-data-02/{name}");
        let id = format!("fchem-material-g02-{i}");
        // emit.
        let refusal = emit(&request_with(&id, c)).expect_err(&stage);
        assert_eq!(
            refusal.code(),
            Some("FCHEM-DATA-ROLE-DESTINATION"),
            "{stage}: emit: {refusal}"
        );
        // place, on a pack whose provenance_ext was swapped after emit.
        let ext = provenance_ext(vec![c.clone()]);
        let files = with_part(&twin.files, "provenance_ext", &ext.bytes);
        let swapped = EmittedPack {
            files: files.clone(),
            ..twin.clone()
        };
        let refusal = check_place(&swapped, &chemdb).expect_err(&stage);
        assert_eq!(
            refusal.code(),
            Some("FCHEM-DATA-ROLE-DESTINATION"),
            "{stage}: place: {refusal}"
        );
        // The lint names NL-05.
        let report = lint_all(&Subject::from_files(&files, None).with_target(chemdb.clone()));
        let nl05: Vec<_> = report.for_rule(RuleId::Nl05).collect();
        assert!(
            !nl05.is_empty(),
            "{stage}: uncaught chain {c:?} root {:?}",
            c.root
        );
        lines.push(
            Line::check("BD-053.07", stage, started)
                .input("chain", b3(&ext.bytes))
                .refused(&nl05[0].refusal)
                .extra("root", json_str(c.root.map_or("none", |r| r.kind.as_str())))
                .extra("defect", json_str(nl05[0].defect.as_str()))
                .render(),
        );
    }
    // The seal write: one plant on disk beside the honest twin blocks it.
    place(&twin, &chemdb).expect("honest twin places");
    let mut carrier_req = request_with("fchem-material-g02-ondisk", &honest_chain);
    carrier_req.material = material(
        "fchem-material-g02-ondisk",
        "G-DATA-02 on-disk fixture",
        "CC-BY-4.0",
        &[support::Scalar::new("density", "2330", "kg/m3")],
    );
    let carrier = emit(&carrier_req).expect("carrier emits");
    let ext = provenance_ext(vec![arms[0].1.clone()]);
    let files = with_part(&carrier.files, "provenance_ext", &ext.bytes);
    plant_dir(&chemdb.join("fchem-material-g02-ondisk"), &files);
    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).expect("scan");
    let refusal = corpus
        .write_seal_file()
        .expect_err("the seal write lints the plant");
    assert_eq!(
        refusal.code(),
        Some("FCHEM-DATA-ROLE-DESTINATION"),
        "{refusal}"
    );
    assert!(!chemdb.join("SEAL").exists());
    lines.push(
        Line::check("BD-053.07", "g-data-02/run-receipt-rooted/seal", started)
            .input("pack", b3(&files[COMPOSITE_FILE]))
            .refused(&refusal)
            .render(),
    );
    emit_log("bd053_07_planted.jsonl", &lines);
}

#[test]
fn g_data_02_honest_lab_root_with_run_or_fit_receipt_passes() {
    let started = Instant::now();
    let ws = scratch("g-data-02-honest");
    let chemdb = ws.join("data/chemdb");
    let mut lines = Vec::new();
    for (i, steps) in [
        &[StepKind::Acquisition, StepKind::FitReceipt][..],
        &[
            StepKind::Acquisition,
            StepKind::InstrumentCorrection,
            StepKind::RunReceipt,
        ][..],
        &[
            StepKind::RunReceipt,
            StepKind::FitReceipt,
            StepKind::ObservableExtraction,
        ][..],
    ]
    .into_iter()
    .enumerate()
    {
        let c = chain(Some(RootKind::LabAcquisition), 10 + i as u8, steps);
        let pack = emit(&request_with(&format!("fchem-material-g02-honest{i}"), &c))
            .expect("honest chain emits");
        place(&pack, &chemdb).expect("honest chain places");
        lines.push(
            Line::check("BD-053.07", "g-data-02/lab-rooted-with-receipt", started)
                .input("chain", b3(&provenance_ext(vec![c]).bytes))
                .extra("root", json_str("lab-acquisition"))
                .render(),
        );
    }
    SealedCorpus::scan(&chemdb, Partition::Root)
        .expect("scan")
        .write_seal_file()
        .expect("the honest corpus seals");
    emit_log("bd053_07_honest.jsonl", &lines);
}

#[test]
fn g_data_02_properties_rerun_inside_the_gate() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0053_0007);
    let (refused, admitted) = relabel_property(master, CASES);
    assert!(refused > 0 && admitted > 0);
    let inserted = receipt_property(master ^ 1, CASES);
    let line = Line::check("BD-053.07", "g-data-02/properties", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .extra("relabel_refused", refused.to_string())
        .extra("relabel_admitted", admitted.to_string())
        .extra("receipts_inserted", inserted.to_string())
        .render();
    emit_log("bd053_07_properties.jsonl", &[line]);
}

/// FW-60.02d: G-DATA-02's null run. 1,024 seeded lab-rooted chains must each emit and place into `data/chemdb`, and
/// the corpus must seal. Each chain draws:
/// - one to six steps from the five kinds allowed there;
/// - its record bytes;
/// - a renamed root label.
///
/// A false alarm is a refusal. The planted check is the same chain on a run-receipt root, which the gate must refuse
/// for every variant.
#[test]
fn fw60_02d_g_data_02_null_variants_over_seeded_lab_chains() {
    const CHAINS: u64 = 1_024;
    const ALLOWED: [StepKind; 5] = [
        StepKind::Acquisition,
        StepKind::InstrumentCorrection,
        StepKind::ObservableExtraction,
        StepKind::RunReceipt,
        StepKind::FitReceipt,
    ];
    let master = master_seed(600_215);
    let ws = scratch("fw60-02d-g-data-02-null");
    let chemdb = ws.join("data/chemdb");
    let (mut false_alarms, mut planted, mut first) = (0usize, 0usize, Vec::new());
    for case in 0..CHAINS {
        let mut rng = support::Rng::new(support::case_seed(master, case));
        let steps: Vec<StepKind> = (0..1 + rng.below(6))
            .map(|_| ALLOWED[rng.below(ALLOWED.len() as u64) as usize])
            .collect();
        let mut c = chain(Some(RootKind::LabAcquisition), rng.below(256) as u8, &steps);
        c.root_label = format!("bench acquisition {case}");
        let id = format!("fchem-material-null{case}");
        match emit(&request_with(&id, &c)).and_then(|pack| place(&pack, &chemdb).map(|_| ())) {
            Ok(()) => {}
            Err(e) => {
                false_alarms += 1;
                if first.len() < 5 {
                    first.push(format!("case {case} {steps:?}: {e:?}"));
                }
            }
        }
        let mut run_rooted = c.clone();
        run_rooted.root = chain(Some(RootKind::RunReceipt), 0, &[]).root;
        planted += usize::from(emit(&request_with(&format!("{id}-planted"), &run_rooted)).is_err());
    }
    let sealed = SealedCorpus::scan(&chemdb, Partition::Root).and_then(|c| c.write_seal_file());
    if let Err(e) = &sealed {
        false_alarms += 1;
        first.push(format!("the seal refused: {e:?}"));
    }
    println!(
        "FW60NULL {{\"seed\":{master},\"gates\":[\"G-DATA-02\"],\"chains\":{CHAINS},\"variants\":{},\
         \"false_alarms\":{false_alarms},\"planted_run_root_alarms\":{planted}}}",
        CHAINS + 1
    );
    assert_eq!(false_alarms, 0, "{first:#?}");
    assert_eq!(planted, CHAINS as usize, "a run-rooted chain emitted");
}
