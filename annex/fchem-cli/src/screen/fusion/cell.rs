//! Cell spectra use the same graph, source and pressure conventions as molar inputs.
use super::{Request, crystals, fields, invalid, number, series, shown};
use crate::envelope::{Outcome, Refused};
use crate::json::{self, Value};
use fchem_rung_meso::fusion::{
    MAX_TEMPERATURES,
    cell::{Cell, MAX_STATES, State},
};
use fchem_rung_network::digits;

pub(super) const LAYOUT: &str = "Use the finite-cell format in annex/fchem-cli/examples/inputs/levels.json. Give a common molecules_per_cell and one array per phase with energy_eV, volume_A3 and positive integer degeneracy.";
const LIMITS: [&str; 3] = [
    "The graph identifies a substance. The supplied finite cells must cover every relevant phase on one energy reference and counting measure. Their energies, volumes and counts are held fixed.",
    "Fusion heat and volume are liquid minus solid per mole of molecules at the last transition. Earlier transitions are excluded. No phase identity or bulk convergence is established.",
    "Each pressure slope is local to one crystal at the stated pressure. Tied crystals can have different slopes. Do not extrapolate these slopes to other pressures.",
];

fn count(v: &Value) -> Result<u64, Refused> {
    if let Value::Number(n) = v
        && let Ok(count) = n.parse::<u64>()
        && count != 0
    {
        return Ok(count);
    }
    Err(invalid(
        "supply positive integers for molecules_per_cell and degeneracy",
    ))
}

fn spectrum(v: &Value) -> Result<Vec<State>, Refused> {
    let rows = v
        .as_array()
        .filter(|a| (1..=MAX_STATES).contains(&a.len()))
        .ok_or_else(|| invalid("supply 1 to 1024 states in each phase array"))?;
    rows.iter()
        .map(|row| {
            let [e, v, n] = fields(row, ["energy_eV", "volume_A3", "degeneracy"])?;
            Ok(State {
                energy_ev: number(e)?,
                volume_a3: number(v)?,
                degeneracy: count(n)?,
            })
        })
        .collect()
}

pub(super) fn read(record: &Value) -> Result<Cell, Refused> {
    let [p, t, n, l, s] = fields(
        record,
        [
            "pressure_Pa",
            "grid_K",
            "molecules_per_cell",
            "liquid",
            "crystals",
        ],
    )?;
    Ok(Cell {
        pressure_pa: number(p)?,
        grid_k: series(t, MAX_TEMPERATURES, number)?,
        molecules_per_cell: u32::try_from(count(n)?)
            .map_err(|_| invalid("too many molecules in a cell"))?,
        liquid: spectrum(l)?,
        crystals: crystals(s, spectrum)?,
    })
}

pub(super) fn answer(req: Request<'_>, smiles: &str, id: &str, p: &Cell) -> Outcome {
    let result = p.fusion()?;
    let possible = result
        .possible_last
        .iter()
        .map(|v| {
            format!(
                concat!(
                    r#"{{"crystal":{},"tm_K":{},"fusion_J_mol":{},"#,
                    r#""delta_V_cm3_mol":{},"dTm_dP_K_MPa":{}}}"#
                ),
                json::string(&v.crystal),
                shown(v.tm_k),
                shown(v.heat_j_mol),
                shown(v.volume_cm3_mol),
                shown(v.slope_k_mpa)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.screen-cell-fusion.v1","target":{{"smiles":{},"molecule_id":{}}},"origin":{},"source":{},"#,
            r#""pressure_Pa":"{}","grid_K":{},"molecules_per_cell":{},"tm_K":{},"fusion_J_mol":{},"#,
            r#""possible_last":[{}],"earlier":{},"limits":{}}}"#
        ),
        json::string(smiles),
        json::string(id),
        json::string(req.origin),
        json::string(req.source),
        digits(p.pressure_pa),
        json::strings(&p.grid_k.iter().copied().map(digits).collect::<Vec<_>>()),
        p.molecules_per_cell,
        shown(result.tm_k),
        shown(result.heat_j_mol),
        possible,
        json::strings(&result.earlier),
        json::strings(&LIMITS)
    ))
}
