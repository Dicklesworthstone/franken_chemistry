//! Stable JSON over the actual compiled recipe, with exact endpoints as strings.

use fchem_formulation::formulation::SemanticValue;
use fchem_formulation::route::{
    EnvironmentProfile, FilmState, Interpolation, Operation, ProcessRoute, RouteInputs,
    StreamAction, Trajectory,
};
use fchem_formulation::{
    AcidConvention, AmountDecl, BasisDecl, CompiledRecipe, Conversion, ConversionReceipt,
    FormulationRefusal, IngredientRef, InputKind, PuBalance, QuantityInput, Rational,
    RationalInterval, RecipeDecl,
};

pub(super) fn string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch.is_control() || ch == '\u{2028}' || ch == '\u{2029}' => {
                out.push_str(&format!("\\u{:04x}", u32::from(ch)))
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn strings<'a>(values: impl IntoIterator<Item = &'a str>) -> String {
    format!(
        "[{}]",
        values.into_iter().map(string).collect::<Vec<_>>().join(",")
    )
}

fn optional(value: Option<&str>) -> String {
    value.map(string).unwrap_or_else(|| "null".to_owned())
}

pub(super) fn rational(value: Rational) -> String {
    string(&value.to_string())
}

pub(super) fn quantity(value: RationalInterval, unit: &str) -> String {
    format!(
        "{{\"lo\":{},\"hi\":{},\"unit\":{}}}",
        rational(value.lo()),
        rational(value.hi()),
        string(unit)
    )
}

fn input(value: &QuantityInput, unit: &str) -> String {
    let origin = match value.kind() {
        InputKind::Command => "command",
        InputKind::Specification => "declared specification",
        InputKind::Measurement => "measurement",
        InputKind::Illustrative => "illustrative",
        InputKind::Derived => "derived calculation",
    };
    format!(
        "{{\"quantity\":{},\"nominal\":{},\"origin\":{},\"source\":{}}}",
        quantity(value.bounds(), unit),
        value
            .nominal()
            .map(rational)
            .unwrap_or_else(|| "null".into()),
        string(origin),
        string(value.source())
    )
}

