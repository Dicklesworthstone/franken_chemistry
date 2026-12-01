//! BD-045.06: G-ID-06 (§30.3, §30.7): formulation × route × specimen permutations give the §30.3 distinctness
//! pattern. Planted defect: a specimen cut changes `MaterialStateId`.
//!
//! The gate check takes a mapping `(specimen, exposure history, phase) -> MaterialStateId` and requires: specimens of
//! one (formulation, route) map to one state whatever their lot, cut, parents, seed or exposure (INV-ID-11); two
//! formulations under one route, or one formulation under two routes, map to distinct states (INV-ID-12). The honest
//! arm runs it over `SpecimenRef::material_state` and `fchem-registry`'s `MaterialState::id`; the planted arm over a
//! test-only mapping that folds the cut label into the chemistry field, which must fail. 1,000 seeded combinations,
//! each with sibling designs and several specimens differing in origin, cut and exposure. Neither arm is ignored.
//!
//! Green proves: the specimen crate's mapping keeps specimens, cuts and exposures out of `MaterialStateId` and keeps
//! recipe and route in it, and the gate catches a cut folded in.
//! Green does NOT prove: the candidate-bound M0 registry `gate_evidence` for `fchem-claims.json` (BD-059/BD-063/
//! BD-075 are not built), nor the fs-matdb revision path (revision 0 only, `fchem-registry`).

mod support;

use fchem_elements::codec::Id;
use fchem_registry::{
    Chemistry, FormulationId, MaterialState, MaterialStateKind, PhaseTag, ProcessRouteId,
};
use fchem_specimen::{CandidateDesign, ExposureHistory, SpecimenRef};
use fs_blake3::ContentHash;
use std::time::Instant;
use support::make::{conditioning, random_design, random_history};
use support::{LogLine, Rng, case_seed, master_seed};

const BEAD: &str = "BD-045.06";
const COMBINATIONS: u64 = 1_000;

type Mapping = dyn Fn(&SpecimenRef, &ExposureHistory, &PhaseTag) -> Id<MaterialStateKind>;

fn honest(
    specimen: &SpecimenRef,
    _exposure: &ExposureHistory,
    phase: &PhaseTag,
) -> Id<MaterialStateKind> {
    specimen.material_state(phase.clone()).id()
}

/// PLANTED: the cut label folded into the chemistry field.
fn cut_in_state(
    specimen: &SpecimenRef,
    _exposure: &ExposureHistory,
    phase: &PhaseTag,
) -> Id<MaterialStateKind> {
    let design = specimen.design();
    let chemistry = match specimen.cut_label() {
        None => design.formulation,
        Some(cut) => {
            let mixed = fs_blake3::hash_domain(
                "org.franken-chemistry.planted-cut.v1",
                &[design.formulation.as_bytes().as_slice(), cut.as_bytes()].concat(),
            );
            FormulationId::from_full_bytes(mixed.0)
        }
    };
    MaterialState::new(
        Chemistry::Formulation(chemistry),
        phase.clone(),
        design.route,
    )
    .id()
}

struct Combination {
    seed: u64,
    /// (design, specimen, exposure) triples; designs repeat across specimens.
    cases: Vec<(CandidateDesign, SpecimenRef, ExposureHistory)>,
}

fn virtual_of(design: CandidateDesign, rng: &mut Rng) -> SpecimenRef {
    SpecimenRef::virtual_specimen(design, &rng.ident(8))
        .solver("fsim-thermal", "0.4.1")
        .seed(rng.next_u64())
        .conditioning(conditioning())
        .build()
        .expect("virtual specimen")
}

