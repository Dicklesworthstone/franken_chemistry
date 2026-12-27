//! Read one polymer notation without completing a material specification (§13.4, BD-038 and BD-039).

use std::collections::BTreeMap;

use fchem_elements::codec::ContentHash;
use fchem_molgraph::{AromaticForm, Molecule, read_smiles, write_smiles};
use fchem_polymer::{RepeatUnit, SiteType, Terminal, parse_bigsmiles};

use super::polymer_error;
use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::Sources;

pub(crate) const USAGE: &str = "fchem polymer inspect bigsmiles|psmiles TEXT";

fn terminal(t: Terminal) -> String {
    match t {
        Terminal::Empty => "[]".to_owned(),
        Terminal::Site(site) => site.to_string(),
    }
}

/// Write the perceived graph, including stereo and disconnected components. Plain H can
/// disappear on perception and a branch can change the traversal. Use the writer's own
/// permutation both to restore the descriptors and to number their neighbours.
fn fragment(
    role: &str,
    molecule: &Molecule,
    sites: &BTreeMap<usize, SiteType>,
    key: [u8; 32],
) -> Outcome {
    let written = write_smiles(molecule, AromaticForm::Perceived)
        .map_err(|e| Refused::internal(format!("could not write the {role} graph: {e}")))?;
    let graph = molecule.graph();
    let mut position = vec![0; graph.vertex_count()];
    for (i, &vertex) in written.atom_order.iter().enumerate() {
        position[vertex] = i + 1;
    }
    let mut pieces = written.text.split('*');
    let mut text = pieces.next().unwrap_or_default().to_owned();
    let mut attachments = Vec::with_capacity(sites.len());
    let mismatch = || Refused::internal("the written graph lost an attachment or its bonded atom");
    for &vertex in &written.atom_order {
        let Some(site) = sites.get(&vertex) else {
            continue;
        };
        let &[(atom, _)] = graph.neighbors(vertex) else {
            return Err(mismatch());
        };
        let element = graph
            .vertex(atom)
            .and_then(|v| v.atom())
            .ok_or_else(mismatch)?;
        text.push_str(&site.to_string());
        text.push_str(pieces.next().ok_or_else(mismatch)?);
        attachments.push(format!(
            "{{\"position\":{},\"descriptor\":\"{site}\",\"partner\":\"{}\",\"atom\":{},\"element\":\"{}\"}}",
            position[vertex], site.partner(), position[atom], element.symbol()
        ));
    }
    if pieces.next().is_some() || attachments.len() != sites.len() {
        return Err(mismatch());
    }
    Ok(format!(
        "{{\"role\":\"{role}\",\"graph\":{},\"components\":{},\"site_count\":{},\"sites\":[{}],\"typed_key\":\"b3:{}\"}}",
        json::string(&text),
        graph.component_count(),
        sites.len(),
        attachments.join(","),
        ContentHash(key).to_hex()
    ))
}

fn repeat(unit: &RepeatUnit) -> Outcome {
    fragment("repeat", unit.molecule(), unit.sites(), unit.key())
}

pub(crate) fn run(args: &[String], _sources: &Sources) -> Outcome {
    let wrong = |what: String| Refused::usage(what, format!("Usage: {USAGE}"));
    if let Some(flag) = args.iter().find(|arg| arg.starts_with("--")) {
        return Err(wrong(format!("unknown option {flag}")));
    }
    let [notation, text] = args else {
        return Err(wrong(
            "give a notation and one quoted polymer string".to_owned(),
        ));
    };
    if text.len() > super::LIMIT {
        return Err(Refused::resource(
            "FCHEM-WK-BUDGET",
            "the polymer string is larger than 256 KiB",
            "Supply a single complete object or repeat unit up to 256 KiB.",
        ));
    }
    let (terminals, fragments, convention) = match notation.as_str() {
        "bigsmiles" => {
            let object = parse_bigsmiles(text).map_err(polymer_error)?;
            let terminals = format!(
                "{{\"left\":\"{}\",\"right\":\"{}\"}}",
                terminal(object.left()),
                terminal(object.right())
            );
            let mut fragments = object
                .repeat_units()
                .iter()
                .map(repeat)
                .collect::<Result<Vec<_>, _>>()?;
            for end in object.end_groups() {
                fragments.push(fragment(
                    "end",
                    end.molecule(),
                    &BTreeMap::from([end.site()]),
                    end.key(),
                )?);
            }
            (
                terminals,
                fragments,
                "[] has no outside bond. End groups include outer fragments and are listed once per typed key. With no end rows the end groups are unstated.",
            )
        }
        "psmiles" => {
            let molecule = read_smiles(text)
                .map_err(|e| Refused::typed(e.code.as_str(), e.reason, e.next_actions.join(" ")))?;
            let unit = RepeatUnit::from_psmiles(molecule).map_err(polymer_error)?;
            (
                "null".to_owned(),
                vec![repeat(&unit)?],
                "By convention the first * in the input is [<] and the second is [>]. PSMILES supplies no terminals or end groups.",
            )
        }
        _ => {
            return Err(wrong(format!(
                "unknown notation {notation:?}, use bigsmiles or psmiles"
            )));
        }
    };
    let limitations = [
        convention,
        "[$] joins [$] and [<] joins [>]. Site and atom positions count atoms and descriptors together from 1 in each displayed graph.",
        "Each typed key in JSON identifies one graph with its site types. The list gives no sequence, proportions, chain architecture, molar-mass distribution or material properties.",
    ];
    Ok(format!(
        "{{\"schema\":\"fchem.polymer-graph.v1\",\"notation\":{},\"terminals\":{terminals},\"fragments\":[{}],\"limitations\":{}}}",
        json::string(notation),
        fragments.join(","),
        json::strings(&limitations)
    ))
}
