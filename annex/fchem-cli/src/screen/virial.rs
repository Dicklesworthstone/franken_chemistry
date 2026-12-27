//! Bind a molecular graph to the original six computed dimer grids. All assets
//! are compiled into the command. No electronic-structure or fluid solver runs.

use crate::envelope::{Outcome, Refused};
use crate::json::{self, Value};
use crate::sources::Sources;
use fchem_elements::Rational;
use fchem_molgraph::read_smiles;
use fchem_rung_meso::frozen::Frozen;
use fchem_rung_meso::virial::{Curve, Order, Pair, Virial};

pub(crate) const USAGE: &str = "fchem screen virial SMILES --kelvin T";
const TOP: i128 = 5000;
const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const RESTORE: &str = "Restore the complete reviewed graph and counterpoise grids. Check the electronic calculation and its orientation rule.";
const LIMITS: [&str; 4] = [
    "Estimated for classical rigid rotors. The grids contain computed pair energies. No measured phase property enters this calculation.",
    "The core is closed below 2.4 angstroms. The potential is zero beyond 14 angstroms. Nuclear quantum effects, bond flexibility and many-body interactions are omitted.",
    "The sign check compares the primary MP2 result with radial, angular and basis controls. The spread cannot bound physical error.",
    "The Boyle temperature is the model zero of B2. It describes dilute gas behavior only. Check B2 with independent low-density pressure measurements.",
];

#[derive(Clone, Copy)]
struct Grid {
    file: Frozen,
    bytes: &'static str,
}

macro_rules! grid {
    ($path:literal,$digest:literal) => {
        Grid {
            file: Frozen {
                path: concat!("docs/delivery/BD-554/origin/frozen/", $path),
                blake3: $digest,
            },
            bytes: include_str!(concat!(
                "../../../../docs/delivery/BD-554/origin/frozen/",
                $path
            )),
        }
    };
}

struct Gas {
    formula: &'static str,
    smiles: &'static str,
    id: &'static str,
    floor: i128,
    history: &'static str,
    primary: Grid,
    basis: Grid,
    angular: Grid,
}

static GASES: [Gas; 2] = [
    Gas {
        formula: "N2",
        smiles: "N#N",
        id: "fchem:molecule:6bcd135e6954e941a14e3ef6b3280ec0928eebf1865f92a35e6cca747272a653",
        floor: 20,
        history: "N2 missed all three fluid targets (0/3).",
        primary: grid!(
            "N2/primary.cp.json",
            "601f239e0d21d2040c7335156d2364d39a5da6818b77530d39b923130e2eb77e"
        ),
        basis: grid!(
            "N2/basis.cp.json",
            "ca020f19ab4f376a6e80f085731ecc5fb8f0999d6613932b5e74aaa71c0e873d"
        ),
        angular: grid!(
            "N2/angular.cp.json",
            "2d37fde3bc9a987119d4f75ff10862d6cb5388dc588a8ad3ce306df92f33106e"
        ),
    },
    Gas {
        formula: "H2",
        smiles: "[H][H]",
        id: "fchem:molecule:81a182dd2ccbb931bcdcb4bd8454d2618d4b64e919ccb0f23419e397b2f251e3",
        floor: 8,
        history: "H2 met two fluid targets (2/3, incomplete). The boiling point lacked an eligible reference.",
        primary: grid!(
            "H2/primary.cp.json",
            "56ec35f8ca99811215fa60aef0965db38ca29b604233968b3e47c0402a7270d2"
        ),
        basis: grid!(
            "H2/basis.cp.json",
            "fe0f612b684b17b12c2f0f0026b42607c371f310fe0575de2ed019981289fead"
        ),
        angular: grid!(
            "H2/angular.cp.json",
            "b2bc891a5c5c399b1c817619419f89f40b2c254818f802056624984b7a897750"
        ),
    },
];

fn gas(smiles: &str) -> Result<&'static Gas, Refused> {
    let id = read_smiles(smiles)
        .and_then(|mol| mol.id())
        .map_err(|e| {
            Refused::typed(
                e.code.as_str(),
                format!("{smiles:?}: {}", e.reason),
                e.next_actions.join(" "),
            )
        })?
        .display();
    GASES.iter().find(|g| g.id==id).ok_or_else(||Refused::typed(
        DOMAIN,format!("no dimer calculation for the graph of {smiles:?}"),
        "Use neutral unlabelled N#N or [H][H]. Other molecules need their own counterpoise surface and independent dilute gas measurements."
    ))
}

