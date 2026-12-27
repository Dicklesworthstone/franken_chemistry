//! Partial bath withdrawal and explicitly sourced molecular refills.

use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::molar::{
    MolarBoundary, MolarDiffusion, MolarFilmEvent, MolarFilmHistory, MolarFilmProblem,
    MolarHistorySpecies, MolarProfile, MolarSpeciesInput, MolarTimeControl,
    RetainedBoundaryConditions,
};
use fchem_rung_meso::film_migration::{FilmGeometry, FilmReservoir, SelectedCoefficient};
use fchem_rung_meso::migration::{Face, FixedDomain};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}
fn declared(value: &str) -> QuantityInput {
    QuantityInput::illustrative(
        RationalInterval::point(q(value)),
        "independent synthetic exchange control",
    )
    .unwrap()
}
fn coefficient(value: &str) -> SelectedCoefficient {
    SelectedCoefficient::new(
        declared(value),
        q(value),
        "explicit selected coefficient".into(),
    )
    .unwrap()
}
fn sealed() -> MolarBoundary {
    MolarBoundary::Sealed {
        source: "no-flux control".into(),
    }
}
fn bath(volume: &str, initial: &str, k: &str) -> MolarBoundary {
    MolarBoundary::Partition {
        reservoir: FilmReservoir::ExternalMedium,
        volume_m3: q(volume),
        initial_mol: q(initial),
        partition: coefficient(k),
        transfer_m_s: coefficient("10"),
        source: "fixed well-mixed receiver volume and sourced partition".into(),
    }
}
fn species(
    id: &str,
    film: &str,
    receiver: MolarBoundary,
    d: &str,
    maximum: &str,
) -> MolarSpeciesInput {
    MolarSpeciesInput {
        id: id.into(),
        profile: MolarProfile::Uniform { total_mol: q(film) },
        diffusion: MolarDiffusion::new(
            DiffusionSpec::new(
                DiffusionKind::FickMutual,
                FluxFrame::Polymer,
                ConcentrationBasis::MolesPerCurrentVolume,
                ["T", "c", "state"]
                    .map(|axis| AxisId::new(axis).unwrap())
                    .to_vec(),
            )
            .unwrap(),
            declared(d),
            RationalInterval::point(q("300")),
            RationalInterval::new(Rational::ZERO, q(maximum)).unwrap(),
            "fixed".into(),
            "constant D throughout the declared synthetic concentration domain".into(),
        )
        .unwrap(),
        diffusivity_m2_s: q(d),
        gamma: declared("1"),
        substrate: sealed(),
        top: receiver,
        source: "named neutral molecule in an independent passive control".into(),
    }
}
fn model(species: Vec<MolarSpeciesInput>) -> MolarFilmProblem {
    MolarFilmProblem::new(
        FilmGeometry::new(
            q("1"),
            q("1"),
            8,
            q("300"),
            "fixed".into(),
            FixedDomain::new(
                Rational::ONE,
                RationalInterval::point(Rational::ONE),
                Rational::ZERO,
                "fixed current domain".into(),
            )
            .unwrap(),
            "unit synthetic film".into(),
        )
        .unwrap(),
        species,
        "synthetic molecular exchange".into(),
        "no reactions or binding in this passive history".into(),
        "explicit independent neutral-species premise".into(),
    )
    .unwrap()
}
fn incoming(entries: &[(&str, &str)]) -> BTreeMap<String, Rational> {
    entries
        .iter()
        .map(|(id, amount)| ((*id).into(), q(amount)))
        .collect()
}
fn control() -> MolarTimeControl {
    MolarTimeControl::new(0.001, 0.2, 1e-12, 1e-8, 1e-12, 1e-12, 100_000).unwrap()
}
fn row<'a>(history: &'a MolarFilmHistory, id: &str) -> &'a MolarHistorySpecies {
    history.species().iter().find(|row| row.id() == id).unwrap()
}
fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}
fn audit(history: &MolarFilmHistory) {
    for row in history.species() {
        assert!(row.amount_balance_relative_error() <= 1e-12);
        assert!(
            row.cell_amounts_mol()
                .iter()
                .all(|n| n.is_finite() && *n >= 0.0)
        );
        assert!(row.substrate_amount_mol().is_finite() && row.substrate_amount_mol() >= 0.0);
        assert!(row.top_amount_mol().is_finite() && row.top_amount_mol() >= 0.0);
    }
    assert!(history.max_amount_balance_relative_error() <= 1e-12);
    assert!(history.max_node_balance_relative_error() <= 1e-12);
    assert!(!history.admitted());
    assert!(!history.all_source_uncertainty_propagated());
}

