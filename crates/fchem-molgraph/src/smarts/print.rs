//! Deterministic SMARTS subset printer (`parse -> print -> parse` round-trip, BD-182.01).

use super::{
    AtomExpr, AtomPrimitive, BondExpr, BondPrimitive, ElementAromaticity, QueryBond, SmartsPattern,
};
use crate::graph::Chirality;
use fchem_formula::Element;
use std::collections::BTreeMap;
use std::fmt::Write as _;

pub(crate) fn print_smarts(pattern: &SmartsPattern) -> String {
    let n = pattern.atom_count();
    let mut children: Vec<Vec<(usize, &BondExpr)>> = vec![Vec::new(); n];
    let mut ring_edges: Vec<Vec<(usize, usize, &BondExpr)>> = vec![Vec::new(); n];
    let mut roots: Vec<usize> = Vec::new();

    for (idx, atom) in pattern.atoms().iter().enumerate() {
        if atom.tree_parent.is_none() {
            roots.push(idx);
        }
    }

    // Partition bonds into parse-tree edges and ring-closure edges, indexing ring closures
    // deterministically by edge index.
    let mut ring_bond_ids: Vec<(usize, &QueryBond)> = Vec::new();
    for (edge_idx, bond) in pattern.bonds().iter().enumerate() {
        let is_tree_ab = pattern.atoms()[bond.b].tree_parent == Some(bond.a);
        let is_tree_ba = pattern.atoms()[bond.a].tree_parent == Some(bond.b);
        if is_tree_ab {
            children[bond.a].push((bond.b, &bond.expr));
        } else if is_tree_ba {
            children[bond.b].push((bond.a, &bond.expr));
        } else {
            ring_bond_ids.push((edge_idx, bond));
        }
    }
    for ch in &mut children {
        ch.sort_by_key(|&(child, _)| child);
    }

    // Order each atom's ring closures by the atom's SMARTS stereo_slots position (so chiral
    // patterns preserve exact tetrahedral ligand ordering on round-trip!), falling back to
    // partner index.
    for &(edge_idx, bond) in &ring_bond_ids {
        ring_edges[bond.a].push((bond.b, edge_idx, &bond.expr));
        ring_edges[bond.b].push((bond.a, edge_idx, &bond.expr));
    }
    for (atom_idx, rings) in ring_edges.iter_mut().enumerate() {
        let slots = &pattern.atoms()[atom_idx].stereo_slots;
        rings.sort_by_key(|&(other, _, _)| {
            let pos = slots
                .iter()
                .position(|l| matches!(l, super::QueryLigand::Atom(v) if *v == other))
                .unwrap_or(usize::MAX);
            (pos, other)
        });
    }

    let mut out = String::new();
    let mut free_digits: [bool; 10] = [true; 10];
    free_digits[0] = false;
    let mut active_edge_digit: BTreeMap<usize, usize> = BTreeMap::new();

    for (comp_i, &root) in roots.iter().enumerate() {
        if comp_i > 0 {
            out.push('.');
        }
        emit_dfs(
            root,
            pattern,
            &children,
            &ring_edges,
            &mut free_digits,
            &mut active_edge_digit,
            &mut out,
        );
    }
    out
}

fn emit_dfs(
    atom_idx: usize,
    pattern: &SmartsPattern,
    children: &[Vec<(usize, &BondExpr)>],
    ring_edges: &[Vec<(usize, usize, &BondExpr)>],
    free_digits: &mut [bool; 10],
    active_edge_digit: &mut BTreeMap<usize, usize>,
    out: &mut String,
) {
    out.push('[');
    write_atom_expr(&pattern.atoms()[atom_idx].expr, out);
    out.push(']');

    // Emit ring closures and tree children in `stereo_slots` order so chiral patterns
    // with interleaved ring closures and branches preserve exact tetrahedral ligand order.
    let ch = &children[atom_idx];
    let rings = &ring_edges[atom_idx];
    let slots = &pattern.atoms()[atom_idx].stereo_slots;

    #[derive(Clone, Copy)]
    enum OutItem<'a> {
        Ring(usize, &'a BondExpr),
        Child(usize, &'a BondExpr),
    }

    let mut items: Vec<(usize, usize, OutItem<'_>)> = Vec::with_capacity(ch.len() + rings.len());
    for &(other, edge_idx, bond_expr) in rings {
        let pos = slots
            .iter()
            .position(|l| matches!(l, super::QueryLigand::Atom(v) if *v == other))
            .unwrap_or(usize::MAX);
        items.push((pos, other, OutItem::Ring(edge_idx, bond_expr)));
    }
    for &(child, bond_expr) in ch {
        let pos = slots
            .iter()
            .position(|l| matches!(l, super::QueryLigand::Atom(v) if *v == child))
            .unwrap_or(usize::MAX);
        items.push((pos, child, OutItem::Child(child, bond_expr)));
    }
    items.sort_by_key(|&(pos, key, _)| (pos, key));

    let last_child_pos = items
        .iter()
        .rposition(|(_, _, it)| matches!(it, OutItem::Child(_, _)));

    for (idx, &(_, _, item)) in items.iter().enumerate() {
        match item {
            OutItem::Ring(edge_idx, bond_expr) => {
                if let Some(digit) = active_edge_digit.remove(&edge_idx) {
                    let _ = write!(out, "{digit}");
                    free_digits[digit] = true;
                } else {
                    let digit = (1..=9)
                        .find(|&d| free_digits[d])
                        .expect("parsed pattern had <= 9 simultaneous open rings");
                    free_digits[digit] = false;
                    active_edge_digit.insert(edge_idx, digit);
                    write_bond_expr(bond_expr, out);
                    let _ = write!(out, "{digit}");
                }
            }
            OutItem::Child(child, bond_expr) => {
                // Only omit parentheses on the very last outgoing item if no ring closure
                // follows it on the same parent atom!
                let is_trailing_main = Some(idx) == last_child_pos && idx + 1 == items.len();
                if !is_trailing_main {
                    out.push('(');
                }
                write_bond_expr(bond_expr, out);
                emit_dfs(
                    child,
                    pattern,
                    children,
                    ring_edges,
                    free_digits,
                    active_edge_digit,
                    out,
                );
                if !is_trailing_main {
                    out.push(')');
                }
            }
        }
    }
}

fn write_bond_expr(expr: &BondExpr, out: &mut String) {
    match expr {
        BondExpr::Implicit => {}
        BondExpr::Prim(p) => out.push(bond_prim_char(*p)),
        BondExpr::Not(inner) => {
            out.push('!');
            write_bond_expr(inner, out);
        }
        BondExpr::AndHigh(items) => {
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push('&');
                }
                write_bond_expr(item, out);
            }
        }
        BondExpr::Or(items) => {
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_bond_expr(item, out);
            }
        }
        BondExpr::AndLow(items) => {
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(';');
                }
                write_bond_expr(item, out);
            }
        }
    }
}

