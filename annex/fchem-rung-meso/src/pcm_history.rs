//! Conditional, piecewise-isothermal recharge with carried nucleation and growth.
//!
//! A complete remelt occurs only before the first stage. Stage boundaries do not
//! reset surviving capsules or already nucleated cohorts. Each stage supplies its
//! own sourced hazard cards and prescribed-temperature reduction. Linear growth
//! carries fractional progress across stages. A class uses its fixed population
//! duration unless a stage explicitly declares a local linear-growth duration.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::enclosure::{interval_enclosure, rational_enclosure};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::QuantityInput;
use fs_ivl::Interval;

use crate::pcm_population::{
    CapsulePopulation, GrowthLaw, HazardCard, LatentLedger, MAX_CLASSES, ThermalReduction,
    attenuation, complement, contains, finite, fraction_at, label, linear_early, probability,
    sourced,
};
use crate::{domain, positive_range};

/// Bounds the number of chronological prescribed holds, not a numerical grid.
pub const MAX_HISTORY_STAGES: usize = 64;
/// Together with the stage cap, bounds the quadratic cohort-convolution work.
pub const MAX_HISTORY_CELLS: usize = 4096;

/// One class's declaration for a stage. By default its growth law must match
/// the population's law. A stage-specific linear rate requires an explicit card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryKinetics {
    hazard: HazardCard,
    growth: GrowthLaw,
    stage_linear_growth: bool,
}

impl HistoryKinetics {
    pub fn new(hazard: HazardCard, growth: GrowthLaw) -> Self {
        Self {
            hazard,
            growth,
            stage_linear_growth: false,
        }
    }

    /// A sourced full-growth duration at this stage's temperature. Each
    /// nucleated cohort gains dt / duration_s until its progress reaches one.
    /// This declaration applies to nuclei carried in as well as newly formed.
    pub fn with_stage_linear_growth(
        hazard: HazardCard,
        duration_s: QuantityInput,
        valid_temperature_k: RationalInterval,
    ) -> Result<Self> {
        sourced(&duration_s, "stage linear growth duration")?;
        positive_range(duration_s.bounds(), "stage linear growth duration")?;
        positive_range(valid_temperature_k, "stage growth temperature domain")?;
        Ok(Self {
            hazard,
            growth: GrowthLaw::Linear {
                duration_s,
                valid_temperature_k,
            },
            stage_linear_growth: true,
        })
    }

    pub fn hazard(&self) -> &HazardCard {
        &self.hazard
    }
    pub fn growth(&self) -> &GrowthLaw {
        &self.growth
    }
}

/// A finite isothermal segment in the caller's chronological order.
///
/// Duration must be a positive sourced point value. Uncertain stage boundaries
/// need correlated integration and are refused, never replaced by midpoints.
/// Thermal hold domains are in cumulative seconds since the initial remelt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistorySegment {
    label: String,
    temperature_k: QuantityInput,
    duration_s: QuantityInput,
    thermal: ThermalReduction,
    classes: BTreeMap<String, HistoryKinetics>,
}

