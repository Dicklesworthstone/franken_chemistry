use super::{
    LabError,
    budget::Budget,
    cli::Request,
    output::{array, number, object, quoted},
};
use crate::{custom_mech, kinetics_analysis, kinetics_sensitivity, mechanism_scaling};
use fs_gas::chemistry::isobaric;
use fs_gas::chemistry::{self, IsochoricKineticsMethod, IsochoricKineticsSolve};
use fs_qty::chemistry::SpeciesId;
use fs_qty::{Amount, Energy, Pressure, Temperature, Time, Volume};
use fs_thermochem::UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K as R;
use fs_thermochem::equilibrium::composition::volume::{
    EquilibriumInternalEnergySolveV1, EquilibriumVolumeEntropySolveV1, EquilibriumVolumeErrorV1,
    EquilibriumVolumeSolveV1, IdealGasIsochoricEquilibriumV1,
};
use fs_thermochem::equilibrium::composition::{
    CompositionEquilibriumErrorV1, EquilibriumEnthalpySolveV1, EquilibriumExpansionErrorV1,
    EquilibriumSolveV1, IdealGasEquilibriumSolutionV1, IdealGasEquilibriumV1,
};
use fs_thermochem::kinetics::IdealGasKineticsV1;
use fs_thermochem::kinetics::{gri30, hydrogen};
use kinetics_analysis::KineticSnapshot;
use kinetics_sensitivity::{EvaluationFailure, Observation, SensitivityControl};
use std::io::Read;

pub const FRANKENSIM_REV: &str = "dca8bbb841e4f1303660983800cd6b8f6343fa16";
pub const ATTRIBUTION: &str = "Cantera 3.2.0 BSD-3-Clause, commit 4a8358eb80cfeb50474386b5f9ec0b3a83519889; source notices retained in the pinned FrankenSim kinetics source. ContinuousAt300K caloric convention.";

pub struct Loaded {
    pub mechanism: IdealGasKineticsV1,
    pub digest: String,
    pub source: String,
    pub maximum_temperature_k: f64,
}

pub struct ResultRecord {
    pub payload: String,
    pub conservation: String,
    pub rows: Vec<(String, String)>,
    pub svg: Option<String>,
}

fn input_error(e: impl std::fmt::Display) -> LabError {
    LabError::physics(e.to_string())
}

pub fn load(request: &Request) -> Result<Loaded, LabError> {
    let (mechanism, source, maximum, bytes) = match request.mechanism.as_str() {
        "ohmech" => (
            hydrogen::cantera_h2o2(hydrogen::HydrogenCalorics::ContinuousAt300K).map_err(input_error)?,
            "Cantera h2o2.yaml / ohmech; all channels reversible".to_owned(),
            hydrogen::MAXIMUM_TEMPERATURE_K, b"ohmech-continuous-at-300K".to_vec(),
        ),
        "gri30" => (
            gri30::cantera_gri30(gri30::Gri30Calorics::ContinuousAt300K).map_err(input_error)?,
            "GRI-Mech 3.0: 53 species, 325 channels, including 16 originally irreversible channels; no universal detailed balance".to_owned(),
            gri30::MAXIMUM_TEMPERATURE_K, b"gri30-continuous-at-300K".to_vec(),
        ),
        path => {
            let mut text = String::new();
            std::fs::File::open(path).and_then(|f| f.take(1_048_577).read_to_string(&mut text))
                .map_err(|e| LabError::new("FCHEM-IO-SCHEMA-INVALID", format!("cannot read mechanism: {e}"),
                    "Provide a readable UTF-8 mechanism file of at most 1 MiB.", 1))?;
            if text.len() > 1_048_576 { return Err(LabError::usage("custom mechanism exceeds 1 MiB")); }
            let bank = gri30::cantera_gri30(gri30::Gri30Calorics::ContinuousAt300K).map_err(input_error)?;
            let custom = custom_mech::load_custom_mechanism_json(&text, bank.thermodynamics())
                .map_err(|e| LabError::new(e.code, e.message, e.remediation, 2))?;
            let description = format!("Custom mechanism over the GRI-Mech 3.0 source bank; {} irreversible channels: {}. No universal detailed balance is asserted.",
                custom.irreversible_count, custom.irreversible_ids.join(","));
            (custom.mechanism, description, gri30::MAXIMUM_TEMPERATURE_K, text.into_bytes())
        }
    };
    let mut identity = FRANKENSIM_REV.as_bytes().to_vec();
    identity.extend_from_slice(&bytes);
    Ok(Loaded {
        mechanism,
        digest: super::output::digest(&identity),
        source,
        maximum_temperature_k: maximum,
    })
}

fn feed(request: &Request, mechanism: &IdealGasKineticsV1) -> Result<Vec<Amount>, LabError> {
    let species = mechanism.thermodynamics().elemental_matrix().species();
    let mut amounts = vec![Amount::new(0.0); species.len()];
    for (name, amount) in &request.mixture {
        let id = SpeciesId::new(name.as_str()).map_err(input_error)?;
        let i = species.binary_search(&id).map_err(|_| LabError::new("FCHEM-ID-UNKNOWN-SPECIES",
            format!("species {name} is absent from the selected thermodynamic bank"),
            "Use a species named by the selected mechanism; no alias or formula guessing is performed.", 2))?;
        amounts[i] = Amount::new(*amount);
    }
    Ok(amounts)
}

fn sparse(
    mechanism: &IdealGasKineticsV1,
    amounts: &[Amount],
) -> Result<Vec<(SpeciesId, Amount)>, LabError> {
    if amounts.len()
        != mechanism
            .thermodynamics()
            .elemental_matrix()
            .species()
            .len()
        || amounts
            .iter()
            .any(|n| !n.value().is_finite() || n.value() < 0.0)
    {
        return Err(LabError::new(
            "FCHEM-NUM-NONFINITE",
            "invalid accepted species state",
            "Resolve the numerical failure; invalid amounts are never omitted or clipped.",
            2,
        ));
    }
    Ok(mechanism
        .thermodynamics()
        .elemental_matrix()
        .species()
        .iter()
        .cloned()
        .zip(amounts.iter().copied())
        .filter(|(_, n)| n.value() > 0.0)
        .collect())
}

fn validate_temperature(request: &Request, maximum: f64) -> Result<(), LabError> {
    if !(300.0..=maximum).contains(&request.temperature_k) {
        return Err(LabError::physics(format!(
            "temperature must be in the source-supported interval [300,{maximum}] K"
        )));
    }
    Ok(())
}

