//! Independent A3+B3 scission/plateau oracle and damaged-state scope guards.
use fchem_durability::*;
use fchem_elements::RationalInterval;
use fchem_formulation::QuantityInput;
use fchem_rung_network::plateau::{MeasuredTg, PlateauQuery, StrandMolarMass};
use fchem_rung_network::{NetworkInput, NetworkSpecies};

const SOURCE: &str = "synthetic declared control; no measured-material validation";

fn q(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}
fn point(n: i128) -> RationalInterval {
    RationalInterval::point(Rational::integer(n))
}
fn range(lo: i128, hi: i128) -> RationalInterval {
    RationalInterval::new(Rational::integer(lo), Rational::integer(hi)).unwrap()
}
fn input(value: Rational) -> QuantityInput {
    QuantityInput::illustrative(RationalInterval::point(value), SOURCE).unwrap()
}

fn fixture() -> (
    MigrantState,
    NetworkInput,
    NetworkScissionMapping,
    MigrantTransition,
) {
    let at = Location::Network("film".into());
    let species = [
        ("edge", "C4H8O2", true),
        ("acid-end", "C2H4O2", true),
        ("alcohol", "C2H6O", false),
        ("water", "H2O", false),
    ]
    .into_iter()
    .map(|(id, formula, bound)| Species {
        id: id.into(),
        source: SOURCE.into(),
        basis: if bound {
            SpeciesBasis::BoundGroup {
                formula: Formula::parse(formula).unwrap(),
                network: "film".into(),
            }
        } else {
            SpeciesBasis::Molecular {
                formula: Formula::parse(formula).unwrap(),
            }
        },
    })
    .collect();
    let inventory = MobileSpeciesInventory::new(
        species,
        vec![
            InventoryEntry {
                species: "edge".into(),
                location: at.clone(),
                amount: InventoryAmount::Moles(Rational::integer(3)),
            },
            InventoryEntry {
                species: "water".into(),
                location: Location::Bulk,
                amount: InventoryAmount::Moles(Rational::integer(3)),
            },
        ],
    )
    .unwrap();
    let state = MigrantState::new(inventory, Some("water".into())).unwrap();
    let network = NetworkInput::new(
        vec![NetworkSpecies::new("A3", 3, Rational::ONE, Rational::integer(300)).unwrap()],
        vec![NetworkSpecies::new("B3", 3, Rational::ONE, Rational::integer(600)).unwrap()],
        input(Rational::ONE),
    )
    .unwrap();
    let mapping = NetworkScissionMapping::uniform_independent_formed_ab(
        "film".into(), "edge".into(), "explicit complete edge census".into(),
        "Same precursor batch; one group per formed A-B edge; uniform independent deletion; products are terminal remnants without added connectivity".into(),
    ).unwrap();
    let terms = [
        ("edge", at.clone(), -1),
        ("water", Location::Bulk, -1),
        ("acid-end", at, 1),
        ("alcohol", Location::Bulk, 1),
    ]
    .into_iter()
    .map(|(species, location, coefficient)| StoichiometricTerm {
        species: species.into(),
        location,
        coefficient: Rational::integer(coefficient),
    })
    .collect();
    let transition = MigrantTransition::Reaction(ChemicalChange {
        id: "quarter-cleavage".into(),
        extent_mol: q(3, 4),
        mechanism: Mechanism {
            id: "declared-cleavage".into(),
            source: "authored reaction composition".into(),
            terms,
        },
        laws: TransitionLaws {
            forward: DeclaredLaw {
                source: "authored extent".into(),
                semantics: "consume intact edge and water".into(),
            },
            reverse: ReverseLaw::Irreversible {
                reason: "deletion-only control".into(),
            },
        },
    });
    (state, network, mapping, transition)
}

fn reference(steps: usize, volume: QuantityInput) -> DamagedNetworkReference {
    DamagedNetworkReference::new(
        "film".into(), steps, "damaged dry film phase".into(), "checkpoint reference record".into(),
        "Volume and measured Tg describe this exact history checkpoint on the same dry participating population; no swelling push-forward".into(),
        volume, range(290, 320), range(1, 10), "declared damaged-phase plateau applicability".into(),
    ).unwrap()
}

fn query(temperature: RationalInterval, frequency: RationalInterval, scope: &str) -> PlateauQuery {
    PlateauQuery::new(
        scope,
        QuantityInput::specified(temperature, "authored use temperature").unwrap(),
        frequency,
        Some(
            MeasuredTg::new(
                scope,
                "DMA tan-delta peak",
                QuantityInput::measured(range(250, 260), "synthetic damaged-state Tg record")
                    .unwrap(),
            )
            .unwrap(),
        ),
        Some(Rational::integer(20)),
    )
    .unwrap()
}

