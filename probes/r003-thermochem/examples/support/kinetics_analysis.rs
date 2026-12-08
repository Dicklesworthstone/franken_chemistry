//! Kinetic rate attribution for the off-graph R003 workbench (FW-52.05).
//!
//! The upstream mechanism is the sole owner of kinetic and thermodynamic laws.
//! It exposes net reaction progress, not separate forward/reverse turnover.
//! All extensive rates multiply the snapshot's own volume before integration.
//! Element edges are a declared, proportional attribution of net stoichiometry;
//! they are not inferred atom maps or evidence for a molecular mechanism.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use fs_qty::Temperature;
use fs_thermochem::kinetics::{IdealGasKineticsV1, KineticWorkspaceV1, KineticsErrorV1};

pub const MAX_ANALYSIS_SNAPSHOTS: usize = 4096;
pub const FLUX_CONVENTION: &str = "net-stoichiometric-proportional-attribution-v1";
pub const RATE_SEMANTICS: &str =
    "net reaction contributions; separate forward/reverse turnover is unavailable";
const DOMAIN: &str = "FCHEM-CLM-OUT-OF-REGIME";
const BUDGET: &str = "FCHEM-RUNG-BUDGET";
const BALANCE: &str = "FCHEM-ID-COMPOSITION-UNCLOSED";

#[derive(Clone, Debug, PartialEq)]
pub struct AnalysisRefusal {
    pub code: &'static str,
    pub what: String,
    pub fix: &'static str,
}

impl std::fmt::Display for AnalysisRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.what)
    }
}

impl std::error::Error for AnalysisRefusal {}

fn refusal(code: &'static str, what: impl Into<String>) -> AnalysisRefusal {
    AnalysisRefusal {
        code,
        what: what.into(),
        fix: if code == BUDGET {
            "Use fewer snapshots or a smaller mechanism within the declared run budget."
        } else {
            "Supply finite, ordered snapshots with the mechanism's canonical species, positive volume, supported temperature, and a declared element present in the mechanism."
        },
    }
}

fn kinetic_error(error: KineticsErrorV1) -> AnalysisRefusal {
    let code = if matches!(
        error,
        KineticsErrorV1::Cancelled | KineticsErrorV1::AllocationRefused
    ) {
        BUDGET
    } else {
        DOMAIN
    };
    refusal(
        code,
        format!("Upstream kinetic evaluation refused: {error}"),
    )
}