#[test]
fn partial_water_refill_keeps_the_surviving_mixture_and_adds_total_incoming_moles() {
    let problem = model(vec![
        species("water", "1", bath("1", "8", "1"), "0", "100"),
        species("solute", "1", bath("1", "2", "1"), "0", "100"),
    ]);
    let before = MolarFilmHistory::new(&problem)
        .unwrap()
        .advance(q("5"), &control())
        .unwrap();
    let refill = incoming(&[("water", "2"), ("solute", "0")]);
    let after = before
        .exchange_receiver(
            Face::Top,
            q("1/4"),
            refill.clone(),
            "declared water refill".into(),
        )
        .unwrap();

    // The receiver loses 2 mol water and gains the declared 2 mol; incoming
    // moles are not multiplied again by the one-quarter withdrawal fraction.
    assert_eq!(row(&after, "water").top_amount_mol(), 8.0);
    assert_eq!(row(&after, "water").wiped_amount_mol(), 2.0);
    assert_eq!(row(&after, "water").introduced_amount_mol(), 2.0);
    assert_eq!(row(&after, "water").expected_accounted_amount_mol(), 11.0);
    assert_eq!(row(&after, "solute").top_amount_mol(), 1.5);
    assert_eq!(row(&after, "solute").wiped_amount_mol(), 0.5);
    assert_eq!(row(&after, "solute").introduced_amount_mol(), 0.0);
    assert_eq!(after.problem(), before.problem());
    assert_eq!(after.active_problem(), before.active_problem());
    assert_eq!(after.elapsed_s(), before.elapsed_s());
    assert_eq!(after.attempted_steps(), before.attempted_steps());
    assert_eq!(after.attempt_limit(), before.attempt_limit());
    for (old, new) in before.species().iter().zip(after.species()) {
        assert_eq!(old.cell_amounts_mol(), new.cell_amounts_mol());
        assert_eq!(old.face_net_transfers_mol(), new.face_net_transfers_mol());
        assert_eq!(new.retired_amount_mol(), 0.0);
    }
    let MolarFilmEvent::ReceiverExchange(receipt) = after.events().last().unwrap() else {
        panic!("exchange receipt");
    };
    assert_eq!(receipt.time_s(), q("5"));
    assert_eq!(receipt.face(), Face::Top);
    assert_eq!(receipt.fraction(), q("1/4"));
    assert_eq!(receipt.source(), "declared water refill");
    assert_eq!(receipt.incoming_by_species_mol(), &refill);
    assert_eq!(receipt.removed_by_species_mol()["water"], 2.0);
    assert_eq!(receipt.removed_by_species_mol()["solute"], 0.5);
    audit(&after);
}

#[test]
fn refilling_the_evolved_bath_changes_later_uptake_without_resetting_the_film() {
    let problem = model(vec![species("water", "0", bath("1", "1", "1"), "1", "100")]);
    let wet = MolarFilmHistory::new(&problem)
        .unwrap()
        .advance(q("0.2"), &control())
        .unwrap();
    assert!(row(&wet, "water").bulk_amount_mol() > 0.0);
    let clean = wet
        .replace_receiver(Face::Top, q("1/4"), "molecule-free carrier".into())
        .unwrap();
    let refill = wet
        .exchange_receiver(
            Face::Top,
            q("1/4"),
            incoming(&[("water", "1/4")]),
            "water recharge".into(),
        )
        .unwrap();
    close(
        row(&refill, "water").top_amount_mol(),
        0.75 * row(&wet, "water").top_amount_mol() + 0.25,
        2e-16,
    );
    assert_eq!(
        row(&refill, "water").cell_amounts_mol(),
        row(&wet, "water").cell_amounts_mol()
    );
    assert_eq!(
        row(&refill, "water").face_net_transfers_mol(),
        row(&wet, "water").face_net_transfers_mol()
    );
    let final_refill = refill.advance(q("0.2"), &control()).unwrap();
    let final_clean = clean.advance(q("0.2"), &control()).unwrap();
    assert!(
        row(&final_refill, "water").bulk_amount_mol()
            > row(&final_clean, "water").bulk_amount_mol()
    );
    close(
        row(&final_refill, "water").accounted_amount_mol(),
        1.25,
        2e-12,
    );
    assert_eq!(final_refill.elapsed_s(), q("0.4"));
    audit(&final_refill);
    audit(&final_clean);
}