#[test]
fn quarter_scission_reaches_independent_shear_oracle_and_preserves_full_chain() {
    let (initial, network, mapping, transition) = fixture();
    let state = initial.apply(&transition, Direction::Forward).unwrap();
    let unchanged = state.clone();
    let reference = reference(1, input(q(1, 1000)));
    let query = query(point(300), point(1), reference.state_scope());
    let report = solve_history_plateau(&state, &network, &mapping, &reference, &query).unwrap();
    // Independent A3+B3 branch q=(1-p)/p=1/3 at p=3/4:
    // junctions=2*(2/3)^3=16/27 mol; strands=(3/2)*junctions=8/9 mol.
    // Phantom strands=strands-junctions=8/27 mol. SI gas constant is exact.
    let rt = 8.314_462_618_153_24 * 300.0;
    let response = report.response();
    assert!(
        response
            .affine_permanent_shear_pa()
            .contains((8.0 / 9.0) * 1000.0 * rt)
    );
    assert!(
        response
            .phantom_permanent_shear_pa()
            .contains((8.0 / 27.0) * 1000.0 * rt)
    );
    assert!(response.affine_permanent_shear_pa().width() < 0.1);
    assert_eq!(report.reference(), &reference);
    assert_eq!(response.query(), &query);
    assert_eq!(report.scission().initial(), &network);
    assert_eq!(report.scission().mapping(), &mapping);
    assert_eq!(report.scission().scission_fraction(), q(1, 4));
    assert_eq!(
        report.scission().initial().conversion_a().bounds(),
        point(1)
    );
    assert_eq!(
        report.scission().contributions()[0].law.source,
        "authored extent"
    );
    assert_eq!(
        report.scission().contributions()[0].mechanism.source,
        "authored reaction composition"
    );
    assert_eq!(
        response.density().strand_molar_mass(),
        StrandMolarMass::MissingReferenceMass
    );
    assert!(response.density().mass_density_kg_m3().is_none());
    assert!(!report.admitted());
    assert_eq!(state, unchanged);
    assert_eq!(state.water().unwrap().total().unwrap(), q(9, 4));
    assert!(state.audit().is_ok());
}

#[test]
fn reverse_gel_eliminates_permanent_shear_without_inventing_a_finite_strand_mass() {
    let (state, network, mapping, transition) = fixture();
    let state = state
        .apply(&transition, Direction::Forward)
        .unwrap()
        .apply(&transition, Direction::Forward)
        .unwrap();
    let reference = reference(2, input(q(1, 1000)));
    let query = query(point(300), point(1), reference.state_scope());
    let report = solve_history_plateau(&state, &network, &mapping, &reference, &query).unwrap();
    for interval in [
        report.response().affine_permanent_shear_pa(),
        report.response().phantom_permanent_shear_pa(),
    ] {
        assert_eq!(interval.lo(), 0.0);
        assert_eq!(interval.hi(), 0.0);
    }
    assert_eq!(
        report.response().density().strand_molar_mass(),
        StrandMolarMass::NoNetwork
    );
}

#[test]
fn separately_mapped_retained_mass_changes_density_not_topology_and_mc_cancels_volume() {
    let (state, network, mapping, transition) = fixture();
    let state = state.apply(&transition, Direction::Forward).unwrap();
    let mass = RetainedNetworkMass::new(
        input(Rational::integer(600)),
        "same damaged dry population; independently supplied retained mass".into(),
    )
    .unwrap();
    let first = reference(1, input(q(1, 1000))).with_retained_mass(mass.clone());
    let second = reference(1, input(q(2, 1000))).with_retained_mass(mass);
    let query = query(point(300), point(1), first.state_scope());
    let a = solve_history_plateau(&state, &network, &mapping, &first, &query).unwrap();
    let b = solve_history_plateau(&state, &network, &mapping, &second, &query).unwrap();
    assert_eq!(a.scission(), b.scission());
    assert_eq!(
        a.scission().initial().total_mass_g(),
        Rational::integer(900)
    );
    assert!(
        a.response()
            .density()
            .mass_density_kg_m3()
            .unwrap()
            .contains(600.0)
    );
    assert!(
        b.response()
            .density()
            .mass_density_kg_m3()
            .unwrap()
            .contains(300.0)
    );
    assert_eq!(
        a.response().density().strand_molar_mass(),
        b.response().density().strand_molar_mass()
    );
    match a.response().density().strand_molar_mass() {
        StrandMolarMass::Finite(value) => assert!(value.contains(0.675)),
        other => panic!("unexpected strand mass: {other:?}"),
    }
    let impossible = reference(1, input(q(1, 1000))).with_retained_mass(
        RetainedNetworkMass::new(input(Rational::integer(901)), "same population".into()).unwrap(),
    );
    assert!(solve_history_plateau(&state, &network, &mapping, &impossible, &query).is_err());
}