impl HistorySegment {
    pub fn new(
        name: impl Into<String>,
        temperature_k: QuantityInput,
        duration_s: QuantityInput,
        thermal: ThermalReduction,
        classes: Vec<(String, HistoryKinetics)>,
    ) -> Result<Self> {
        let name = name.into();
        label(&name, "history stage")?;
        sourced(&temperature_k, "history temperature")?;
        positive_range(temperature_k.bounds(), "history temperature")?;
        sourced(&duration_s, "history stage duration")?;
        positive_range(duration_s.bounds(), "history stage duration")?;
        if duration_s.bounds().lo() != duration_s.bounds().hi() {
            return Err(domain(
                "uncertain history stage durations are outside this integration subset",
                "Supply exact sourced stage boundaries or use a history integrator that retains their joint uncertainty; do not substitute midpoint durations.",
            ));
        }
        contains(
            thermal.temperature_k(),
            temperature_k.bounds(),
            "stage thermal temperature",
        )?;
        if classes.is_empty() || classes.len() > MAX_CLASSES {
            return Err(domain(
                format!("a history stage requires 1..={MAX_CLASSES} class cards"),
                "Provide exactly one explicit kinetic card for every named population class.",
            ));
        }
        let mut cards = BTreeMap::new();
        for (name, card) in classes {
            label(&name, "history class name")?;
            if cards.insert(name, card).is_some() {
                return Err(domain(
                    "history class cards must have unique names",
                    "Keep exactly one sourced card per class and stage; duplicates cannot silently overwrite a declaration.",
                ));
            }
        }
        Ok(Self {
            label: name,
            temperature_k,
            duration_s,
            thermal,
            classes: cards,
        })
    }
    pub fn label(&self) -> &str {
        &self.label
    }
    pub fn temperature_k(&self) -> &QuantityInput {
        &self.temperature_k
    }
    pub fn duration_s(&self) -> &QuantityInput {
        &self.duration_s
    }
    pub fn thermal(&self) -> &ThermalReduction {
        &self.thermal
    }
    pub fn classes(&self) -> &BTreeMap<String, HistoryKinetics> {
        &self.classes
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HistoryClassTrace {
    pub name: String,
    /// The current segment's rate, after its card's radius scaling.
    pub hazard_per_s: RationalInterval,
    /// Exact accumulated integrated hazard since the initial complete remelt.
    pub cumulative_hazard: RationalInterval,
    pub survival: Interval,
    pub crystallized_fraction: Interval,
    pub uncrystallized_fraction: Interval,
}

/// A stage-end marginal mean and its unresolved tail. No physical reset occurs
/// when this record is produced. Fractions are weighted by latent capacity.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryTrace {
    pub label: String,
    pub elapsed_s: Rational,
    pub classes: Vec<HistoryClassTrace>,
    pub recovered_fraction: Interval,
    pub uncrystallized_fraction: Interval,
    pub never_nucleated_fraction: Interval,
}

impl HistoryTrace {
    /// Conditional latent bookkeeping, not total heat or observed DSC agreement.
    pub fn latent_ledger(&self, initial_capacity_j: QuantityInput) -> Result<LatentLedger> {
        sourced(&initial_capacity_j, "initial population latent capacity")?;
        let capacity = interval_enclosure(initial_capacity_j.bounds());
        let released_j = finite(capacity * self.recovered_fraction)?;
        let unrecovered_j = finite(capacity * self.uncrystallized_fraction)?;
        let closure_residual_j = finite(capacity - released_j - unrecovered_j)?;
        Ok(LatentLedger {
            initial_capacity_j,
            released_j,
            unrecovered_j,
            closure_residual_j,
        })
    }
}

/// Full immutable input history plus every stage-end result. These conditional
/// numerical enclosures are Estimated and unadmitted; product claims remain
/// Indeterminate. The same one-cycle marginal is compatible with quenched and
/// annealed populations and does not identify repeated-cycle correlations.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryRecharge {
    population: CapsulePopulation,
    segments: Vec<HistorySegment>,
    traces: Vec<HistoryTrace>,
}

impl HistoryRecharge {
    pub fn population(&self) -> &CapsulePopulation {
        &self.population
    }
    pub fn segments(&self) -> &[HistorySegment] {
        &self.segments
    }
    pub fn traces(&self) -> &[HistoryTrace] {
        &self.traces
    }
    pub fn final_trace(&self) -> &HistoryTrace {
        // Construction requires at least one segment and evaluates every one.
        &self.traces[self.traces.len() - 1]
    }
    pub const fn admitted(&self) -> bool {
        false
    }
    pub fn intact_shell_identified_set(&self) -> RationalInterval {
        RationalInterval::new(Rational::ZERO, Rational::ONE).expect("ordered constants")
    }
    pub fn require_integrity(&self) -> Result<()> {
        Err(Refusal::new(
            RefusalCode::CapsuleIntegrity,
            "a prescribed recharge history does not identify shell integrity or retained-core reservoirs",
            "Supply independently eligible orthogonal integrity evidence for this specimen, or retain the identified set [0, 1].",
        ))
    }
    pub fn require_scalar_reduction(&self) -> Result<()> {
        Err(Refusal::new(
            RefusalCode::ScalarReductionUnadmitted,
            "history integration supplies no scalar-reduction admission or spatial authority",
            "Validate the proposed reduction against the full population and held-out histories through G-RUNG-61.",
        ))
    }
}

struct PreparedHistory {
    times: Vec<Rational>,
    rates: Vec<Vec<RationalInterval>>,
    cumulative: Vec<Vec<RationalInterval>>,
}