fn controls(request: &Request, maximum: f64) -> IsochoricKineticsSolve {
    let total: f64 = request.mixture.values().sum();
    IsochoricKineticsSolve {
        method: IsochoricKineticsMethod::Sdirk2,
        minimum_temperature_k: 300.0,
        maximum_temperature_k: maximum,
        energy_tolerance_j: (total * 3e-4).max(1e-12),
        relative_tolerance: 1e-7,
        absolute_amount_tolerance_mol: (total * 1e-12).max(1e-25),
        entropy_tolerance_j_k: (total * 1e-5).max(1e-12),
        relative_conservation_tolerance: 1e-10,
        initial_step_s: (request.end_time_s / request.samples as f64).min(1e-8),
        maximum_step_s: request.end_time_s / request.samples as f64,
        minimum_step_s: (request.end_time_s / request.samples as f64).min(1e-16) * 1e-3,
        maximum_steps: 20000,
        maximum_newton_iterations: 48,
        maximum_backtracks: 48,
        maximum_temperature_iterations: 96,
    }
}

struct Trajectory {
    snapshots: Vec<KineticSnapshot>,
    tau_ign_s: Option<f64>,
    maximum_energy_residual_j: f64,
    maximum_element_residual: f64,
}

fn integrate(
    request: &Request,
    mechanism: &IdealGasKineticsV1,
    maximum: f64,
    budget: &Budget,
) -> Result<Trajectory, LabError> {
    validate_temperature(request, maximum)?;
    let interval = request.end_time_s / request.samples as f64;
    if !interval.is_finite() || interval.min(1e-16) * 1e-3 <= 0.0 {
        return Err(LabError::usage(
            "sample interval is not representable with positive solver time controls",
        ));
    }
    let mut amounts = feed(request, mechanism)?;
    let initial_amounts = amounts.clone();
    let total: f64 = amounts.iter().map(|n| n.value()).sum();
    let volume = total * R * request.temperature_k / request.pressure_pa;
    if !volume.is_finite() || volume <= 0.0 {
        return Err(LabError::physics(
            "initial ideal-gas volume is not finite and positive",
        ));
    }
    let mut snapshots = vec![KineticSnapshot {
        time_s: 0.0,
        temperature_k: request.temperature_k,
        volume_m3: volume,
        amounts_mol: amounts.iter().map(|a| a.value()).collect(),
    }];
    let mut temperature = request.temperature_k;
    let mut target: Option<Energy> = None;
    let mut maximum_energy_residual_j = 0.0_f64;
    let mut maximum_element_residual = 0.0_f64;
    let mut tau_ign_s = None;
    let ctrl = controls(request, maximum);
    // Compile one workspace per trajectory, including each sensitivity run.
    // Sampling does not rebuild the mechanism or reset the original U/H target.
    let mut isochoric = if request.mode == "uv" {
        Some(
            chemistry::IsochoricReactor::new(mechanism.clone(), ctrl, || budget.cancelled())
                .map_err(reactor_error)?,
        )
    } else {
        None
    };
    let mut isobaric = if request.mode == "hp" {
        Some(
            isobaric::IsobaricReactor::new(mechanism.clone(), ctrl, || budget.cancelled())
                .map_err(reactor_error)?,
        )
    } else {
        None
    };
    for step in 1..=request.samples {
        budget.check()?;
        let previous_time = snapshots.last().expect("initial snapshot").time_s;
        let time = request.end_time_s * (step as f64 / request.samples as f64);
        let duration = Time::new(time - previous_time);
        let start_temperature = temperature;
        let (next_amounts, next_temperature, next_volume, next_target, balance) =
            if request.mode == "hp" {
                let reactor = isobaric.as_mut().expect("constant pressure workspace");
                let result = match target {
                    None => reactor.advance_adiabatic(
                        &amounts,
                        Pressure::new(request.pressure_pa),
                        Temperature::new(temperature),
                        duration,
                        || budget.cancelled(),
                    ),
                    Some(energy) => reactor.advance_adiabatic_enthalpy(
                        &amounts,
                        energy,
                        Pressure::new(request.pressure_pa),
                        Temperature::new(temperature),
                        duration,
                        || budget.cancelled(),
                    ),
                }
                .map_err(|e| budget.check().err().unwrap_or_else(|| reactor_error(e)))?;
                (
                    result.amounts().to_vec(),
                    result.temperature().value(),
                    result.volume().value(),
                    result.target_enthalpy(),
                    result.balance(),
                )
            } else {
                let reactor = isochoric.as_mut().expect("constant volume workspace");
                let result = match target {
                    None => reactor.advance_adiabatic(
                        &amounts,
                        Volume::new(volume),
                        Temperature::new(temperature),
                        duration,
                        || budget.cancelled(),
                    ),
                    Some(energy) => reactor.advance_adiabatic_energy(
                        &amounts,
                        energy,
                        Volume::new(volume),
                        Temperature::new(temperature),
                        duration,
                        || budget.cancelled(),
                    ),
                }
                .map_err(|e| budget.check().err().unwrap_or_else(|| reactor_error(e)))?;
                (
                    result.amounts().to_vec(),
                    result.temperature().value(),
                    result.volume().value(),
                    result.target_internal_energy(),
                    result.balance(),
                )
            };
        target.get_or_insert(next_target);
        amounts = next_amounts;
        temperature = next_temperature;
        maximum_energy_residual_j = maximum_energy_residual_j.max(balance.energy_residual_j.abs());
        maximum_element_residual =
            maximum_element_residual.max(balance.maximum_relative_element_residual);
        if tau_ign_s.is_none() && temperature >= request.temperature_k + 200.0 {
            let fraction = ((request.temperature_k + 200.0 - start_temperature)
                / (temperature - start_temperature))
                .clamp(0.0, 1.0);
            tau_ign_s = Some(previous_time + fraction * (time - previous_time));
        }
        snapshots.push(KineticSnapshot {
            time_s: time,
            temperature_k: temperature,
            volume_m3: next_volume,
            amounts_mol: amounts.iter().map(|a| a.value()).collect(),
        });
    }
    maximum_element_residual =
        maximum_element_residual.max(element_residual(mechanism, &initial_amounts, &amounts));
    budget.check()?;
    if maximum_element_residual > ctrl.relative_conservation_tolerance {
        return Err(LabError::new(
            "FCHEM-NUM-BALANCE",
            "whole-trajectory elemental balance exceeds the declared tolerance",
            "Reduce the numerical error and re-run; no conservation claim is emitted.",
            2,
        ));
    }
    Ok(Trajectory {
        snapshots,
        tau_ign_s,
        maximum_energy_residual_j,
        maximum_element_residual,
    })
}

