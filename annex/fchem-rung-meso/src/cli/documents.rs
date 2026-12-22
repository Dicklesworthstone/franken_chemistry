//! Bounded input documents for recipe calculations on a measured article.
use super::bound_pu::design::invalid;
use fchem_elements::Result;
use fchem_formulation::recipe::toml::MAX_DOCUMENT_BYTES;
use std::fs::File;
use std::io::Read;

fn document(path: &str, stdin: &mut impl Read) -> Result<String> {
    let mut file;
    let reader: &mut dyn Read = if path == "-" {
        stdin
    } else {
        file = File::open(path).map_err(|e| invalid(format!("cannot open {path:?}: {e}")))?;
        &mut file
    };
    let mut bytes = Vec::new();
    reader
        .take((MAX_DOCUMENT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| invalid(format!("cannot read {path:?}: {e}")))?;
    if bytes.len() > MAX_DOCUMENT_BYTES {
        return Err(invalid(format!(
            "input {path:?} exceeds {MAX_DOCUMENT_BYTES} bytes"
        )));
    }
    String::from_utf8(bytes).map_err(|e| invalid(format!("input {path:?} is not UTF-8: {e}")))
}

pub fn read_pair(recipe: &str, record: &str, stdin: &mut impl Read) -> Result<(String, String)> {
    if recipe == "-" && record == "-" {
        return Err(invalid(
            "only one of the recipe and weighing record may use standard input",
        ));
    }
    let recipe_bytes = document(recipe, stdin)?;
    let record_bytes = document(record, stdin)?;
    Ok((recipe_bytes, record_bytes))
}
