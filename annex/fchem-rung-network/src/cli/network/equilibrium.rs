//! Optional dry equilibrium elastic conversion for one permanent model member.

use super::bound_pu::design::{missing, string};
use super::bound_pu::pu::quantity;
use super::bound_pu::sourced;
use super::{ivl, sourced_json};
use fchem_elements::{RationalInterval, Refusal, RefusalCode, Result};
use fchem_rung_network::entanglement::EntangledPlateauResponse;
use fchem_rung_network::equilibrium::{EquilibriumBulk, PermanentMember};
use fchem_rung_network::plateau::PlateauResponse;

enum Member {
    Affine,
    Phantom,
    Trapped,
}

pub(super) struct YoungQuery {
    bulk: EquilibriumBulk,
    member: Member,
}

impl YoungQuery {
    pub(super) fn parse(fields: &[String]) -> Result<Self> {
        let member = match fields[0].as_str() {
            "affine" => Member::Affine,
            "phantom" => Member::Phantom,
            "trapped" => Member::Trapped,
            _ => {
                return Err(Refusal::new(
                    RefusalCode::RungSlotSemantics,
                    "equilibrium Young's modulus needs a permanent network shear member",
                    "Choose affine, phantom or trapped; a relaxing amplitude cannot supply equilibrium stiffness.",
                ));
            }
        };
        if fields[1] != "isotropic-dry" {
            return Err(Refusal::new(
                RefusalCode::RungSlotSemantics,
                "the bulk-to-Young conversion requires a homogeneous isotropic dry reference state",
                "Supply an isotropic-dry declaration, or use a tensor or cellular constitutive law for that material.",
            ));
        }
        let bulk = EquilibriumBulk::isotropic_dry(
            &fields[6],
            RationalInterval::new(fields[7].parse()?, fields[8].parse()?)?,
            RationalInterval::new(fields[9].parse()?, fields[10].parse()?)?,
            sourced(&fields[2..6])?,
        )?;
        Ok(Self { bulk, member })
    }

    pub(super) fn output(
        &self,
        plateau: &PlateauResponse,
        trapped: Option<&Result<EntangledPlateauResponse>>,
    ) -> Result<String> {
        let (name, member) = match self.member {
            Member::Affine => ("affine", PermanentMember::Affine(plateau)),
            Member::Phantom => ("phantom", PermanentMember::Phantom(plateau)),
            Member::Trapped => {
                let response = trapped
                    .ok_or_else(|| missing("--entanglement-plateau-pa"))?
                    .as_ref()
                    .map_err(Clone::clone)?;
                ("trapped", PermanentMember::Trapped(response))
            }
        };
        let young = self.bulk.young_pa(member)?;
        Ok(format!(
            concat!(
                r#"{{"status":"estimated","authority":"unadmitted","grants":[],"#,
                r#""member":{},"symmetry":"isotropic","volume_basis":"dry-reference","#,
                r#""limit":"equilibrium","contribution":"permanent","mode":"uniaxial","#,
                r#""family_or_phase":{},"bulk_temperature_band":{},"bulk_conversion_a_band":{},"#,
                r#""relaxed_bulk_modulus":{},"young_modulus":{}}}"#
            ),
            string(name),
            string(self.bulk.scope()),
            quantity(self.bulk.temperature_k(), "K"),
            quantity(self.bulk.conversion_a(), "1"),
            sourced_json(self.bulk.modulus_pa(), "Pa"),
            ivl(young, "Pa"),
        ))
    }
}
