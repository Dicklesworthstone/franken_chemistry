//! The recipe example's `weighed` mode, unchanged, with the recipe and the weighing record passed as text: the CLI
//! reads them from paths, which a page does not have. `report` and `weighed` are the example's own files.

#[allow(dead_code)]
#[path = "../../../crates/fchem-formulation/examples/recipe/report.rs"]
mod report;
#[path = "../../../crates/fchem-formulation/examples/recipe/weighed.rs"]
mod weighed;

/// Input: the recipe TOML, a line `%%RECORD%%`, the weighing record TOML, a line `%%ARGS%%`, then one CLI option per
/// line (`--check-command`, `--balance-point`, `1.01`, ...), exactly as the CLI takes them after the two paths.
pub fn weighed(text: &str) -> (String, u8) {
    let Some((recipe, rest)) = text.split_once("\n%%RECORD%%\n") else {
        return (report::refusal(&invalid("the input has no %%RECORD%% line")), 2);
    };
    let (record, args) = rest.split_once("\n%%ARGS%%\n").unwrap_or((rest, ""));
    let args: Vec<String> = args.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect();
    let mut options: &[String] = &args;
    let checks = weighed::Checks::take(&mut options);
    let result = weighed::Selection::parse(options, &mut std::io::empty())
        .and_then(|selection| weighed::report(recipe, record, selection, checks));
    match result {
        Ok(output) => (output, 0),
        Err(error) => (report::refusal(&error), 2),
    }
}

fn invalid(reason: &str) -> fchem_formulation::FormulationRefusal {
    fchem_formulation::FormulationRefusal::new(
        fchem_formulation::FormulationCode::Core(fchem_elements::RefusalCode::CompositionUnclosed),
        reason,
        "Send the recipe, a %%RECORD%% line, the weighing record, and optionally %%ARGS%% with one option per line.",
    )
}