fn element_residual(mechanism: &IdealGasKineticsV1, before: &[Amount], after: &[Amount]) -> f64 {
    let matrix = mechanism.thermodynamics().elemental_matrix();
    // All rows remain dimensionless. A row absent initially is scaled by the
    // total initial atom inventory, rather than mixing an absolute molar error
    // into the maximum relative residual.
    let initial_atoms: f64 = (0..matrix.row_count())
        .map(|row| {
            before
                .iter()
                .enumerate()
                .map(|(i, n)| matrix.get(row, i).unwrap_or(0) as f64 * n.value())
                .sum::<f64>()
        })
        .sum();
    (0..matrix.row_count())
        .map(|row| {
            let initial: f64 = before
                .iter()
                .enumerate()
                .map(|(i, n)| matrix.get(row, i).unwrap_or(0) as f64 * n.value())
                .sum();
            let final_value: f64 = after
                .iter()
                .enumerate()
                .map(|(i, n)| matrix.get(row, i).unwrap_or(0) as f64 * n.value())
                .sum();
            let scale = if initial == 0.0 {
                initial_atoms
            } else {
                initial
            };
            ((final_value - initial) / scale).abs()
        })
        .fold(0.0, f64::max)
}

fn quantity(
    request: &Request,
    mechanism: &IdealGasKineticsV1,
    trajectory: &Trajectory,
) -> Result<Observation, LabError> {
    let last = trajectory.snapshots.last().expect("nonempty trajectory");
    match request.quantity.as_str() {
        "tau_ign" => Ok(trajectory
            .tau_ign_s
            .map_or(Observation::NotIgnited, Observation::Value)),
        "temperature_end" => Ok(Observation::Value(last.temperature_k)),
        "temperature_peak" => Ok(Observation::Value(
            sampled_temperature_peak(&trajectory.snapshots)?
                .1
                .temperature_k,
        )),
        name => {
            let species = if name == "x_co_end" { "CO" } else { "NO" };
            let i = mechanism
                .thermodynamics()
                .elemental_matrix()
                .species()
                .iter()
                .position(|id| id.as_str() == species)
                .ok_or_else(|| {
                    LabError::physics(format!("observable {name} is absent from this mechanism"))
                })?;
            let total: f64 = last.amounts_mol.iter().sum();
            Ok(Observation::Value(last.amounts_mol[i] / total))
        }
    }
}

pub fn reactor(
    request: &Request,
    loaded: &Loaded,
    budget: &Budget,
) -> Result<ResultRecord, LabError> {
    if request.confidence_interval {
        return Err(LabError::new(
            "FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL",
            "local prefactor sensitivity is not a calibrated confidence interval",
            "Supply an identified parameter uncertainty model and independent calibration evidence.",
            2,
        ));
    }
    let reactions = loaded.mechanism.reactions();
    let selected: Vec<usize> = if request.reaction_ids.is_empty() {
        (0..reactions.len()).collect()
    } else {
        request
            .reaction_ids
            .iter()
            .map(|id| {
                reactions
                    .iter()
                    .position(|r| r.reaction().as_str() == id)
                    .ok_or_else(|| LabError::usage(format!("unknown reaction ID {id}")))
            })
            .collect::<Result<_, _>>()?
    };
    if request.sensitivity && matches!(request.quantity.as_str(), "x_co_end" | "x_no_end") {
        let name = if request.quantity == "x_co_end" {
            "CO"
        } else {
            "NO"
        };
        if !loaded
            .mechanism
            .thermodynamics()
            .elemental_matrix()
            .species()
            .iter()
            .any(|id| id.as_str() == name)
        {
            return Err(LabError::physics(format!(
                "observable {} is absent from this mechanism",
                request.quantity
            )));
        }
    }
    let baseline = integrate(
        request,
        &loaded.mechanism,
        loaded.maximum_temperature_k,
        budget,
    )?;
    let mut analysis = None;
    if request.rop || request.flux_element.is_some() {
        analysis = Some(
            kinetics_analysis::analyze_trajectory(
                &loaded.mechanism,
                &baseline.snapshots,
                request.flux_element.as_deref(),
                || budget.cancelled(),
            )
            .map_err(|e| {
                budget
                    .check()
                    .err()
                    .unwrap_or_else(|| LabError::new(e.code, e.what, e.fix, 2))
            })?,
        );
    }
    let sensitivity = if request.sensitivity {
        let ids: Vec<String> = selected
            .iter()
            .map(|&i| reactions[i].reaction().as_str().to_owned())
            .collect();
        let observed = quantity(request, &loaded.mechanism, &baseline)?;
        let report = kinetics_sensitivity::analyze(
            &ids,
            observed,
            SensitivityControl {
                max_evaluations: selected.len() * 4,
                max_wall_s: budget.remaining_s() as f64,
                as_confidence_interval: false,
            },
            |index, multiplier| {
                budget
                    .check()
                    .map_err(|e| EvaluationFailure::new(e.code, e.what))?;
                let perturbed = mechanism_scaling::scale_reaction(
                    &loaded.mechanism,
                    selected[index],
                    multiplier,
                )?;
                let result = integrate(request, &perturbed, loaded.maximum_temperature_k, budget)
                    .map_err(|e| EvaluationFailure::new(e.code, e.what))?;
                quantity(request, &perturbed, &result)
                    .map_err(|e| EvaluationFailure::new(e.code, e.what))
            },
        )
        .map_err(|e| {
            LabError::new(
                e.code,
                e.message,
                e.remediation,
                if e.code == "FCHEM-GYM-EXCEEDS-MACHINE-LAW" {
                    3
                } else {
                    2
                },
            )
        })?;
        budget.check()?;
        report.to_json()
    } else {
        "null".into()
    };
    let last = baseline.snapshots.last().expect("nonempty trajectory");
    let (_, peak) = sampled_temperature_peak(&baseline.snapshots)?;
    let history = trajectory_json(&loaded.mechanism, &baseline.snapshots, budget)?;
    let final_amounts: Vec<Amount> = last.amounts_mol.iter().copied().map(Amount::new).collect();
    let mut rows = vec![
        (
            "Endpoint temperature / K".into(),
            last.temperature_k.to_string(),
        ),
        (
            "Endpoint pressure / Pa".into(),
            (last.amounts_mol.iter().sum::<f64>() * R * last.temperature_k / last.volume_m3)
                .to_string(),
        ),
        (
            "Sampled peak temperature / K".into(),
            peak.temperature_k.to_string(),
        ),
        (
            "First sampled peak time / s".into(),
            peak.time_s.to_string(),
        ),
        (
            "Ignition delay / s".into(),
            baseline
                .tau_ign_s
                .map_or("not observed by horizon".into(), |t| t.to_string()),
        ),
        (
            "Sample interval / s".into(),
            (request.end_time_s / request.samples as f64).to_string(),
        ),
    ];
    rows.push((
        "Maximum element residual / 1".into(),
        baseline.maximum_element_residual.to_string(),
    ));
    let svg = analysis
        .as_ref()
        .and_then(|a| a.integrated_flux.as_ref())
        .map(|flux| flux.to_svg());
    let payload = object(&[
        (
            "solver_controls",
            solver_controls_json(request, loaded.maximum_temperature_k),
        ),
        ("model", quoted("homogeneous ideal-gas adiabatic reactor")),
        ("mechanism", quoted(&loaded.source)),
        ("attribution", quoted(ATTRIBUTION)),
        ("mode", quoted(&request.mode)),
        (
            "source_temperature_support_k",
            array(&[number(300.0), number(loaded.maximum_temperature_k)]),
        ),
        (
            "initial_mixture_mol",
            object(
                &request
                    .mixture
                    .iter()
                    .map(|(s, n)| (s.as_str(), number(*n)))
                    .collect::<Vec<_>>(),
            ),
        ),
        (
            "state",
            state_json(
                &loaded.mechanism,
                &final_amounts,
                last.temperature_k,
                last.volume_m3,
            )?,
        ),
        (
            "element_residual_normalization",
            quoted("initial row inventory; initially absent rows use total initial atom inventory"),
        ),
        ("end_time_s", number(request.end_time_s)),
        ("sample_count", baseline.snapshots.len().to_string()),
        ("trajectory", history),
        (
            "ignition",
            object(&[
                ("temperature_rise_k", "200".into()),
                ("delay_s", baseline.tau_ign_s.map_or("null".into(), number)),
                (
                    "status",
                    quoted(if baseline.tau_ign_s.is_some() {
                        "observed"
                    } else {
                        "not_observed_by_horizon"
                    }),
                ),
                (
                    "method",
                    quoted(
                        "linear interpolation of uniformly sampled temperatures; no continuous-event or statistical precision claim",
                    ),
                ),
                (
                    "maximum_sample_interval_s",
                    number(request.end_time_s / request.samples as f64),
                ),
            ]),
        ),
        (
            "analysis",
            analysis.as_ref().map_or("null".into(), |a| a.to_json()),
        ),
        ("sensitivity_quantity", quoted(&request.quantity)),
        ("sensitivity", sensitivity),
        (
            "uncertainty",
            quoted(
                "Numerical tolerances and sampling resolution only; no parameter covariance or empirical validation",
            ),
        ),
        (
            "budget_enforcement",
            quoted(
                "single-threaded cooperative wall checks and sampled Linux VmHWM; no qualified OS-containment claim",
            ),
        ),
    ]);
    let conservation = object(&[
        (
            "maximum_element_residual",
            residual(baseline.maximum_element_residual, "1", Some(1e-10)),
        ),
        (
            "maximum_energy_residual",
            residual(
                baseline.maximum_energy_residual_j,
                "J",
                Some(controls(request, loaded.maximum_temperature_k).energy_tolerance_j),
            ),
        ),
    ]);
    Ok(ResultRecord {
        payload,
        conservation,
        rows,
        svg,
    })
}

