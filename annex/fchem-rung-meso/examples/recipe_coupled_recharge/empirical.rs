//! Count complete measured-article selections, never independent marginal projections.
use super::{
    AvailableMeltingCapacity, BTreeMap, Rational, Result, WeighedLatentInput,
    WeighedThermalInventory, WeighedThermalPoint, coupled::PreparedCoupled,
    design::formulation_error, interval_json, invalid, missing, string, take, weighed,
};
use fchem_elements::enclosure::Interval;
use fchem_elements::{RationalInterval, Refusal, RefusalCode, molar_mass::outward};
use fchem_formulation::basis::weighed::{BalanceSelection, JointSampleReceipt};
use fchem_rung_meso::pcm_coupled::{CoupledTrace, FiniteBath, FiniteBathStage, FiniteBathTrace};
use std::collections::BTreeSet;

pub(super) fn point(args: &[String], cursor: &mut usize) -> Result<WeighedThermalPoint> {
    let f = take(args, cursor, 7, "--balance-point")?;
    Ok(WeighedThermalPoint {
        indicated_feed_g: BTreeMap::new(),
        scale: f[0].parse()?,
        offset_g: f[1].parse()?,
        indicated_article_g: f[2].parse()?,
        capsule_core_share: f[3].parse()?,
        crystallization_j_per_g_core: f[4].parse()?,
        sensible_j_per_g_k: f[5].parse()?,
        source: f[6].clone(),
    })
}

pub(super) struct Sample {
    source: String,
    // Canonical order makes rounding and the work charged to each row reproducible.
    rows: BTreeMap<String, (WeighedThermalPoint, u32)>,
}

impl Sample {
    pub(super) fn parse(args: &[String], cursor: &mut usize) -> Result<Self> {
        let source = take(args, cursor, 1, "--empirical")?[0].clone();
        let mut rows = BTreeMap::new();
        while args.get(*cursor).is_some_and(|s| s == "--count") {
            *cursor += 1;
            let count = &take(args, cursor, 1, "--count")?[0];
            if !count.bytes().all(|b| b.is_ascii_digit()) {
                return Err(invalid("expected an unsigned decimal occurrence count"));
            }
            let count = count
                .parse::<u32>()
                .map_err(|_| invalid("invalid occurrence count"))?;
            if take(args, cursor, 1, "--count")?[0] != "--balance-point" {
                return Err(missing("--balance-point after --count N"));
            }
            let mut row = point(args, cursor)?;
            while args.get(*cursor).is_some_and(|s| s == "--feed-reading") {
                *cursor += 1;
                let f = take(args, cursor, 2, "--feed-reading")?;
                if row
                    .indicated_feed_g
                    .insert(f[0].clone(), f[1].parse()?)
                    .is_some()
                {
                    return Err(invalid(format!(
                        "duplicate feed reading for {:?}",
                        row.source
                    )));
                }
            }
            if rows.insert(row.source.clone(), (row, count)).is_some() {
                return Err(invalid(
                    "each counted balance selection needs a distinct source",
                ));
            }
        }
        if rows.is_empty() {
            return Err(missing(
                "--count N --balance-point after --empirical SOURCE",
            ));
        }
        Ok(Self { source, rows })
    }