fn receipt(value: &ConversionReceipt) -> String {
    let convention = &value.convention;
    let inputs = value
        .inputs
        .iter()
        .map(|v| {
            format!(
                "{{\"name\":{},\"input\":{}}}",
                string(&v.name),
                input(&v.value, v.unit.symbol())
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"operation\":{},\"admitted\":false,\"convention\":{{\"id\":{},\"blake3\":{},\"source\":{},\"applicability\":{},\"status\":{},\"atomic_weight_pack_blake3\":{},\"applicability_predicate\":{}}},\"inputs\":[{}],\"output\":{}}}",
        string(value.operation),
        string(convention.id),
        string(&convention.content_blake3),
        string(convention.source),
        string(convention.applicability),
        string(convention.status),
        string(convention.atomic_weight_pack_blake3),
        string(convention.applicability_predicate),
        inputs,
        quantity(value.output, value.output_unit.symbol())
    )
}

fn receipts(values: &[ConversionReceipt]) -> String {
    format!(
        "[{}]",
        values.iter().map(receipt).collect::<Vec<_>>().join(",")
    )
}

fn balance(value: &PuBalance) -> String {
    let quantities = [
        ("hydroxyl_equivalents", value.hydroxyl_equivalents, "eq"),
        ("water_equivalents", value.water_equivalents, "eq"),
        ("additional_equivalents", value.additional_equivalents, "eq"),
        ("acid_equivalents", value.acid_equivalents, "eq"),
        (
            "total_active_h_equivalents",
            value.total_active_h_equivalents,
            "eq",
        ),
        (
            "required_nco_equivalents",
            value.required_nco_equivalents,
            "eq",
        ),
        ("nco_equivalent_weight", value.nco_equivalent_weight, "g/eq"),
        (
            "required_isocyanate_mass",
            value.required_isocyanate_mass_g,
            "g",
        ),
    ]
    .into_iter()
    .map(|(name, value, unit)| format!("{}:{}", string(name), quantity(value, unit)))
    .collect::<Vec<_>>()
    .join(",");
    let acids = match value.acid_convention {
        AcidConvention::CountActiveHydrogen => "count_active_hydrogen",
        AcidConvention::ExcludeDeclared => "excluded_declared",
    };
    format!(
        "{{\"acid_convention\":{},\"quantities\":{{{}}},\"receipts\":{}}}",
        string(acids),
        quantities,
        receipts(&value.receipts)
    )
}

fn conversion(value: Option<&Conversion>) -> String {
    value
        .map(|v| {
            format!(
                "{{\"quantity\":{},\"receipt\":{}}}",
                quantity(v.value, v.receipt.output_unit.symbol()),
                receipt(&v.receipt)
            )
        })
        .unwrap_or_else(|| "null".into())
}

fn basis(value: &BasisDecl) -> String {
    match value {
        BasisDecl::MassGrams => "{\"kind\":\"mass_g\",\"amount_unit\":\"g\",\"calculation_reference\":\"declared gram batch\"}".into(),
        BasisDecl::MassFraction => "{\"kind\":\"mass_fraction\",\"amount_unit\":\"1\",\"calculation_reference\":\"one gram reference batch for any stoichiometry; no physical batch size inferred\"}".into(),
        BasisDecl::Pphp { reference } => format!(
            "{{\"kind\":\"pphp\",\"amount_unit\":\"pphp\",\"reference_slots\":{},\"calculation_reference\":\"100 g of the declared polyol reference slots\"}}",
            strings(reference.iter().map(String::as_str))
        ),
    }
}

fn ingredient(value: &IngredientRef) -> String {
    let specification = match value {
        IngredientRef::OpaqueGrade(grade) => format!(
            "{{\"grade\":{},\"supplier\":{},\"document_blake3\":{},\"revision\":{},\"tier\":{}}}",
            string(grade.grade()),
            optional(grade.supplier().name()),
            string(&grade.spec().doc_hash().to_hex()),
            string(grade.spec().revision()),
            string(grade.spec().tier().display_name())
        ),
        _ => "null".into(),
    };
    let reference = match value {
        IngredientRef::Molecule(id) => string(&id.to_string()),
        IngredientRef::Polymer(id) => string(&id.display()),
        _ => "null".into(),
    };
    let subassembly = match value {
        IngredientRef::PcmSubassembly {
            core,
            shell,
            core_mass_fraction,
        } => format!(
            "{{\"core\":{},\"shell\":{},\"core_mass_fraction\":{}}}",
            ingredient(core),
            ingredient(shell),
            quantity(*core_mass_fraction, "1")
        ),
        _ => "null".into(),
    };
    format!(
        "{{\"id\":{},\"kind\":{},\"reference\":{},\"specification\":{},\"subassembly\":{}}}",
        string(&value.id().display()),
        string(value.case()),
        reference,
        specification,
        subassembly
    )
}

fn trajectory(value: &Trajectory, unit: &str) -> String {
    let segments = value
        .segments()
        .iter()
        .map(|s| {
            format!(
                "{{\"duration_s\":{},\"start\":{},\"end\":{}}}",
                rational(s.duration_s),
                rational(s.start),
                rational(s.end)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("{{\"unit\":{},\"segments\":[{}]}}", string(unit), segments)
}

fn operation(value: &Operation) -> String {
    match value {
        Operation::Mix { label, inputs } => format!(
            "{{\"kind\":\"mix\",\"label\":{},\"inputs\":{}}}",
            string(label),
            strings(inputs.iter().map(String::as_str))
        ),
        Operation::Apply {
            label,
            thickness_um,
            film,
        } => format!(
            "{{\"kind\":\"apply\",\"label\":{},\"thickness_um\":{},\"film_state\":{}}}",
            string(label),
            rational(*thickness_um),
            string(match film {
                FilmState::Wet => "wet",
                FilmState::Dry => "dry",
            })
        ),
        Operation::Cure {
            label,
            temperature,
            humidity,
        }
        | Operation::PostCure {
            label,
            temperature,
            humidity,
        } => format!(
            "{{\"kind\":{},\"label\":{},\"temperature\":{},\"relative_humidity\":{}}}",
            string(if matches!(value, Operation::Cure { .. }) {
                "cure"
            } else {
                "post_cure"
            }),
            string(label),
            trajectory(temperature, "K"),
            humidity
                .as_ref()
                .map(|v| trajectory(v, "1"))
                .unwrap_or_else(|| "null".into())
        ),
        Operation::Foam { label } => format!("{{\"kind\":\"foam\",\"label\":{}}}", string(label)),
        Operation::Cut { label } => format!("{{\"kind\":\"cut\",\"label\":{}}}", string(label)),
        Operation::OnStream { stream, action } => format!(
            "{{\"kind\":\"on_stream\",\"stream\":{},\"action\":{}}}",
            string(stream),
            stream_action(action),
        ),
        Operation::Split {
            label,
            input,
            output_mass_fractions,
        } => format!(
            "{{\"kind\":\"split\",\"label\":{},\"input\":{},\"output_mass_fractions\":{{{}}}}}",
            string(label),
            string(input),
            output_mass_fractions
                .iter()
                .map(|(name, value)| { format!("{}:{}", string(name), rational(*value)) })
                .collect::<Vec<_>>()
                .join(","),
        ),
        Operation::Merge {
            label,
            inputs,
            output,
        } => format!(
            "{{\"kind\":\"merge\",\"label\":{},\"inputs\":{},\"output\":{}}}",
            string(label),
            strings(inputs.iter().map(String::as_str)),
            string(output),
        ),
    }
}

fn environment(value: &EnvironmentProfile) -> String {
    format!(
        "{{\"interpolation\":{},\"duration_s\":{},\"knots\":[{}]}}",
        string(match value.interpolation() {
            Interpolation::Linear => "linear",
            Interpolation::Previous => "previous",
        }),
        rational(value.duration_s()),
        value
            .knots()
            .iter()
            .map(|knot| format!(
                "{{\"time_s\":{},\"temperature_k\":{},\"relative_humidity\":{}}}",
                rational(knot.time_s),
                rational(knot.temperature_k),
                rational(knot.relative_humidity),
            ))
            .collect::<Vec<_>>()
            .join(","),
    )
}

fn stream_action(value: &StreamAction) -> String {
    match value {
        StreamAction::Mix {
            label,
            duration_s,
            speed_rpm,
        } => format!(
            "{{\"kind\":\"mix\",\"label\":{},\"duration_s\":{},\"speed_rpm\":{}}}",
            string(label),
            rational(*duration_s),
            rational(*speed_rpm),
        ),
        StreamAction::Apply {
            label,
            thickness_um,
            film,
        } => format!(
            "{{\"kind\":\"apply\",\"label\":{},\"thickness_um\":{},\"film_state\":{}}}",
            string(label),
            rational(*thickness_um),
            string(if *film == FilmState::Wet {
                "wet"
            } else {
                "dry"
            }),
        ),
        StreamAction::Cure {
            label,
            environment: profile,
        }
        | StreamAction::PostCure {
            label,
            environment: profile,
        } => format!(
            "{{\"kind\":{},\"label\":{},\"environment\":{}}}",
            string(if matches!(value, StreamAction::Cure { .. }) {
                "cure"
            } else {
                "post_cure"
            }),
            string(label),
            environment(profile),
        ),
        StreamAction::Foam {
            label,
            duration_s,
            pressure_pa,
        } => format!(
            "{{\"kind\":\"foam\",\"label\":{},\"duration_s\":{},\"pressure_pa\":{}}}",
            string(label),
            rational(*duration_s),
            rational(*pressure_pa),
        ),
        StreamAction::Cut {
            label,
            dimensions_mm,
        } => format!(
            "{{\"kind\":\"cut\",\"label\":{},\"dimensions_mm\":[{}]}}",
            string(label),
            dimensions_mm
                .iter()
                .map(|value| rational(*value))
                .collect::<Vec<_>>()
                .join(","),
        ),
    }
}

/// Serialize the original typed route without translating its commands or identity.
pub(crate) fn process_route(value: &ProcessRoute) -> String {
    let inputs = match value.inputs() {
        None => "null".into(),
        Some(RouteInputs::WholeFeed { stream }) => {
            format!("{{\"kind\":\"whole_feed\",\"stream\":{}}}", string(stream))
        }
        Some(RouteInputs::Packages { streams }) => format!(
            "{{\"kind\":\"packages\",\"streams\":{{{}}}}}",
            streams
                .iter()
                .map(|(stream, package)| { format!("{}:{}", string(stream), string(package)) })
                .collect::<Vec<_>>()
                .join(","),
        ),
    };
    format!(
        "{{\"id\":{},\"operation_count\":{},\"operations\":[{}],\"input_binding\":{},\"final_streams\":{}}}",
        string(&value.id().display()),
        value.ops().len(),
        value
            .ops()
            .iter()
            .map(operation)
            .collect::<Vec<_>>()
            .join(","),
        inputs,
        value
            .final_streams()
            .map(|streams| strings(streams.iter().map(String::as_str)))
            .unwrap_or_else(|| "null".into()),
    )
}

pub fn compiled(text: &str, declared: &RecipeDecl, value: &CompiledRecipe) -> String {
    let amount_unit = match value.spec.entry_basis() {
        BasisDecl::MassGrams => "g",
        BasisDecl::MassFraction => "1",
        BasisDecl::Pphp { .. } => "pphp",
    };
    let slots = value.spec.slots().iter().map(|(name, slot)| {
        let mode = declared.slots.iter().find(|d| &d.name == name).map(|d| match d.amount {
            AmountDecl::FromIndex => "from_index_at_labelled_nominals",
            AmountDecl::Exact(_) => "exact_command",
        }).unwrap_or("exact_command");
        let kinds = value.cards.get(name).map(|card| card.kinds().iter().map(|kind| {
            let (name, quantity, unit) = match kind {
                SemanticValue::OhNumber(v) => ("oh_number", v.input(), "mg KOH/g"),
                SemanticValue::AcidNumber(v) => ("acid_number", v.input(), "mg KOH/g"),
                SemanticValue::NcoContent(v) => ("nco_pct", v.input(), "mass %"),
                SemanticValue::EquivalentWeight(v) => ("equivalent_weight", v.input(), "g/eq"),
                SemanticValue::Density(v) => ("density", v.input(), "g/cm^3"),
            };
            let temperature = if let SemanticValue::Density(v) = kind {
                format!(",\"temperature_k\":{}", rational(v.temperature_k()))
            } else { String::new() };
            format!("{{\"kind\":{},\"input\":{}{}}}", string(name), input(quantity, unit), temperature)
        }).collect::<Vec<_>>().join(",")).unwrap_or_default();
        let core = value.core_fractions.get(name).map(|v| input(v.input(), "1")).unwrap_or_else(|| "null".into());
        format!(
            "{{\"name\":{},\"ingredient\":{},\"role\":{},\"package\":{},\"stage\":{},\"volatile\":{},\"commanded_amount\":{{\"value\":{},\"unit\":{},\"mode\":{}}},\"datasheet_inputs\":[{}],\"capsule_core_fraction\":{}}}",
            string(name), ingredient(slot.ingredient()), string(slot.role().name()), optional(slot.package()),
            optional(slot.stage()), slot.volatile(), rational(value.spec.amounts()[name]), string(amount_unit), string(mode), kinds, core
        )
    }).collect::<Vec<_>>().join(",");
    let bases = value
        .spec
        .derived()
        .iter()
        .map(|(name, simplex)| {
            let fractions = simplex
                .fractions()
                .iter()
                .map(|(slot, v)| format!("{}:{}", string(slot), rational(*v)))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{}:{{\"total\":{},\"amount_unit\":{},\"fractions\":{{{}}}}}",
                string(name),
                value
                    .spec
                    .basis_total(name)
                    .map(rational)
                    .unwrap_or_else(|| "null".into()),
                string(amount_unit),
                fractions
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let steps = value
        .spec
        .steps()
        .iter()
        .map(|s| {
            format!(
                "{{\"basis\":{},\"members\":{},\"total\":{},\"relation\":{}}}",
                string(&s.basis),
                strings(s.members.iter().map(String::as_str)),
                rational(s.total),
                string(s.relation)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let route = value
        .route
        .as_ref()
        .map(process_route)
        .unwrap_or_else(|| "null".into());
    let candidate = value
        .candidate()
        .map(|c| string(&c.id().display()))
        .unwrap_or_else(|| "null".into());
    let target = value
        .target_index
        .map(|t| {
            format!(
                "{{\"value\":{},\"count_water\":{},\"count_amines\":{},\"count_acids\":{}}}",
                rational(t.value.value()),
                t.count_water
                    .map(|b| b.to_string())
                    .unwrap_or_else(|| "null".into()),
                t.count_amines
                    .map(|b| b.to_string())
                    .unwrap_or_else(|| "null".into()),
                t.count_acids
            )
        })
        .unwrap_or_else(|| "null".into());
    format!(
        "{{\"schema\":\"fchem.recipe.report.v1\",\"ok\":true,\"origin\":\"computed\",\"scope\":\"conditional arithmetic\",\"authority\":\"unadmitted\",\"admitted\":false,\"input\":{{\"schema\":\"fchem.recipe.v1\",\"document_blake3\":{},\"source_documents_verified\":false}},\"formulation_id\":{},\"entry_basis\":{},\"slots\":[{}],\"bases\":{{{}}},\"basis_steps\":[{}],\"route\":{},\"candidate_design_id\":{},\"target_index\":{},\"balance_nominal\":{},\"balance_range\":{},\"achieved_index_nominal\":{},\"achieved_index_range\":{},\"compilation_receipts\":{}}}",
        string(&fchem_elements::codec::document_hash(text).to_hex()),
        string(&value.spec.id().display()),
        basis(value.spec.entry_basis()),
        slots,
        bases,
        steps,
        route,
        candidate,
        target,
        value
            .balance_nominal
            .as_ref()
            .map(balance)
            .unwrap_or_else(|| "null".into()),
        value
            .balance_range
            .as_ref()
            .map(balance)
            .unwrap_or_else(|| "null".into()),
        conversion(value.achieved_index_nominal.as_ref()),
        conversion(value.achieved_index_range.as_ref()),
        receipts(value.spec.receipts())
    )
}

pub fn refusal(error: &FormulationRefusal) -> String {
    format!(
        "{{\"schema\":\"fchem.refusal.v1\",\"ok\":false,\"code\":{},\"reason\":{},\"next_actions\":{},\"needed\":{}}}",
        string(error.code.as_str()),
        string(&error.reason),
        strings(error.next_actions.iter().map(String::as_str)),
        strings(error.needed.iter().map(String::as_str))
    )
}

pub fn help() -> String {
    format!(
        "{{\"schema\":\"fchem.recipe.help.v1\",\"usage\":{}}}",
        strings([
            "cargo run --locked -p fchem-formulation --example recipe -- RECIPE.toml",
            "cargo run --locked -p fchem-formulation --example recipe -- weighed RECIPE.toml WEIGHING.toml",
            "Use --check-command immediately after WEIGHING.toml to test all programmed feed masses under one shared calibration. The witness shows a possible weighing only. An incompatible result is a successful check.",
            "Use --check-co2 with [pu] and [article] to bound loss beyond water-derived CO2. A zero lower bound is inconclusive. Both checks may appear once before a selection.",
            "Optional after the weighing and checks: --balance-point SCALE OFFSET_G SOURCE --feed-reading SLOT INDICATED_G ... [--article-reading INDICATED_G]",
            "Place --save-point NEW_FILE before --balance-point to store a single selection. Use --replay-point FILE with the same recipe and weighing to recompute it, optionally with fresh checks. A saved point has no sample counts.",
            "For a counted sample, use --empirical SOURCE followed by 1 to 64 repetitions of --count N --balance-point SCALE OFFSET_G LABEL and all readings. Use distinct labels and positive counts. The sample covers these observations only.",
            "Place --save-sample NEW_FILE before --empirical to save the counted readings without overwriting a file. Use --replay-sample FILE instead of a selection to recompute the report with the original recipe and weighing bytes. Checks are optional on either run.",
            "Supply one exact indication for every slot and one for the article only when present. SOURCE labels the selection. The conditional balance_point shares one calibration and leaves the original projections intact. No probability law is inferred.",
            "The weighed command accepts a fchem.weighing.v1 batch document and returns joint-calibration feed fraction projections. Either path may be - for stdin. To also enclose the achieved PU index, add a [pu] table with residual_water_g, residual_water_source and a [pu.inactive] table mapping nonreactive slots to exclusion rationales.",
            "For sourced partial retention add [article.partial_retention.SLOT] with quoted fraction and source fields. The fixed fraction lies in [0,1], is conditional, and cannot overlap [article.retained]. Reports separate retained mass, assigned outgoing mass, and unassigned loss under the shared calibration.",
            "Only one input may be - for standard input. Each UTF-8 document is limited to 256 KiB and a binary replay to 2 MiB.",
            "Input: the strict fchem.recipe.v1 TOML subset. Quoted exact amounts, explicit water accounting, labelled nominal values and full datasheet ranges.",
            "Output: one fchem.recipe.report.v1 JSON line with exact rational strings, ingredient/formulation/route/candidate identities, commanded bases, nominal and range balances, achieved index and conversion receipts.",
            "The document hash identifies the submitted bytes. Source document hashes are retained declarations; this command does not acquire or verify supplier documents.",
            "Calculated values remain unadmitted conditional arithmetic. A nominal does not replace its datasheet range; no measured batch property or performance claim is produced.",
            "Exit 0: success or help. Exit 2: typed refusal with repair actions.",
        ])
    )
}
