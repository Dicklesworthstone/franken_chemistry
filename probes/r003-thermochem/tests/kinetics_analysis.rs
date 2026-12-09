#![forbid(unsafe_code)]

#[path = "../examples/support/kinetics_analysis.rs"]
mod kinetics_analysis;
#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use fs_qty::Temperature;
use fs_qty::chemistry::{ReactionId, SpeciesId};
use fs_thermochem::MolarEnergyQuantityV1;
use fs_thermochem::kinetics::gri30::{Gri30Calorics, cantera_gri30};
use fs_thermochem::kinetics::hydrogen::{HydrogenCalorics, cantera_h2o2};
use fs_thermochem::kinetics::{
    ArrheniusRateV1, ElementaryReactionV1, IdealGasKineticsV1, ReactionProgressRateQuantityV1,
};
use kinetics_analysis::{KineticSnapshot, analyze_snapshot, analyze_trajectory};

fn mechanism(
    reactants: &[(&str, u32)],
    products: &[(&str, u32)],
    reversible: bool,
) -> IdealGasKineticsV1 {
    let bank = cantera_h2o2(HydrogenCalorics::ContinuousAt300K).unwrap();
    let side = |items: &[(&str, u32)]| {
        items
            .iter()
            .map(|(id, n)| (SpeciesId::new(*id).unwrap(), *n))
            .collect()
    };
    let law = ArrheniusRateV1::new(
        Temperature::new(1000.0),
        ReactionProgressRateQuantityV1::new(1.0),
        0.0,
        MolarEnergyQuantityV1::new(0.0),
    )
    .unwrap();
    let mut reaction = ElementaryReactionV1::new(
        ReactionId::new("synthetic-unit-rate").unwrap(),
        side(reactants),
        side(products),
        law,
    )
    .unwrap();
    if !reversible {
        reaction = reaction.irreversible();
    }
    IdealGasKineticsV1::new(
        bank.thermodynamics().clone(),
        "synthetic-attribution-control",
        1,
        vec![reaction],
        bank.relative_mass_tolerance(),
    )
    .unwrap()
}

fn snapshot(
    mechanism: &IdealGasKineticsV1,
    amounts: &[(&str, f64)],
    volume_m3: f64,
) -> KineticSnapshot {
    let ids = mechanism.thermodynamics().elemental_matrix().species();
    let mut amounts_mol = vec![0.0; ids.len()];
    for (name, value) in amounts {
        let index = ids.iter().position(|id| id.as_str() == *name).unwrap();
        amounts_mol[index] = *value;
    }
    KineticSnapshot {
        time_s: 0.0,
        temperature_k: 1000.0,
        volume_m3,
        amounts_mol,
    }
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-12 * expected.abs().max(1.0),
        "actual={actual:e}, expected={expected:e}"
    );
}

#[test]
fn extensive_rop_and_atom_flux_reproduce_known_elementary_reaction() {
    let mechanism = mechanism(&[("H2", 1), ("O", 1)], &[("H", 1), ("OH", 1)], false);
    // c_H2=2, c_O=3 mol/m3, q=6 mol/(m3 s), V=2 m3 => extent rate=12 mol/s.
    let sample = snapshot(&mechanism, &[("H2", 4.0), ("O", 6.0)], 2.0);
    let result = analyze_snapshot(&mechanism, &sample, Some("H"), || false).unwrap();
    close(result.reaction_progress[0].progress_mol_m3_s, 6.0);
    close(result.reaction_progress[0].progress_mol_s, 12.0);
    for (name, expected) in [("H2", -12.0), ("O", -12.0), ("H", 12.0), ("OH", 12.0)] {
        let row = result
            .species_rop
            .iter()
            .find(|row| row.species == name)
            .unwrap();
        close(row.net_mol_s, expected);
        close(row.production_mol_s - row.destruction_mol_s, expected);
        close(row.decomposition_residual_mol_s, 0.0);
        assert_eq!(row.channels.len(), 1);
    }
    let graph = result.flux.as_ref().unwrap();
    assert_eq!(graph.edges.len(), 2);
    for target in ["H", "OH"] {
        let edge = graph
            .edges
            .iter()
            .find(|e| e.from == "H2" && e.to == target)
            .unwrap();
        close(edge.value, 12.0);
    }
    assert!(graph.maximum_node_residual < 1e-12);
    let json = mini_json::parse_json(&result.to_json()).unwrap();
    assert_eq!(json.get("volume_m3").unwrap().as_f64(), Some(2.0));
    assert!(
        json.get("rate_semantics")
            .unwrap()
            .as_str()
            .unwrap()
            .contains("net reaction")
    );
    assert_eq!(
        json.get("element_flux")
            .unwrap()
            .get("atom_mapping_identified")
            .unwrap()
            .as_bool(),
        Some(false)
    );
}