fn request(args: &[String]) -> Result<(&'static Gas, f64), Refused> {
    let usage = |what: String| Refused::usage(what, format!("Usage: {USAGE}"));
    let mut smiles = None;
    let mut temperature = None;
    let mut rest = args.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--kelvin" if temperature.is_none() => {
                temperature = Some(
                    rest.next()
                        .ok_or_else(|| usage("--kelvin needs a temperature".to_owned()))?,
                );
            }
            "--kelvin" => return Err(usage("give --kelvin only once".to_owned())),
            flag if flag.starts_with("--") => return Err(usage(format!("unknown option {flag}"))),
            input if smiles.is_none() => smiles = Some(input),
            extra => return Err(usage(format!("{extra:?} is a second structure"))),
        }
    }
    let smiles = smiles.ok_or_else(|| usage("give one SMILES".to_owned()))?;
    let text = temperature.ok_or_else(|| usage("give --kelvin T".to_owned()))?;
    let bad = || {
        usage(format!(
            "--kelvin {text:?} needs a plain decimal temperature"
        ))
    };
    // Check the exact decimal first. Rounding to binary64 could admit a query past an endpoint.
    let exact = text.parse::<Rational>().map_err(|_| bad())?;
    let t = text.parse::<f64>().map_err(|_| bad())?;
    let target = gas(smiles)?;
    if exact < Rational::integer(target.floor) || exact > Rational::integer(TOP) {
        return Err(Refused::typed(
            DOMAIN,
            format!(
                "{text} K is outside this calculation for {}",
                target.formula
            ),
            format!(
                "Query {} to {TOP} K. Measure the low-density pressure dependence at the temperature of interest.",
                target.floor
            ),
        ));
    }
    Ok((target, t))
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(text) => text.parse::<f64>().ok().filter(|n| n.is_finite()),
        _ => None,
    }
}

struct Surface {
    radii: Vec<f64>,
    curves: Vec<Curve>,
    bond: f64,
}

impl Grid {
    fn load(self, gas: &Gas, name: &str, method: usize) -> Result<Surface, Refused> {
        self.file.check(self.bytes)?;
        let invalid = || {
            Refused::typed(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!(
                    "{} does not describe the expected {} grid for {}",
                    self.file.path, name, gas.formula
                ),
                RESTORE,
            )
        };
        let raw = Value::parse(self.bytes).map_err(|_| invalid())?;
        surface(&raw, gas, name, method).ok_or_else(invalid)
    }

    fn source(self, bond: f64) -> String {
        format!(
            r#"{{"file":{},"blake3":"b3:{}","bond_A":{bond}}}"#,
            json::string(self.file.path),
            self.file.blake3
        )
    }
}

// The digest pins the full quadrature including its angles, units and coordinates.
// Recheck graph, electronic method, method column and shape independently here so
// a swapped asset cannot quietly become a valid input for a different grid.
fn surface(raw: &Value, gas: &Gas, name: &str, method: usize) -> Option<Surface> {
    let text = |path: &str| raw.at(path).and_then(Value::as_str);
    let basis = if name == "basis" {
        "aug-cc-pvdz"
    } else {
        "aug-cc-pvtz"
    };
    let orientations = if name == "angular" { 9 } else { 24 };
    if text("schema") != Some("fchem.pair.v1")
        || text("molecule.graph.molecule_id") != Some(gas.id)
        || text("molecule.graph.canonical") != Some(gas.smiles)
        || text("molecule.graph.formula") != Some(gas.formula)
        || text("molecule.graph.admission") != Some("unadmitted")
        || text("grid") != Some(name)
        || text("basis") != Some(basis)
        || text("methods.0") != Some("DF-RHF")
        || text("methods.1") != Some("frozen-core DF-MP2")
        || text("colour") != Some("Estimated")
        || raw.get("admitted")? != &Value::Bool(false)
        || raw.get("writes_to_chemdb")? != &Value::Bool(false)
        || !raw.get("grants")?.as_array()?.is_empty()
    {
        return None;
    }
    let radii = raw
        .get("r_A")?
        .as_array()?
        .iter()
        .map(number)
        .collect::<Option<Vec<_>>>()?;
    let rows = raw.get("curves")?.as_array()?;
    let bond = number(raw.get("bond_A")?)?;
    if radii.len() != 21
        || radii.first() != Some(&2.4)
        || radii.last() != Some(&14.0)
        || rows.len() != orientations
        || !(0.7..1.8).contains(&bond)
    {
        return None;
    }
    let mut curves = Vec::with_capacity(rows.len());
    for row in rows {
        let angle = row.get("orientation")?.as_array()?;
        let energy = row.get("energies_K")?.as_array()?;
        if angle.len() != 4 || energy.len() != radii.len() {
            return None;
        }
        let energies_k = energy
            .iter()
            .map(|sample| {
                let pair = sample.as_array()?;
                if pair.len() != 2 {
                    return None;
                }
                number(pair.get(method)?)
            })
            .collect::<Option<Vec<_>>>()?;
        curves.push(Curve {
            weight: number(&angle[3])?,
            energies_k,
        });
    }
    Some(Surface {
        radii,
        curves,
        bond,
    })
}

#[derive(Clone, Copy)]
struct Answer {
    state: Virial,
    boyle: Option<f64>,
}

impl Answer {
    fn compute(surface: &Surface, order: Order, t: f64, floor: f64) -> Result<Self, Refused> {
        let pair = Pair::compile(&surface.radii, &surface.curves, order)?;
        let state = pair.at(t)?;
        let boyle = pair.boyle(floor, TOP as f64)?;
        Ok(Self { state, boyle })
    }