const MAX_HISTORY_SNAPSHOTS: usize = 1001;

/// An output-grid maximum, not a continuous extremum. Strictly greater updates
/// preserve the earliest sample when several samples share the same maximum.
fn sampled_temperature_peak(
    snapshots: &[KineticSnapshot],
) -> Result<(usize, &KineticSnapshot), LabError> {
    if snapshots.is_empty() || snapshots.len() > MAX_HISTORY_SNAPSHOTS {
        return Err(LabError::new(
            "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
            "reactor history must contain 1..=1001 output samples",
            "Use --samples in 1..=1000; an oversized history is never silently truncated.",
            3,
        ));
    }
    let mut peak = 0;
    for (i, snapshot) in snapshots.iter().enumerate() {
        if !snapshot.time_s.is_finite()
            || snapshot.time_s < 0.0
            || !snapshot.temperature_k.is_finite()
            || snapshot.temperature_k <= 0.0
            || (i > 0 && snapshot.time_s <= snapshots[i - 1].time_s)
        {
            return Err(LabError::new(
                "FCHEM-NUM-NONFINITE",
                "reactor history has an invalid temperature or non-increasing sample time",
                "Resolve the numerical failure; samples are never repaired, reordered or omitted.",
                2,
            ));
        }
        if snapshot.temperature_k > snapshots[peak].temperature_k {
            peak = i;
        }
    }
    Ok((peak, &snapshots[peak]))
}

fn trajectory_json(
    mechanism: &IdealGasKineticsV1,
    snapshots: &[KineticSnapshot],
    budget: &Budget,
) -> Result<String, LabError> {
    budget.check()?;
    let (peak_index, peak) = sampled_temperature_peak(snapshots)?;
    let species = mechanism.thermodynamics().elemental_matrix().species();
    let mut samples = Vec::with_capacity(snapshots.len());
    let mut maximum_interval_s = 0.0_f64;
    for (i, snapshot) in snapshots.iter().enumerate() {
        budget.check()?;
        if snapshot.amounts_mol.len() != species.len()
            || snapshot
                .amounts_mol
                .iter()
                .any(|n| !n.is_finite() || *n < 0.0)
            || !snapshot.volume_m3.is_finite()
            || snapshot.volume_m3 <= 0.0
        {
            return Err(LabError::new(
                "FCHEM-NUM-NONFINITE",
                "reactor history has invalid canonical amounts or volume",
                "Resolve the numerical failure; no incomplete or non-finite trajectory is emitted.",
                2,
            ));
        }
        let total_mol = snapshot.amounts_mol.iter().sum::<f64>();
        let pressure_pa = total_mol * R * snapshot.temperature_k / snapshot.volume_m3;
        if !total_mol.is_finite()
            || total_mol <= 0.0
            || !pressure_pa.is_finite()
            || pressure_pa <= 0.0
        {
            return Err(LabError::new(
                "FCHEM-NUM-NONFINITE",
                "reactor history has an invalid total amount or ideal-gas pressure",
                "Use a supported finite state; zero, NaN and infinity are not substituted for missing quantities.",
                2,
            ));
        }
        if i > 0 {
            maximum_interval_s = maximum_interval_s.max(snapshot.time_s - snapshots[i - 1].time_s);
        }
        samples.push(object(&[
            ("time_s", number(snapshot.time_s)),
            ("temperature_k", number(snapshot.temperature_k)),
            ("pressure_pa", number(pressure_pa)),
            ("volume_m3", number(snapshot.volume_m3)),
            (
                "amounts_mol",
                array(
                    &snapshot
                        .amounts_mol
                        .iter()
                        .copied()
                        .map(number)
                        .collect::<Vec<_>>(),
                ),
            ),
        ]));
    }
    let result = object(&[
        ("schema", quoted("fchem.reactor-trajectory.v1")),
        (
            "species",
            array(
                &species
                    .iter()
                    .map(|id| quoted(id.as_str()))
                    .collect::<Vec<_>>(),
            ),
        ),
        ("sample_count", samples.len().to_string()),
        ("maximum_sample_interval_s", number(maximum_interval_s)),
        ("samples", array(&samples)),
        (
            "sampled_peak",
            object(&[
                ("sample_index", peak_index.to_string()),
                ("time_s", number(peak.time_s)),
                ("temperature_k", number(peak.temperature_k)),
                (
                    "tie_policy",
                    quoted("earliest sample at the maximum temperature"),
                ),
                ("continuous_maximum_claimed", "false".into()),
            ]),
        ),
        (
            "sampling_caveat",
            quoted(
                "Uniform output-grid samples; solver states between samples are not exported. Peaks, radical overshoot and ignition events can occur between samples. Increase --samples to assess output-grid resolution; the sampled peak is not a continuous maximum or a statistical interval.",
            ),
        ),
    ]);
    budget.check()?;
    Ok(result)
}