fn combination(seed: u64) -> Combination {
    let mut rng = Rng::new(seed);
    let base = random_design(&mut rng);
    let other = random_design(&mut rng);
    // Base, a second formulation under the same route, the same formulation under a second route.
    let designs = [
        base,
        CandidateDesign {
            formulation: other.formulation,
            route: base.route,
        },
        CandidateDesign {
            formulation: base.formulation,
            route: other.route,
        },
    ];
    let mut cases = Vec::new();
    for design in designs {
        let measured = SpecimenRef::measured(
            design,
            0,
            &rng.ident(8),
            ContentHash(rng.bytes32()),
            "plaque",
        )
        .expect("measured");
        let virt = virtual_of(design, &mut rng);
        for specimen in [
            measured.clone(),
            measured.cut("edge").expect("cut"),
            measured.cut("centre").expect("cut"),
            virt.clone(),
            virt.cut("edge").expect("cut"),
        ] {
            cases.push((design, specimen, random_history(&mut rng, 0, 3)));
        }
    }
    Combination { seed, cases }
}

/// The G-ID-06 gate check over one combination: the §30.3 pattern, or the first violation.
fn gate(mapping: &Mapping, combo: &Combination, phase: &PhaseTag) -> Result<(), String> {
    let states: Vec<_> = combo
        .cases
        .iter()
        .map(|(_, s, h)| mapping(s, h, phase))
        .collect();
    for (a, (da, sa, _)) in combo.cases.iter().enumerate() {
        for (b, (db, sb, _)) in combo.cases.iter().enumerate().skip(a + 1) {
            let same_design = da == db;
            if same_design && states[a] != states[b] {
                return Err(format!(
                    "seed {}: cut entered MaterialStateId undetected? specimens {} (cut {:?}) and {} (cut {:?}) of one \
                     design map to {} and {}",
                    combo.seed,
                    sa.display(),
                    sa.cut_label(),
                    sb.display(),
                    sb.cut_label(),
                    states[a].display(),
                    states[b].display()
                ));
            }
            if !same_design && states[a] == states[b] {
                return Err(format!(
                    "seed {}: distinct designs {da:?} and {db:?} share state {}",
                    combo.seed,
                    states[a].display()
                ));
            }
        }
    }
    Ok(())
}

fn run_arm(arm: &str, mapping: &Mapping) -> (Result<(), String>, String) {
    let started = Instant::now();
    let master = master_seed(0x61d0_0006);
    let phase = PhaseTag::parse("cured-network").expect("committed tag");
    let mut result = Ok(());
    let mut specimens = 0usize;
    for index in 0..COMBINATIONS {
        let combo = combination(case_seed(master, index));
        specimens += combo.cases.len();
        if let Err(e) = gate(mapping, &combo, &phase) {
            result = Err(e);
            break;
        }
    }
    let line = LogLine::check(BEAD, format!("g-id-06/{arm}"), started)
        .input("seed", format!("seed:{master}"))
        .extra("combinations", COMBINATIONS.to_string())
        .extra("specimens_checked", specimens.to_string())
        .extra(
            "gate",
            support::json_str(if result.is_ok() { "pass" } else { "fail" }),
        )
        .render();
    (result, line)
}

#[test]
fn g_id_06_honest_arm_specimen_cut_and_exposure_never_enter_material_state() {
    let (result, line) = run_arm("honest", &honest);
    result.expect("G-ID-06 honest arm");
    // The state is fs-matdb's four fields from recipe, phase and route only.
    let mut rng = Rng::new(3);
    let design = random_design(&mut rng);
    let state = virtual_of(design, &mut rng)
        .cut("edge")
        .unwrap()
        .material_state(PhaseTag::parse("cured-network").unwrap())
        .to_fs_matdb();
    assert_eq!(state.chemistry, design.formulation.display());
    assert_eq!(state.process, design.route.display());
    assert_eq!(state.revision, 0);
    let _: ProcessRouteId = design.route;
    support::emit("bd-045-06-g-id-06-honest.jsonl", &[line]);
}

#[test]
fn g_id_06_planted_arm_specimen_cut_in_material_state_fails() {
    let (result, line) = run_arm("planted", &cut_in_state);
    let err = result
        .expect_err("cut entered MaterialStateId undetected: the planted mapping passed G-ID-06");
    assert!(err.contains("of one design map to"), "{err}");
    support::emit("bd-045-06-g-id-06-planted.jsonl", &[line]);
}