fn bond_prim_char(prim: BondPrimitive) -> char {
    match prim {
        BondPrimitive::Single => '-',
        BondPrimitive::Double => '=',
        BondPrimitive::Triple => '#',
        BondPrimitive::Quadruple => '$',
        BondPrimitive::Aromatic => ':',
        BondPrimitive::Any => '~',
        BondPrimitive::Ring => '@',
    }
}

fn write_atom_expr(expr: &AtomExpr, out: &mut String) {
    match expr {
        AtomExpr::Prim(p) => write_atom_prim(p, out),
        AtomExpr::Not(inner) => {
            out.push('!');
            write_atom_expr(inner, out);
        }
        AtomExpr::AndHigh(items) => {
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push('&');
                }
                write_atom_expr(item, out);
            }
        }
        AtomExpr::Or(items) => {
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_atom_expr(item, out);
            }
        }
        AtomExpr::AndLow(items) => {
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(';');
                }
                write_atom_expr(item, out);
            }
        }
    }
}

fn write_atom_prim(prim: &AtomPrimitive, out: &mut String) {
    match prim {
        AtomPrimitive::Wildcard => out.push('*'),
        AtomPrimitive::AnyAliphatic => out.push('A'),
        AtomPrimitive::AnyAromatic => out.push('a'),
        AtomPrimitive::Element {
            atomic_number,
            aromaticity,
        } => match aromaticity {
            ElementAromaticity::Any => {
                let _ = write!(out, "#{atomic_number}");
            }
            ElementAromaticity::Aliphatic => {
                let sym = Element::from_atomic_number(*atomic_number)
                    .expect("validated atomic number 1..=118")
                    .symbol();
                out.push_str(sym);
            }
            ElementAromaticity::Aromatic => {
                let sym = Element::from_atomic_number(*atomic_number)
                    .expect("validated aromatic organic atomic number")
                    .symbol();
                out.push_str(&sym.to_ascii_lowercase());
            }
        },
        AtomPrimitive::TotalHydrogens(n) => {
            let _ = write!(out, "H{n}");
        }
        AtomPrimitive::ImplicitHydrogens(None) => out.push('h'),
        AtomPrimitive::ImplicitHydrogens(Some(n)) => {
            let _ = write!(out, "h{n}");
        }
        AtomPrimitive::Degree(n) => {
            let _ = write!(out, "D{n}");
        }
        AtomPrimitive::Connectivity(n) => {
            let _ = write!(out, "X{n}");
        }
        AtomPrimitive::Valence(n) => {
            let _ = write!(out, "v{n}");
        }
        AtomPrimitive::Charge(q) => {
            if *q >= 0 {
                let _ = write!(out, "+{q}");
            } else {
                let _ = write!(out, "{q}");
            }
        }
        AtomPrimitive::Isotope(m) => {
            let _ = write!(out, "{m}");
        }
        AtomPrimitive::RingMembership(None) => out.push('R'),
        AtomPrimitive::RingMembership(Some(n)) => {
            let _ = write!(out, "R{n}");
        }
        AtomPrimitive::SmallestRingSize(None) => out.push('r'),
        AtomPrimitive::SmallestRingSize(Some(n)) => {
            let _ = write!(out, "r{n}");
        }
        AtomPrimitive::RingBondCount(None) => out.push('x'),
        AtomPrimitive::RingBondCount(Some(n)) => {
            let _ = write!(out, "x{n}");
        }
        AtomPrimitive::Chirality(Chirality::Anticlockwise) => out.push('@'),
        AtomPrimitive::Chirality(Chirality::Clockwise) => out.push_str("@@"),
        AtomPrimitive::Recursive(inner) => {
            out.push_str("$(");
            out.push_str(&print_smarts(inner));
            out.push(')');
        }
    }
}