fn state_json(
    mechanism: &IdealGasKineticsV1,
    amounts: &[Amount],
    temperature: f64,
    volume: f64,
) -> Result<String, LabError> {
    sparse(mechanism, amounts)?;
    let total: f64 = amounts.iter().map(|n| n.value()).sum();
    let pressure = total * R * temperature / volume;
    if [total, temperature, volume, pressure]
        .iter()
        .any(|v| !v.is_finite() || *v <= 0.0)
    {
        return Err(LabError::new(
            "FCHEM-NUM-NONFINITE",
            "invalid endpoint thermodynamic state",
            "Resolve the numerical failure; unavailable state quantities are not replaced by null or zero.",
            2,
        ));
    }
    let species = mechanism.thermodynamics().elemental_matrix().species();
    let values = species
        .iter()
        .zip(amounts)
        .map(|(id, n)| {
            object(&[
                ("species", quoted(id.as_str())),
                ("amount_mol", number(n.value())),
                ("mole_fraction", number(n.value() / total)),
            ])
        })
        .collect::<Vec<_>>();
    Ok(object(&[
        ("temperature_k", number(temperature)),
        ("volume_m3", number(volume)),
        ("pressure_pa", number(pressure)),
        ("species", array(&values)),
    ]))
}

fn residual(value: f64, unit: &str, tolerance: Option<f64>) -> String {
    object(&[
        ("value", number(value)),
        ("unit", quoted(unit)),
        ("tolerance", tolerance.map_or("null".into(), number)),
    ])
}

fn hp_product_lower_bounds(maximum: f64) -> Vec<f64> {
    [1000.0, 600.0, 300.0]
        .into_iter()
        .filter(|lower| *lower < maximum)
        .collect()
}

fn equilibrium_error(error: CompositionEquilibriumErrorV1) -> LabError {
    use CompositionEquilibriumErrorV1 as E;
    let code = match &error {
        E::AllocationRefused | E::Cancelled => "FCHEM-WK-BUDGET",
        E::SingularSystem | E::NoConvergence { .. } | E::EnthalpyNoConvergence { .. } => {
            "FCHEM-NUM-SOLVER-FAILURE"
        }
        E::Arithmetic(_) => "FCHEM-NUM-NONFINITE",
        E::MassBalance { .. } => "FCHEM-NUM-BALANCE",
        _ => return input_error(error),
    };
    LabError::new(
        code,
        error.to_string(),
        "Review the numerical controls and supported thermodynamic domain; failed equilibrium is not a physical endpoint.",
        if code == "FCHEM-WK-BUDGET" { 3 } else { 2 },
    )
}

fn equilibrate_hp_with_brackets(
    request: &Request,
    eq: &IdealGasEquilibriumV1,
    input: &[(SpeciesId, Amount)],
    maximum: f64,
    control: EquilibriumSolveV1,
    budget: &Budget,
) -> Result<(IdealGasEquilibriumSolutionV1, f64), LabError> {
    use CompositionEquilibriumErrorV1 as E;
    let mut last_error = None;
    for lower in hp_product_lower_bounds(maximum) {
        budget.check()?;
        let mut cancellation = || budget.cancelled();
        let cancelled: &mut dyn FnMut() -> bool = &mut cancellation;
        // The original feed temperature and enthalpy target never change.
        // A warm product bracket avoids an unnecessary cold equilibrium solve
        // with unrepresentable trace hydrocarbons. Cooler endpoints remain
        // available through the declared fallback brackets.
        let result = eq.equilibrate_hp(
            Pressure::new(request.pressure_pa),
            input,
            Temperature::new(request.temperature_k),
            EquilibriumEnthalpySolveV1 {
                equilibrium: control,
                minimum_temperature_k: lower,
                maximum_temperature_k: maximum,
                enthalpy_tolerance_j: request.mixture.values().sum::<f64>() * 1e-5,
                maximum_temperature_iterations: 200,
            },
            cancelled,
        );
        // Cancellation and shared resource exhaustion must stop the complete
        // request, never start another attempt with a fresh budget.
        budget.check()?;
        match result {
            Ok(solution) => return Ok((solution, lower)),
            Err(error) => {
                if !matches!(
                    error,
                    E::SingularSystem
                        | E::Arithmetic(_)
                        | E::NoConvergence { .. }
                        | E::EnthalpyNotBracketed { .. }
                        | E::EnthalpyNoConvergence { .. }
                ) {
                    return Err(equilibrium_error(error));
                }
                last_error = Some(error);
            }
        }
    }
    Err(last_error.map_or_else(
        || {
            LabError::physics(
                "the source interval admits no positive-width HP product-temperature bracket",
            )
        },
        equilibrium_error,
    ))
}

const EQUILIBRIUM_VOLUME_TOLERANCE: f64 = 1e-11;
const EQUILIBRIUM_PRESSURE_ITERATIONS: usize = 128;

fn volume_equilibrium_error(error: EquilibriumVolumeErrorV1) -> LabError {
    use EquilibriumExpansionErrorV1 as X;
    use EquilibriumVolumeErrorV1 as V;
    match error {
        V::Equilibrium(inner) | V::Response(X::Equilibrium(inner)) => equilibrium_error(inner),
        V::VolumeNoConvergence { .. }
        | V::InternalEnergyNoConvergence { .. }
        | V::Response(X::EntropyNoConvergence { .. } | X::DerivativeResidual(_)) => LabError::new(
            "FCHEM-NUM-SOLVER-FAILURE",
            error.to_string(),
            "Review the volume, composition and temperature convergence controls; no partial equilibrium endpoint is returned.",
            2,
        ),
        _ => input_error(error),
    }
}

fn retry_volume_bracket(error: &EquilibriumVolumeErrorV1) -> bool {
    use CompositionEquilibriumErrorV1 as E;
    use EquilibriumExpansionErrorV1 as X;
    use EquilibriumVolumeErrorV1 as V;
    match error {
        V::Equilibrium(inner) | V::Response(X::Equilibrium(inner)) => matches!(
            inner,
            E::SingularSystem
                | E::Arithmetic(_)
                | E::NoConvergence { .. }
                | E::EnthalpyNotBracketed { .. }
                | E::EnthalpyNoConvergence { .. }
        ),
        V::VolumeNoConvergence { .. }
        | V::InternalEnergyNotBracketed { .. }
        | V::InternalEnergyNoConvergence { .. }
        | V::Response(X::EntropyNotBracketed { .. } | X::EntropyNoConvergence { .. }) => true,
        _ => false,
    }
}