fn prepare(population: &CapsulePopulation, segments: &[HistorySegment]) -> Result<PreparedHistory> {
    if segments.is_empty() || segments.len() > MAX_HISTORY_STAGES {
        return Err(domain(
            format!("a recharge history requires 1..={MAX_HISTORY_STAGES} segments"),
            "Supply a bounded chronological prescribed history without dropping or resetting its earlier stages.",
        ));
    }
    if population
        .classes()
        .len()
        .checked_mul(segments.len())
        .is_none_or(|n| n > MAX_HISTORY_CELLS)
    {
        return Err(domain(
            format!("history exceeds {MAX_HISTORY_CELLS} class-stage cells"),
            "Use a scientifically justified bounded discretization; silently truncating classes or stages is not supported.",
        ));
    }
    let mut names = BTreeSet::new();
    let mut times = vec![Rational::ZERO];
    let mut rates = Vec::with_capacity(segments.len());
    let mut cumulative = vec![vec![
        RationalInterval::point(Rational::ZERO);
        population.classes().len()
    ]];
    for (index, stage) in segments.iter().enumerate() {
        if !names.insert(stage.label()) {
            return Err(domain(
                "history stage labels must be unique",
                "Identify each chronological stage separately.",
            ));
        }
        if stage.classes.len() != population.classes().len()
            || population
                .classes()
                .iter()
                .any(|class| !stage.classes.contains_key(class.name()))
        {
            return Err(domain(
                format!(
                    "stage {:?} has missing or extra population class cards",
                    stage.label()
                ),
                "Provide exactly the population's named classes in every stage; no class can disappear, appear or inherit an unstated card.",
            ));
        }
        if stage.thermal.driving_temperature() != population.thermal().driving_temperature() {
            return Err(domain(
                "the history changes its declared driving-temperature location",
                "Keep one physically supported driving temperature, or use a coupled provider resolving the different thermal locations.",
            ));
        }
        let end = times[index].checked_add(stage.duration_s.bounds().lo())?;
        let window = RationalInterval::new(times[index], end)?;
        contains(
            population.thermal().hold_s(),
            window,
            "cumulative population hold",
        )?;
        contains(stage.thermal.hold_s(), window, "cumulative stage hold")?;
        contains(
            population.thermal().temperature_k(),
            stage.temperature_k.bounds(),
            "population temperature",
        )?;
        let mut stage_rates = Vec::with_capacity(population.classes().len());
        let mut next = Vec::with_capacity(population.classes().len());
        for (class_index, class) in population.classes().iter().enumerate() {
            let card = &stage.classes[class.name()];
            if card.stage_linear_growth && matches!(class.growth(), GrowthLaw::Instantaneous) {
                return Err(domain(
                    "a stage-specific duration requires a population class with linear growth",
                    "Declare a finite linear growth model for the class across the history.",
                ));
            }
            if !card.stage_linear_growth && card.growth() != class.growth() {
                return Err(domain(
                    format!(
                        "stage {:?} changes the growth law or source for class {:?}",
                        stage.label(),
                        class.name()
                    ),
                    "Use the population growth law or explicitly supply a stage-specific linear growth duration.",
                ));
            }
            contains(
                card.hazard().valid_temperature_k(),
                stage.temperature_k.bounds(),
                "stage hazard temperature",
            )?;
            if let GrowthLaw::Linear {
                valid_temperature_k,
                ..
            } = card.growth()
            {
                contains(
                    *valid_temperature_k,
                    stage.temperature_k.bounds(),
                    "history growth temperature",
                )?;
            }
            let rate = card.hazard().hazard_per_s(class.radius_m().bounds())?;
            next.push(
                cumulative[index][class_index]
                    .checked_add(rate.checked_mul(stage.duration_s.bounds())?)?,
            );
            stage_rates.push(rate);
        }
        times.push(end);
        rates.push(stage_rates);
        cumulative.push(next);
    }
    Ok(PreparedHistory {
        times,
        rates,
        cumulative,
    })
}

fn corner(value: RationalInterval, high: bool) -> Rational {
    if high { value.hi() } else { value.lo() }
}

