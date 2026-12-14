//! Optional sourced joint PCM support, alongside the unchanged parent box.

use super::bound_pu::design::{invalid, string, take};
use super::bound_pu::pu::quantity;
use fchem_elements::Result;
use fchem_formulation::{
    EnclosureMethod, EnclosureStatus, LatentQuantityEnclosure, PcmJointState, PcmLatentBudget,
    PcmLatentSegment,
};

pub(super) const FLAG: &str = "--joint-latent-segment START_ESCAPED_G START_CORE_SHARE START_H END_ESCAPED_G END_CORE_SHARE END_H SUBDIVISIONS SOURCE (optional sourced finite joint segment inside the original gas/core/DSC box; H is J/g-core, subdivisions in 1..=65536; no probability law inferred; parent box retained)";

pub(super) struct Options {
    start: PcmJointState,
    end: PcmJointState,
    subdivisions: u32,
    source: String,
}

impl Options {
    pub(super) fn bind<'a>(&self, budget: &PcmLatentBudget<'a>) -> Result<PcmLatentSegment<'a>> {
        budget.joint_segment(self.start, self.end, self.source.clone())
    }
}

pub(super) fn parse(arguments: &[String], cursor: &mut usize) -> Result<Options> {
    let fields = take(arguments, cursor, 8, "--joint-latent-segment")?;
    let state = |index: usize| -> Result<PcmJointState> {
        Ok(PcmJointState {
            escaped_co2_mass_g: fields[index].parse()?,
            capsule_core_share: fields[index + 1].parse()?,
            enthalpy_j_per_g_core: fields[index + 2].parse()?,
        })
    };
    Ok(Options {
        start: state(0)?,
        end: state(3)?,
        subdivisions: fields[6]
            .parse()
            .map_err(|_| invalid("joint latent subdivisions must be an integer in 1..=65536"))?,
        source: fields[7].clone(),
    })
}

fn state(value: PcmJointState) -> String {
    format!(
        r#"{{"escaped_co2_g":"{}","core_share":"{}","enthalpy_j_per_g_core":"{}"}}"#,
        value.escaped_co2_mass_g, value.capsule_core_share, value.enthalpy_j_per_g_core
    )
}

fn enclosure(value: LatentQuantityEnclosure, unit: &str) -> String {
    let method = match value.method {
        EnclosureMethod::LinearFractionalEndpoints => "linear-fractional-endpoints",
        EnclosureMethod::QuadraticStationaryPoint => "quadratic-stationary-point",
        EnclosureMethod::RationalIntervalSubdivision => "rational-interval-subdivision",
    };
    let status = match value.status {
        EnclosureStatus::Exact => "Exact",
        EnclosureStatus::Conservative => "Conservative",
    };
    format!(
        r#"{{"bounds":{},"attained":{},"residual_gap":"{}","method":"{method}","status":"{status}","subdivisions":{}}}"#,
        quantity(value.bounds, unit),
        quantity(value.attained, unit),
        value.residual_gap,
        value.subdivisions
    )
}

pub(super) fn output(budget: &PcmLatentBudget<'_>, options: &Options) -> Result<String> {
    let joint = options.bind(budget)?;
    let enclosed = joint.enclosure(options.subdivisions)?;
    Ok(format!(
        concat!(
            r#"{{"scope":"caller-declared finite joint support; conditional arithmetic only","authority":"unadmitted","#,
            r#""support_kind":"closed-line-segment","law":null,"source":{},"start":{},"end":{},"#,
            r#""denominator_lower_g":"{}","total_batch":{},"per_final_mass":{}}}"#
        ),
        string(joint.source()),
        state(joint.start()),
        state(joint.end()),
        enclosed.denominator_lower_bound_g,
        enclosure(enclosed.total_batch_j, "J"),
        enclosure(enclosed.per_final_g_j, "J/g-final-article")
    ))
}