fn equilibrate_volume_with_brackets(
    request: &Request,
    eq: &IdealGasEquilibriumV1,
    input: &[(SpeciesId, Amount)],
    maximum: f64,
    control: EquilibriumSolveV1,
    budget: &Budget,
) -> Result<(IdealGasIsochoricEquilibriumV1, f64), LabError> {
    if !matches!(request.mode.as_str(), "uv" | "sv") {
        return Err(LabError::usage(
            "fixed-volume equilibrium mode must be uv or sv",
        ));
    }
    let entropy_target = if request.mode == "sv" {
        Some(
            request
                .entropy_j_k
                .filter(|s| s.is_finite())
                .ok_or_else(|| {
                    LabError::usage("SV requires an explicit finite signed total entropy --s-j-k")
                })?,
        )
    } else {
        None
    };
    let initial_total = request.mixture.values().sum::<f64>();
    let volume = initial_total * R * request.temperature_k / request.pressure_pa;
    if !volume.is_finite() || volume <= 0.0 {
        return Err(LabError::physics(
            "derived fixed volume n_feed R T / P must be finite and positive",
        ));
    }
    let volume_control = EquilibriumVolumeSolveV1 {
        equilibrium: control,
        relative_volume_tolerance: EQUILIBRIUM_VOLUME_TOLERANCE,
        maximum_pressure_iterations: EQUILIBRIUM_PRESSURE_ITERATIONS,
    };
    let mut last_error = None;
    for lower in hp_product_lower_bounds(maximum) {
        budget.check()?;
        // All equilibrium modes share one callback interface, avoiding repeated
        // upstream generic instantiations while retaining the same live budget.
        let mut cancellation = || budget.cancelled();
        let cancelled: &mut dyn FnMut() -> bool = &mut cancellation;
        let result = if let Some(entropy_target) = entropy_target {
            eq.equilibrate_sv(
                Volume::new(volume),
                input,
                entropy_target,
                EquilibriumVolumeEntropySolveV1 {
                    volume: volume_control,
                    minimum_temperature_k: lower,
                    maximum_temperature_k: maximum,
                    entropy_tolerance_j_k: initial_total * 1e-7,
                    maximum_temperature_iterations: 200,
                },
                cancelled,
            )
        } else {
            // The original feed internal energy is evaluated at the inlet T.
            // Warming the product bracket never preheats the reactants.
            eq.equilibrate_uv(
                Volume::new(volume),
                input,
                Temperature::new(request.temperature_k),
                EquilibriumInternalEnergySolveV1 {
                    volume: volume_control,
                    minimum_temperature_k: lower,
                    maximum_temperature_k: maximum,
                    energy_tolerance_j: initial_total * 1e-5,
                    maximum_temperature_iterations: 200,
                },
                cancelled,
            )
        };
        budget.check()?;
        match result {
            Ok(solution) => return Ok((solution, lower)),
            Err(error) => {
                if !retry_volume_bracket(&error) {
                    return Err(volume_equilibrium_error(error));
                }
                last_error = Some(error);
            }
        }
    }
    Err(last_error.map_or_else(
        || {
            LabError::physics(
                "the source interval admits no fixed-volume product-temperature bracket",
            )
        },
        volume_equilibrium_error,
    ))
}