#[test]
fn isotope_named_species_keep_distinct_removal_and_incoming_amounts() {
    // Formula/isotope reconciliation belongs to the durability binding. The
    // transport owner must preserve distinct declared identities unchanged.
    let problem = model(vec![
        species("water", "0", bath("1", "2", "1"), "0", "100"),
        species("water-18O", "0", bath("1", "1", "1"), "0", "100"),
    ]);
    let history = MolarFilmHistory::new(&problem)
        .unwrap()
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            incoming(&[("water", "0"), ("water-18O", "1/4")]),
            "labelled refill".into(),
        )
        .unwrap();
    assert_eq!(row(&history, "water").top_amount_mol(), 1.0);
    assert_eq!(row(&history, "water-18O").top_amount_mol(), 0.75);
    assert_eq!(row(&history, "water").introduced_amount_mol(), 0.0);
    assert_eq!(row(&history, "water-18O").introduced_amount_mol(), 0.25);
    assert_eq!(row(&history, "water").wiped_amount_mol(), 1.0);
    assert_eq!(row(&history, "water-18O").wiped_amount_mol(), 0.5);
    audit(&history);
}

#[test]
fn the_combined_mixture_and_partition_factor_determine_concentration_applicability() {
    // V*K*c_max = 2*3*4 = 24 mol. A tenth withdrawal leaves 18 mol.
    let problem = model(vec![species("water", "0", bath("2", "20", "3"), "1", "4")]);
    let before = MolarFilmHistory::new(&problem).unwrap();
    let saved = before.clone();
    let error = before
        .exchange_receiver(
            Face::Top,
            q("1/10"),
            incoming(&[("water", "7")]),
            "too concentrated after mixing".into(),
        )
        .unwrap_err();
    assert!(error.reason.contains("combined retained and incoming"));
    assert_eq!(before, saved);

    // Six incoming moles would exceed the film-equivalent bound if considered
    // in the replacement volume alone, but the declared mixed bath is exactly
    // at the valid bound. It is the mixed receiver that contacts the film.
    let accepted = before
        .exchange_receiver(
            Face::Top,
            q("1/10"),
            incoming(&[("water", "6")]),
            "concentrated refill mixed into retained liquid".into(),
        )
        .unwrap();
    assert_eq!(row(&accepted, "water").top_amount_mol(), 24.0);
    let continued = accepted.advance(q("0.01"), &control()).unwrap();
    assert!(row(&continued, "water").bulk_amount_mol() > 0.0);
    assert!(row(&continued, "water").top_amount_mol() < 24.0);
    audit(&continued);
}

#[test]
fn exact_charges_just_outside_the_mixed_domain_cannot_hide_in_float_rounding() {
    // Each pair has identical binary64 values. The extra mole fraction still lies outside the card.
    for (receiver, maximum, fraction, edge, above) in [
        (
            bath("1/9", "0", "1"),
            "1",
            "1",
            "1/9",
            "10000000000000000009/90000000000000000000",
        ),
        // Retaining 18 mol leaves room for exactly 6 in this 24 mol bath.
        (
            bath("2", "20", "3"),
            "4",
            "1/10",
            "6",
            "6.000000000000000001",
        ),
        // Half the old bath plus the incoming charge overflows i128. The room
        // left by that charge still fits and is strictly less than half a mole.
        (
            bath("1", "1", "1"),
            "1",
            "1/2",
            "1/2",
            "50000000000000000000000000000000000001/100000000000000000000000000000000000001",
        ),
        // Here the mixed moles fit, but dividing them by three overflows.
        (
            bath("3", "1", "1"),
            "1/3",
            "1/2",
            "1/2",
            "0.50000000000000000000000000000000000001",
        ),
    ] {
        let problem = model(vec![species("water", "0", receiver, "1", maximum)]);
        let before = MolarFilmHistory::new(&problem).unwrap();
        let saved = before.clone();
        let refill = |charge| {
            before.exchange_receiver(
                Face::Top,
                q(fraction),
                incoming(&[("water", charge)]),
                "exact charge at the mixed concentration limit".into(),
            )
        };
        audit(&refill(edge).unwrap());
        let error = refill(above).unwrap_err();
        assert!(error.reason.contains("combined retained and incoming"));
        assert_eq!(before, saved);
    }
}

