//! Reaction networks written as text, and a rank that shares no code with the library.

use fchem_elements::{Rational, Result};
use fchem_formula::Formula;
use fchem_formula::conservation::crnt::{MassActionVerdict, NetworkReaction, NetworkStructure};
use std::collections::BTreeMap;

pub fn species(list: &[(&str, &str)]) -> BTreeMap<String, Formula> {
    list.iter()
        .map(|(name, formula)| ((*name).to_owned(), Formula::parse(formula).unwrap()))
        .collect()
}

/// `2 A + B` as terms.
fn terms(text: &str) -> Vec<(String, Rational)> {
    text.split(" + ")
        .map(|term| match term.split_once(' ') {
            Some((n, name)) => (name.to_owned(), n.parse().unwrap()),
            None => (term.to_owned(), Rational::ONE),
        })
        .collect()
}

/// `A > B` is one reaction, `A = B` is two.
pub fn reactions(list: &[&str]) -> Vec<NetworkReaction> {
    let mut out = Vec::new();
    for text in list {
        let (left, right) = text
            .split_once(" = ")
            .or_else(|| text.split_once(" > "))
            .unwrap();
        let mut push = |from: &str, to: &str| {
            out.push(NetworkReaction {
                id: format!("{from} to {to}"),
                reactants: terms(from),
                products: terms(to),
            });
        };
        push(left, right);
        if text.contains('=') {
            push(right, left);
        }
    }
    out
}

pub fn analyze(list: &[(&str, &str)], steps: &[&str]) -> Result<NetworkStructure> {
    NetworkStructure::analyze(&species(list), &reactions(steps))
}

pub type Shape = ((usize, usize, usize), usize, bool, MassActionVerdict);

/// Complexes, linkage classes and rank; the deficiency; weak reversibility; the verdict.
pub fn shape(n: &NetworkStructure) -> Shape {
    (
        (n.complexes(), n.linkage_classes(), n.rank()),
        n.deficiency(),
        n.weakly_reversible(),
        n.mass_action_verdict(),
    )
}

/// Rank modulo a prime.
pub fn rank_mod_prime(mut rows: Vec<Vec<i128>>) -> usize {
    const P: i128 = 2_147_483_647;
    let inverse = |mut base: i128| {
        let (mut power, mut out) = (P - 2, 1);
        while power > 0 {
            if power & 1 == 1 {
                out = out * base % P;
            }
            base = base * base % P;
            power >>= 1;
        }
        out
    };
    let mut rank = 0;
    for column in 0..rows[0].len() {
        let Some(at) = (rank..rows.len()).find(|&r| rows[r][column].rem_euclid(P) != 0) else {
            continue;
        };
        rows.swap(rank, at);
        let scale = inverse(rows[rank][column].rem_euclid(P));
        let pivot = rows[rank].clone();
        for row in &mut rows[rank + 1..] {
            let factor = row[column].rem_euclid(P) * scale % P;
            for (x, p) in row.iter_mut().zip(&pivot) {
                *x = (*x - factor * p.rem_euclid(P)).rem_euclid(P);
            }
        }
        rank += 1;
        if rank == rows.len() {
            break;
        }
    }
    rank
}