/// Walk backward through the stages. At the end of an earlier stage, every
/// nucleus will receive the same subsequent linear progress, capped at one.
/// This splits that earlier stage into mature and still-growing birth times.
fn growing_fraction(
    history: &PreparedHistory,
    segments: &[HistorySegment],
    class_index: usize,
    class_name: &str,
    high: bool,
) -> Result<Interval> {
    let fixed = segments
        .iter()
        .all(|stage| !stage.classes[class_name].stage_linear_growth);
    let observation_time = history.times[segments.len()];
    let mut later_progress = Rational::ZERO;
    let mut total = Interval::point(0.0);
    for (index, stage) in segments.iter().enumerate().rev() {
        let GrowthLaw::Linear { duration_s, .. } = stage.classes[class_name].growth() else {
            return Err(domain(
                "a finite-growth history contains an instantaneous stage",
                "Supply a linear growth law for this class at every stage.",
            ));
        };
        let duration = corner(duration_s.bounds(), !high);
        let span = stage.duration_s.bounds().lo();
        // With one fixed law the physical age is already known exactly.
        // Enclose age / duration in floating intervals only when multiplying:
        // the rational quotient can overflow even when both inputs and the
        // complete chronological history fit within the supported range.
        let (mature, carried_progress) = if fixed {
            let start = history.times[index];
            let end = history.times[index + 1];
            let cutoff = if observation_time > duration {
                observation_time.checked_sub(duration)?
            } else {
                Rational::ZERO
            };
            let mature = cutoff.min(end).max(start).checked_sub(start)?;
            let age = observation_time.checked_sub(end)?;
            (
                mature,
                rational_enclosure(age) / rational_enclosure(duration),
            )
        } else {
            let until_full = Rational::ONE
                .checked_sub(later_progress)?
                .checked_mul(duration)?;
            let mature = span.checked_sub(span.min(until_full))?;
            let carried = rational_enclosure(later_progress);
            // Only an earlier birth can consume this update. The last stage can
            // still advance existing nuclei even if its own hazard is zero.
            if !history.cumulative[index][class_index].hi().is_zero() {
                later_progress = if span >= until_full {
                    Rational::ONE
                } else {
                    later_progress.checked_add(span.checked_div(duration)?)?
                };
            }
            (mature, carried)
        };
        let recent = span.checked_sub(mature)?;
        let rate = corner(history.rates[index][class_index], high);
        if !rate.is_zero() {
            let depth = corner(history.cumulative[index][class_index], high);
            if !mature.is_zero() {
                total = total
                    + attenuation(rational_enclosure(depth))? * fraction_at(rate, mature, None)?;
            }
            if !recent.is_zero() {
                let recent_depth = depth.checked_add(rate.checked_mul(mature)?)?;
                let early = linear_early(
                    rational_enclosure(rate),
                    rational_enclosure(recent),
                    rational_enclosure(duration),
                )?;
                let carried = carried_progress * fraction_at(rate, recent, None)?;
                total = total + attenuation(rational_enclosure(recent_depth))? * (early + carried);
            }
        }
        if history.cumulative[index][class_index].hi().is_zero() {
            break;
        }
    }
    probability(total)
}

/// Integrate a bounded prescribed history after one initial complete remelt.
///
/// Every stage's rate support must cover its complete temperature support.
/// Growth progress continues across every boundary at the declared local rate.
/// Full-support extrema use all lower hazards with the largest stage durations,
/// and all upper hazards with the smallest durations. This follows stochastic
/// ordering of first-nucleation time, not independent sums of stage fractions.
pub fn prescribed_recharge(
    population: &CapsulePopulation,
    segments: &[HistorySegment],
) -> Result<HistoryRecharge> {
    let history = prepare(population, segments)?;
    let mut traces = Vec::with_capacity(segments.len());
    for (stage_index, stage) in segments.iter().enumerate() {
        let end = stage_index + 1;
        let mut classes = Vec::with_capacity(population.classes().len());
        let mut recovered = Interval::point(0.0);
        let mut never_nucleated = Interval::point(0.0);
        for (class_index, class) in population.classes().iter().enumerate() {
            let depth = history.cumulative[end][class_index];
            let survival = if depth.hi().is_zero() {
                Interval::point(1.0)
            } else {
                probability(attenuation(interval_enclosure(depth))?)?
            };
            let fraction = match class.growth() {
                _ if depth.hi().is_zero() => Interval::point(0.0),
                GrowthLaw::Instantaneous => complement(survival)?,
                GrowthLaw::Linear { .. } => {
                    let stages = &segments[..end];
                    let low = growing_fraction(&history, stages, class_index, class.name(), false)?;
                    let high = growing_fraction(&history, stages, class_index, class.name(), true)?;
                    probability(Interval::new(low.lo(), high.hi()))?
                }
            };
            let weight = rational_enclosure(class.latent_share());
            recovered = recovered + weight * fraction;
            never_nucleated = never_nucleated + weight * survival;
            classes.push(HistoryClassTrace {
                name: class.name().to_owned(),
                hazard_per_s: history.rates[stage_index][class_index],
                cumulative_hazard: depth,
                survival,
                crystallized_fraction: fraction,
                uncrystallized_fraction: complement(fraction)?,
            });
        }
        let recovered = if classes
            .iter()
            .all(|class| class.crystallized_fraction.hi() == 0.0)
        {
            Interval::point(0.0)
        } else {
            probability(recovered)?
        };
        let never_nucleated = if classes.iter().all(|class| class.survival.lo() == 1.0) {
            Interval::point(1.0)
        } else {
            probability(never_nucleated)?
        };
        traces.push(HistoryTrace {
            label: stage.label.clone(),
            elapsed_s: history.times[end],
            classes,
            recovered_fraction: recovered,
            uncrystallized_fraction: complement(recovered)?,
            never_nucleated_fraction: never_nucleated,
        });
    }
    Ok(HistoryRecharge {
        population: population.clone(),
        segments: segments.to_vec(),
        traces,
    })
}