#[test]
fn a_checkpoint_card_cannot_cross_history_positions_networks_or_damaged_phase_scopes() {
    let (state, network, mapping, transition) = fixture();
    let reference = reference(1, input(q(1, 1000)));
    let query = query(point(300), point(1), reference.state_scope());
    assert!(solve_history_plateau(&state, &network, &mapping, &reference, &query).is_err());
    let state = state.apply(&transition, Direction::Forward).unwrap();
    let wrong_scope = self::query(point(300), point(1), "different undamaged phase");
    assert!(solve_history_plateau(&state, &network, &mapping, &reference, &wrong_scope).is_err());
    let wrong_mapping = NetworkScissionMapping::uniform_independent_formed_ab(
        "other film".into(),
        "edge".into(),
        "mapping".into(),
        "uniform independent deletion".into(),
    )
    .unwrap();
    assert!(solve_history_plateau(&state, &network, &wrong_mapping, &reference, &query).is_err());
    let later = state.apply(&transition, Direction::Forward).unwrap();
    let snapshot = later.clone();
    assert!(solve_history_plateau(&later, &network, &mapping, &reference, &query).is_err());
    assert_eq!(later, snapshot);
}

#[test]
fn complete_temperature_frequency_and_volume_supports_survive_without_midpoint_selection() {
    let (state, network, mapping, transition) = fixture();
    let state = state.apply(&transition, Direction::Forward).unwrap();
    let volume = QuantityInput::specified(
        RationalInterval::new(q(1, 1000), q(2, 1000)).unwrap(),
        "dry-volume bounds",
    )
    .unwrap();
    let reference = reference(1, volume);
    let query = query(range(300, 310), range(1, 10), reference.state_scope());
    let report = solve_history_plateau(&state, &network, &mapping, &reference, &query).unwrap();
    let result = report.response().affine_permanent_shear_pa();
    assert!(result.contains((8.0 / 9.0) * 500.0 * 8.314_462_618_153_24 * 300.0));
    assert!(result.contains((8.0 / 9.0) * 1000.0 * 8.314_462_618_153_24 * 310.0));
    for outside in [
        self::query(range(300, 321), point(1), reference.state_scope()),
        self::query(point(300), range(1, 11), reference.state_scope()),
    ] {
        assert_eq!(
            solve_history_plateau(&state, &network, &mapping, &reference, &outside)
                .unwrap_err()
                .code,
            RefusalCode::PlateauPremise
        );
    }
}

#[test]
fn sources_measured_tg_and_strict_plateau_margin_are_mandatory() {
    let args = |volume, premise: &str| {
        DamagedNetworkReference::new(
            "film".into(),
            0,
            "phase".into(),
            SOURCE.into(),
            premise.into(),
            volume,
            range(290, 320),
            range(1, 10),
            SOURCE.into(),
        )
    };
    assert!(args(QuantityInput::command(q(1, 1000)), "same dry population").is_err());
    assert!(args(input(q(1, 1000)), " ").is_err());
    assert!(RetainedNetworkMass::new(input(Rational::integer(600)), "".into()).is_err());
    assert!(MeasuredTg::new("phase", "DMA", input(Rational::integer(260))).is_err());
    let tg = MeasuredTg::new(
        "phase",
        "DMA",
        QuantityInput::measured(point(260), SOURCE).unwrap(),
    )
    .unwrap();
    let make = |temperature, tg, margin| {
        PlateauQuery::new(
            "phase",
            input(Rational::integer(temperature)),
            point(1),
            tg,
            margin,
        )
    };
    assert_eq!(
        make(300, None, Some(Rational::integer(20)))
            .unwrap_err()
            .code,
        RefusalCode::PlateauPremise
    );
    assert!(make(300, Some(tg.clone()), None).is_err());
    assert!(make(280, Some(tg), Some(Rational::integer(20))).is_err());
}
