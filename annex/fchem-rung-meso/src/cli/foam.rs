//! Conditional water-blown PU balance and joint final-after-CO2 composition.

pub use fchem_rung_network::cli::bound_pu;

mod dsc;

mod joint;

use bound_pu::design::{self, CliOutcome, invalid, missing, string, strings, take, whole};
use bound_pu::pu::{origin, quantity, receipt_json};
use bound_pu::{InputRoute, set_once, sourced};
use fchem_elements::{Rational, Result};
use fchem_formulation::Operation;
use fchem_formulation::QuantityInput;
use fchem_formulation::basis::foam::{FoamGasPoint, FoamGasSupport, WaterReaction};
use fchem_formulation::basis::realized::{FoamComposition, FoamEnclosure, FoamRealization};
use std::process::ExitCode;

pub fn main() -> ExitCode {
    let result = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", result.output);
    ExitCode::from(result.exit_code)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    match evaluate(arguments) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}

struct FoamOptions<'a> {
    reaction: WaterReaction,
    retained: QuantityInput,
    point: Option<PointSelection>,
    dsc: Option<fchem_formulation::basis::pcm_budget::CoreDscCard>,
    point_enthalpy: Option<Rational>,
    joint_latent: Option<joint::Options>,
    whole_batch_at_foam: Option<WholeBatchDeclaration>,
    bound_arguments: &'a [String],
}

struct WholeBatchDeclaration {
    operation_index: usize,
    source: String,
}

#[derive(Clone, Copy)]
enum PointSelection {
    Composition {
        escaped_g: Rational,
        core_share: Rational,
    },
    Reaction(ReactionSelection),
}

#[derive(Clone, Copy)]
struct ReactionSelection {
    water_eq: Rational,
    nonwater_eq: Rational,
    nco_eq: Rational,
    extent_mol: Rational,
    retained_fraction: Rational,
    core_share: Rational,
}

struct SelectedPoint {
    escaped_g: Rational,
    core_share: Rational,
    article: FoamRealization,
    reaction: Option<(ReactionSelection, FoamGasPoint)>,
}

impl PointSelection {
    fn evaluate(
        self,
        gas: &FoamGasSupport,
        composition: &FoamComposition,
    ) -> Result<SelectedPoint> {
        let (escaped_g, core_share, reaction) = match self {
            Self::Composition {
                escaped_g,
                core_share,
            } => (escaped_g, core_share, None),
            Self::Reaction(input) => {
                let streams = gas.evaluate(
                    input.water_eq,
                    input.nonwater_eq,
                    input.nco_eq,
                    input.extent_mol,
                    input.retained_fraction,
                )?;
                (
                    streams.escaped_co2_mass_g,
                    input.core_share,
                    Some((input, streams)),
                )
            }
        };
        Ok(SelectedPoint {
            escaped_g,
            core_share,
            article: composition.evaluate(escaped_g, core_share)?,
            reaction,
        })
    }
}

