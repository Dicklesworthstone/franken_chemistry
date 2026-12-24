//! A declared deformation gradient and its six ordered simple-shear increments.

use super::bound_pu::design::{refused, string};
use super::bound_pu::sourced;
use super::{ivl, sourced_json};
use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, Refusal, RefusalCode, Result};
use fchem_rung_network::deformation::{
    DeformedNetwork, FaceNormalLoad, GaussianMember, NetworkPrestate,
};
use fchem_rung_network::digits;
use fchem_rung_network::plateau::PlateauResponse;

/// The greatest volume, as a multiple of the dry one, that the command accepts. Swollen networks reach some hundreds.
const GREATEST_SWELLING: i128 = 1000;

pub(super) struct DeformationQuery {
    member: GaussianMember,
    prestate: NetworkPrestate,
}

impl DeformationQuery {
    pub(super) fn parse(fields: &[String]) -> Result<Self> {
        let member = match fields[0].as_str() {
            "affine" => GaussianMember::Affine,
            "phantom" => GaussianMember::Phantom,
            _ => {
                return Err(Refusal::new(
                    RefusalCode::RungSlotSemantics,
                    "current Gaussian shear needs an affine or phantom chemical network",
                    "Select affine or phantom. A trapped or temporary entanglement contribution needs its own finite-strain law.",
                ));
            }
        };
        let mut gradient = [[Rational::ZERO; 3]; 3];
        for (component, source) in gradient.iter_mut().flatten().zip(&fields[5..]) {
            *component = source.parse()?;
        }
        Ok(Self {
            member,
            prestate: NetworkPrestate {
                scope: fields[1].clone(),
                frame: fields[2].clone(),
                checkpoint: fields[3].clone(),
                source: fields[4].clone(),
                gradient,
            },
        })
    }

    pub(super) fn output(
        &self,
        plateau: &PlateauResponse,
        load: Option<Result<FaceNormalLoad>>,
    ) -> Result<String> {
        let response = self.prestate.apply(plateau, self.member)?;
        let volume = response.jacobian();
        if volume < Rational::new(1, 2)? || volume > Rational::integer(GREATEST_SWELLING) {
            return Err(Refusal::new(
                RefusalCode::RungSlotSemantics,
                format!(
                    "this deformation gives {} times the volume of the dry network, and 0.5 to {GREATEST_SWELLING} is possible",
                    digits(volume)
                ),
                "Give the entries as ratios of a current to a dry length, not in percent: 1 is no change and 2 is twice as long.",
            ));
        }
        let loaded = load.map_or_else(String::new, |load| {
            let report = match load.and_then(|load| loaded_stress(&response, &load)) {
                Ok(report) => report,
                Err(error) => format!(
                    r#"{{"status":"refused","refusal":{}}}"#,
                    refused(error).output
                ),
            };
            format!(r#","loaded_stress":{report}"#)
        });
        let member = match self.member {
            GaussianMember::Affine => "affine",
            GaussianMember::Phantom => "phantom",
        };
        let gradient = self.prestate.gradient.map(|row| {
            let entries = row.map(|component| string(&component.to_string()));
            format!("[{}]", entries.join(","))
        });
        let mut planes = Vec::with_capacity(6);
        for i in 0..3 {
            for j in 0..3 {
                if i == j {
                    continue;
                }
                let plane = response.simple_shear(i, j)?;
                planes.push(format!(
                    concat!(
                        r#"{{"displacement_axis":{},"gradient_axis":{},"tangent":{},"#,
                        r#""initial_shear_stress":{},"sigma_jj_minus_sigma_ii":{}}}"#
                    ),
                    i + 1,
                    j + 1,
                    ivl(plane.tangent_pa, "Pa"),
                    ivl(plane.initial_shear_stress_pa, "Pa"),
                    ivl(plane.normal_stress_difference_pa, "Pa"),
                ));
            }
        }
        Ok(format!(
            concat!(
                r#"{{"status":"estimated","authority":"unadmitted","grants":[],"#,
                r#""model":"Gaussian permanent network","protocol":"undrained spatial simple shear","#,
                r#""volume_basis":"current","member":{},"family_or_phase":{},"frame":{},"#,
                r#""checkpoint":{},"source":{},"dry_to_current_F":[{}],"J":{},"planes":[{}]{}}}"#
            ),
            string(member),
            string(&self.prestate.scope),
            string(&self.prestate.frame),
            string(&self.prestate.checkpoint),
            string(&self.prestate.source),
            gradient.join(","),
            string(&response.jacobian().to_string()),
            planes.join(","),
            loaded,
        ))
    }
}

pub(super) fn parse_face_load(fields: &[String]) -> Result<FaceNormalLoad> {
    Ok(FaceNormalLoad {
        outward: [fields[0].parse()?, fields[1].parse()?, fields[2].parse()?],
        normal_stress_pa: sourced(&fields[3..7])?,
        frame: fields[7].clone(),
        checkpoint: fields[8].clone(),
    })
}

fn stress_row(row: [Interval; 3]) -> String {
    format!("[{}]", row.map(|entry| ivl(entry, "Pa")).join(","))
}

fn loaded_stress(response: &DeformedNetwork<'_>, load: &FaceNormalLoad) -> Result<String> {
    let result = response.under_normal_load(load)?;
    let normal = load.outward.map(|v| string(&v.to_string()));
    Ok(format!(
        concat!(
            r#"{{"status":"estimated","authority":"unadmitted","grants":[],"#,
            r#""outward_direction":[{}],"frame":{},"checkpoint":{},"#,
            r#""normal_stress_tension_positive":{},"cauchy_per_current_area":[{}],"#,
            r#""first_piola_per_dry_area":[{}],"traction_per_current_area":{}}}"#
        ),
        normal.join(","),
        string(&load.frame),
        string(&load.checkpoint),
        sourced_json(&load.normal_stress_pa, "Pa"),
        result.cauchy_pa.map(stress_row).join(","),
        result.first_piola_pa.map(stress_row).join(","),
        stress_row(result.face_traction_pa),
    ))
}