#[test]
fn an_empty_bath_at_the_limit_allows_unchanged_conditions_after_refilling() {
    let problem = model(vec![species(
        "water",
        "3",
        bath("1/10000", "0", "1"),
        "1",
        "100",
    )]);
    // The old film has 3 mol/m³. With no transport the bath has none of it.
    // A half exchange at 0.01 mol reaches exactly 100 mol/m³, not 101.5.
    let charged = MolarFilmHistory::new(&problem)
        .unwrap()
        .advance(Rational::ZERO, &control())
        .unwrap()
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            incoming(&[("water", "1/100")]),
            "charge the empty bath to the limit".into(),
        )
        .unwrap();
    assert_eq!(
        charged
            .active_problem()
            .maximum_concentration_mol_m3("water"),
        Some(q("100"))
    );
    let conditions = [
        RetainedBoundaryConditions::Sealed {
            source: "same backing".into(),
        },
        RetainedBoundaryConditions::Partition {
            partition: coefficient("1"),
            transfer_m_s: coefficient("10"),
            source: "same liquid".into(),
        },
    ];
    let continued = charged
        .change_conditions(
            q("300"),
            BTreeMap::from([("water".into(), conditions)]),
            "unchanged temperature and partition".into(),
            "fixed volume and film".into(),
        )
        .unwrap();
    assert_eq!(continued.species(), charged.species());
    audit(&continued);
}

#[test]
fn a_positive_evolved_tail_cannot_disappear_when_rounding_a_refill() {
    let problem = model(vec![species("water", "0", bath("1", "1", "1"), "1", "1")]);
    let evolved = MolarFilmHistory::new(&problem)
        .unwrap()
        .advance(q("0.1"), &control())
        .unwrap();
    let prior = row(&evolved, "water").top_amount_mol();
    assert!(prior > 0.0 && prior < 1.0);
    assert_eq!(prior * 1e-18 + 1.0, 1.0);
    let refill = |history: &MolarFilmHistory, fraction, amount| {
        history.exchange_receiver(
            Face::Top,
            q(fraction),
            incoming(&[("water", amount)]),
            "known incoming moles after transport".into(),
        )
    };
    let almost_all = "0.999999999999999999";
    let saved = evolved.clone();
    let error = refill(&evolved, almost_all, "1").unwrap_err();
    assert!(error.reason.contains("combined retained and incoming"));
    assert_eq!(saved, evolved);

    // The tail remains positive through another partial withdrawal. A complete
    // exchange removes it and restores an exact, refillable bath charge.
    let half = refill(&evolved, almost_all, "1/2").unwrap();
    let error = refill(&half, "1/2", "3/4").unwrap_err();
    assert!(error.reason.contains("combined retained and incoming"));
    let fresh = refill(&half, "1", "1/2").unwrap();
    let at_cap = refill(&fresh, "1/2", "3/4").unwrap();
    assert_eq!(row(&at_cap, "water").top_amount_mol(), 1.0);
    assert_eq!(
        at_cap
            .active_problem()
            .maximum_concentration_mol_m3("water"),
        Some(q("1"))
    );
    audit(&at_cap);
}

