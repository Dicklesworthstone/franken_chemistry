#![forbid(unsafe_code)]

//! User-supplied recipe → conserved PCM inventory → chronological recharge.
//!
//! Every physical and kinetic input is explicit. The shared foam adapter owns
//! recipe parsing, physical batch scaling, gas loss and the core DSC identity.
//! The existing population kernel carries surviving and growing cohorts across
//! all stages; this adapter neither supplies fixture kinetics nor admits them.

#[allow(dead_code)]
#[path = "../../support/formulation/foam.rs"]
pub(crate) mod foam;
pub(crate) use foam::bound_pu;
#[path = "thermal/weighed.rs"]
mod composition;
#[path = "recipe_foam_recharge/input.rs"]
mod input;
#[allow(dead_code)]
#[path = "thermal/json.rs"]
mod json;
#[path = "recipe_foam_recharge/report.rs"]
mod report;
#[path = "recipe_foam_recharge/weighed.rs"]
mod weighed;
#[path = "thermal/documents.rs"]
mod documents;

use std::collections::BTreeMap;
use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome, missing};
use fchem_elements::{Refusal, RefusalCode, Result};
use fchem_formulation::PcmLatentBudget;
use fchem_rung_meso::pcm_inventory::{
    BoundHistoryRecharge, BoundPcmRecharge, PopulationMaterialBinding,
};

pub struct PreparedRecharge {
    pub foam: foam::CompiledFoam,
    pub result: BoundHistoryRecharge,
    /// Includes the explicit approximation source for instantaneous growth,
    /// whose library enum otherwise has no source field.
    pub growth_declarations: BTreeMap<String, String>,
}

fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    execute_with_input(arguments, &mut std::io::stdin().lock())
}

pub fn execute_with_input(arguments: &[String], stdin: &mut impl std::io::Read) -> CliOutcome {
    let result = (|| {
        design::bounded_arguments(arguments)?;
        if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
            return Ok(report::help_json());
        }
        let parsed = input::parse(arguments)?;
        match parsed.inventory {
            input::InventoryInput::Foam(tail) => report::output_json(&prepare_foam(parsed, tail)?),
            input::InventoryInput::Weighed {
                recipe,
                record,
                check_command,
            } => weighed::run(parsed, recipe, record, check_command, stdin),
        }
    })();
    match result {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

pub fn prepare(arguments: &[String]) -> Result<PreparedRecharge> {
    design::bounded_arguments(arguments)?;
    let parsed = input::parse(arguments)?;
    let input::InventoryInput::Foam(tail) = parsed.inventory else {
        return Err(design::invalid("a modeled foam inventory requires --foam"));
    };
    prepare_foam(parsed, tail)
}

fn prepare_foam(parsed: input::Parsed<'_>, tail: &[String]) -> Result<PreparedRecharge> {
    let foam = foam::compile_with_composition(tail)?;
    if foam.selected_composition.is_some() || foam.has_joint_latent_conditioning {
        return Err(Refusal::new(
            RefusalCode::NetworkDomain,
            "recipe recharge does not yet carry a selected composition point or correlated latent segment",
            "Supply the original foam, core-share and DSC interval supports without --point, --reaction-point or --joint-latent-segment, or use a recharge provider that preserves that explicit joint conditioning; it cannot be silently discarded.",
        ));
    }
    let card = foam
        .dsc_card
        .as_ref()
        .ok_or_else(|| missing("--core-dsc full-transition melting reference"))?;
    let budget = PcmLatentBudget::from_foam(&foam.gas, &parsed.binding.capsule_slot, card.clone())?;
    let binding = PopulationMaterialBinding {
        expected_formulation: foam.gas.bound().formulation().id(),
        capsule_slot: parsed.binding.capsule_slot,
        expected_capsule: parsed.binding.expected_capsule,
        reference_dsc: card.record().clone(),
        reference_scan: card.scan().clone(),
        recharge_cycle_index: parsed.binding.cycle,
        specimen_state: parsed.binding.specimen_state,
        transfer_assumption: parsed.binding.transfer_assumption,
    };
    let inventory = BoundPcmRecharge::from_budget(&budget, parsed.population, binding)?;
    let result = inventory.prescribed_recharge(&parsed.segments)?;
    Ok(PreparedRecharge {
        foam,
        result,
        growth_declarations: parsed.growth_declarations,
    })
}