pub fn equilibrate(
    request: &Request,
    loaded: &Loaded,
    budget: &Budget,
) -> Result<ResultRecord, LabError> {
    validate_temperature(request, loaded.maximum_temperature_k)?;
    budget.check()?;
    let eq = loaded.mechanism.thermodynamics();
    let initial = feed(request, &loaded.mechanism)?;
    let input = sparse(&loaded.mechanism, &initial)?;
    let control = EquilibriumSolveV1 {
        relative_balance_tolerance: 1e-12,
        dimensionless_potential_tolerance: 1e-10,
        maximum_iterations: 1024,
        maximum_backtracks: 64,
    };
    let initial_total = initial.iter().map(|n| n.value()).sum::<f64>();
    let mut volume_solution = None;
    let (solution, hp_lower_bound) = if request.mode == "tp" {
        let mut cancellation = || budget.cancelled();
        let cancelled: &mut dyn FnMut() -> bool = &mut cancellation;
        let solution = eq
            .equilibrate_tp(
                Temperature::new(request.temperature_k),
                Pressure::new(request.pressure_pa),
                &input,
                control,
                cancelled,
            )
            .map_err(|e| budget.check().err().unwrap_or_else(|| equilibrium_error(e)))?;
        (solution, None)
    } else if request.mode == "hp" {
        let (solution, lower) = equilibrate_hp_with_brackets(
            request,
            eq,
            &input,
            loaded.maximum_temperature_k,
            control,
            budget,
        )?;
        (solution, Some(lower))
    } else {
        let (state, lower) = equilibrate_volume_with_brackets(
            request,
            eq,
            &input,
            loaded.maximum_temperature_k,
            control,
            budget,
        )?;
        let solution = state.equilibrium().clone();
        volume_solution = Some((state, lower));
        (solution, None)
    };
    let final_amounts: Vec<Amount> = solution.species().iter().map(|s| s.amount).collect();
    let temperature = solution.temperature().value();
    let total: f64 = final_amounts.iter().map(|n| n.value()).sum();
    let volume = total * R * temperature / solution.pressure().value();
    let enthalpy = |amounts: &[Amount], t: f64| -> Result<f64, LabError> {
        amounts
            .iter()
            .zip(eq.models())
            .map(|(n, model)| {
                model
                    .evaluate_properties(Temperature::new(t))
                    .map(|p| n.value() * p.h().value())
                    .map_err(input_error)
            })
            .sum()
    };
    let delta_h =
        enthalpy(&final_amounts, temperature)? - enthalpy(&initial, request.temperature_k)?;
    let residual_element = element_residual(&loaded.mechanism, &initial, &final_amounts);
    if !delta_h.is_finite() || !residual_element.is_finite() || residual_element > 1e-12 {
        return Err(LabError::new(
            "FCHEM-NUM-BALANCE",
            "equilibrium endpoint does not close finite source quantities and element balance",
            "Review numerical controls and the supported source domain before using this endpoint.",
            2,
        ));
    }
    if let Some((state, _)) = &volume_solution {
        let within = |value: f64, tolerance: f64| value.is_finite() && value.abs() <= tolerance;
        let target_closed = if request.mode == "uv" {
            state
                .energy_residual()
                .is_some_and(|r| within(r.value(), initial_total * 1e-5))
        } else {
            state
                .thermodynamic()
                .entropy_residual_j_k()
                .is_some_and(|r| within(r, initial_total * 1e-7))
        };
        if !state.internal_energy().value().is_finite()
            || !state.thermodynamic().entropy_j_k().is_finite()
            || !within(
                state.relative_volume_residual(),
                EQUILIBRIUM_VOLUME_TOLERANCE,
            )
            || !target_closed
        {
            return Err(LabError::new(
                "FCHEM-NUM-BALANCE",
                "fixed-volume equilibrium does not close its declared energy or entropy and volume targets",
                "Review numerical and source limits; an unconverged target cannot be published as a physical endpoint.",
                2,
            ));
        }
    }
    budget.check()?;
    let mut payload_fields = vec![
        (
            "solver_controls",
            solver_controls_json(request, loaded.maximum_temperature_k),
        ),
        (
            "model",
            quoted("ideal-gas Gibbs equilibrium; no kinetic path or ignition time inferred"),
        ),
        ("mechanism", quoted(&loaded.source)),
        ("attribution", quoted(ATTRIBUTION)),
        ("mode", quoted(&request.mode)),
        (
            "hp_product_temperature_bracket_k",
            hp_lower_bound.map_or("null".into(), |lower| {
                array(&[number(lower), number(loaded.maximum_temperature_k)])
            }),
        ),
        (
            "state",
            state_json(&loaded.mechanism, &final_amounts, temperature, volume)?,
        ),
        (
            "element_residual_normalization",
            quoted("initial row inventory; initially absent rows use total initial atom inventory"),
        ),
        ("enthalpy_change_j", number(delta_h)),
        (
            "caveats",
            array(&[
                quoted("no condensed or solid phases, including graphite"),
                quoted("ideal-gas fugacity approximation; no real-gas high-pressure validation"),
                quoted(
                    "equilibrium endpoint over the selected thermodynamic species bank, independent of its kinetic channel subset",
                ),
            ]),
        ),
    ];
    if let Some((state, lower)) = &volume_solution {
        payload_fields.push(("volume_equilibrium", object(&[
            ("declared_volume_m3", number(state.volume().value())),
            ("volume_definition", quoted("n_feed R T_reference / P_reference; final pressure is solved")),
            ("reference_amount_mol", number(initial_total)),
            ("reference_temperature_k", number(request.temperature_k)),
            ("reference_pressure_pa", number(request.pressure_pa)),
            ("enthalpy_change_reference", quoted("Frozen declared feed at the reference temperature; this difference is not a heat or work prediction")),
            ("internal_energy_j", number(state.internal_energy().value())),
            ("target_internal_energy_j", state.target_internal_energy().map_or("null".into(), |u| number(u.value()))),
            ("entropy_j_k", number(state.thermodynamic().entropy_j_k())),
            ("target_entropy_j_k", request.entropy_j_k.map_or("null".into(), number)),
            ("product_temperature_bracket_k", array(&[number(*lower), number(loaded.maximum_temperature_k)])),
            ("constraint_semantics", quoted(if request.mode == "uv" {
                "Original feed internal energy at the declared inlet temperature, volume and element inventory are conserved; pressure and entropy may change. This is an equilibrium endpoint without an ignition or finite-rate claim."
            } else {
                "Explicit total entropy, volume and element inventory are conserved. Declared T/P construct the volume; they do not specify the final T/P or a frozen-feed entropy. Internal energy may change; no irreversible combustion path is inferred."
            })),
        ])));
    }
    let payload = object(&payload_fields);
    let mut conservation_fields = vec![
        (
            "maximum_element_residual",
            residual(residual_element, "1", Some(1e-12)),
        ),
        (
            "enthalpy_change",
            residual(
                delta_h,
                "J",
                if request.mode == "hp" {
                    Some(initial_total * 1e-5)
                } else {
                    None
                },
            ),
        ),
    ];
    if let Some((state, _)) = &volume_solution {
        conservation_fields.push((
            "relative_volume_residual",
            residual(
                state.relative_volume_residual(),
                "1",
                Some(EQUILIBRIUM_VOLUME_TOLERANCE),
            ),
        ));
        conservation_fields.push((
            "internal_energy_residual",
            state.energy_residual().map_or("null".into(), |r| {
                residual(r.value(), "J", Some(initial_total * 1e-5))
            }),
        ));
        conservation_fields.push((
            "entropy_residual",
            state
                .thermodynamic()
                .entropy_residual_j_k()
                .map_or("null".into(), |r| {
                    residual(r, "J/K", Some(initial_total * 1e-7))
                }),
        ));
    }
    let conservation = object(&conservation_fields);
    let mut rows = vec![
        (
            "Equilibrium temperature / K".into(),
            temperature.to_string(),
        ),
        (
            "Pressure / Pa".into(),
            solution.pressure().value().to_string(),
        ),
        (
            if request.mode == "sv" {
                "Enthalpy vs declared feed reference / J"
            } else {
                "Enthalpy change / J"
            }
            .into(),
            delta_h.to_string(),
        ),
        (
            "Maximum element residual / 1".into(),
            residual_element.to_string(),
        ),
    ];
    if let Some((state, _)) = &volume_solution {
        rows.push((
            "Fixed volume / m^3".into(),
            state.volume().value().to_string(),
        ));
        rows.push((
            "Internal energy / J".into(),
            state.internal_energy().value().to_string(),
        ));
        rows.push((
            "Total entropy / J/K".into(),
            state.thermodynamic().entropy_j_k().to_string(),
        ));
        if let Some(value) = state.energy_residual() {
            rows.push((
                "Internal-energy residual / J".into(),
                value.value().to_string(),
            ));
        }
        if let Some(value) = state.thermodynamic().entropy_residual_j_k() {
            rows.push(("Entropy residual / J/K".into(), value.to_string()));
        }
    }
    budget.check()?;
    Ok(ResultRecord {
        payload,
        conservation,
        svg: None,
        rows,
    })
}

fn reactor_error(error: chemistry::IsochoricKineticsError) -> LabError {
    use chemistry::IsochoricKineticsError as E;
    let code = match &error {
        E::WorkLimit { .. } | E::AllocationRefused | E::Cancelled => "FCHEM-WK-BUDGET",
        E::TemperatureNoConvergence { .. } | E::StepFailure { .. } => "FCHEM-NUM-SOLVER-FAILURE",
        E::Balance(_) => "FCHEM-NUM-BALANCE",
        _ => "FCHEM-CLM-OUT-OF-REGIME",
    };
    LabError::new(
        code,
        error.to_string(),
        "Review the source domain and numerical controls; failed integration is never a non-ignition observation.",
        if code == "FCHEM-WK-BUDGET" { 3 } else { 2 },
    )
}