impl<'a> FoamOptions<'a> {
    fn parse(arguments: &'a [String]) -> Result<Self> {
        let mut cursor = 0;
        let mut reaction = None;
        let mut loss_model = None;
        let mut retained = None;
        let mut point = None;
        let mut dsc = None;
        let mut point_enthalpy = None;
        let mut joint_latent = None;
        let mut whole_batch_at_foam = None;
        let bound_arguments = loop {
            let flag = arguments.get(cursor).ok_or_else(|| missing("--bound-pu"))?;
            cursor += 1;
            match flag.as_str() {
                "--bound-pu" => break &arguments[cursor..],
                "--whole-batch-at-foam" => {
                    let fields = take(arguments, &mut cursor, 2, flag)?;
                    let index: usize = whole(
                        &fields[0],
                        "the operation of --whole-batch-at-foam (the first is 0)",
                    )?;
                    if index >= fchem_formulation::route::MAX_OPS
                        || fields[1].trim().is_empty()
                        || fields[1].len() > 512
                    {
                        return Err(invalid(
                            "the foam operation index or whole-batch declaration source is outside its bounded schema",
                        ));
                    }
                    set_once(
                        &mut whole_batch_at_foam,
                        WholeBatchDeclaration {
                            operation_index: index,
                            source: fields[1].clone(),
                        },
                        flag,
                    )?;
                }
                "--water-reaction" => {
                    let value = &take(arguments, &mut cursor, 1, flag)?[0];
                    if value != "exhaust-limiting-reagent" {
                        return Err(invalid(
                            "supported water reaction is exhaust-limiting-reagent",
                        ));
                    }
                    set_once(&mut reaction, WaterReaction::ExhaustLimitingReagent, flag)?;
                }
                "--loss-model" => {
                    let value = &take(arguments, &mut cursor, 1, flag)?[0];
                    if value != "co2-only" {
                        return Err(invalid("supported final mass loss model is co2-only"));
                    }
                    set_once(&mut loss_model, (), flag)?;
                }
                "--retained-co2-fraction" => {
                    let fields = take(arguments, &mut cursor, 4, flag)?;
                    set_once(&mut retained, sourced(fields)?, flag)?;
                }
                "--core-dsc" => set_once(&mut dsc, dsc::parse(arguments, &mut cursor)?, flag)?,
                "--joint-latent-segment" => {
                    set_once(
                        &mut joint_latent,
                        joint::parse(arguments, &mut cursor)?,
                        flag,
                    )?;
                }
                "--dsc-point-j-g-core" => {
                    let value = &take(arguments, &mut cursor, 1, flag)?[0];
                    set_once(&mut point_enthalpy, value.parse()?, flag)?;
                }
                "--point" | "--reaction-point" => {
                    let selection = if flag == "--point" {
                        let fields = take(arguments, &mut cursor, 2, flag)?;
                        PointSelection::Composition {
                            escaped_g: fields[0].parse()?,
                            core_share: fields[1].parse()?,
                        }
                    } else {
                        let fields = take(arguments, &mut cursor, 6, flag)?;
                        PointSelection::Reaction(ReactionSelection {
                            water_eq: fields[0].parse()?,
                            nonwater_eq: fields[1].parse()?,
                            nco_eq: fields[2].parse()?,
                            extent_mol: fields[3].parse()?,
                            retained_fraction: fields[4].parse()?,
                            core_share: fields[5].parse()?,
                        })
                    };
                    set_once(&mut point, selection, "--point or --reaction-point")?;
                }
                _ => return Err(invalid(format!("unknown foam option {flag:?}"))),
            }
        };
        loss_model.ok_or_else(|| missing("--loss-model"))?;
        if point_enthalpy.is_some() && (dsc.is_none() || point.is_none()) {
            return Err(invalid(
                "--dsc-point-j-g-core requires --core-dsc and a selected --point or --reaction-point",
            ));
        }
        if joint_latent.is_some() && dsc.is_none() {
            return Err(invalid("--joint-latent-segment requires --core-dsc"));
        }
        Ok(Self {
            reaction: reaction.ok_or_else(|| missing("--water-reaction"))?,
            retained: retained.ok_or_else(|| missing("--retained-co2-fraction"))?,
            point,
            dsc,
            point_enthalpy,
            joint_latent,
            whole_batch_at_foam,
            bound_arguments,
        })
    }
}

fn evaluate(arguments: &[String]) -> Result<String> {
    design::bounded_arguments(arguments)?;
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return Ok(help_json());
    }
    compile_with_composition(arguments).map(|result| result.output)
}

/// The same validated command evaluated once for downstream thermal consumers.
pub struct CompiledFoam {
    /// Retain the original physical batch and joint gas-loss support for downstream consumers.
    pub gas: FoamGasSupport,
    pub composition: FoamComposition,
    pub dsc_card: Option<fchem_formulation::basis::pcm_budget::CoreDscCard>,
    /// A consumer must use this conditioning or explicitly refuse it, never silently drop it.
    joint_latent: Option<joint::Options>,
    pub selected_dsc_j_per_g_core: Option<Rational>,
    pub selected_composition: Option<(Rational, Rational)>,
    pub output: String,
}

impl CompiledFoam {
    pub fn has_joint_latent_conditioning(&self) -> bool {
        self.joint_latent.is_some()
    }

    pub fn latent_segment<'a>(
        &self,
        budget: &fchem_formulation::PcmLatentBudget<'a>,
    ) -> Result<fchem_formulation::PcmLatentSegment<'a>> {
        self.joint_latent
            .as_ref()
            .ok_or_else(|| missing("--joint-latent-segment within --foam"))?
            .bind(budget)
    }
}

/// Parse the shared, explicitly branch-labelled core DSC record grammar.
/// Consumers retain this record and bind its ordered core to their own budget.
pub fn parse_core_dsc(
    arguments: &[String],
    cursor: &mut usize,
) -> Result<fchem_formulation::CoreDscCard> {
    dsc::parse(arguments, cursor)
}

/// Parse the shared core DSC record grammar, naming `flag` in any refusal.
pub fn parse_core_dsc_for(
    flag: &str,
    arguments: &[String],
    cursor: &mut usize,
) -> Result<fchem_formulation::CoreDscCard> {
    dsc::parse_for_flag(flag, arguments, cursor)
}