#[test]
fn negative_net_progress_reverses_directed_element_edges() {
    let mechanism = mechanism(&[("H2", 1), ("O", 1)], &[("H", 1), ("OH", 1)], true);
    let sample = snapshot(&mechanism, &[("H", 1.0), ("OH", 1.0)], 1.0);
    let result = analyze_snapshot(&mechanism, &sample, Some("H"), || false).unwrap();
    let q = result.reaction_progress[0].progress_mol_s;
    assert!(q < 0.0 && q.is_finite());
    let graph = result.flux.unwrap();
    assert_eq!(graph.edges.len(), 2);
    assert!(graph.edges.iter().all(|e| e.to == "H2" && e.value > 0.0));
    for edge in &graph.edges {
        close(edge.value, -q);
    }
    close(graph.maximum_node_residual, 0.0);
}

#[test]
fn unchanged_stoichiometric_catalyst_has_no_invented_atom_transfer() {
    let mechanism = mechanism(
        &[("H", 1), ("O2", 1), ("H2O", 1)],
        &[("O", 1), ("OH", 1), ("H2O", 1)],
        false,
    );
    let sample = snapshot(&mechanism, &[("H", 1.0), ("O2", 2.0), ("H2O", 3.0)], 2.0);
    let result = analyze_snapshot(&mechanism, &sample, Some("O"), || false).unwrap();
    let water = result
        .species_rop
        .iter()
        .find(|row| row.species == "H2O")
        .unwrap();
    assert!(water.channels.is_empty());
    close(water.net_mol_s, 0.0);
    let graph = result.flux.unwrap();
    assert!(graph.edges.iter().all(|e| e.from != "H2O" && e.to != "H2O"));
    assert_eq!(graph.edges.len(), 2);
    close(graph.maximum_node_residual, 0.0);
}

#[test]
fn multiple_donor_receiver_flux_is_explicitly_fractional_attribution() {
    let mechanism = mechanism(&[("H2", 1), ("OH", 1)], &[("H", 1), ("H2O", 1)], false);
    let sample = snapshot(&mechanism, &[("H2", 1.0), ("OH", 1.0)], 1.0);
    let result = analyze_snapshot(&mechanism, &sample, Some("H"), || false).unwrap();
    let graph = result.flux.unwrap();
    assert_eq!(graph.edges.len(), 4);
    for (from, to, expected) in [
        ("H2", "H", 2.0 / 3.0),
        ("H2", "H2O", 4.0 / 3.0),
        ("OH", "H", 1.0 / 3.0),
        ("OH", "H2O", 2.0 / 3.0),
    ] {
        close(
            graph
                .edges
                .iter()
                .find(|e| e.from == from && e.to == to)
                .unwrap()
                .value,
            expected,
        );
    }
    assert!(graph.maximum_node_residual < 1e-12);
    let json = mini_json::parse_json(&graph.to_json()).unwrap();
    assert_eq!(
        json.get("convention").unwrap().as_str(),
        Some(kinetics_analysis::FLUX_CONVENTION)
    );
    assert_eq!(
        json.get("atom_mapping_identified").unwrap().as_bool(),
        Some(false)
    );
}

