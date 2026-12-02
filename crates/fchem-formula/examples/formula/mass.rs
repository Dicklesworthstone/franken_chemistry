use super::{Formula, Refusal, RefusalCode, Result, invalid, json_string};
use fchem_elements::mass_table::{MAX_TABLE_BYTES, MassTable, MassTableKind, TableReference};
use fchem_formula::mass::{IsotopeConvention, molar_mass};
use std::io::Read;

pub(super) fn evaluate(arguments: &[String]) -> Result<String> {
    let [formula, convention, options @ ..] = arguments else {
        return Err(invalid(
            "--mass requires FORMULA, isotope convention and table options",
        ));
    };
    let formula = Formula::parse(formula)?;
    let convention = match convention.as_str() {
        "normal-terrestrial" => IsotopeConvention::NormalTerrestrial,
        "explicit-only" => IsotopeConvention::ExplicitOnly,
        _ => return Err(invalid("specify normal-terrestrial or explicit-only")),
    };
    let (mut standard, mut nuclides) = (None, None);
    let (tables, extra) = options.as_chunks::<2>();
    if !extra.is_empty() {
        return Err(invalid("each mass table option requires a file path"));
    }
    for [flag, path] in tables {
        let (slot, kind) = match flag.as_str() {
            "--standard" => (&mut standard, MassTableKind::NormalTerrestrial),
            "--nuclides" => (&mut nuclides, MassTableKind::Nuclides),
            _ => return Err(invalid(format!("unknown mass table option {flag:?}"))),
        };
        if slot.is_some() {
            return Err(invalid("duplicate mass table option"));
        }
        let read_error = |error| {
            Refusal::new(
                RefusalCode::IsotopeConvention,
                format!("cannot read mass table {path:?}: {error}"),
                "Provide a readable mass table file.",
            )
        };
        let mut data = Vec::new();
        std::fs::File::open(path)
            .map_err(read_error)?
            .take(MAX_TABLE_BYTES as u64 + 1)
            .read_to_end(&mut data)
            .map_err(read_error)?;
        let table = MassTable::parse(&data)?;
        if table.reference().kind != kind {
            return Err(invalid("mass table header kind does not match its option"));
        }
        *slot = Some(table);
    }
    let receipt = molar_mass(&formula, convention, standard.as_ref(), nuclides.as_ref())?;
    Ok(format!(
        "{{\"schema\":\"fchem.formula-mass.v1\",\"ok\":true,\"formula\":{},\"isotope_convention\":{},\"grams_per_mole\":{{\"lo\":{},\"hi\":{}}},\"standard_table\":{},\"nuclide_table\":{},\"scope\":\"neutral formula under supplied tables and declared isotope convention\",\"authority\":\"unadmitted\",\"colour\":null,\"grants\":[]}}",
        json_string(&receipt.canonical_formula),
        json_string(receipt.convention.label()),
        json_string(&receipt.grams_per_mole.lo().to_string()),
        json_string(&receipt.grams_per_mole.hi().to_string()),
        table_json(receipt.standard_table.as_ref()),
        table_json(receipt.nuclide_table.as_ref()),
    ))
}

fn table_json(reference: Option<&TableReference>) -> String {
    reference.map_or_else(|| "null".into(), |reference| format!(
        "{{\"kind\":{},\"source\":{},\"version\":{},\"table_blake3_domain\":\"fchem.mass-table.v1\",\"table_blake3\":{}}}",
        json_string(reference.kind.label()),json_string(&reference.source),json_string(&reference.version),
        json_string(&reference.fingerprint)))
}
