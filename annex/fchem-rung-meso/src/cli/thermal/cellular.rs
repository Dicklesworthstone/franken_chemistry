//! Standalone sourced Gibson–Ashby scaling and optional Young-modulus channels.

use super::bound_pu::design::{invalid, missing, string, strings, take};
use super::bound_pu::pu::quantity;
use super::bound_pu::{set_once, sourced};
use super::sourced_json;
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_rung_meso::cellular::{
    CORRESPONDENCE_ASSUMPTION, CellularKind, CellularModel, CellularResponse, CellularScaling,
    YoungModuli,
};

pub(super) const HELP: &[&str] = &[
    "--topology open|closed",
    "--c1 LOW HIGH KIND SOURCE (nonnegative bending coefficient)",
    "--relative-density LOW HIGH KIND SOURCE (rho_foam/rho_matrix)",
    "--max-relative-density R (positive, at most one; a domain reaching one must recover the solid across the whole parameter support)",
    "--c-face LOW HIGH KIND SOURCE (closed cells only; nonnegative face coefficient)",
    "--edge-solid-fraction LOW HIGH KIND SOURCE (closed cells only; fraction of solid in edges/struts, in [0,1])",
    "--matrix-young-storage LOW HIGH KIND SOURCE and --matrix-young-loss LOW HIGH KIND SOURCE (optional pair of nonnegative Young moduli in Pa, at the same frequency, temperature and state)",
];

pub(super) fn command(arguments: &[String]) -> Result<String> {
    let mut cursor = 0;
    let mut topology = None;
    let mut c1 = None;
    let mut c_face = None;
    let mut edge_fraction = None;
    let mut density = None;
    let mut maximum = None;
    let mut storage = None;
    let mut loss = None;
    while let Some(flag) = arguments.get(cursor) {
        cursor += 1;
        if flag == "--topology" {
            let value = &take(arguments, &mut cursor, 1, flag)?[0];
            let kind = match value.as_str() {
                "open" => CellularKind::OpenCell,
                "closed" => CellularKind::ClosedCell,
                _ => return Err(invalid("--topology must be open or closed")),
            };
            set_once(&mut topology, kind, flag)?;
            continue;
        }
        if flag == "--max-relative-density" {
            let value = &take(arguments, &mut cursor, 1, flag)?[0];
            set_once(&mut maximum, value.parse::<Rational>()?, flag)?;
            continue;
        }
        let target = match flag.as_str() {
            "--c1" => &mut c1,
            "--c-face" => &mut c_face,
            "--edge-solid-fraction" => &mut edge_fraction,
            "--relative-density" => &mut density,
            "--matrix-young-storage" => &mut storage,
            "--matrix-young-loss" => &mut loss,
            _ => return Err(invalid(format!("unknown cellular option {flag:?}"))),
        };
        set_once(
            target,
            sourced(take(arguments, &mut cursor, 4, flag)?)?,
            flag,
        )?;
    }
    let topology = topology.ok_or_else(|| missing("--topology"))?;
    let c1 = c1.ok_or_else(|| missing("--c1"))?;
    let maximum = maximum.ok_or_else(|| missing("--max-relative-density"))?;
    let model = match topology {
        CellularKind::OpenCell => {
            if c_face.is_some() || edge_fraction.is_some() {
                return Err(invalid(
                    "--c-face and --edge-solid-fraction require --topology closed",
                ));
            }
            CellularModel::open_cell(c1, maximum)?
        }
        CellularKind::ClosedCell => CellularModel::closed_cell(
            c1,
            c_face.ok_or_else(|| missing("--c-face"))?,
            edge_fraction.ok_or_else(|| missing("--edge-solid-fraction"))?,
            maximum,
        )?,
    };
    let scaling = model.evaluate(density.ok_or_else(|| missing("--relative-density"))?)?;
    let response = match (storage, loss) {
        (None, None) => None,
        (Some(storage), Some(loss)) => Some(scaling.scale_young(YoungModuli::new(storage, loss)?)?),
        (None, Some(_)) => return Err(missing("--matrix-young-storage")),
        (Some(_), None) => return Err(missing("--matrix-young-loss")),
    };
    output(&scaling, response.as_ref())
}

fn output(scaling: &CellularScaling, response: Option<&CellularResponse>) -> Result<String> {
    let model = scaling.model();
    let formula = match model.kind() {
        CellularKind::OpenCell => "C1*r^2",
        CellularKind::ClosedCell => "C1*phi^2*r^2 + Cface*(1-phi)*r",
    };
    let density_domain = RationalInterval::new(Rational::ZERO, model.max_relative_density())?;
    let assumptions = strings(
        [
            "relative density is rho_foam/rho_matrix",
            "phi is the fraction of solid in cell edges or struts; 1-phi is the face fraction",
            "independent declared parameter supports, with phi and 1-phi sharing one variable",
            "no pneumatic contribution or finite-strain constitutive prediction",
        ]
        .into_iter(),
    );
    let c_face = model
        .c_face()
        .map_or_else(|| "null".into(), |value| sourced_json(value, "1"));
    let edge_fraction = model
        .edge_solid_fraction()
        .map_or_else(|| "null".into(), |value| sourced_json(value, "1"));
    let matrix = response.map_or_else(
        || "null".into(),
        |value| {
            format!(
                r#"{{"storage":{},"loss":{}}}"#,
                sourced_json(value.matrix().storage_pa(), "Pa"),
                sourced_json(value.matrix().loss_pa(), "Pa"),
            )
        },
    );
    let young = response.map_or_else(
        || {
            r#"{"status":"absent","reason":"Supply both --matrix-young-storage and --matrix-young-loss to scale the same-condition Young-modulus channels."}"#.into()
        },
        |value| {
            format!(
                r#"{{"status":"estimated","mode":"Young","storage":{},"loss":{}}}"#,
                quantity(value.storage_pa(), "Pa"),
                quantity(value.loss_pa(), "Pa"),
            )
        },
    );
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.thermal.v1","ok":true,"operation":"cellular","authority":"unadmitted","model_status":"Estimated","grants":[],"#,
            r#""admitted":false,"permitted_use":{},"scope":"conditional Gibson-Ashby Young-modulus scaling","#,
            r#""model":{{"topology":{},"factor_formula":{},"relative_density_domain":{},"assumptions":{},"correspondence_assumption":{},"pneumatic_contribution":false,"enclosure_arithmetic":"checked rational"}},"#,
            r#""inputs":{{"c1":{},"c_face":{},"edge_solid_fraction":{},"relative_density":{},"matrix_young":{}}},"#,
            r#""relative_modulus_factor":{},"scaled_young":{}}}"#
        ),
        string(scaling.permitted_use()),
        string(model.kind().as_str()),
        string(formula),
        quantity(density_domain, "1"),
        assumptions,
        string(CORRESPONDENCE_ASSUMPTION),
        sourced_json(model.c1(), "1"),
        c_face,
        edge_fraction,
        sourced_json(scaling.relative_density(), "1"),
        matrix,
        quantity(scaling.factor(), "1"),
        young,
    ))
}