pub fn solver_controls_json(request: &Request, maximum: f64) -> String {
    if request.command == "equilibrate" {
        if matches!(request.mode.as_str(), "uv" | "sv") {
            let total = request.mixture.values().sum::<f64>();
            return object(&[
                (
                    "method",
                    quoted(if request.mode == "uv" {
                        "gibbs_uv"
                    } else {
                        "gibbs_sv"
                    }),
                ),
                ("relative_balance_tolerance", "1e-12".into()),
                ("dimensionless_potential_tolerance", "1e-10".into()),
                ("maximum_iterations", "1024".into()),
                ("maximum_backtracks", "64".into()),
                ("source_minimum_temperature_k", "300".into()),
                ("maximum_temperature_k", number(maximum)),
                (
                    "product_lower_bound_candidates_k",
                    array(
                        &hp_product_lower_bounds(maximum)
                            .into_iter()
                            .map(number)
                            .collect::<Vec<_>>(),
                    ),
                ),
                (
                    "bracket_policy",
                    quoted(
                        "ordered warm-to-cold product brackets; unchanged energy or entropy target and fixed volume; retry only numerical convergence or unbracketed-target failures within one shared budget",
                    ),
                ),
                (
                    "volume_definition",
                    quoted("n_feed R T_reference / P_reference; final pressure is solved"),
                ),
                (
                    "relative_volume_tolerance",
                    number(EQUILIBRIUM_VOLUME_TOLERANCE),
                ),
                (
                    "maximum_pressure_iterations",
                    EQUILIBRIUM_PRESSURE_ITERATIONS.to_string(),
                ),
                (
                    "energy_tolerance_j",
                    if request.mode == "uv" {
                        number(total * 1e-5)
                    } else {
                        "null".into()
                    },
                ),
                (
                    "entropy_tolerance_j_k",
                    if request.mode == "sv" {
                        number(total * 1e-7)
                    } else {
                        "null".into()
                    },
                ),
                ("maximum_temperature_iterations", "200".into()),
            ]);
        }
        return object(&[
            (
                "method",
                quoted(if request.mode == "tp" {
                    "gibbs_tp"
                } else {
                    "gibbs_hp"
                }),
            ),
            ("relative_balance_tolerance", "1e-12".into()),
            ("dimensionless_potential_tolerance", "1e-10".into()),
            ("maximum_iterations", "1024".into()),
            ("maximum_backtracks", "64".into()),
            ("source_minimum_temperature_k", "300".into()),
            ("maximum_temperature_k", number(maximum)),
            (
                "hp_product_lower_bound_candidates_k",
                if request.mode == "hp" {
                    array(
                        &hp_product_lower_bounds(maximum)
                            .into_iter()
                            .map(number)
                            .collect::<Vec<_>>(),
                    )
                } else {
                    "null".into()
                },
            ),
            (
                "hp_bracket_policy",
                if request.mode == "hp" {
                    quoted(
                        "ordered warm-to-cold product brackets; unchanged inlet feed and enthalpy; retry only numerical convergence or unbracketed-target failures within one shared budget",
                    )
                } else {
                    "null".into()
                },
            ),
            (
                "enthalpy_tolerance_j",
                number(request.mixture.values().sum::<f64>() * 1e-5),
            ),
            ("maximum_temperature_iterations", "200".into()),
        ]);
    }
    let c = controls(request, maximum);
    object(&[
        ("method", quoted("Sdirk2")),
        ("minimum_temperature_k", number(c.minimum_temperature_k)),
        ("maximum_temperature_k", number(c.maximum_temperature_k)),
        ("energy_tolerance_j", number(c.energy_tolerance_j)),
        ("relative_tolerance", number(c.relative_tolerance)),
        (
            "absolute_amount_tolerance_mol",
            number(c.absolute_amount_tolerance_mol),
        ),
        ("entropy_tolerance_j_k", number(c.entropy_tolerance_j_k)),
        (
            "relative_conservation_tolerance",
            number(c.relative_conservation_tolerance),
        ),
        ("initial_step_s", number(c.initial_step_s)),
        ("maximum_step_s", number(c.maximum_step_s)),
        ("minimum_step_s", number(c.minimum_step_s)),
        ("maximum_steps", c.maximum_steps.to_string()),
        (
            "maximum_newton_iterations",
            c.maximum_newton_iterations.to_string(),
        ),
        ("maximum_backtracks", c.maximum_backtracks.to_string()),
        (
            "maximum_temperature_iterations",
            c.maximum_temperature_iterations.to_string(),
        ),
    ])
}

#[cfg(test)]
mod history_tests {
    use super::*;

    fn sampled(temperatures: &[f64]) -> Vec<KineticSnapshot> {
        temperatures
            .iter()
            .enumerate()
            .map(|(i, temperature)| KineticSnapshot {
                time_s: i as f64,
                temperature_k: *temperature,
                volume_m3: 1.0,
                amounts_mol: vec![1.0; 10],
            })
            .collect()
    }

    #[test]
    fn sampled_peak_retains_transient_and_earliest_tie() {
        let snapshots = sampled(&[1000.0, 1600.0, 1600.0, 1100.0]);
        let (index, peak) = sampled_temperature_peak(&snapshots).unwrap();
        assert_eq!(index, 1);
        assert_eq!(peak.time_s, 1.0);
        assert_eq!(peak.temperature_k, 1600.0);
        let args: Vec<String> = ["reactor", "--mix", "N2:1"]
            .iter()
            .map(|s| (*s).into())
            .collect();
        let super::super::cli::Action::Run(mut request) = super::super::cli::parse(&args).unwrap()
        else {
            panic!("expected reactor request");
        };
        let trajectory = Trajectory {
            snapshots,
            tau_ign_s: None,
            maximum_energy_residual_j: 0.0,
            maximum_element_residual: 0.0,
        };
        let mechanism =
            hydrogen::cantera_h2o2(hydrogen::HydrogenCalorics::ContinuousAt300K).unwrap();
        request.quantity = "temperature_peak".into();
        assert_eq!(
            quantity(&request, &mechanism, &trajectory).unwrap(),
            Observation::Value(1600.0)
        );
        request.quantity = "temperature_end".into();
        assert_eq!(
            quantity(&request, &mechanism, &trajectory).unwrap(),
            Observation::Value(1100.0)
        );
    }

    #[test]
    fn sampled_peak_refuses_invalid_or_unbounded_histories() {
        assert!(sampled_temperature_peak(&[]).is_err());
        assert!(sampled_temperature_peak(&sampled(&vec![1000.0; 1002])).is_err());
        for temperature in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(sampled_temperature_peak(&sampled(&[1000.0, temperature])).is_err());
        }
        let mut snapshots = sampled(&[1000.0, 1100.0]);
        for time in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            snapshots[1].time_s = time;
            assert!(sampled_temperature_peak(&snapshots).is_err());
        }
    }
}