#[test]
fn trapezoids_apply_each_samples_volume_before_integration() {
    let mechanism = mechanism(&[("H2", 1), ("O", 1)], &[("H", 1), ("OH", 1)], false);
    let first = snapshot(&mechanism, &[("H2", 2.0), ("O", 3.0)], 1.0);
    // Same concentrations, three times the volume: this supplied diagnostic
    // sequence is deliberately not a closed-reactor trajectory. Its endpoint
    // mismatch must be reported, not erased or called exact conservation.
    let mut last = snapshot(&mechanism, &[("H2", 6.0), ("O", 9.0)], 3.0);
    last.time_s = 2.0;
    let result = analyze_trajectory(&mechanism, &[first, last], Some("H"), || false).unwrap();
    assert_eq!(result.sample_count, 2);
    close(result.duration_s, 2.0);
    close(result.maximum_sample_interval_s, 2.0);
    let h2 = result
        .integrated_species_rop
        .iter()
        .find(|r| r.species == "H2")
        .unwrap();
    // Integral of q V = (6*1 + 6*3)*2/2 = 24 mol.
    close(h2.net_mol, -24.0);
    close(h2.destruction_mol, 24.0);
    close(h2.endpoint_change_mol, 4.0);
    close(h2.quadrature_endpoint_residual_mol, -28.0);
    let flux = result.integrated_flux.as_ref().unwrap();
    assert!(flux.integrated);
    for edge in &flux.edges {
        close(edge.value, 24.0);
    }
    close(flux.maximum_node_residual, 0.0);
    let json = mini_json::parse_json(&result.to_json()).unwrap();
    assert_eq!(
        json.get("schema").unwrap().as_str(),
        Some("fchem.kinetics.analysis.v1")
    );
    assert!(
        json.get("quadrature")
            .unwrap()
            .as_str()
            .unwrap()
            .contains("not exact conservation")
    );
}

#[test]
fn single_sample_integrates_to_zero_and_zero_rates_are_valid() {
    let mechanism = mechanism(&[("H2", 1), ("O", 1)], &[("H", 1), ("OH", 1)], false);
    let sample = snapshot(&mechanism, &[("H2", 1.0)], 1.0);
    let result = analyze_trajectory(&mechanism, &[sample], Some("H"), || false).unwrap();
    close(result.duration_s, 0.0);
    assert!(
        result
            .integrated_species_rop
            .iter()
            .all(|r| r.net_mol == 0.0)
    );
    assert!(result.integrated_flux.as_ref().unwrap().edges.is_empty());
    assert!(
        result
            .integrated_flux
            .as_ref()
            .unwrap()
            .to_svg()
            .contains("No net transfer")
    );
    mini_json::parse_json(&result.to_json()).unwrap();
}