#[test]
fn the_old_charge_is_not_a_minimum_after_a_withdrawal_transfer_or_fresh_bath() {
    let problem = model(vec![species("water", "0", bath("1", "1", "1"), "1", "1")]);
    let full = MolarFilmHistory::new(&problem).unwrap();
    let diluted = full
        .replace_receiver(Face::Top, q("1/4"), "clean carrier".into())
        .unwrap();
    let evolved = full.advance(q("0.1"), &control()).unwrap();
    let fresh = full
        .change_boundary(
            Face::Top,
            BTreeMap::from([("water".into(), bath("1", "0", "1"))]),
            "new empty bath".into(),
        )
        .unwrap();
    // A 1% exchange introduces 2% of capacity. It cannot fit the original full bath.
    let charge = |history: &MolarFilmHistory| {
        history.exchange_receiver(
            Face::Top,
            q("1/100"),
            incoming(&[("water", "1/50")]),
            "fresh dose".into(),
        )
    };
    assert!(charge(&full).is_err());
    for history in [&diluted, &evolved, &fresh] {
        let prior = row(history, "water").top_amount_mol();
        assert!(prior < 0.98);
        let after = charge(history).unwrap();
        close(
            row(&after, "water").top_amount_mol(),
            0.99 * prior + 0.02,
            1e-15,
        );
        audit(&after);
    }
}

#[test]
fn an_immobile_hold_cannot_erase_the_exact_retained_charge() {
    for (d, time) in [("0", "1"), ("1", "0")] {
        let problem = model(vec![species("water", "0", bath("1", "1", "1"), d, "1")]);
        let held = MolarFilmHistory::new(&problem)
            .unwrap()
            .advance(q(time), &control())
            .unwrap();
        let add = |n| {
            held.exchange_receiver(
                Face::Top,
                q("1/2"),
                incoming(&[("water", n)]),
                "test".into(),
            )
        };
        audit(&add("1/2").unwrap());
        let error = add("0.500000000000000001").unwrap_err();
        assert!(error.reason.contains("combined retained and incoming"));
    }
}

#[test]
fn a_nonbinary_domain_edge_remains_usable_by_exchange_and_continuation() {
    let problem = model(vec![species(
        "water",
        "0",
        bath("1/3", "1/3", "1"),
        "1",
        "1",
    )]);
    let initial = MolarFilmHistory::new(&problem).unwrap();
    let mixed = initial
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            incoming(&[("water", "1/6")]),
            "same-concentration half refill".into(),
        )
        .unwrap();
    close(row(&mixed, "water").top_amount_mol(), 1.0 / 3.0, 1e-16);
    close(row(&mixed, "water").accounted_amount_mol(), 0.5, 1e-16);
    let continued = mixed.advance(q("0.01"), &control()).unwrap();
    audit(&continued);
}

#[test]
fn complete_exchange_books_removal_without_retiring_or_reintroducing_survivors() {
    let problem = model(vec![species("water", "1", bath("1", "2", "1"), "0", "100")]);
    let before = MolarFilmHistory::new(&problem).unwrap();
    let after = before
        .exchange_receiver(
            Face::Top,
            Rational::ONE,
            incoming(&[("water", "1/5")]),
            "complete fresh bath".into(),
        )
        .unwrap();
    assert_eq!(row(&after, "water").top_amount_mol(), 0.2);
    assert_eq!(row(&after, "water").wiped_amount_mol(), 2.0);
    assert_eq!(row(&after, "water").introduced_amount_mol(), 0.2);
    assert_eq!(row(&after, "water").retired_amount_mol(), 0.0);
    assert_eq!(after.active_problem(), &problem);
    close(row(&after, "water").accounted_amount_mol(), 3.2, 1e-15);
    audit(&after);
}

#[test]
fn zero_incoming_exchange_matches_clean_replacement_without_changing_its_receipt() {
    let problem = model(vec![species("water", "1", bath("1", "2", "1"), "1", "100")]);
    let before = MolarFilmHistory::new(&problem)
        .unwrap()
        .advance(q("0.1"), &control())
        .unwrap();
    let clean = before
        .replace_receiver(Face::Top, q("1/3"), "clean carrier".into())
        .unwrap();
    let explicit = before
        .exchange_receiver(
            Face::Top,
            q("1/3"),
            incoming(&[("water", "0")]),
            "explicit zero-molecule carrier".into(),
        )
        .unwrap();
    assert_eq!(clean.species(), explicit.species());
    assert_eq!(clean.elapsed_s(), explicit.elapsed_s());
    assert_eq!(clean.attempted_steps(), explicit.attempted_steps());
    assert!(matches!(
        clean.events().last(),
        Some(MolarFilmEvent::ReceiverReplacement(_))
    ));
    assert!(matches!(
        explicit.events().last(),
        Some(MolarFilmEvent::ReceiverExchange(_))
    ));
    audit(&clean);
    audit(&explicit);
}

