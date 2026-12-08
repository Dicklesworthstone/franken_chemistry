//! Exact chemistry precedes a separately reported passive molar transient.

#[allow(dead_code)]
#[path = "../examples/migrant_ledger.rs"]
mod ledger_command;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_durability::{
    CheckpointTransport, InventoryAmount, Location, MigrantState, Rational, RetainedLocation,
};
use fchem_elements::RationalInterval;
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::molar::{
    MolarBoundary, MolarDiffusion, MolarFilmProblem, MolarProfile, MolarSpeciesInput,
    MolarTimeControl,
};
use fchem_rung_meso::film_migration::{FilmGeometry, FilmReservoir, SelectedCoefficient};
use fchem_rung_meso::migration::FixedDomain;

const HYDROLYSIS: &str = include_str!("../examples/inputs/hydrolysis.ledger");
fn q(s: &str) -> Rational {
    s.parse().unwrap()
}
fn input(value: &str) -> QuantityInput {
    QuantityInput::illustrative(
        RationalInterval::point(q(value)),
        "explicit synthetic control",
    )
    .unwrap()
}
fn checkpoint() -> MigrantState {
    let document = HYDROLYSIS.replacen(
        "reaction | hydrolyse",
        concat!(
            "mass | filler | nonreacting retained host | synthetic source\n",
            "amount | filler | bulk | kg | 1/10\n",
            "bound | intact | CHNO2 | film | declared retained network census\n",
            "amount | intact | network:film | mol | 3/1000\n",
            "reaction | hydrolyse"
        ),
        1,
    );
    let result = ledger_command::execute_document(&document);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    result.checkpoint().unwrap().clone()
}
fn mol(state: &MigrantState, id: &str, at: &Location) -> Rational {
    match state.inventory().amount(id, at).unwrap() {
        InventoryAmount::Moles(value) => value,
        InventoryAmount::MassKg(_) => panic!("test requested nonmolar input"),
    }
}
fn coefficient(value: &str) -> SelectedCoefficient {
    SelectedCoefficient::new(input(value), q(value), "supplied point".into()).unwrap()
}
fn species(state: &MigrantState, id: &str) -> MolarSpeciesInput {
    MolarSpeciesInput {
        id: id.into(),
        profile: MolarProfile::Uniform {
            total_mol: mol(state, id, &Location::Bulk),
        },
        diffusion: MolarDiffusion::new(
            DiffusionSpec::new(
                DiffusionKind::FickMutual,
                FluxFrame::Polymer,
                ConcentrationBasis::MolesPerCurrentVolume,
                ["T", "c", "state"]
                    .map(|a| AxisId::new(a).unwrap())
                    .to_vec(),
            )
            .unwrap(),
            input("1"),
            RationalInterval::point(q("300")),
            RationalInterval::new(q("0"), q("10")).unwrap(),
            "fixed".into(),
            "constant D across the whole synthetic domain".into(),
        )
        .unwrap(),
        diffusivity_m2_s: q("1"),
        gamma: input("1"),
        substrate: MolarBoundary::Sealed {
            source: "sealed backing".into(),
        },
        top: MolarBoundary::Partition {
            reservoir: FilmReservoir::ExternalMedium,
            volume_m3: q("1"),
            initial_mol: mol(state, id, &Location::Medium),
            partition: coefficient("1"),
            transfer_m_s: coefficient("10"),
            source: "one named retained medium at the top face".into(),
        },
        source: "explicit spatially uniform checkpoint realization".into(),
    }
}
fn problem(inputs: Vec<MolarSpeciesInput>) -> MolarFilmProblem {
    let geometry = FilmGeometry::new(
        q("1"),
        q("1"),
        8,
        q("300"),
        "fixed".into(),
        FixedDomain::new(
            q("1"),
            RationalInterval::point(q("1")),
            q("0"),
            "fixed domain".into(),
        )
        .unwrap(),
        "synthetic unit geometry".into(),
    )
    .unwrap();
    MolarFilmProblem::new(
        geometry,
        inputs,
        "declared terminal transient".into(),
        "no further reactions or binding".into(),
        "independent neutral scalar diffusion".into(),
    )
    .unwrap()
}
fn all_mobile(state: &MigrantState) -> Vec<MolarSpeciesInput> {
    ["ester", "water", "acid", "alcohol"]
        .map(|id| species(state, id))
        .to_vec()
}
fn retained() -> Vec<RetainedLocation> {
    vec![
        RetainedLocation {
            species: "filler".into(),
            location: Location::Bulk,
            reason: "nonreacting host remains outside the molar transport model".into(),
        },
        RetainedLocation {
            species: "intact".into(),
            location: Location::Network("film".into()),
            reason: "bound network groups do not independently diffuse".into(),
        },
        RetainedLocation {
            species: "acid".into(),
            location: Location::Wipe,
            reason: "the earlier used wipe stays outside the active film and receiver".into(),
        },
    ]
}
fn control() -> MolarTimeControl {
    MolarTimeControl::new(0.001, 0.2, 1e-12, 1e-8, 1e-15, 1e-12, 100_000).unwrap()
}