/// Amounts use mechanism.thermodynamics().elemental_matrix().species() order.
#[derive(Clone, Debug, PartialEq)]
pub struct KineticSnapshot {
    pub time_s: f64,
    pub temperature_k: f64,
    pub volume_m3: f64,
    pub amounts_mol: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReactionProgress {
    pub reaction: String,
    pub equation: String,
    pub progress_mol_m3_s: f64,
    pub progress_mol_s: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RateContribution {
    pub reaction: String,
    /// Signed net reaction contribution, not gross forward or reverse turnover.
    pub net_mol_s: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpeciesRop {
    pub species: String,
    pub net_mol_s: f64,
    pub production_mol_s: f64,
    pub destruction_mol_s: f64,
    pub upstream_net_mol_s: f64,
    pub decomposition_residual_mol_s: f64,
    /// Descending absolute contribution, then reaction identity for ties.
    pub channels: Vec<RateContribution>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FluxEdge {
    pub from: String,
    pub to: String,
    /// mol of tracked atoms per second, or mol after time integration.
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FluxNode {
    pub species: String,
    pub incoming: f64,
    pub outgoing: f64,
    pub expected_net: f64,
    /// incoming - outgoing - expected_net, in the graph's declared units.
    pub balance_residual: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ElementFlux {
    pub element: String,
    pub integrated: bool,
    pub nodes: Vec<FluxNode>,
    pub edges: Vec<FluxEdge>,
    pub maximum_node_residual: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnapshotAnalysis {
    pub time_s: f64,
    pub temperature_k: f64,
    pub volume_m3: f64,
    pub reaction_progress: Vec<ReactionProgress>,
    pub species_rop: Vec<SpeciesRop>,
    pub maximum_rop_residual_mol_s: f64,
    pub flux: Option<ElementFlux>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IntegratedContribution {
    pub reaction: String,
    pub net_mol: f64,
    pub production_mol: f64,
    pub destruction_mol: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IntegratedSpeciesRop {
    pub species: String,
    pub net_mol: f64,
    pub production_mol: f64,
    pub destruction_mol: f64,
    pub endpoint_change_mol: f64,
    /// Sampled-rate quadrature minus the supplied endpoint change. This is not
    /// an exact-conservation certificate or a solver truncation-error estimate.
    pub quadrature_endpoint_residual_mol: f64,
    pub channels: Vec<IntegratedContribution>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TrajectoryAnalysis {
    pub sample_count: usize,
    pub duration_s: f64,
    pub maximum_sample_interval_s: f64,
    pub first: SnapshotAnalysis,
    pub last: SnapshotAnalysis,
    pub integrated_species_rop: Vec<IntegratedSpeciesRop>,
    pub integrated_flux: Option<ElementFlux>,
    pub maximum_quadrature_endpoint_residual_mol: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct Sum {
    sum: f64,
    correction: f64,
}

impl Sum {
    fn add(&mut self, value: f64) {
        let total = self.sum + value;
        self.correction += if self.sum.abs() >= value.abs() {
            (self.sum - total) + value
        } else {
            (value - total) + self.sum
        };
        self.sum = total;
    }

    fn value(self) -> f64 {
        self.sum + self.correction
    }
}

fn finite(value: f64, context: &str) -> Result<f64, AnalysisRefusal> {
    if value.is_finite() {
        Ok(if value == 0.0 { 0.0 } else { value })
    } else {
        Err(refusal(DOMAIN, format!("Non-finite {context}")))
    }
}

fn poll(cancelled: &mut impl FnMut() -> bool) -> Result<(), AnalysisRefusal> {
    if cancelled() {
        Err(refusal(
            BUDGET,
            "Kinetic analysis cancelled at the run budget boundary",
        ))
    } else {
        Ok(())
    }
}

fn atom_counts(mechanism: &IdealGasKineticsV1, element: &str) -> Result<Vec<f64>, AnalysisRefusal> {
    let matrix = mechanism.thermodynamics().elemental_matrix();
    let row = matrix
        .elements()
        .iter()
        .position(|e| e.as_str() == element)
        .ok_or_else(|| {
            refusal(
                DOMAIN,
                format!("Tracked element {element:?} is absent from the mechanism"),
            )
        })?;
    let mut counts = Vec::with_capacity(matrix.column_count());
    for i in 0..matrix.column_count() {
        let count = matrix
            .get(row, i)
            .expect("admitted elemental matrix dimensions");
        // All elementary sides have total order <= 32. This keeps every atom
        // count and complete side inventory exactly representable in binary64.
        if !(0..=(1_i128 << 48)).contains(&count) {
            return Err(refusal(
                DOMAIN,
                "Element counts exceed the exact binary64 attribution domain",
            ));
        }
        counts.push(count as f64);
    }
    if counts.iter().all(|x| *x == 0.0) {
        return Err(refusal(
            DOMAIN,
            "Tracked element has no carriers in this mechanism",
        ));
    }
    Ok(counts)
}

fn equation(mechanism: &IdealGasKineticsV1, index: usize) -> String {
    let reaction = &mechanism.reactions()[index];
    let side = |items: &[(fs_qty::chemistry::SpeciesId, u32)]| {
        items
            .iter()
            .map(|(id, n)| {
                if *n == 1 {
                    id.as_str().to_owned()
                } else {
                    format!("{n} {}", id.as_str())
                }
            })
            .collect::<Vec<_>>()
            .join(" + ")
    };
    format!(
        "{} {} {}",
        side(reaction.reactants()),
        if reaction.is_reversible() {
            "<=>"
        } else {
            "=>"
        },
        side(reaction.products())
    )
}

/// Analyze one immutable state using the original upstream kinetic evaluator.
pub fn analyze_snapshot(
    mechanism: &IdealGasKineticsV1,
    snapshot: &KineticSnapshot,
    tracked_element: Option<&str>,
    mut cancelled: impl FnMut() -> bool,
) -> Result<SnapshotAnalysis, AnalysisRefusal> {
    let mut workspace = KineticWorkspaceV1::new(mechanism).map_err(kinetic_error)?;
    analyze_with_workspace(
        mechanism,
        snapshot,
        tracked_element,
        &mut workspace,
        &mut cancelled,
    )
}

fn analyze_with_workspace(
    mechanism: &IdealGasKineticsV1,
    snapshot: &KineticSnapshot,
    tracked_element: Option<&str>,
    workspace: &mut KineticWorkspaceV1,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<SnapshotAnalysis, AnalysisRefusal> {
    poll(cancelled)?;
    let species = mechanism.stoichiometry().species();
    if !snapshot.time_s.is_finite()
        || snapshot.time_s < 0.0
        || !snapshot.temperature_k.is_finite()
        || snapshot.temperature_k <= 0.0
        || !snapshot.volume_m3.is_finite()
        || snapshot.volume_m3 <= 0.0
        || snapshot.amounts_mol.len() != species.len()
        || snapshot
            .amounts_mol
            .iter()
            .any(|v| !v.is_finite() || *v < 0.0)
        || snapshot.amounts_mol.iter().all(|v| *v == 0.0)
    {
        return Err(refusal(
            DOMAIN,
            "Invalid snapshot time, temperature, volume or canonical amounts",
        ));
    }
    let counts = tracked_element
        .map(|e| atom_counts(mechanism, e))
        .transpose()?;
    let concentrations: Vec<_> = snapshot
        .amounts_mol
        .iter()
        .map(|v| finite(v / snapshot.volume_m3, "species concentration"))
        .collect::<Result<_, _>>()?;
    mechanism
        .evaluate(
            Temperature::new(snapshot.temperature_k),
            &concentrations,
            workspace,
            &mut *cancelled,
        )
        .map_err(kinetic_error)?;
    let reaction_progress: Vec<_> = workspace
        .reaction_rates()
        .iter()
        .enumerate()
        .map(|(j, rate)| {
            Ok(ReactionProgress {
                reaction: mechanism.reactions()[j].reaction().as_str().to_owned(),
                equation: equation(mechanism, j),
                progress_mol_m3_s: finite(*rate, "volumetric reaction progress")?,
                progress_mol_s: finite(rate * snapshot.volume_m3, "extensive reaction progress")?,
            })
        })
        .collect::<Result<_, AnalysisRefusal>>()?;
    let mut maximum_rop_residual_mol_s: f64 = 0.0;
    let mut species_rop = Vec::with_capacity(species.len());
    for (i, id) in species.iter().enumerate() {
        poll(cancelled)?;
        let mut net = Sum::default();
        let mut production = Sum::default();
        let mut destruction = Sum::default();
        let mut channels = Vec::new();
        for (j, reaction) in reaction_progress.iter().enumerate() {
            let coefficient = mechanism
                .stoichiometry()
                .get(i, j)
                .expect("admitted stoichiometric dimensions");
            if coefficient == 0 {
                continue;
            }
            let value = finite(
                coefficient as f64 * reaction.progress_mol_s,
                "species ROP contribution",
            )?;
            net.add(value);
            production.add(value.max(0.0));
            destruction.add((-value).max(0.0));
            channels.push(RateContribution {
                reaction: reaction.reaction.clone(),
                net_mol_s: value,
            });
        }
        channels.sort_by(|a, b| {
            b.net_mol_s
                .abs()
                .total_cmp(&a.net_mol_s.abs())
                .then_with(|| a.reaction.cmp(&b.reaction))
        });
        let net_mol_s = finite(net.value(), "net ROP")?;
        let production_mol_s = finite(production.value(), "production ROP")?;
        let destruction_mol_s = finite(destruction.value(), "destruction ROP")?;
        let upstream_net_mol_s = finite(
            workspace.species_rates()[i] * snapshot.volume_m3,
            "upstream ROP",
        )?;
        let residual = finite(net_mol_s - upstream_net_mol_s, "ROP decomposition residual")?;
        let scale = production_mol_s
            .max(destruction_mol_s)
            .max(upstream_net_mol_s.abs());
        if residual.abs() > 256.0 * f64::EPSILON * scale.max(f64::MIN_POSITIVE) {
            return Err(refusal(
                BALANCE,
                format!(
                    "ROP does not reproduce upstream species rate for {}",
                    id.as_str()
                ),
            ));
        }
        maximum_rop_residual_mol_s = maximum_rop_residual_mol_s.max(residual.abs());
        species_rop.push(SpeciesRop {
            species: id.as_str().to_owned(),
            net_mol_s,
            production_mol_s,
            destruction_mol_s,
            upstream_net_mol_s,
            decomposition_residual_mol_s: residual,
            channels,
        });
    }
    let flux = match (tracked_element, counts) {
        (Some(element), Some(counts)) => Some(snapshot_flux(
            mechanism,
            element,
            &counts,
            &reaction_progress,
            &species_rop,
            cancelled,
        )?),
        _ => None,
    };
    Ok(SnapshotAnalysis {
        time_s: snapshot.time_s,
        temperature_k: snapshot.temperature_k,
        volume_m3: snapshot.volume_m3,
        reaction_progress,
        species_rop,
        maximum_rop_residual_mol_s,
        flux,
    })
}

fn snapshot_flux(
    mechanism: &IdealGasKineticsV1,
    element: &str,
    counts: &[f64],
    progress: &[ReactionProgress],
    rop: &[SpeciesRop],
    cancelled: &mut impl FnMut() -> bool,
) -> Result<ElementFlux, AnalysisRefusal> {
    let mut edges: BTreeMap<(String, String), Sum> = BTreeMap::new();
    for (j, reaction) in progress.iter().enumerate() {
        poll(cancelled)?;
        if reaction.progress_mol_s == 0.0 {
            continue;
        }
        let direction = reaction.progress_mol_s.signum();
        let mut donors = Vec::new();
        let mut receivers = Vec::new();
        let mut donor_total = Sum::default();
        let mut receiver_total = Sum::default();
        for (i, atoms) in counts.iter().enumerate() {
            let coefficient = mechanism
                .stoichiometry()
                .get(i, j)
                .expect("admitted stoichiometric dimensions") as f64;
            let value = coefficient * atoms * direction;
            if value < 0.0 {
                donors.push((i, -value));
                donor_total.add(-value);
            }
            if value > 0.0 {
                receivers.push((i, value));
                receiver_total.add(value);
            }
        }
        let total = finite(donor_total.value(), "reaction atom inventory")?;
        if (total - receiver_total.value()).abs() > 64.0 * f64::EPSILON * total {
            return Err(refusal(
                BALANCE,
                "Unclosed elemental inventory in the admitted reaction",
            ));
        }
        if total == 0.0 {
            continue;
        }
        for &(from, from_atoms) in &donors {
            for &(to, to_atoms) in &receivers {
                let transfer = finite(
                    reaction.progress_mol_s.abs() * from_atoms * (to_atoms / total),
                    "attributed elemental flux",
                )?;
                edges
                    .entry((rop[from].species.clone(), rop[to].species.clone()))
                    .or_default()
                    .add(transfer);
            }
        }
    }
    let expected = rop
        .iter()
        .zip(counts)
        .filter(|(_, count)| **count > 0.0)
        .map(|(species, count)| {
            Ok((
                species.species.clone(),
                finite(species.net_mol_s * count, "elemental production rate")?,
            ))
        })
        .collect::<Result<Vec<_>, AnalysisRefusal>>()?;
    finish_flux(element, false, edges, &expected)
}

fn finish_flux(
    element: &str,
    integrated: bool,
    edges: BTreeMap<(String, String), Sum>,
    expected: &[(String, f64)],
) -> Result<ElementFlux, AnalysisRefusal> {
    let edges = edges
        .into_iter()
        .map(|((from, to), sum)| {
            Ok(FluxEdge {
                from,
                to,
                value: finite(sum.value(), "total attributed edge flux")?,
            })
        })
        .collect::<Result<Vec<_>, AnalysisRefusal>>()?;
    let mut maximum_node_residual: f64 = 0.0;
    let nodes = expected
        .iter()
        .map(|(species, expected_net)| {
            let mut incoming = Sum::default();
            let mut outgoing = Sum::default();
            for edge in &edges {
                if edge.from == *species {
                    outgoing.add(edge.value);
                }
                if edge.to == *species {
                    incoming.add(edge.value);
                }
            }
            let incoming = finite(incoming.value(), "incoming atom flux")?;
            let outgoing = finite(outgoing.value(), "outgoing atom flux")?;
            let balance_residual = finite(
                incoming - outgoing - expected_net,
                "atom flux node residual",
            )?;
            let scale = incoming.max(outgoing).max(expected_net.abs());
            if balance_residual.abs() > 512.0 * f64::EPSILON * scale.max(f64::MIN_POSITIVE) {
                return Err(refusal(
                    BALANCE,
                    format!("Element flux for {species} fails its node balance: residual={balance_residual:e}, scale={scale:e}"),
                ));
            }
            maximum_node_residual = maximum_node_residual.max(balance_residual.abs());
            Ok(FluxNode {
                species: species.clone(),
                incoming,
                outgoing,
                expected_net: *expected_net,
                balance_residual,
            })
        })
        .collect::<Result<Vec<_>, AnalysisRefusal>>()?;
    Ok(ElementFlux {
        element: element.to_owned(),
        integrated,
        nodes,
        edges,
        maximum_node_residual,
    })
}

#[derive(Clone, Copy, Debug, Default)]
struct IntegratedRate {
    net: Sum,
    production: Sum,
    destruction: Sum,
}

/// Composite trapezoids of extensive rates. Endpoint disagreement remains an
/// explicit sampling residual; no numerical quadrature is called exact.
pub fn analyze_trajectory(
    mechanism: &IdealGasKineticsV1,
    snapshots: &[KineticSnapshot],
    tracked_element: Option<&str>,
    mut cancelled: impl FnMut() -> bool,
) -> Result<TrajectoryAnalysis, AnalysisRefusal> {
    if snapshots.is_empty() || snapshots.len() > MAX_ANALYSIS_SNAPSHOTS {
        return Err(refusal(
            if snapshots.is_empty() { DOMAIN } else { BUDGET },
            format!("Trajectory must contain 1..={MAX_ANALYSIS_SNAPSHOTS} snapshots"),
        ));
    }
    if snapshots
        .windows(2)
        .any(|pair| pair[1].time_s <= pair[0].time_s)
    {
        return Err(refusal(
            DOMAIN,
            "Trajectory sample times must be strictly increasing",
        ));
    }
    let mut workspace = KineticWorkspaceV1::new(mechanism).map_err(kinetic_error)?;
    let first = analyze_with_workspace(
        mechanism,
        &snapshots[0],
        tracked_element,
        &mut workspace,
        &mut cancelled,
    )?;
    let mut last = first.clone();
    let ns = first.species_rop.len();
    let nr = first.reaction_progress.len();
    let mut rates = vec![vec![IntegratedRate::default(); nr]; ns];
    let mut flux_edges: BTreeMap<(String, String), Sum> = BTreeMap::new();
    let mut flux_expected: BTreeMap<String, Sum> = BTreeMap::new();
    if let Some(flux) = &first.flux {
        for node in &flux.nodes {
            flux_expected.entry(node.species.clone()).or_default();
        }
    }
    let mut maximum_sample_interval_s: f64 = 0.0;
    for snapshot in &snapshots[1..] {
        let current = analyze_with_workspace(
            mechanism,
            snapshot,
            tracked_element,
            &mut workspace,
            &mut cancelled,
        )?;
        let dt = current.time_s - last.time_s;
        maximum_sample_interval_s = maximum_sample_interval_s.max(dt);
        for (i, row) in rates.iter_mut().enumerate() {
            poll(&mut cancelled)?;
            for (j, rate) in row.iter_mut().enumerate() {
                let coefficient = mechanism
                    .stoichiometry()
                    .get(i, j)
                    .expect("admitted stoichiometric dimensions")
                    as f64;
                if coefficient == 0.0 {
                    continue;
                }
                let left = coefficient * last.reaction_progress[j].progress_mol_s;
                let right = coefficient * current.reaction_progress[j].progress_mol_s;
                rate.net
                    .add(finite((left * 0.5 + right * 0.5) * dt, "integrated ROP")?);
                rate.production.add(finite(
                    (left.max(0.0) * 0.5 + right.max(0.0) * 0.5) * dt,
                    "integrated production",
                )?);
                rate.destruction.add(finite(
                    ((-left).max(0.0) * 0.5 + (-right).max(0.0) * 0.5) * dt,
                    "integrated destruction",
                )?);
            }
        }
        if let (Some(left), Some(right)) = (&last.flux, &current.flux) {
            for graph in [left, right] {
                for edge in &graph.edges {
                    flux_edges
                        .entry((edge.from.clone(), edge.to.clone()))
                        .or_default()
                        .add(finite(edge.value * (dt * 0.5), "integrated atom flux")?);
                }
                for node in &graph.nodes {
                    flux_expected
                        .entry(node.species.clone())
                        .or_default()
                        .add(finite(
                            node.expected_net * (dt * 0.5),
                            "integrated atom source",
                        )?);
                }
            }
        }
        last = current;
    }
    let mut maximum_quadrature_endpoint_residual_mol: f64 = 0.0;
    let mut integrated_species_rop = Vec::with_capacity(ns);
    for (i, row) in rates.into_iter().enumerate() {
        let mut net = Sum::default();
        let mut production = Sum::default();
        let mut destruction = Sum::default();
        let mut channels = Vec::new();
        for (j, rate) in row.into_iter().enumerate() {
            if mechanism.stoichiometry().get(i, j) == Some(0) {
                continue;
            }
            let net_mol = finite(rate.net.value(), "integrated channel net")?;
            let production_mol = finite(rate.production.value(), "integrated channel production")?;
            let destruction_mol =
                finite(rate.destruction.value(), "integrated channel destruction")?;
            net.add(net_mol);
            production.add(production_mol);
            destruction.add(destruction_mol);
            channels.push(IntegratedContribution {
                reaction: first.reaction_progress[j].reaction.clone(),
                net_mol,
                production_mol,
                destruction_mol,
            });
        }
        channels.sort_by(|a, b| {
            (b.production_mol * 0.5 + b.destruction_mol * 0.5)
                .total_cmp(&(a.production_mol * 0.5 + a.destruction_mol * 0.5))
                .then_with(|| a.reaction.cmp(&b.reaction))
        });
        let net_mol = finite(net.value(), "integrated species net")?;
        let endpoint_change_mol = snapshots.last().expect("nonempty trajectory").amounts_mol[i]
            - snapshots[0].amounts_mol[i];
        let quadrature_endpoint_residual_mol = finite(
            net_mol - endpoint_change_mol,
            "quadrature endpoint residual",
        )?;
        maximum_quadrature_endpoint_residual_mol =
            maximum_quadrature_endpoint_residual_mol.max(quadrature_endpoint_residual_mol.abs());
        integrated_species_rop.push(IntegratedSpeciesRop {
            species: first.species_rop[i].species.clone(),
            net_mol,
            production_mol: finite(production.value(), "integrated species production")?,
            destruction_mol: finite(destruction.value(), "integrated species destruction")?,
            endpoint_change_mol,
            quadrature_endpoint_residual_mol,
            channels,
        });
    }
    let integrated_flux = tracked_element
        .map(|element| {
            let expected = flux_expected
                .into_iter()
                .map(|(id, sum)| Ok((id, finite(sum.value(), "integrated elemental source")?)))
                .collect::<Result<Vec<_>, AnalysisRefusal>>()?;
            finish_flux(element, true, flux_edges, &expected)
        })
        .transpose()?;
    Ok(TrajectoryAnalysis {
        sample_count: snapshots.len(),
        duration_s: last.time_s - first.time_s,
        maximum_sample_interval_s,
        first,
        last,
        integrated_species_rop,
        integrated_flux,
        maximum_quadrature_endpoint_residual_mol,
    })
}

fn quote(input: &str) -> String {
    let mut output = String::from("\"");
    for ch in input.chars() {
        match ch {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            c if c.is_control() => {
                let _ = write!(output, "\\u{:04x}", c as u32);
            }
            c => output.push(c),
        }
    }
    output.push('"');
    output
}

fn array<T>(items: &[T], format: impl Fn(&T) -> String) -> String {
    format!(
        "[{}]",
        items.iter().map(format).collect::<Vec<_>>().join(",")
    )
}

impl SnapshotAnalysis {
    pub fn to_json(&self) -> String {
        let progress = array(&self.reaction_progress, |r| {
            format!(
                "{{\"reaction\":{},\"equation\":{},\"progress_mol_m3_s\":{},\"progress_mol_s\":{}}}",
                quote(&r.reaction),
                quote(&r.equation),
                r.progress_mol_m3_s,
                r.progress_mol_s,
            )
        });
        let rop = array(&self.species_rop, |r| {
            let channels = array(&r.channels, |c| {
                format!(
                    "{{\"reaction\":{},\"net_mol_s\":{}}}",
                    quote(&c.reaction),
                    c.net_mol_s,
                )
            });
            format!(
                "{{\"species\":{},\"net_mol_s\":{},\"production_mol_s\":{},\"destruction_mol_s\":{},\"upstream_net_mol_s\":{},\"decomposition_residual_mol_s\":{},\"channels\":{channels}}}",
                quote(&r.species),
                r.net_mol_s,
                r.production_mol_s,
                r.destruction_mol_s,
                r.upstream_net_mol_s,
                r.decomposition_residual_mol_s,
            )
        });
        format!(
            "{{\"time_s\":{},\"temperature_k\":{},\"volume_m3\":{},\"rate_semantics\":{},\"reaction_progress\":{progress},\"species_rop\":{rop},\"maximum_rop_residual_mol_s\":{},\"element_flux\":{}}}",
            self.time_s,
            self.temperature_k,
            self.volume_m3,
            quote(RATE_SEMANTICS),
            self.maximum_rop_residual_mol_s,
            self.flux
                .as_ref()
                .map_or_else(|| "null".to_owned(), ElementFlux::to_json),
        )
    }
}

impl TrajectoryAnalysis {
    pub fn to_json(&self) -> String {
        let rop = array(&self.integrated_species_rop, |r| {
            let channels = array(&r.channels, |c| {
                format!(
                    "{{\"reaction\":{},\"net_mol\":{},\"production_mol\":{},\"destruction_mol\":{}}}",
                    quote(&c.reaction),
                    c.net_mol,
                    c.production_mol,
                    c.destruction_mol,
                )
            });
            format!(
                "{{\"species\":{},\"net_mol\":{},\"production_mol\":{},\"destruction_mol\":{},\"endpoint_change_mol\":{},\"quadrature_endpoint_residual_mol\":{},\"channels\":{channels}}}",
                quote(&r.species),
                r.net_mol,
                r.production_mol,
                r.destruction_mol,
                r.endpoint_change_mol,
                r.quadrature_endpoint_residual_mol,
            )
        });
        format!(
            "{{\"schema\":\"fchem.kinetics.analysis.v1\",\"rate_semantics\":{},\"quadrature\":\"composite trapezoids of sampled extensive rates; endpoint residuals diagnose sampling, not exact conservation\",\"sample_count\":{},\"duration_s\":{},\"maximum_sample_interval_s\":{},\"first\":{},\"last\":{},\"integrated_species_rop\":{rop},\"integrated_element_flux\":{},\"maximum_quadrature_endpoint_residual_mol\":{}}}",
            quote(RATE_SEMANTICS),
            self.sample_count,
            self.duration_s,
            self.maximum_sample_interval_s,
            self.first.to_json(),
            self.last.to_json(),
            self.integrated_flux
                .as_ref()
                .map_or_else(|| "null".to_owned(), ElementFlux::to_json),
            self.maximum_quadrature_endpoint_residual_mol,
        )
    }
}

impl ElementFlux {
    pub fn to_json(&self) -> String {
        let nodes = array(&self.nodes, |n| {
            format!(
                "{{\"species\":{},\"incoming\":{},\"outgoing\":{},\"expected_net\":{},\"balance_residual\":{}}}",
                quote(&n.species),
                n.incoming,
                n.outgoing,
                n.expected_net,
                n.balance_residual,
            )
        });
        let edges = array(&self.edges, |e| {
            format!(
                "{{\"from\":{},\"to\":{},\"value\":{}}}",
                quote(&e.from),
                quote(&e.to),
                e.value,
            )
        });
        format!(
            "{{\"element\":{},\"convention\":{},\"atom_mapping_identified\":false,\"unchanged_stoichiometric_carriers_removed\":true,\"units\":{},\"integrated\":{},\"maximum_node_residual\":{},\"nodes\":{nodes},\"edges\":{edges}}}",
            quote(&self.element),
            quote(FLUX_CONVENTION),
            quote(if self.integrated {
                "mol of tracked atoms"
            } else {
                "mol of tracked atoms/s"
            }),
            self.integrated,
            self.maximum_node_residual,
        )
    }

    /// Deterministic directed edge diagram. Every edge is retained in canonical
    /// order. The edge-list layout stays legible for dense GRI graphs and states
    /// that attribution does not reconstruct a molecular atom map.
    pub fn to_svg(&self) -> String {
        let rows = self.edges.len().max(1);
        let height = 122 + rows * 32;
        let mut output = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"960\" height=\"{height}\" viewBox=\"0 0 960 {height}\" role=\"img\"><title>{} element flux attribution</title><desc>Net stoichiometric proportional attribution. Molecular atom maps are not identified. All edges shown in canonical order.</desc><defs><marker id=\"arrow\" markerWidth=\"8\" markerHeight=\"8\" refX=\"7\" refY=\"4\" orient=\"auto\"><path d=\"M0 0 L8 4 L0 8 Z\" fill=\"#1b6a88\"/></marker></defs><rect width=\"960\" height=\"{height}\" fill=\"#fff\"/><g font-family=\"sans-serif\" font-size=\"14\" fill=\"#162b38\"><text x=\"24\" y=\"30\" font-size=\"20\">{} element flux attribution</text><text x=\"24\" y=\"54\">Net reaction progress; proportional stoichiometric allocation, not identified atom maps</text><text x=\"24\" y=\"76\">Units: {}</text>",
            xml(&self.element),
            xml(&self.element),
            if self.integrated {
                "mol of tracked atoms"
            } else {
                "mol of tracked atoms/s"
            },
        );
        if self.edges.is_empty() {
            output
                .push_str("<text x=\"24\" y=\"112\">No net transfer at the supplied state.</text>");
        }
        let max_value = self.edges.iter().map(|e| e.value).fold(0.0_f64, f64::max);
        for (i, edge) in self.edges.iter().enumerate() {
            let y = 112 + 32 * i;
            let width = if max_value > 0.0 {
                1.0 + 4.0 * (edge.value / max_value).sqrt()
            } else {
                1.0
            };
            let _ = write!(
                output,
                "<text x=\"24\" y=\"{y}\">{}</text><path d=\"M170 {} H490\" stroke=\"#1b6a88\" stroke-width=\"{width:.3}\" fill=\"none\" marker-end=\"url(#arrow)\"/><text x=\"516\" y=\"{y}\">{}</text><text x=\"690\" y=\"{y}\">{:.8e}</text>",
                xml(&edge.from),
                y - 5,
                xml(&edge.to),
                edge.value,
            );
        }
        output.push_str("</g></svg>\n");
        output
    }
}

fn xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