pub fn compile_with_composition(arguments: &[String]) -> Result<CompiledFoam> {
    design::bounded_arguments(arguments)?;
    let options = FoamOptions::parse(arguments)?;
    let input = bound_pu::compile_input(options.bound_arguments)?;
    let modeled_step = match &input.route {
        InputRoute::Declared(route) => {
            if options.whole_batch_at_foam.is_some() {
                return Err(invalid(
                    "--whole-batch-at-foam applies only to --recipe input; declared stream routes must pass their complete topology check",
                ));
            }
            let (index, stream) = route.whole_batch_foam_step(input.bound.formulation())?;
            format!(
                r#"{{"operation_index_zero_based":{index},"stream":{},"mass_basis":"whole batch at foaming"}}"#,
                string(stream)
            )
        }
        InputRoute::Recipe(route) => {
            let declaration = options.whole_batch_at_foam.as_ref().ok_or_else(|| {
                missing("--whole-batch-at-foam OPERATION_INDEX SOURCE for a recipe-file route")
            })?;
            let route = route.as_ref().ok_or_else(|| {
                missing("a typed route with one Foam operation in the recipe file")
            })?;
            let mut foaming = route
                .ops()
                .iter()
                .enumerate()
                .filter(|(_, operation)| matches!(operation, Operation::Foam { .. }));
            let Some((index, _)) = foaming.next() else {
                return Err(missing("one Foam operation in the original recipe route"));
            };
            if foaming.next().is_some() {
                return Err(invalid(
                    "--whole-batch-at-foam covers a route with one Foam operation, and this route has several",
                ));
            }
            if declaration.operation_index != index {
                return Err(invalid(format!(
                    "--whole-batch-at-foam names operation {}, but this route foams in operation {index}, counted from 0",
                    declaration.operation_index
                )));
            }
            format!(
                concat!(
                    r#"{{"operation_index_zero_based":{},"stream":null,"mass_basis":"whole batch at foaming","#,
                    r#""whole_batch_binding":{{"kind":"explicit declaration","authority":"unverified declaration","#,
                    r#""topology_verified":false,"route_id":{},"source":{},"scope":"all commanded feed is present at this operation; named mix groups are not resolved or inferred"}}}}"#
                ),
                index,
                string(&route.id().display()),
                string(&declaration.source),
            )
        }
    };
    let gas = FoamGasSupport::from_bound(&input.bound, options.reaction, options.retained)?;
    let (slot, composition) = FoamComposition::from_batch(&gas)?;
    let point = options
        .point
        .map(|input| input.evaluate(&gas, &composition))
        .transpose()?;
    let calorimetry_point = point
        .as_ref()
        .zip(options.point_enthalpy)
        .map(|(article, enthalpy)| (article.escaped_g, article.core_share, enthalpy));
    let dsc_card = options.dsc.clone();
    let latent_budget = match options.dsc {
        Some(card) => dsc::output(
            &gas,
            slot,
            card,
            calorimetry_point,
            options.joint_latent.as_ref(),
        )?,
        None => "null".into(),
    };
    let output = format!(
        concat!(
            r#"{{"schema":"fchem.foam.v1","ok":true,"authority":"unadmitted","scope":"conditional arithmetic","#,
            r#""modeled_step":{},"bound_pu":{},"gas":{},"composition":{},"latent_budget":{},"point":{}}}"#
        ),
        modeled_step,
        bound_pu::balance_json(&input.bound, input.design_record),
        gas_json(&gas),
        composition_json(&composition, slot, composition.marginals()?),
        latent_budget,
        point.as_ref().map_or_else(|| "null".into(), point_json),
    );
    Ok(CompiledFoam {
        gas,
        dsc_card,
        joint_latent: options.joint_latent,
        selected_dsc_j_per_g_core: options.point_enthalpy,
        selected_composition: point
            .as_ref()
            .map(|point| (point.escaped_g, point.core_share)),
        composition,
        output,
    })
}

fn gas_json(gas: &FoamGasSupport) -> String {
    let retained = gas.retained_fraction();
    format!(
        concat!(
            r#"{{"water_reaction":"exhaust-limiting-reagent","loss_model":"co2-only","#,
            r#""retained_co2_fraction":{{"quantity":{},"origin":{},"source":{}}},"#,
            r#""supplied_nco":{},"nonwater_demand":{},"water_extent":{},"#,
            r#""generated_co2":{},"retained_co2":{},"escaped_co2":{},"generation_receipt":{}}}"#
        ),
        quantity(retained.bounds(), "1"),
        string(origin(retained.kind())),
        string(retained.source()),
        quantity(gas.supplied_nco_equivalents(), "eq"),
        quantity(gas.nonwater_demand_equivalents(), "eq"),
        quantity(gas.water_extent_mol(), "mol"),
        quantity(gas.generated_co2_mass_g(), "g"),
        quantity(gas.retained_co2_mass_g(), "g"),
        quantity(gas.escaped_co2_mass_g(), "g"),
        receipt_json(gas.generation_receipt())
    )
}