#[test]
fn booked_hydrolysis_products_and_water_feed_transport_without_reconstructing_moles() {
    let state = checkpoint();
    assert_eq!(mol(&state, "ester", &Location::Bulk), q("4/5000"));
    assert_eq!(mol(&state, "water", &Location::Bulk), q("3/10000"));
    assert_eq!(mol(&state, "acid", &Location::Bulk), q("3/20000"));
    assert_eq!(mol(&state, "acid", &Location::Wipe), q("1/20000"));
    assert_eq!(mol(&state, "alcohol", &Location::Bulk), q("1/5000"));
    let binding =
        CheckpointTransport::new(&state, problem(all_mobile(&state)), retained()).unwrap();
    let result = binding.evolve(q("20"), &control()).unwrap();
    assert_eq!(result.binding().checkpoint(), &state);
    assert_eq!(state.ledger().len(), 2);
    // K=1 and equal film/medium volumes partition each mobile amount equally.
    for (id, total) in [
        ("ester", 0.0008),
        ("water", 0.0003),
        ("acid", 0.00015),
        ("alcohol", 0.0002),
    ] {
        let film = result.amount_mol(id, &Location::Bulk).unwrap();
        let medium = result.amount_mol(id, &Location::Medium).unwrap();
        assert!((film - total / 2.0).abs() < 1e-10, "{id}: {film}");
        assert!((film + medium - total).abs() < 1e-15);
    }
    assert_eq!(
        result.water_amount_mol(&Location::Bulk).unwrap(),
        result.amount_mol("water", &Location::Bulk).unwrap()
    );
    assert_eq!(result.amount_mol("acid", &Location::Wipe).unwrap(), 0.00005);
    assert_eq!(
        result.audit().unchanged_nonreacting_mass_kg["filler"],
        q("0.1")
    );
    assert_eq!(result.audit().unchanged_charge_moles, q("0"));
    assert!(
        result
            .audit()
            .species
            .iter()
            .all(|row| row.relative_error <= 1e-12)
    );
    assert!(
        result
            .audit()
            .elements
            .iter()
            .all(|row| row.relative_error <= 1e-12)
    );
    assert!(!result.admitted());
}

#[test]
fn omitted_retention_and_duplicate_or_conflicting_classification_refuse() {
    let state = checkpoint();
    let model = problem(all_mobile(&state));
    let mut missing = retained();
    missing.pop();
    let error = CheckpointTransport::new(&state, model.clone(), missing).unwrap_err();
    assert!(error.reason.contains("acid") && error.reason.contains("wipe"));
    let mut duplicate = retained();
    duplicate.push(duplicate[0].clone());
    assert!(CheckpointTransport::new(&state, model.clone(), duplicate).is_err());
    let mut conflict = retained();
    conflict.push(RetainedLocation {
        species: "water".into(),
        location: Location::Bulk,
        reason: "would double-classify the live film water".into(),
    });
    assert!(CheckpointTransport::new(&state, model, conflict).is_err());
}

#[test]
fn profile_and_receiver_amounts_must_match_the_exact_checkpoint() {
    let state = checkpoint();
    let mut inputs = all_mobile(&state);
    inputs[0].profile = MolarProfile::Uniform {
        total_mol: q("1/1000"),
    };
    assert!(
        CheckpointTransport::new(&state, problem(inputs), retained())
            .unwrap_err()
            .reason
            .contains("bulk amount")
    );
    let mut inputs = all_mobile(&state);
    if let MolarBoundary::Partition { initial_mol, .. } = &mut inputs[0].top {
        *initial_mol = q("1/1000");
    }
    assert!(
        CheckpointTransport::new(&state, problem(inputs), retained())
            .unwrap_err()
            .reason
            .contains("receiver moles")
    );
}

#[test]
fn a_single_ledger_reservoir_cannot_be_duplicated_across_faces_even_when_empty() {
    let state = checkpoint();
    let mut inputs = all_mobile(&state);
    inputs[0].substrate = inputs[0].top.clone();
    assert!(
        CheckpointTransport::new(&state, problem(inputs), retained())
            .unwrap_err()
            .reason
            .contains("two face compartments")
    );
}