#[test]
fn invalid_refills_refuse_without_changing_any_prior_state() {
    let problem = model(vec![
        species("a", "1", bath("1", "1", "1"), "0", "100"),
        species("b", "1", bath("1", "1", "1"), "0", "100"),
    ]);
    let history = MolarFilmHistory::new(&problem).unwrap();
    let saved = history.clone();
    for values in [
        incoming(&[("a", "1")]),
        incoming(&[("a", "1"), ("unknown", "0")]),
        incoming(&[("a", "1"), ("b", "0"), ("unknown", "0")]),
        incoming(&[("a", "-1"), ("b", "0")]),
    ] {
        assert!(
            history
                .exchange_receiver(Face::Top, q("1/2"), values, "invalid incoming map".into())
                .is_err()
        );
        assert_eq!(history, saved);
    }
    for fraction in ["-1/10", "11/10", "0"] {
        assert!(
            history
                .exchange_receiver(
                    Face::Top,
                    q(fraction),
                    incoming(&[("a", "1"), ("b", "0")]),
                    "invalid volume exchange".into(),
                )
                .is_err()
        );
        assert_eq!(history, saved);
    }
    for source in ["", "unusable\tprovenance"] {
        assert!(
            history
                .exchange_receiver(
                    Face::Top,
                    q("1/2"),
                    incoming(&[("a", "1"), ("b", "0")]),
                    source.into(),
                )
                .is_err()
        );
        assert_eq!(history, saved);
    }
    let no_change = history
        .exchange_receiver(
            Face::Top,
            Rational::ZERO,
            incoming(&[("a", "0"), ("b", "0")]),
            "explicit zero exchange".into(),
        )
        .unwrap();
    assert_eq!(no_change.species(), history.species());
    assert_eq!(no_change.events().len(), history.events().len() + 1);
    audit(&no_change);
}

#[test]
fn sealed_species_receive_only_zero_and_shared_receiver_role_and_volume_must_match() {
    let water = species("water", "0", bath("1", "1", "1"), "0", "100");
    let excluded = species("excluded", "1", sealed(), "1", "100");
    let partial = MolarFilmHistory::new(&model(vec![water.clone(), excluded])).unwrap();
    assert!(
        partial
            .exchange_receiver(
                Face::Top,
                q("1/2"),
                incoming(&[("water", "1/2"), ("excluded", "1")]),
                "cannot dose a sealed species".into(),
            )
            .is_err()
    );
    let accepted = partial
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            incoming(&[("water", "1/2"), ("excluded", "0")]),
            "only participating species".into(),
        )
        .unwrap();
    assert_eq!(row(&accepted, "excluded"), row(&partial, "excluded"));
    audit(&accepted);
    let held = accepted.advance(q("0.1"), &control()).unwrap();
    let clean = held
        .replace_receiver(Face::Top, Rational::ONE, "full clean exchange".into())
        .unwrap();
    assert_eq!(row(&clean, "excluded"), row(&held, "excluded"));

    let mut other_role = bath("1", "1", "1");
    if let MolarBoundary::Partition { reservoir, .. } = &mut other_role {
        *reservoir = FilmReservoir::Counterface;
    }
    for boundary in [bath("2", "1", "1"), other_role] {
        let incompatible = species("other", "0", boundary, "0", "100");
        let history = MolarFilmHistory::new(&model(vec![water.clone(), incompatible])).unwrap();
        let original = history.clone();
        assert!(
            history
                .exchange_receiver(
                    Face::Top,
                    q("1/2"),
                    incoming(&[("water", "0"), ("other", "0")]),
                    "inconsistent receiver".into(),
                )
                .is_err()
        );
        assert_eq!(history, original);
    }
}

#[test]
fn collector_or_vapour_boundaries_are_not_finite_refillable_carriers() {
    let mut vapour = bath("1", "1", "1");
    if let MolarBoundary::Partition { reservoir, .. } = &mut vapour {
        *reservoir = FilmReservoir::Vapour;
    }
    for boundary in [
        sealed(),
        MolarBoundary::PerfectSink {
            reservoir: FilmReservoir::ExternalMedium,
            initial_mol: q("1"),
            source: "irreversible collector".into(),
        },
        MolarBoundary::Evaporating {
            initial_mol: q("1"),
            transfer_m_s: coefficient("10"),
            ambient_concentration_mol_m3: Rational::ZERO,
            source: "zero-ambient vapour collector".into(),
        },
        vapour,
    ] {
        let history =
            MolarFilmHistory::new(&model(vec![species("water", "0", boundary, "0", "100")]))
                .unwrap();
        assert!(
            history
                .exchange_receiver(
                    Face::Top,
                    q("1/2"),
                    incoming(&[("water", "0")]),
                    "not a finite liquid carrier".into(),
                )
                .is_err()
        );
    }
}