#[test]
fn invalid_states_elements_order_and_cancellation_refuse() {
    let mechanism = mechanism(&[("H2", 1), ("O", 1)], &[("H", 1), ("OH", 1)], false);
    let sample = snapshot(&mechanism, &[("H2", 1.0), ("O", 1.0)], 1.0);
    assert_eq!(
        analyze_snapshot(&mechanism, &sample, Some("Cl"), || false)
            .unwrap_err()
            .code,
        "FCHEM-CLM-OUT-OF-REGIME"
    );
    assert_eq!(
        analyze_snapshot(&mechanism, &sample, None, || true)
            .unwrap_err()
            .code,
        "FCHEM-RUNG-BUDGET"
    );
    for bad_volume in [0.0, -1.0, f64::INFINITY, f64::NAN] {
        let mut bad = sample.clone();
        bad.volume_m3 = bad_volume;
        assert_eq!(
            analyze_snapshot(&mechanism, &bad, None, || false)
                .unwrap_err()
                .code,
            "FCHEM-CLM-OUT-OF-REGIME"
        );
    }
    for bad_amount in [-1.0, f64::NAN, f64::INFINITY] {
        let mut bad = sample.clone();
        bad.amounts_mol[0] = bad_amount;
        assert!(analyze_snapshot(&mechanism, &bad, None, || false).is_err());
    }
    let mut bad = sample.clone();
    bad.amounts_mol.pop();
    assert!(analyze_snapshot(&mechanism, &bad, None, || false).is_err());
    let mut bad = sample.clone();
    bad.temperature_k = 6000.0;
    assert!(analyze_snapshot(&mechanism, &bad, None, || false).is_err());
    assert!(analyze_trajectory(&mechanism, &[], None, || false).is_err());
    assert!(
        analyze_trajectory(&mechanism, &[sample.clone(), sample.clone()], None, || {
            false
        })
        .is_err()
    );
    let oversized = vec![sample; kinetics_analysis::MAX_ANALYSIS_SNAPSHOTS + 1];
    assert_eq!(
        analyze_trajectory(&mechanism, &oversized, None, || false)
            .unwrap_err()
            .code,
        "FCHEM-RUNG-BUDGET"
    );
}

#[test]
fn extensive_scaling_and_no_flux_selection_preserve_kinetic_law() {
    let mechanism = mechanism(&[("H2", 1), ("O", 1)], &[("H", 1), ("OH", 1)], false);
    let initial = snapshot(&mechanism, &[("H2", 4.0), ("O", 6.0)], 2.0);
    let baseline = analyze_snapshot(&mechanism, &initial, None, || false).unwrap();
    assert!(baseline.flux.is_none());
    for scale in [0.125, 0.5, 4.0, 16.0] {
        let mut changed = initial.clone();
        changed.volume_m3 *= scale;
        for n in &mut changed.amounts_mol {
            *n *= scale;
        }
        let result = analyze_snapshot(&mechanism, &changed, None, || false).unwrap();
        close(
            result.reaction_progress[0].progress_mol_m3_s,
            baseline.reaction_progress[0].progress_mol_m3_s,
        );
        close(
            result.reaction_progress[0].progress_mol_s,
            baseline.reaction_progress[0].progress_mol_s * scale,
        );
    }
}

#[test]
fn full_hydrogen_and_gri_mechanisms_close_decomposition_and_graph_balances() {
    for (mechanism, element) in [
        (
            cantera_h2o2(HydrogenCalorics::ContinuousAt300K).unwrap(),
            "H",
        ),
        (cantera_gri30(Gri30Calorics::ContinuousAt300K).unwrap(), "C"),
    ] {
        let mut sample = snapshot(
            &mechanism,
            &[("H2", 0.2), ("O2", 0.1), ("H2O", 0.2), ("N2", 0.4)],
            1.0,
        );
        // Strictly positive small trace supports avoid direction-boundary issues
        // and cover all existing channels without changing any upstream source.
        for n in &mut sample.amounts_mol {
            *n += 1e-8;
        }
        sample.temperature_k = 1500.0;
        let result = analyze_snapshot(&mechanism, &sample, Some(element), || false).unwrap();
        for row in &result.species_rop {
            let scale = row.production_mol_s.max(row.destruction_mol_s).max(1.0);
            assert!(row.decomposition_residual_mol_s.abs() < 1e-12 * scale);
        }
        for node in &result.flux.as_ref().unwrap().nodes {
            let scale = node.incoming.max(node.outgoing).max(1.0);
            assert!(node.balance_residual.abs() < 1e-11 * scale);
        }
        assert_eq!(
            result,
            analyze_snapshot(&mechanism, &sample, Some(element), || false).unwrap()
        );
        let graph = result.flux.as_ref().unwrap();
        assert_eq!(graph.to_svg(), graph.to_svg());
        assert!(!graph.to_svg().contains("<script"));
        assert!(graph.to_svg().contains("not identified atom maps"));
        mini_json::parse_json(&result.to_json()).unwrap();
    }
}