    fn json(self) -> String {
        let v = self.state;
        let root = self
            .boyle
            .map_or_else(|| "null".to_owned(), |k| k.to_string());
        format!(
            r#"{{"B2_cm3_mol":{},"repulsion_cm3_mol":{},"attraction_magnitude_cm3_mol":{},"Boyle_K":{root}}}"#,
            v.b2, v.repulsion, v.attraction
        )
    }

    // Leave a numerical tie at cancellation. This guard is not a physical uncertainty band.
    fn sign(self) -> i8 {
        let s = self.state;
        if s.b2.abs() <= 1e-10 * (s.repulsion + s.attraction) {
            0
        } else if s.b2 < 0.0 {
            -1
        } else {
            1
        }
    }
}

fn sign_check(issued: Answer, refined: Answer, basis: Answer, angular: Answer) -> &'static str {
    let sign = issued.sign();
    if sign == 0 || refined.sign() != sign {
        "unresolved at radial precision"
    } else if basis.sign() != sign || angular.sign() != sign {
        "sensitive to basis or orientation rule"
    } else if sign < 0 {
        "negative across MP2 controls"
    } else {
        "positive across MP2 controls"
    }
}

pub(crate) fn run(args: &[String], _sources: &Sources) -> Outcome {
    let (gas, t) = request(args)?;
    let primary = gas.primary.load(gas, "primary", 1)?;
    let basis = gas.basis.load(gas, "basis", 1)?;
    let angular = gas.angular.load(gas, "angular", 1)?;
    let hf = gas.primary.load(gas, "primary", 0)?;
    if primary.radii != basis.radii
        || primary.radii != angular.radii
        || primary.bond != angular.bond
    {
        return Err(Refused::typed(
            "FCHEM-RUNG-SOURCE-UNRESOLVED",
            "inconsistent dimer grids",
            RESTORE,
        ));
    }
    let lo = gas.floor as f64;
    let issued = Answer::compute(&primary, Order::Issued, t, lo)?;
    let radial = Answer::compute(&primary, Order::Refined, t, lo)?;
    let smaller = Answer::compute(&basis, Order::Issued, t, lo)?;
    let coarser = Answer::compute(&angular, Order::Issued, t, lo)?;
    let uncorrelated = Answer::compute(&hf, Order::Issued, t, lo)?;
    let sign = sign_check(issued, radial, smaller, coarser);
    let v = issued.state;
    let sensitivity = format!(
        r#"{{"sign":{},"mean_energy_first_B2_cm3_mol":{},"mean_energy_first_shift_cm3_mol":{}}}"#,
        json::string(sign),
        v.mean_energy_b2,
        v.mean_energy_b2 - v.b2
    );
    let sources = format!(
        r#"{{"primary":{},"basis":{},"angular":{}}}"#,
        gas.primary.source(primary.bond),
        gas.basis.source(basis.bond),
        gas.angular.source(angular.bond)
    );
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.screen-virial.v1","target":{{"smiles":{},"formula":{},"molecule_id":{}}},"T_K":{},"range_K":[{},{}],"#,
            r#""model":"rigid classical Mayer integral, counterpoise DF-MP2/aug-cc-pVTZ, 24 orientations, 16 radial nodes per interval","#,
            r#""primary":{},"sensitivity":{},"quadrature_32":{},"basis":{},"angular":{},"hf":{},"#,
            r#""grids":{},"original_fluid_screen":{},"limitations":{}}}"#,
        ),
        json::string(gas.smiles),
        json::string(gas.formula),
        json::string(gas.id),
        t,
        gas.floor,
        TOP,
        issued.json(),
        sensitivity,
        radial.json(),
        smaller.json(),
        coarser.json(),
        uncorrelated.json(),
        sources,
        json::string(gas.history),
        json::strings(&LIMITS)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiled_bytes_match_identity_method_and_grid() {
        for (i, g) in GASES.iter().enumerate() {
            assert_eq!(
                gas(g.smiles)
                    .unwrap_or_else(|_| panic!("graph {}", g.formula))
                    .id,
                g.id
            );
            let other = &GASES[1 - i];
            for (grid, name) in [
                (g.primary, "primary"),
                (g.basis, "basis"),
                (g.angular, "angular"),
            ] {
                assert!(grid.load(g, name, 1).is_ok());
                assert!(grid.load(other, name, 1).is_err());
                assert!(grid.load(g, "swapped", 1).is_err());
                assert!(grid.load(g, name, 2).is_err());
                let mut wrong = grid;
                wrong.bytes = other.primary.bytes;
                assert_eq!(
                    wrong.load(other, "primary", 1).err().unwrap().code,
                    "FCHEM-RUNG-SOURCE-UNRESOLVED"
                );
                let changed = grid.bytes.replacen("DF-MP2", "DF-MP3", 1);
                assert!(grid.file.check(&changed).is_err());
                let raw = Value::parse(&changed).unwrap();
                assert!(surface(&raw, g, name, 1).is_none());
            }
        }
    }
}