#[test]
fn mirrored_faces_receive_identical_refills_in_the_correct_removal_ledger() {
    let top = species("water", "1", bath("1", "2", "1"), "1", "100");
    let mut substrate = top.clone();
    std::mem::swap(&mut substrate.substrate, &mut substrate.top);
    let top = MolarFilmHistory::new(&model(vec![top]))
        .unwrap()
        .advance(q("0.1"), &control())
        .unwrap()
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            incoming(&[("water", "3/4")]),
            "top refill".into(),
        )
        .unwrap();
    let substrate = MolarFilmHistory::new(&model(vec![substrate]))
        .unwrap()
        .advance(q("0.1"), &control())
        .unwrap()
        .exchange_receiver(
            Face::Substrate,
            q("1/2"),
            incoming(&[("water", "3/4")]),
            "substrate refill".into(),
        )
        .unwrap();
    let a = row(&top, "water");
    let b = row(&substrate, "water");
    close(a.top_amount_mol(), b.substrate_amount_mol(), 1e-12);
    close(a.wiped_by_face_mol()[1], b.wiped_by_face_mol()[0], 1e-12);
    assert_eq!(a.wiped_by_face_mol()[0], 0.0);
    assert_eq!(b.wiped_by_face_mol()[1], 0.0);
    assert_eq!(a.introduced_by_face_mol(), [0.0, 0.75]);
    assert_eq!(b.introduced_by_face_mol(), [0.75, 0.0]);
    for (a, b) in a
        .cell_amounts_mol()
        .iter()
        .zip(b.cell_amounts_mol().iter().rev())
    {
        close(*a, *b, 1e-12);
    }
    audit(&top);
    audit(&substrate);
}

#[test]
fn exchange_preserves_the_spent_attempt_budget_and_uses_an_event_slot() {
    let problem = model(vec![species("water", "1", bath("1", "0", "1"), "1", "100")]);
    let tiny = MolarTimeControl::new(0.001, 0.001, 1e-12, 1.0, 1.0, 1e-12, 1).unwrap();
    let spent = MolarFilmHistory::new(&problem)
        .unwrap()
        .advance(q("0.001"), &tiny)
        .unwrap();
    assert_eq!(spent.attempted_steps(), 1);
    let refill = spent
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            incoming(&[("water", "1/4")]),
            "refill after work budget spent".into(),
        )
        .unwrap();
    assert_eq!(refill.attempted_steps(), 1);
    assert_eq!(refill.attempt_limit(), 1);
    assert!(refill.advance(q("0.001"), &control()).is_err());
    let zero = refill.advance(Rational::ZERO, &control()).unwrap();
    assert_eq!(zero.attempted_steps(), 1);
    assert_eq!(zero.species(), refill.species());
    audit(&zero);

    let mut no_work = MolarFilmHistory::new(&problem).unwrap();
    for _ in 0..128 {
        no_work = no_work
            .exchange_receiver(
                Face::Top,
                Rational::ZERO,
                incoming(&[("water", "0")]),
                "bounded zero exchange".into(),
            )
            .unwrap();
    }
    assert_eq!(no_work.events().len(), 128);
    assert_eq!(no_work.attempted_steps(), 0);
    assert!(
        no_work
            .exchange_receiver(
                Face::Top,
                Rational::ZERO,
                incoming(&[("water", "0")]),
                "one event too many".into(),
            )
            .is_err()
    );
}

