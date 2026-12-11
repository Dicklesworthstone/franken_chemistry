//! Complete bounded exact vertex enumeration, with no floating feasibility test.

use super::{
    FiniteMwdSupport, MAX_AMBIGUITY_ACTIVE_SETS, MomentConstraint, PopulationExclusion,
    Result, invalid,
};
use fchem_elements::Rational;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    coefficients: Vec<Rational>,
    bound: Rational,
}

pub(super) fn dot(a: &[Rational], b: &[Rational]) -> Result<Rational> {
    debug_assert_eq!(a.len(), b.len());
    let mut value = Rational::ZERO;
    for (a, b) in a.iter().zip(b) {
        value = value.checked_add(a.checked_mul(*b)?)?;
    }
    Ok(value)
}

fn moment_row(n: &[Rational], d: &[Rational], value: Rational) -> Result<Row> {
    let coefficients = n
        .iter()
        .zip(d)
        .map(|(n, d)| Ok(n.checked_sub(value.checked_mul(*d)?)?))
        .collect::<Result<Vec<_>>>()?;
    Ok(Row {
        coefficients,
        bound: Rational::ZERO,
    })
}

fn negate(row: Row) -> Result<Row> {
    Ok(Row {
        coefficients: row
            .coefficients
            .into_iter()
            .map(|value| Ok(value.checked_neg()?))
            .collect::<Result<Vec<_>>>()?,
        bound: row.bound.checked_neg()?,
    })
}

/// Return an independent RREF equality basis; `None` means inconsistency.
fn reduce(rows: Vec<Row>, variables: usize) -> Result<Option<Vec<Row>>> {
    let mut matrix: Vec<Vec<Rational>> = rows
        .into_iter()
        .map(|row| {
            let mut augmented = row.coefficients;
            augmented.push(row.bound);
            augmented
        })
        .collect();
    let mut rank = 0;
    for column in 0..variables {
        let Some(pivot_row) = (rank..matrix.len()).find(|row| !matrix[*row][column].is_zero())
        else {
            continue;
        };
        matrix.swap(rank, pivot_row);
        let pivot = matrix[rank][column];
        for value in &mut matrix[rank][column..=variables] {
            *value = value.checked_div(pivot)?;
        }
        let basis = matrix[rank].clone();
        for (index, row) in matrix.iter_mut().enumerate() {
            if index == rank || row[column].is_zero() {
                continue;
            }
            let factor = row[column];
            for c in column..=variables {
                row[c] = row[c].checked_sub(factor.checked_mul(basis[c])?)?;
            }
        }
        rank += 1;
    }
    if matrix.iter().any(|row| {
        row[..variables].iter().all(|value| value.is_zero())
            && !row[variables].is_zero()
    }) {
        return Ok(None);
    }
    Ok(Some(
        matrix
            .into_iter()
            .take(rank)
            .map(|mut row| {
                let bound = row[variables];
                row.truncate(variables);
                Row {
                    coefficients: row,
                    bound,
                }
            })
            .collect(),
    ))
}

fn budget() -> super::Refusal {
    invalid(
        format!("complete finite-support enumeration exceeds {MAX_AMBIGUITY_ACTIVE_SETS} active sets"),
        "Supply a smaller justified support or stronger sourced equality constraints; partial extrema are not returned.",
    )
}

fn empty() -> super::Refusal {
    invalid(
        "no number-fraction distribution satisfies the joint finite-support constraints",
        "Check the declared support and measurement intervals; no input is widened or repaired.",
    )
}

fn combination_count(n: usize, k: usize) -> Result<usize> {
    if k > n {
        return Ok(0);
    }
    let k = k.min(n - k);
    let mut count = 1usize;
    for i in 1..=k {
        count = count.checked_mul(n - k + i).ok_or_else(budget)? / i;
        if count > MAX_AMBIGUITY_ACTIVE_SETS {
            return Err(budget());
        }
    }
    Ok(count)
}

pub(super) fn vertices(
    support: &FiniteMwdSupport,
    constraints: &[MomentConstraint],
    exclusions: &[PopulationExclusion],
) -> Result<(Vec<Vec<Rational>>, usize)> {
    let n = support.points.len();
    let mut equalities = vec![Row {
        coefficients: vec![Rational::ONE; n],
        bound: Rational::ONE,
    }];
    let mut inequalities = Vec::with_capacity(n + 2 * constraints.len());
    for index in 0..n {
        let mut coefficients = vec![Rational::ZERO; n];
        coefficients[index] = Rational::integer(-1);
        inequalities.push(Row {
            coefficients,
            bound: Rational::ZERO,
        });
    }
    for constraint in constraints {
        let (numerator, denominator) = constraint.moment.coefficients(support)?;
        if constraint.bounds.lo() == constraint.bounds.hi() {
            equalities.push(moment_row(&numerator, &denominator, constraint.bounds.lo())?);
        } else {
            inequalities.push(moment_row(&numerator, &denominator, constraint.bounds.hi())?);
            inequalities.push(negate(moment_row(
                &numerator,
                &denominator,
                constraint.bounds.lo(),
            )?)?);
        }
    }
    for exclusion in exclusions {
        let index = support
            .points
            .binary_search(&exclusion.population)
            .map_err(|_| empty())?;
        let mut coefficients = vec![Rational::ZERO; n];
        coefficients[index] = Rational::ONE;
        equalities.push(Row {
            coefficients,
            bound: Rational::ZERO,
        });
    }
    let equalities = reduce(equalities, n)?.ok_or_else(empty)?;
    inequalities.sort_by(|a, b| {
        (&a.coefficients, a.bound).cmp(&(&b.coefficients, b.bound))
    });
    inequalities.dedup();
    let needed = n - equalities.len();
    let attempts = combination_count(inequalities.len(), needed)?;
    if attempts == 0 {
        return Err(empty());
    }
    let mut indices: Vec<usize> = (0..needed).collect();
    let mut vertices = BTreeSet::new();
    let mut checked = 0;
    loop {
        let mut equations = equalities.clone();
        equations.extend(indices.iter().map(|index| inequalities[*index].clone()));
        if let Some(basis) = reduce(equations, n)? {
            if basis.len() == n {
                // Full rank gives one pivot in every column, ordered by column.
                let point: Vec<Rational> = basis.iter().map(|row| row.bound).collect();
                let mut feasible = true;
                for inequality in &inequalities {
                    if dot(&inequality.coefficients, &point)? > inequality.bound {
                        feasible = false;
                        break;
                    }
                }
                if feasible {
                    vertices.insert(point);
                }
            }
        }
        checked += 1;
        if needed == 0 {
            break;
        }
        let Some(position) = (0..needed)
            .rev()
            .find(|index| indices[*index] < inequalities.len() - needed + *index)
        else {
            break;
        };
        indices[position] += 1;
        for index in position + 1..needed {
            indices[index] = indices[index - 1] + 1;
        }
    }
    debug_assert_eq!(checked, attempts);
    if vertices.is_empty() {
        return Err(empty());
    }
    Ok((vertices.into_iter().collect(), checked))
}