#[test]
fn a_shared_named_receiver_has_one_physical_volume_across_species() {
    let state = checkpoint();
    let mut inputs = all_mobile(&state);
    if let MolarBoundary::Partition { volume_m3, .. } = &mut inputs[0].top {
        *volume_m3 = q("2");
    }
    assert!(
        CheckpointTransport::new(&state, problem(inputs), retained())
            .unwrap_err()
            .reason
            .contains("one physical volume")
    );
}

#[test]
fn bound_groups_opaque_bins_and_unknown_species_cannot_enter_the_mobile_model() {
    let state = checkpoint();
    for id in ["intact", "filler", "unknown"] {
        let mut input = species(&state, "water");
        input.id = id.into();
        let error = CheckpointTransport::new(&state, problem(vec![input]), retained()).unwrap_err();
        assert!(
            error.reason.contains("bound")
                || error.reason.contains("kg bin")
                || error.reason.contains("unknown")
        );
    }
}

#[test]
fn neutral_isotope_identity_and_retained_charge_survive_the_numerical_audit() {
    let input = concat!(
        "schema | fchem.migrant-ledger.v1\nrun | labels\n",
        "molecule | labelled | [13]CH4 | supplied isotope label\n",
        "molecule | ion | Na+ | retained ion\n",
        "amount | labelled | bulk | mol | 1\namount | ion | bulk | mol | 1/10\n"
    );
    let command = ledger_command::execute_document(input);
    assert_eq!(command.exit_code, 0, "{}", command.output);
    let state = command.checkpoint().unwrap();
    let keep_ion = vec![RetainedLocation {
        species: "ion".into(),
        location: Location::Bulk,
        reason: "no electrochemical provider; ion retained outside this neutral scenario".into(),
    }];
    let result =
        CheckpointTransport::new(state, problem(vec![species(state, "labelled")]), keep_ion)
            .unwrap()
            .evolve(q("1"), &control())
            .unwrap();
    assert_eq!(result.audit().unchanged_charge_moles, q("1/10"));
    assert!(
        result
            .audit()
            .elements
            .iter()
            .any(|a| a.atom.isotope == Some(13))
    );
    let error =
        CheckpointTransport::new(state, problem(vec![species(state, "ion")]), vec![]).unwrap_err();
    assert!(error.reason.contains("electrochemical"));
}

#[test]
fn same_formula_names_remain_separate_species_and_zero_time_retains_source_history() {
    let document = concat!(
        "schema | fchem.migrant-ledger.v1\nrun | isomers\n",
        "molecule | ethanol | C2H6O | explicit ethanol identity\n",
        "molecule | ether | C2H6O | explicit dimethyl ether identity\n",
        "amount | ethanol | bulk | mol | 1\namount | ether | bulk | mol | 2\n"
    );
    let command = ledger_command::execute_document(document);
    let state = command.checkpoint().unwrap();
    let binding = CheckpointTransport::new(
        state,
        problem(vec![species(state, "ethanol"), species(state, "ether")]),
        vec![],
    )
    .unwrap();
    let result = binding.evolve(q("0"), &control()).unwrap();
    assert_eq!(result.amount_mol("ethanol", &Location::Bulk).unwrap(), 1.0);
    assert_eq!(result.amount_mol("ether", &Location::Bulk).unwrap(), 2.0);
    assert_eq!(result.binding().checkpoint(), state);
    assert_eq!(result.audit().species.len(), 2);
}

#[test]
fn help_and_refused_reaction_histories_never_expose_a_partial_checkpoint() {
    assert!(
        ledger_command::execute(&["--help".into()])
            .checkpoint()
            .is_none()
    );
    let input = HYDROLYSIS.replace("| 1/5000 | hydrolysis |", "| 1 | hydrolysis |");
    let refused = ledger_command::execute_document(&input);
    assert_eq!(refused.exit_code, 2);
    assert!(refused.checkpoint().is_none());
    let plateau = include_str!("../examples/inputs/network-plateau.ledger");
    let accepted = ledger_command::execute_document(plateau);
    assert_eq!(accepted.exit_code, 0, "{}", accepted.output);
    assert_eq!(accepted.checkpoint().unwrap().ledger().len(), 2);
    let stale = plateau.replace(
        "plateau | at-reverse-gel | reverse-gel",
        "plateau | stale-card | quarter-cleaved",
    );
    let refused = ledger_command::execute_document(&stale);
    assert_eq!(refused.exit_code, 2, "{}", refused.output);
    assert!(refused.output.contains("belongs after 1 physical steps"));
    assert!(refused.checkpoint().is_none());
}