#[test]
fn repeated_refills_match_the_closed_form_mixing_limit_and_cumulative_inventory() {
    let problem = model(vec![species("water", "0", bath("1", "1", "1"), "0", "100")]);
    let mut history = MolarFilmHistory::new(&problem).unwrap();
    // n_(j+1) = 3*n_j/4 + 1/2, n_0 = 1, so n_j = 2 - (3/4)^j.
    for step in 1..=64 {
        history = history
            .exchange_receiver(
                Face::Top,
                q("1/4"),
                incoming(&[("water", "1/2")]),
                "repeated measured-volume refill".into(),
            )
            .unwrap();
        let state = row(&history, "water");
        close(state.top_amount_mol(), 2.0 - 0.75_f64.powi(step), 2e-15);
        assert_eq!(state.introduced_amount_mol(), f64::from(step) * 0.5);
        close(
            state.accounted_amount_mol(),
            1.0 + f64::from(step) * 0.5,
            5e-13,
        );
        assert_eq!(state.retired_amount_mol(), 0.0);
        audit(&history);
    }
    // The exact denominator no longer fits. Preserve the fixed-point upper
    // bound for future phases instead of treating the last dose as the total.
    assert_eq!(
        history
            .active_problem()
            .maximum_concentration_mol_m3("water"),
        Some(q("2"))
    );
    assert_eq!(history.attempted_steps(), 0);
    assert_eq!(history.elapsed_s(), Rational::ZERO);
}

#[test]
fn a_shared_receiver_role_across_disjoint_species_and_faces_refuses_withdrawal() {
    for opposite in [
        bath("1", "1", "1"),
        MolarBoundary::PerfectSink {
            reservoir: FilmReservoir::ExternalMedium,
            initial_mol: Rational::ONE,
            source: "same named medium at the other face".into(),
        },
    ] {
        for face in [Face::Top, Face::Substrate] {
            let mut water = species("water", "0", bath("1", "2", "1"), "0", "100");
            let mut acid = species("acid", "0", sealed(), "0", "100");
            acid.substrate = opposite.clone();
            if face == Face::Substrate {
                std::mem::swap(&mut water.substrate, &mut water.top);
                std::mem::swap(&mut acid.substrate, &mut acid.top);
            }
            let history = MolarFilmHistory::new(&model(vec![water, acid])).unwrap();
            let before = history.clone();

            // Each species has only one medium boundary, but together they
            // refer to the same bath at two faces. Withdrawing only the selected
            // face would remove water while ignoring acid in that named bath.
            let error = history
                .exchange_receiver(
                    face,
                    q("1/2"),
                    incoming(&[("water", "1"), ("acid", "0")]),
                    "ambiguous cross-face refill".into(),
                )
                .unwrap_err();
            assert!(error.reason.contains("opposite face"));
            assert_eq!(history, before);

            let error = history
                .replace_receiver(face, q("1/2"), "ambiguous cross-face clean carrier".into())
                .unwrap_err();
            assert!(error.reason.contains("opposite face"));
            assert_eq!(history, before);
        }
    }
}

#[test]
fn distinct_receiver_roles_at_opposite_faces_preserve_independent_withdrawals() {
    let water = species("water", "0", bath("1", "2", "1"), "0", "100");
    let mut acid = species("acid", "0", sealed(), "0", "100");
    acid.substrate = MolarBoundary::Partition {
        reservoir: FilmReservoir::Counterface,
        volume_m3: Rational::ONE,
        initial_mol: q("3"),
        partition: coefficient("1"),
        transfer_m_s: coefficient("10"),
        source: "independent counterface compartment".into(),
    };
    let history = MolarFilmHistory::new(&model(vec![water, acid])).unwrap();
    let exchanged = history
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            incoming(&[("water", "1"), ("acid", "0")]),
            "refill only the top medium".into(),
        )
        .unwrap();
    assert_eq!(row(&exchanged, "water").top_amount_mol(), 2.0);
    assert_eq!(row(&exchanged, "water").wiped_amount_mol(), 1.0);
    assert_eq!(row(&exchanged, "acid"), row(&history, "acid"));
    assert_eq!(row(&exchanged, "acid").substrate_amount_mol(), 3.0);
    assert_eq!(exchanged.active_problem(), history.active_problem());

    let cleaned = history
        .replace_receiver(Face::Top, q("1/2"), "clean only the top medium".into())
        .unwrap();
    assert_eq!(row(&cleaned, "water").top_amount_mol(), 1.0);
    assert_eq!(row(&cleaned, "acid"), row(&history, "acid"));
    audit(&exchanged);
    audit(&cleaned);
}