fn composition_json(
    composition: &FoamComposition,
    slot: Option<&str>,
    bounds: FoamEnclosure,
) -> String {
    format!(
        concat!(
            r#"{{"basis":"final-after-co2","capsule_slot":{},"feed_mass_g":{},"capsule_mass_g":{},"#,
            r#""joint_support":{{"escaped_co2_mass":{},"capsule_core_share":{},"law":null}},"#,
            r#""enclosure":{{"class":{},"method":{},"status":{},"denominator_lower_g":{},"residual_gap":"{}"}},"#,
            r#""marginals":{{"final_mass":{},"capsule_fraction":{},"core_fraction":{},"shell_fraction":{},"matrix_fraction":{}}}}}"#
        ),
        slot.map_or_else(|| "null".to_owned(), string),
        string(&composition.feed_mass_g().to_string()),
        string(&composition.capsule_mass_g().to_string()),
        quantity(composition.escaped_co2_mass_g(), "g"),
        quantity(composition.capsule_core_share(), "1"),
        string(FoamEnclosure::EXPRESSION_CLASS),
        string(FoamEnclosure::METHOD),
        string(FoamEnclosure::STATUS),
        string(&bounds.final_mass_g.lo().to_string()),
        FoamEnclosure::RESIDUAL_OPTIMIZATION_GAP,
        quantity(bounds.final_mass_g, "g"),
        quantity(bounds.capsule_fraction, "1"),
        quantity(bounds.core_fraction, "1"),
        quantity(bounds.shell_fraction, "1"),
        quantity(bounds.matrix_fraction, "1")
    )
}

fn point_json(point: &SelectedPoint) -> String {
    let value = &point.article;
    let reaction = point.reaction.map(|(input, streams)| {
        format!(
            concat!(
                r#","reaction":{{"water_demand_eq":"{}","nonwater_demand_eq":"{}","supplied_nco_eq":"{}","#,
                r#""water_extent_mol":"{}","retained_fraction":"{}","reacted_nonwater_eq":"{}","remaining_nco_eq":"{}","#,
                r#""generated_co2_g":"{}","retained_co2_g":"{}","escaped_co2_g":"{}"}}"#
            ),
            input.water_eq, input.nonwater_eq, input.nco_eq, streams.water_extent_mol,
            input.retained_fraction, streams.reacted_nonwater_equivalents, streams.remaining_nco_equivalents,
            streams.generated_co2_mass_g, streams.retained_co2_mass_g, streams.escaped_co2_mass_g
        )
    }).unwrap_or_default();
    format!(
        concat!(
            r#"{{"escaped_co2_g":"{}","capsule_core_share":"{}","final_mass_g":"{}","#,
            r#""core_mass_g":"{}","shell_mass_g":"{}","matrix_mass_g":"{}","#,
            r#""capsule_fraction":"{}","core_fraction":"{}","shell_fraction":"{}","matrix_fraction":"{}"{}}}"#
        ),
        point.escaped_g,
        point.core_share,
        value.final_mass_g,
        value.core_mass_g,
        value.shell_mass_g,
        value.matrix_mass_g,
        value.capsule_fraction,
        value.core_fraction,
        value.shell_fraction,
        value.matrix_fraction,
        reaction
    )
}

pub fn help_json() -> String {
    let flags = [
        dsc::FLAG,
        joint::FLAG,
        "--dsc-point-j-g-core H (optional measured-interval selection at --point or --reaction-point)",
        "--water-reaction exhaust-limiting-reagent (two NCO equivalents per water molecule; allocation to nonwater sites can vary)",
        "--loss-model co2-only (all capsule material is retained; escaped CO2 is the only mass lost from the batch)",
        "--retained-co2-fraction LOW HIGH KIND SOURCE (fraction of generated CO2 remaining in the article)",
        "--whole-batch-at-foam OPERATION_INDEX SOURCE (required only with --recipe: explicitly declare all feed present at the original route's single Foam step; group aliases remain unresolved and topology_verified is false)",
        "--point ESCAPED_CO2_G CAPSULE_CORE_SHARE (optional, one feasible joint composition on the declared support)",
        "--reaction-point WATER_DEMAND_EQ NONWATER_DEMAND_EQ SUPPLIED_NCO_EQ WATER_EXTENT_MOL RETAINED_CO2_FRACTION CAPSULE_CORE_SHARE (alternative to --point; select one feasible allocation and its complete gas and final article balance)",
        "--bound-pu BINDING_ARGUMENTS --design DESIGN_ARGUMENTS, or --bound-pu --recipe FILE RECIPE_BINDING_ARGUMENTS (for PCM foam use one structured PCM capsule; ordinary foam uses zero capsule mass and zero core share)",
    ];
    format!(
        r#"{{"schema":"fchem.foam.help.v1","flags":{},"bound_pu":{}}}"#,
        strings(flags.into_iter()),
        bound_pu::help_json()
    )
}