    pub(super) fn run(
        self,
        input: &WeighedLatentInput,
        recipe: &str,
        weighing: &str,
        checks: super::composition::Checks,
        receiver: Option<&(FiniteBath, Vec<FiniteBathStage>)>,
        prepare: impl Fn(WeighedThermalPoint) -> Result<(WeighedThermalInventory, PreparedCoupled)>,
    ) -> Result<String> {
        let observations = self
            .rows
            .values()
            .map(|(p, n)| {
                (
                    BalanceSelection {
                        source: p.source.clone(),
                        scale: p.scale,
                        offset_g: p.offset_g,
                        readings_g: p.indicated_feed_g.clone(),
                    },
                    *n,
                )
            })
            .collect();
        let receipt = JointSampleReceipt {
            weighing: input.feed.record().clone(),
            source: self.source,
            observations,
        };
        let state = input
            .feed
            .joint_support()
            .realize(None, Some(receipt))
            .map_err(formulation_error)?;
        let law = state.law().ok_or_else(|| missing("joint sample"))?;
        let article = input.finish_article().map_err(formulation_error)?;
        let readings = self
            .rows
            .iter()
            .map(|(name, (p, _))| (name.clone(), p.indicated_article_g))
            .collect();
        let finished = law
            .finish_article(&article, &readings)
            .map_err(formulation_error)?;
        let capsule = BTreeSet::from([input.transfer.capsule_slot.clone()]);
        let feed_share = law.mean_fraction(&capsule).map_err(formulation_error)?;
        let article_share = finished
            .mean_retained_fraction(&capsule)
            .map_err(formulation_error)?;

        let mut means = Vec::new();
        let mut reports = Vec::new();
        let mut used = 0;
        let mut limit = 0;
        for row in finished.observations() {
            let source = &row.selection.source;
            let at_row = |mut error: Refusal| {
                error.reason = format!("observation {source:?}: {}", error.reason);
                error
            };
            let (inventory, mut run) = prepare(self.rows[source].0.clone()).map_err(at_row)?;
            // Charge one trajectory per distinct observation. A multiplicity is a
            // statistical weight, never permission to restart the solver budget.
            limit = run.controls.maximum_work;
            if used >= limit {
                return Err(at_row(Refusal::new(
                    RefusalCode::NetworkDomain,
                    "the sample exhausted its shared coupled work allowance",
                    "Supply a sufficient total work limit within the coupled integration cap.",
                )));
            }
            run.controls.maximum_work = limit - used;
            let history = weighed::History::run(&inventory, &run, receiver).map_err(at_row)?;
            used += history.work_evaluations();
            let traces = history.traces();
            let capacities = history.capacities();
            let weight = outward(RationalInterval::point(Rational::new(
                i128::from(row.count),
                i128::from(law.count()),
            )?))?;
            if means.is_empty() {
                means = traces
                    .iter()
                    .map(|trace| StageMean::new(trace, receiver.is_some()))
                    .collect();
            }
            if means.len() != traces.len() || means.len() != capacities.len() {
                return Err(invalid("incomplete sample trajectory"));
            }
            for (index, ((mean, trace), capacity)) in
                means.iter_mut().zip(traces).zip(capacities).enumerate()
            {
                mean.add(
                    trace,
                    capacity,
                    weight,
                    history.receiver_traces().map(|traces| &traces[index]),
                )?;
            }
            let report = history.report(
                recipe,
                weighing,
                &inventory,
                &run.growth_declarations,
                checks,
            )?;
            reports.push(format!(
                r#"{{"source":{},"count":{},"report":{report}}}"#,
                string(source),
                row.count
            ));
        }
        let stages = means
            .iter()
            .map(StageMean::json)
            .collect::<Vec<_>>()
            .join(",");
        Ok(format!(
            concat!(
                r#"{{"schema":{},"ok":true,"model_status":"Estimated","#,
                r#""authority":"unadmitted","admitted":false,"grants":[],"scope":"declared finite sample only","#,
                r#""source":{},"count":{},"distinct":{},"maximum_work":{},"work_evaluations":{},"#,
                r#""capsule_slot":{},"mean_capsule_fraction":{{"feed":"{}","finished":"{}"}},"#,
                r#"{}"stage_means":[{}],"observations":[{}]}}"#
            ),
            string(if receiver.is_some() {
                "fchem.counted-article-finite-bath-recharge.v1"
            } else {
                "fchem.counted-article-coupled-recharge.v1"
            }),
            string(law.source()),
            law.count(),
            reports.len(),
            limit,
            used,
            string(&input.transfer.capsule_slot),
            feed_share,
            article_share,
            if receiver.is_some() {
                r#""receiver_scope":"each observation is an independent article and receiver run from the same declared receiver initial condition; receivers are not pooled across observations","#
            } else {
                ""
            },
            stages,
            reports.join(",")
        ))
    }
}

