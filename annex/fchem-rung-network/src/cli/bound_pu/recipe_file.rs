//! Read a complete recipe once and bind its original chemistry to a physical batch.

#[allow(dead_code)]
#[path = "../../../../../crates/fchem-formulation/examples/recipe/report.rs"]
mod report;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};

use fchem_elements::{Refusal, RefusalCode, Result};
use fchem_formulation::recipe::RecipePuContext;
use fchem_formulation::recipe::toml::MAX_DOCUMENT_BYTES;
use fchem_formulation::{FormulationId, RecipeDecl};

use super::design::{self, formulation_error, invalid, missing, string, strings, take};
use super::{CompiledInput, InputRoute, set_once, sourced};

fn read_document(reader: impl Read) -> Result<String> {
    let mut bytes = Vec::new();
    reader
        .take((MAX_DOCUMENT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| invalid(format!("cannot read recipe document: {error}")))?;
    if bytes.len() > MAX_DOCUMENT_BYTES {
        return Err(invalid(format!(
            "recipe document exceeds {MAX_DOCUMENT_BYTES} bytes"
        )));
    }
    String::from_utf8(bytes)
        .map_err(|error| invalid(format!("recipe document is not UTF-8: {error}")))
}

fn parse_options(arguments: &[String]) -> Result<(&str, Option<FormulationId>, RecipePuContext)> {
    design::bounded_arguments(arguments)?;
    if arguments.first().map(String::as_str) != Some("--recipe") {
        return Err(invalid("--recipe FILE must begin recipe mode"));
    }
    let mut cursor = 1;
    let path = take(arguments, &mut cursor, 1, "--recipe")?[0].as_str();
    let mut batch_mass_g = None;
    let mut residual_water_g = None;
    let mut expected = None;
    let mut inactive = BTreeMap::new();
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        match flag.as_str() {
            "--batch-g" => {
                let field = &take(arguments, &mut cursor, 1, flag)?[0];
                set_once(&mut batch_mass_g, field.parse()?, flag)?;
            }
            "--expect-formulation" => {
                let field = &take(arguments, &mut cursor, 1, flag)?[0];
                set_once(&mut expected, FormulationId::from_display(field)?, flag)?;
            }
            "--residual-water-g" => {
                set_once(
                    &mut residual_water_g,
                    sourced(take(arguments, &mut cursor, 4, flag)?)?,
                    flag,
                )?;
            }
            "--exclude" => {
                let fields = take(arguments, &mut cursor, 2, flag)?;
                if inactive
                    .insert(fields[0].clone(), fields[1].clone())
                    .is_some()
                {
                    return Err(invalid(format!(
                        "duplicate exclusion for recipe slot {:?}",
                        fields[0]
                    )));
                }
            }
            _ => {
                return Err(invalid(format!(
                    "unknown recipe binding option {flag:?}; chemistry, index and route come from the file and cannot be overridden"
                )));
            }
        }
    }
    // Validate the supplemental declarations before opening a file or consuming
    // stdin. No missing moisture declaration becomes an assumed dry batch.
    let context = RecipePuContext {
        batch_mass_g,
        residual_water_g: residual_water_g.ok_or_else(|| missing("--residual-water-g"))?,
        inactive,
    };
    // The CLI substitutes an empty path for an uncaptured recipe during
    // diagnostic retries. Report invalid options before that placeholder.
    context
        .validate_without_recipe()
        .map_err(formulation_error)?;
    if path.is_empty() {
        return Err(invalid("--recipe requires a nonempty file name or -"));
    }
    Ok((path, expected, context))
}

/// Validate `--recipe FILE` and its supplemental binding flags without opening
/// the recipe or running chemistry checks.
pub fn validate_options(arguments: &[String]) -> Result<()> {
    parse_options(arguments).map(|_| ())
}

pub(super) fn compile(arguments: &[String]) -> Result<CompiledInput> {
    let (path, expected, context) = parse_options(arguments)?;
    let text = if path == "-" {
        read_document(io::stdin().lock())?
    } else {
        let file = File::open(path)
            .map_err(|error| invalid(format!("cannot open recipe {path:?}: {error}")))?;
        read_document(file)?
    };
    let declaration = RecipeDecl::from_toml(&text).map_err(formulation_error)?;
    let result = declaration.bind_pu(&context).map_err(formulation_error)?;
    let compiled = result.compiled();
    if let Some(route) = &compiled.route {
        design::warm_steps(route)?;
    }
    if expected.is_some_and(|id| id != compiled.spec.id()) {
        return Err(Refusal::new(
            RefusalCode::CompositionUnclosed,
            "the recipe file does not match the expected formulation identity",
            "Inspect the recipe document and its ingredient revisions, then supply the intended file or its exact formulation identity.",
        ));
    }
    let candidate = compiled
        .candidate()
        .map(|candidate| {
            format!(
                "{{\"id\":{},\"formulation\":{},\"route\":{},\"architecture\":null}}",
                string(&candidate.id().display()),
                string(&compiled.spec.id().display()),
                string(
                    &compiled
                        .route
                        .as_ref()
                        .expect("candidate has a route")
                        .id()
                        .display()
                ),
            )
        })
        .unwrap_or_else(|| {
            format!(
                "{{\"id\":null,\"formulation\":{},\"route\":null,\"architecture\":null}}",
                string(&compiled.spec.id().display()),
            )
        });
    let design_record = format!(
        concat!(
            "{{\"schema\":\"fchem.design.v1\",\"ok\":true,\"authority\":\"unadmitted\",",
            "\"scope\":\"commanded recipe and original typed process\",\"colour\":null,\"grants\":[],",
            "\"input_mode\":\"recipe-file\",\"arguments\":{},\"recipe\":{},\"route\":{},\"candidate\":{},",
            "\"physical_batch\":{{\"mass_g\":{},\"grams_per_entry_unit\":{},\"weighed\":false}},",
            "\"recipe_document\":{}}}"
        ),
        strings(arguments.iter().map(String::as_str)),
        design::recipe_json(&compiled.spec)?,
        compiled
            .route
            .as_ref()
            .map(report::process_route)
            .unwrap_or_else(|| "null".into()),
        candidate,
        string(&result.batch_mass_g().to_string()),
        string(&result.scale_factor().to_string()),
        report::compiled(&text, &declaration, compiled),
    );
    Ok(CompiledInput {
        bound: result.bound().clone(),
        route: InputRoute::Recipe(compiled.route.clone()),
        design_record,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_reader_stops_before_parsing_and_refuses_invalid_utf8() {
        struct Endless {
            bytes: usize,
        }
        impl Read for Endless {
            fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
                output.fill(b' ');
                self.bytes += output.len();
                Ok(output.len())
            }
        }
        let mut endless = Endless { bytes: 0 };
        assert!(read_document(&mut endless).is_err());
        assert_eq!(endless.bytes, MAX_DOCUMENT_BYTES + 1);
        assert!(read_document(&b"\xff"[..]).is_err());
        assert_eq!(
            read_document(&b"schema = \"fchem.recipe.v1\"\n"[..]).unwrap(),
            "schema = \"fchem.recipe.v1\"\n"
        );
    }
}