/// Arithmetic bounds conditional on each computed trajectory. Normalize each
/// article by its own mass before averaging J/g across the sample.
struct StageMean {
    label: String,
    elapsed_s: Rational,
    temperature: Interval,
    released: Interval,
    available: Interval,
    per_mass: Interval,
    receiver_temperature: Option<Interval>,
    receiver_energy: Option<Interval>,
}

impl StageMean {
    fn new(trace: &CoupledTrace, finite_receiver: bool) -> Self {
        Self {
            label: trace.label.clone(),
            elapsed_s: trace.elapsed_s,
            temperature: Interval::point(0.0),
            released: Interval::point(0.0),
            available: Interval::point(0.0),
            per_mass: Interval::point(0.0),
            receiver_temperature: finite_receiver.then_some(Interval::point(0.0)),
            receiver_energy: finite_receiver.then_some(Interval::point(0.0)),
        }
    }

    fn add(
        &mut self,
        trace: &CoupledTrace,
        capacity: &AvailableMeltingCapacity,
        weight: Interval,
        receiver: Option<&FiniteBathTrace>,
    ) -> Result<()> {
        if self.label != trace.label || self.elapsed_s != trace.elapsed_s {
            return Err(invalid(
                "sample histories do not share the same bath stages",
            ));
        }
        for (mean, value) in [
            (&mut self.temperature, Interval::point(trace.temperature_k)),
            (
                &mut self.released,
                Interval::point(trace.released_crystallization_energy_j),
            ),
            (&mut self.available, capacity.available_total_j),
            (&mut self.per_mass, capacity.available_j_per_final_g),
        ] {
            if value.lo() == 0.0 && value.hi() == 0.0 {
                continue;
            }
            *mean = *mean + weight * value;
            if !mean.lo().is_finite() || !mean.hi().is_finite() {
                return Err(invalid("nonfinite counted thermal mean"));
            }
        }
        match (
            self.receiver_temperature.as_mut(),
            self.receiver_energy.as_mut(),
            receiver,
        ) {
            (Some(temperature), Some(energy), Some(trace)) => {
                *temperature = *temperature + weight * Interval::point(trace.bath_temperature_k);
                if trace.bath_sensible_energy_change_j != 0.0 {
                    *energy =
                        *energy + weight * Interval::point(trace.bath_sensible_energy_change_j);
                }
                for value in [*temperature, *energy] {
                    if !value.lo().is_finite() || !value.hi().is_finite() {
                        return Err(invalid("nonfinite counted receiver mean"));
                    }
                }
            }
            (None, None, None) => {}
            _ => {
                return Err(invalid(
                    "sample histories do not share the same receiver boundary",
                ));
            }
        }
        Ok(())
    }

    fn json(&self) -> String {
        let receiver = match (self.receiver_temperature, self.receiver_energy) {
            (Some(temperature), Some(energy)) => format!(
                r#", "receiver_temperature":{},"receiver_sensible_energy_change":{}"#,
                interval_json(temperature, "K"),
                interval_json(energy, "J"),
            ),
            _ => String::new(),
        };
        format!(
            concat!(
                r#"{{"label":{},"elapsed_s":"{}","temperature":{},"released_crystallization_energy":{},"#,
                r#""available_total":{},"available_per_final_mass":{}{}}}"#
            ),
            string(&self.label),
            self.elapsed_s,
            interval_json(self.temperature, "K"),
            interval_json(self.released, "J"),
            interval_json(self.available, "J"),
            interval_json(self.per_mass, "J/g-final-article"),
            receiver,
        )
    }
}
