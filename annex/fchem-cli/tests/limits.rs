//! End-to-end, independent-enumeration, and corrupted-certificate tests for
//! `fchem formulate limits` (`fc-bd-001-s5qlc`, FW-71.07).
#![forbid(unsafe_code)]

mod common;
mod run;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use fchem_cli::json::{self, Value};
use fchem_cli::limits::{
    ExtremumQuery, ExtremumSense, RawAnswer, RawRestoringOutcome, check_farkas_certificate,
    check_primal_witness, check_secondary_farkas_certificate, finalize_raw, solve_raw,
};
use fchem_elements::Rational;
use fchem_formulation::simplex::feasibility::{ConstraintId, LinearConstraint, LinearRecipeFamily};
use run::{Ran, assert_valid, fchem};

fn log(ran: &Ran, stage: &str) {
    let inputs = ran.text("inputs_blake3").map_or_else(
        || "{}".to_owned(),
        |d| format!("{{\"arguments\":{}}}", json::string(d)),
    );
    common::Line {
        bead: "fc-bd-001-s5qlc",
        stage,
        detail: format!("\"exit\":{}", ran.exit),
        inputs,
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev").map(common::log_revision),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
}

fn table_output(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(args)
        .args(["--format", "table"])
        .current_dir(root())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    String::from_utf8(out.stdout).unwrap()
}

const FOAM_LIMITS: &str = "annex/fchem-cli/examples/inputs/foam-limits.toml";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("limits-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_file(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

fn fchem_stdin(args: &[&str], stdin: &[u8]) -> (i32, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(args)
        .args(["--format", "json"])
        .current_dir(root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.stderr.is_empty(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

fn r(text: &str) -> Rational {
    text.parse()
        .unwrap_or_else(|e| panic!("bad rational {text:?}: {e}"))
}

fn dot(a: &[Rational], x: &[Rational]) -> Rational {
    a.iter().zip(x).fold(Rational::ZERO, |acc, (&ai, &xi)| {
        acc.checked_add(ai.checked_mul(xi).unwrap()).unwrap()
    })
}

/// Independent exact-rational Gaussian elimination for an `n x n` system `A x = b`.
/// Returns `Some(x)` when `A` is nonsingular, `None` otherwise. Never calls `solve_feasibility`.
fn solve_square_exact(a: &[Vec<Rational>], b: &[Rational]) -> Option<Vec<Rational>> {
    let n = b.len();
    let mut aug: Vec<Vec<Rational>> = a
        .iter()
        .zip(b)
        .map(|(row, &rhs)| {
            let mut r = row.clone();
            r.push(rhs);
            r
        })
        .collect();

    for col in 0..n {
        let piv_row = (col..n).find(|&row| !aug[row][col].is_zero())?;
        aug.swap(col, piv_row);
        let piv = aug[col][col];
        for entry in &mut aug[col][col..=n] {
            *entry = entry.checked_div(piv).unwrap();
        }
        for row in 0..n {
            if row == col {
                continue;
            }
            let factor = aug[row][col];
            if factor.is_zero() {
                continue;
            }
            for c in col..=n {
                let prod = factor.checked_mul(aug[col][c]).unwrap();
                aug[row][c] = aug[row][c].checked_sub(prod).unwrap();
            }
        }
    }
    Some((0..n).map(|i| aug[i][n]).collect())
}

/// Independent brute-force vertex enumeration of `{x in Q^n : x >= 0, sum x = 1, A x <= b}`
/// outside `fchem-formulation`'s simplex solver.
fn enumerate_vertices(n: usize, ineqs: &[(Vec<Rational>, Rational)]) -> Vec<Vec<Rational>> {
    // Hyperplanes: `ineqs` plus `-x_j <= 0` for `j = 0..n`.
    let mut all_ineqs: Vec<(Vec<Rational>, Rational)> = ineqs.to_vec();
    for j in 0..n {
        let mut row = vec![Rational::ZERO; n];
        row[j] = Rational::integer(-1);
        all_ineqs.push((row, Rational::ZERO));
    }
    let m = all_ineqs.len();
    let k = n - 1;
    let mut vertices: Vec<Vec<Rational>> = Vec::new();

    fn choose(
        start: usize,
        m: usize,
        k: usize,
        picked: &mut Vec<usize>,
        visit: &mut impl FnMut(&[usize]),
    ) {
        if picked.len() == k {
            visit(picked);
            return;
        }
        for i in start..=(m - (k - picked.len())) {
            picked.push(i);
            choose(i + 1, m, k, picked, visit);
            picked.pop();
        }
    }

    let mut picked = Vec::with_capacity(k);
    choose(0, m, k, &mut picked, &mut |indices| {
        let mut mat = Vec::with_capacity(n);
        let mut rhs = Vec::with_capacity(n);
        mat.push(vec![Rational::ONE; n]);
        rhs.push(Rational::ONE);
        for &idx in indices {
            mat.push(all_ineqs[idx].0.clone());
            rhs.push(all_ineqs[idx].1);
        }
        let Some(x) = solve_square_exact(&mat, &rhs) else {
            return;
        };
        if x.iter().any(|&xj| xj < Rational::ZERO) {
            return;
        }
        let sum = x
            .iter()
            .fold(Rational::ZERO, |acc, &xj| acc.checked_add(xj).unwrap());
        if sum != Rational::ONE {
            return;
        }
        if ineqs.iter().all(|(a, b)| dot(a, &x) <= *b) && !vertices.contains(&x) {
            vertices.push(x);
        }
    });
    vertices
}

fn find_range(items: &[Value], name: &str) -> (Rational, Rational) {
    let entry = items
        .iter()
        .find(|item| item.get("name").and_then(Value::as_str) == Some(name))
        .unwrap_or_else(|| panic!("missing range for {name}"));
    (
        r(entry.at("range.lo").and_then(Value::as_str).unwrap()),
        r(entry.at("range.hi").and_then(Value::as_str).unwrap()),
    )
}

fn recipe_vec(payload: &Value, path: &str, expected_order: &[&str]) -> Vec<Rational> {
    let items = payload.at(path).and_then(Value::as_array).unwrap();
    assert_eq!(items.len(), expected_order.len());
    items
        .iter()
        .zip(expected_order)
        .map(|(entry, &name)| {
            assert_eq!(entry.get("ingredient").and_then(Value::as_str), Some(name));
            r(entry.get("share").and_then(Value::as_str).unwrap())
        })
        .collect()
}

#[test]
fn feasible_foam_example_ranges_match_independent_vertex_enumeration_and_extrema() {
    let ran = fchem(&["formulate", "limits", FOAM_LIMITS]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("claim_class"), Some("NoClaim"));
    assert_eq!(ran.text("payload.status"), Some("feasible"));
    assert!(!ran.line.contains("Validated"), "{}", ran.line);
    let notes = ran
        .payload()
        .get("notes")
        .and_then(Value::as_array)
        .unwrap();
    assert!(
        notes
            .iter()
            .filter_map(Value::as_str)
            .any(|n| n.contains("Exact linear arithmetic") && n.contains("no claim")),
        "{notes:?}"
    );

    // Slot order is lexicographical: mpcm, pmdi, polyol, water.
    let names = ["mpcm", "pmdi", "polyol", "water"];
    let oh = [r("0"), r("0"), r("1/500"), r("1/9")];
    let nco = [r("0"), r("3/400"), r("0"), r("0")];
    let cost = [r("12"), r("4"), r("3"), r("0")];
    let latent = [r("200"), r("0"), r("0"), r("0")];

    // Linearized inequalities of foam-limits.toml in slot order [mpcm, pmdi, polyol, water].
    let ratio_row = |bound: Rational, upper: bool| -> (Vec<Rational>, Rational) {
        let scale = r("100");
        let coeffs = (0..4)
            .map(|j| {
                let sn = scale.checked_mul(nco[j]).unwrap();
                let bd = bound.checked_mul(oh[j]).unwrap();
                if upper {
                    sn.checked_sub(bd).unwrap()
                } else {
                    bd.checked_sub(sn).unwrap()
                }
            })
            .collect();
        (coeffs, Rational::ZERO)
    };
    let ineqs: Vec<(Vec<Rational>, Rational)> = vec![
        // water_share in [1/100, 3/200]
        (vec![r("0"), r("0"), r("0"), r("-1")], r("-1/100")),
        (vec![r("0"), r("0"), r("0"), r("1")], r("3/200")),
        // mpcm_share in [1/10, 1/4]
        (vec![r("-1"), r("0"), r("0"), r("0")], r("-1/10")),
        (vec![r("1"), r("0"), r("0"), r("0")], r("1/4")),
        // latent_floor >= 30
        (vec![r("-200"), r("0"), r("0"), r("0")], r("-30")),
        // cost_cap <= 5.5
        (cost.to_vec(), r("11/2")),
        // nco_index in [95, 105]
        ratio_row(r("95"), false),
        ratio_row(r("105"), true),
    ];

    let vertices = enumerate_vertices(4, &ineqs);
    assert!(
        vertices.len() >= 6,
        "expected non-trivial feasible polytope, got {} vertices",
        vertices.len()
    );

    // Witness recipe lies on simplex and satisfies every inequality.
    let witness = recipe_vec(ran.payload(), "recipe", &names);
    assert_eq!(
        witness
            .iter()
            .fold(Rational::ZERO, |a, &b| a.checked_add(b).unwrap()),
        Rational::ONE
    );
    assert!(witness.iter().all(|&x| x >= Rational::ZERO));
    assert!(ineqs.iter().all(|(a, b)| dot(a, &witness) <= *b));

    let ing_ranges = ran
        .payload()
        .get("ingredient_ranges")
        .and_then(Value::as_array)
        .unwrap();
    for (j, &name) in names.iter().enumerate() {
        let exp_lo = vertices.iter().map(|v| v[j]).min().unwrap();
        let exp_hi = vertices.iter().map(|v| v[j]).max().unwrap();
        assert_eq!(
            find_range(ing_ranges, name),
            (exp_lo, exp_hi),
            "ingredient {name}"
        );
    }

    let amt_ranges = ran
        .payload()
        .get("amount_ranges")
        .and_then(Value::as_array)
        .unwrap();
    for (name, coeffs) in [
        ("cost_per_g", &cost),
        ("latent_j_per_g", &latent),
        ("nco_eq_per_g", &nco),
        ("oh_eq_per_g", &oh),
    ] {
        let exp_lo = vertices.iter().map(|v| dot(coeffs, v)).min().unwrap();
        let exp_hi = vertices.iter().map(|v| dot(coeffs, v)).max().unwrap();
        assert_eq!(
            find_range(amt_ranges, name),
            (exp_lo, exp_hi),
            "amount {name}"
        );
    }

    let ratio_ranges = ran
        .payload()
        .get("ratio_ranges")
        .and_then(Value::as_array)
        .unwrap();
    let ratio_val = |v: &[Rational]| -> Rational {
        r("100")
            .checked_mul(dot(&nco, v))
            .unwrap()
            .checked_div(dot(&oh, v))
            .unwrap()
    };
    let exp_r_lo = vertices.iter().map(|v| ratio_val(v)).min().unwrap();
    let exp_r_hi = vertices.iter().map(|v| ratio_val(v)).max().unwrap();
    assert_eq!(find_range(ratio_ranges, "nco_index"), (exp_r_lo, exp_r_hi));

    // Check --lowest and --highest across all three kinds (ingredient, amount, ratio).
    let low_cost = fchem(&["formulate", "limits", FOAM_LIMITS, "--lowest", "cost_per_g"]);
    let hi_mpcm = fchem(&["formulate", "limits", FOAM_LIMITS, "--highest", "mpcm"]);
    let low_idx = fchem(&["formulate", "limits", FOAM_LIMITS, "--lowest", "nco_index"]);
    let hi_idx = fchem(&["formulate", "limits", FOAM_LIMITS, "--highest", "nco_index"]);
    for (case, sense, target, kind, exp) in [
        (
            &low_cost,
            "lowest",
            "cost_per_g",
            "average",
            vertices.iter().map(|v| dot(&cost, v)).min().unwrap(),
        ),
        (
            &hi_mpcm,
            "highest",
            "mpcm",
            "share",
            vertices.iter().map(|v| v[0]).max().unwrap(),
        ),
        (&low_idx, "lowest", "nco_index", "ratio", exp_r_lo),
        (&hi_idx, "highest", "nco_index", "ratio", exp_r_hi),
    ] {
        assert_eq!(case.exit, 0, "{}", case.line);
        assert_eq!(case.text("payload.extremum.sense"), Some(sense));
        assert_eq!(case.text("payload.extremum.target"), Some(target));
        assert_eq!(case.text("payload.extremum.kind"), Some(kind));
        assert_eq!(r(case.text("payload.extremum.value").unwrap()), exp);
        let ext_x = recipe_vec(case.payload(), "extremum.recipe", &names);
        assert!(ineqs.iter().all(|(a, b)| dot(a, &ext_x) <= *b));
    }

    // Standard input (`-`) gives the exact same payload and inputs digest.
    let raw_bytes = std::fs::read(root().join(FOAM_LIMITS)).unwrap();
    let (stdin_exit, stdin_line) = fchem_stdin(&["formulate", "limits", "-"], &raw_bytes);
    assert_eq!(stdin_exit, 0, "{stdin_line}");
    let stdin_env = Value::parse(stdin_line.trim_end()).unwrap();
    assert_eq!(
        stdin_env.get("inputs_blake3"),
        ran.envelope.get("inputs_blake3")
    );
    assert_eq!(stdin_env.get("payload"), ran.envelope.get("payload"));

    log(&ran, "feasible-example");
    log(&low_cost, "lowest-cost");
    let table_ex = table_output(&["formulate", "limits", FOAM_LIMITS]);
    assert!(table_ex.contains("not admitted"), "{table_ex}");
    assert!(table_ex.contains("Exact linear arithmetic"), "{table_ex}");
    assert!(!table_ex.contains("Validated"), "{table_ex}");
    assert!(
        table_ex.ends_with(
            "The JSON output (--format json) has more detail, also on: ratio_ranges (part), certificate\n"
        ),
        "{table_ex}"
    );
    let table_low = table_output(&["formulate", "limits", FOAM_LIMITS, "--lowest", "cost_per_g"]);
    assert!(
        table_low.contains("extremum.value   ≈4.60208"),
        "{table_low}"
    );
    assert!(table_low.contains("extremum.recipe"), "{table_low}");

    // The annex/README.md guide shows these commands and quotes the exact figures.
    let guide = include_str!("../../README.md").replace("\r\n", "\n");
    for expected in [
        "fchem formulate limits annex/fchem-cli/examples/inputs/foam-limits.toml",
        "--lowest cost_per_g",
        "48667/10575",
        "4.60208",
    ] {
        assert!(guide.contains(expected), "README missing {expected:?}");
    }

    assert_valid(&[
        ran.line,
        low_cost.line,
        hi_mpcm.line,
        low_idx.line,
        hi_idx.line,
        stdin_line,
    ]);
}

#[test]
fn equal_limit_and_signed_amounts_match_independent_enumeration() {
    let dir = scratch("equal");
    let doc = r#"
schema = "fchem.formulation-limits.v1"
scope = "three-ingredient exact equal and signed-amount check"

[ingredients.a]
score = "-2"
oh = "1"
nco = "0"

[ingredients.b]
score = "3"
oh = "0"
nco = "2"

[ingredients.c]
score = "1"
oh = "1"
nco = "1"

[limits.c_fixed]
kind = "share"
ingredient = "c"
equal = "1/5"

[limits.score_min]
kind = "average"
amount = "score"
min = "0"

[limits.idx]
kind = "ratio"
numerator = "nco"
denominator = "oh"
min = "1/2"
max = "2"
"#;
    let file = write_file(&dir, "equal.toml", doc);
    let ran = fchem(&["formulate", "limits", &file]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("payload.status"), Some("feasible"));

    let score = [r("-2"), r("3"), r("1")];
    let oh = [r("1"), r("0"), r("1")];
    let nco = [r("0"), r("2"), r("1")];
    let ineqs = vec![
        (vec![r("0"), r("0"), r("1")], r("1/5")),
        (vec![r("0"), r("0"), r("-1")], r("-1/5")),
        (vec![r("2"), r("-3"), r("-1")], r("0")),
        (vec![r("1/2"), r("-2"), r("-1/2")], r("0")),
        (vec![r("-2"), r("2"), r("-1")], r("0")),
    ];
    let vertices = enumerate_vertices(3, &ineqs);
    assert!(vertices.len() >= 2);
    let ing_ranges = ran
        .payload()
        .get("ingredient_ranges")
        .and_then(Value::as_array)
        .unwrap();
    for (j, name) in ["a", "b", "c"].into_iter().enumerate() {
        assert_eq!(
            find_range(ing_ranges, name),
            (
                vertices.iter().map(|v| v[j]).min().unwrap(),
                vertices.iter().map(|v| v[j]).max().unwrap()
            ),
            "{name}"
        );
    }
    let amt_ranges = ran
        .payload()
        .get("amount_ranges")
        .and_then(Value::as_array)
        .unwrap();
    assert_eq!(
        find_range(amt_ranges, "score"),
        (
            vertices.iter().map(|v| dot(&score, v)).min().unwrap(),
            vertices.iter().map(|v| dot(&score, v)).max().unwrap()
        )
    );
    let ratio_ranges = ran
        .payload()
        .get("ratio_ranges")
        .and_then(Value::as_array)
        .unwrap();
    let ratio_of = |v: &[Rational]| dot(&nco, v).checked_div(dot(&oh, v)).unwrap();
    assert_eq!(
        find_range(ratio_ranges, "idx"),
        (
            vertices.iter().map(|v| ratio_of(v)).min().unwrap(),
            vertices.iter().map(|v| ratio_of(v)).max().unwrap()
        )
    );
    assert_valid(&[ran.line]);
}

#[test]
fn single_conflict_infeasible_reports_exact_restoring_change_for_linear_and_ratio_limits() {
    let dir = scratch("single-conflict");
    // Polyol (oh=1, nco=0, cost=2) and pmdi (oh=0, nco=1, cost=5).
    // pmdi >= 3/4 forces nco_index = 100 * pmdi / (1 - pmdi) >= 300, conflicting with nco_index <= 120.
    let doc = r#"
schema = "fchem.formulation-limits.v1"
scope = "single conflict between pmdi floor and isocyanate index ceiling"

[ingredients.polyol]
oh = "1"
nco = "0"
cost = "2"

[ingredients.pmdi]
oh = "0"
nco = "1"
cost = "5"

[limits.pmdi_floor]
kind = "share"
ingredient = "pmdi"
min = "3/4"

[limits.nco_index]
kind = "ratio"
numerator = "nco"
denominator = "oh"
scale = "100"
min = "90"
max = "120"
"#;
    let file = write_file(&dir, "ratio-conflict.toml", doc);
    let ran = fchem(&["formulate", "limits", &file]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("payload.status"), Some("infeasible"));
    assert_eq!(ran.text("payload.certificate.kind"), Some("farkas_dual"));

    let conflicts = ran
        .payload()
        .get("conflicts")
        .and_then(Value::as_array)
        .unwrap();
    assert_eq!(conflicts.len(), 2, "{}", ran.line);

    let by_limit = |id: &str| {
        conflicts
            .iter()
            .find(|c| c.get("limit").and_then(Value::as_str) == Some(id))
            .unwrap_or_else(|| panic!("missing conflict {id} in {}", ran.line))
    };

    // Moving nco_index.max from 120 up to 300 (change = 180) restores feasibility!
    let idx = by_limit("nco_index");
    assert_eq!(idx.get("bound").and_then(Value::as_str), Some("max"));
    assert_eq!(idx.get("direction").and_then(Value::as_str), Some("raise"));
    assert_eq!(idx.get("enough"), Some(&Value::Bool(true)));
    assert_eq!(
        r(idx.get("restored_bound").and_then(Value::as_str).unwrap()),
        r("300")
    );
    assert_eq!(
        r(idx.get("required_change").and_then(Value::as_str).unwrap()),
        r("180")
    );

    // Moving pmdi_floor.min from 3/4 down to 6/11 (change = 9/44) restores feasibility (since 6/11 / 5/11 * 100 = 120)!
    let pmdi = by_limit("pmdi_floor");
    assert_eq!(pmdi.get("bound").and_then(Value::as_str), Some("min"));
    assert_eq!(pmdi.get("direction").and_then(Value::as_str), Some("lower"));
    assert_eq!(pmdi.get("enough"), Some(&Value::Bool(true)));
    assert_eq!(
        r(pmdi.get("restored_bound").and_then(Value::as_str).unwrap()),
        r("6/11")
    );
    assert_eq!(
        r(pmdi.get("required_change").and_then(Value::as_str).unwrap()),
        r("9/44")
    );

    // Actually apply each restored_bound and confirm feasible, while 1/1000 short stays infeasible.
    let fixed_idx = write_file(
        &dir,
        "fixed-idx.toml",
        &doc.replace("max = \"120\"", "max = \"300\""),
    );
    let fixed_pmdi = write_file(
        &dir,
        "fixed-pmdi.toml",
        &doc.replace("min = \"3/4\"", "min = \"6/11\""),
    );
    let still_short = write_file(
        &dir,
        "short-idx.toml",
        &doc.replace("max = \"120\"", "max = \"2999/10\""),
    );
    let r_idx = fchem(&["formulate", "limits", &fixed_idx]);
    let r_pmdi = fchem(&["formulate", "limits", &fixed_pmdi]);
    let r_short = fchem(&["formulate", "limits", &still_short]);
    assert_eq!(r_idx.text("payload.status"), Some("feasible"));
    assert_eq!(r_pmdi.text("payload.status"), Some("feasible"));
    assert_eq!(r_short.text("payload.status"), Some("infeasible"));

    assert_valid(&[ran.line, r_idx.line, r_pmdi.line, r_short.line]);
}

#[test]
fn two_independent_conflicts_report_irreducible_subset_and_not_enough() {
    let dir = scratch("two-conflicts");
    // Conflict 1: a >= 3/5 and b >= 3/5 (incompatible on simplex since 3/5 + 3/5 > 1).
    // Conflict 2: cost <= 1 when every ingredient has cost >= 2 (completely independent!).
    let doc = r#"
schema = "fchem.formulation-limits.v1"
scope = "two independent linear conflicts"

[ingredients.a]
cost = "2"

[ingredients.b]
cost = "3"

[ingredients.c]
cost = "4"

[limits.a_floor]
kind = "share"
ingredient = "a"
min = "3/5"

[limits.b_floor]
kind = "share"
ingredient = "b"
min = "3/5"

[limits.impossible_cost]
kind = "average"
amount = "cost"
max = "1"
"#;
    let file = write_file(&dir, "two.toml", doc);
    let ran = fchem(&["formulate", "limits", &file]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("payload.status"), Some("infeasible"));

    let conflicts = ran
        .payload()
        .get("conflicts")
        .and_then(Value::as_array)
        .unwrap();
    // Irreducible conflict must be strictly smaller than all 3 limits: either {impossible_cost} (size 1)
    // or {a_floor, b_floor} (size 2), NEVER all 3 together!
    assert!(
        conflicts.len() == 1 || conflicts.len() == 2,
        "expected irreducible conflict subset of size 1 or 2, got {}: {}",
        conflicts.len(),
        ran.line
    );
    for entry in conflicts {
        assert_eq!(
            entry.get("enough"),
            Some(&Value::Bool(false)),
            "{}",
            ran.line
        );
        assert_eq!(
            entry.get("required_change"),
            Some(&Value::Null),
            "{}",
            ran.line
        );
        assert_eq!(
            entry.get("restored_bound"),
            Some(&Value::Null),
            "{}",
            ran.line
        );
        let secondary = entry
            .get("secondary_conflict")
            .and_then(Value::as_array)
            .unwrap();
        assert!(
            !secondary.is_empty(),
            "expected secondary conflict names: {}",
            ran.line
        );
    }
    let checked = ran
        .payload()
        .at("certificate.secondary_duals_checked")
        .unwrap();
    let Value::Number(n_str) = checked else {
        panic!("expected number for secondary_duals_checked");
    };
    assert!(
        n_str.parse::<usize>().unwrap() >= conflicts.len(),
        "every secondary conflict must be verified by fchem-admit"
    );
    assert_valid(&[ran.line]);
}

#[test]
fn zero_denominator_ratios_and_missing_amounts_are_refused_cleanly() {
    let dir = scratch("refusals");
    // 1. All-zero denominator on every ingredient.
    let all_zero = write_file(
        &dir,
        "all-zero-den.toml",
        r#"
schema = "fchem.formulation-limits.v1"
[ingredients.a]
nco = "1"
oh = "0"
[ingredients.b]
nco = "0"
oh = "0"
[limits.idx]
kind = "ratio"
numerator = "nco"
denominator = "oh"
max = "1"
"#,
    );
    // 2. Reachable zero denominator: `filler` has oh=0 and nco=0, so pure filler satisfies
    //    linearized `nco - 1.1*oh <= 0` and `0.9*oh - nco <= 0`, yielding 0/0!
    let reachable_zero = write_file(
        &dir,
        "reachable-zero-den.toml",
        r#"
schema = "fchem.formulation-limits.v1"
[ingredients.polyol]
nco = "0"
oh = "1"
[ingredients.pmdi]
nco = "1"
oh = "0"
[ingredients.filler]
nco = "0"
oh = "0"
[limits.idx]
kind = "ratio"
numerator = "nco"
denominator = "oh"
min = "9/10"
max = "11/10"
"#,
    );
    // 3. Negative denominator on an ingredient.
    let neg_den = write_file(
        &dir,
        "neg-den.toml",
        r#"
schema = "fchem.formulation-limits.v1"
[ingredients.a]
nco = "1"
oh = "1"
[ingredients.b]
nco = "0"
oh = "-1"
[limits.idx]
kind = "ratio"
numerator = "nco"
denominator = "oh"
max = "1"
"#,
    );
    // 4. Ingredient missing an amount an average limit needs.
    let missing_avg = write_file(
        &dir,
        "missing-avg.toml",
        r#"
schema = "fchem.formulation-limits.v1"
[ingredients.polyol]
cost = "3"
[ingredients.pmdi]
nco = "1"
[limits.cost_cap]
kind = "average"
amount = "cost"
max = "5"
"#,
    );
    // 5. Ingredient missing denominator amount a ratio limit needs.
    let missing_ratio = write_file(
        &dir,
        "missing-ratio.toml",
        r#"
schema = "fchem.formulation-limits.v1"
[ingredients.polyol]
nco = "0"
oh = "1"
[ingredients.pmdi]
nco = "1"
[limits.idx]
kind = "ratio"
numerator = "nco"
denominator = "oh"
max = "2"
"#,
    );
    // 6. --lowest targeting an amount only declared on one ingredient.
    let partial_target = write_file(
        &dir,
        "partial-target.toml",
        r#"
schema = "fchem.formulation-limits.v1"
[ingredients.polyol]
cost = "3"
density = "1"
[ingredients.pmdi]
cost = "4"
[limits.cost_cap]
kind = "average"
amount = "cost"
max = "5"
"#,
    );

    let r1 = fchem(&["formulate", "limits", &all_zero]);
    let r2 = fchem(&["formulate", "limits", &reachable_zero]);
    let r3 = fchem(&["formulate", "limits", &neg_den]);
    let r4 = fchem(&["formulate", "limits", &missing_avg]);
    let r5 = fchem(&["formulate", "limits", &missing_ratio]);
    let r6 = fchem(&[
        "formulate",
        "limits",
        &partial_target,
        "--lowest",
        "density",
    ]);

    for (ran, code, needle) in [
        (&r1, "FCHEM-RUNG-OUT-OF-DOMAIN", "second sum is always zero"),
        (&r2, "FCHEM-RUNG-OUT-OF-DOMAIN", "filler=1"),
        (&r3, "FCHEM-RUNG-OUT-OF-DOMAIN", "negative"),
        (&r4, "FCHEM-ID-MISSING-AXIS", "pmdi"),
        (&r5, "FCHEM-ID-MISSING-AXIS", "oh"),
        (&r6, "FCHEM-ID-MISSING-AXIS", "pmdi"),
    ] {
        assert_eq!((ran.exit, ran.code()), (2, code), "{}", ran.line);
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(needle), "expected {needle:?} in {what:?}");
    }
    assert_valid(&[r1.line, r2.line, r3.line, r4.line, r5.line, r6.line]);
}

#[test]
fn corrupted_primal_farkas_secondary_and_restoring_certificates_are_refused() {
    let feasible_text = std::fs::read_to_string(root().join(FOAM_LIMITS)).unwrap();
    let RawAnswer::Feasible { witness } = solve_raw(&feasible_text).unwrap() else {
        panic!("expected feasible example");
    };
    // Honest control passes finalize_raw.
    assert!(
        finalize_raw(
            &feasible_text,
            None,
            RawAnswer::Feasible {
                witness: witness.clone()
            }
        )
        .is_ok()
    );

    // Planted defect 1a: primal witness breaks simplex sum != 1.
    let mut bad_sum = witness.clone();
    bad_sum[0] = bad_sum[0].checked_add(r("1/1000")).unwrap();
    let err = finalize_raw(
        &feasible_text,
        None,
        RawAnswer::Feasible { witness: bad_sum },
    )
    .unwrap_err();
    assert_eq!(
        (err.exit, err.code.as_str()),
        (2, "FCHEM-CLM-VERIFIER-DENY")
    );

    // Planted defect 1b: primal witness stays on simplex (sum = 1, >= 0) but violates mpcm <= 1/4.
    let bad_bound = vec![r("1/2"), r("1/4"), r("1/4"), r("0")];
    let err = finalize_raw(
        &feasible_text,
        None,
        RawAnswer::Feasible { witness: bad_bound },
    )
    .unwrap_err();
    assert_eq!(
        (err.exit, err.code.as_str()),
        (2, "FCHEM-CLM-VERIFIER-DENY")
    );

    // Single-conflict infeasible document.
    let single_infeas = r#"
schema = "fchem.formulation-limits.v1"
scope = "corrupted farkas test"
[ingredients.a]
cost = "2"
[ingredients.b]
cost = "4"
[limits.a_min]
kind = "share"
ingredient = "a"
min = "3/4"
[limits.b_min]
kind = "share"
ingredient = "b"
min = "1/2"
"#;
    let raw_single = solve_raw(single_infeas).unwrap();
    assert!(finalize_raw(single_infeas, None, raw_single.clone()).is_ok());
    let RawAnswer::Infeasible {
        dual_y,
        dual_objective,
        restoring,
    } = raw_single
    else {
        panic!("expected infeasible");
    };

    // Planted defect 2a: corrupted primary Farkas dual breaks y^T M == 0.
    let mut bad_dual = dual_y.clone();
    bad_dual[0] = bad_dual[0].checked_add(r("1/10")).unwrap();
    let err = finalize_raw(
        single_infeas,
        None,
        RawAnswer::Infeasible {
            dual_y: bad_dual,
            dual_objective,
            restoring: restoring.clone(),
        },
    )
    .unwrap_err();
    assert_eq!(
        (err.exit, err.code.as_str()),
        (2, "FCHEM-CLM-VERIFIER-DENY")
    );

    // Planted defect 2b: valid dual vector paired with tampered dual_objective.
    let err = finalize_raw(
        single_infeas,
        None,
        RawAnswer::Infeasible {
            dual_y: dual_y.clone(),
            dual_objective: dual_objective.checked_sub(r("1")).unwrap(),
            restoring: restoring.clone(),
        },
    )
    .unwrap_err();
    assert_eq!(
        (err.exit, err.code.as_str()),
        (2, "FCHEM-CLM-VERIFIER-DENY")
    );

    // Planted defect 2c: tampered restoring witness violates the relaxed family.
    let mut bad_restoring = restoring.clone();
    if let RawRestoringOutcome::Restorable { witness, .. } = &mut bad_restoring[0].outcome {
        *witness = vec![r("1"), r("0")];
    } else {
        panic!("expected Restorable");
    }
    let err = finalize_raw(
        single_infeas,
        None,
        RawAnswer::Infeasible {
            dual_y,
            dual_objective,
            restoring: bad_restoring,
        },
    )
    .unwrap_err();
    assert_eq!(
        (err.exit, err.code.as_str()),
        (2, "FCHEM-CLM-VERIFIER-DENY")
    );

    // Two-conflict infeasible document: test tampering with secondary Farkas dual!
    let two_infeas = r#"
schema = "fchem.formulation-limits.v1"
scope = "corrupted secondary farkas test"
[ingredients.a]
cost = "5"
[ingredients.b]
cost = "5"
[limits.a_min]
kind = "share"
ingredient = "a"
min = "3/4"
[limits.b_min]
kind = "share"
ingredient = "b"
min = "3/4"
[limits.cost_cap]
kind = "average"
amount = "cost"
max = "1"
"#;
    let raw_two = solve_raw(two_infeas).unwrap();
    assert!(finalize_raw(two_infeas, None, raw_two.clone()).is_ok());
    let RawAnswer::Infeasible {
        dual_y: two_dual,
        dual_objective: two_obj,
        mut restoring,
    } = raw_two
    else {
        panic!("expected infeasible");
    };
    let dropped_row = restoring[0].constraint_index;
    // Planted defect 3: secondary dual uses the primary dual (nonzero on dropped_row!).
    restoring[0].outcome = RawRestoringOutcome::IndependentSecondaryConflict {
        secondary_dual_y: two_dual.clone(),
    };
    assert!(two_dual[dropped_row] > Rational::ZERO);
    let err = finalize_raw(
        two_infeas,
        None,
        RawAnswer::Infeasible {
            dual_y: two_dual.clone(),
            dual_objective: two_obj,
            restoring,
        },
    )
    .unwrap_err();
    assert_eq!(
        (err.exit, err.code.as_str()),
        (2, "FCHEM-CLM-VERIFIER-DENY")
    );

    // Direct verifier helpers reject corrupted vectors cleanly.
    let fam = LinearRecipeFamily::new(
        "direct check",
        vec!["a".into(), "b".into()],
        vec![
            LinearConstraint::new(
                ConstraintId::new("a_min").unwrap(),
                vec![r("-1"), r("0")],
                r("-3/4"),
            )
            .unwrap(),
            LinearConstraint::new(
                ConstraintId::new("b_min").unwrap(),
                vec![r("0"), r("-1")],
                r("-1/2"),
            )
            .unwrap(),
        ],
    )
    .unwrap();
    assert_eq!(
        check_primal_witness(&fam, &[r("1/2"), r("1/2")])
            .unwrap_err()
            .code,
        "FCHEM-CLM-VERIFIER-DENY"
    );
    assert_eq!(
        check_farkas_certificate(&fam, &[r("0"), r("0"), r("0"), r("0"), r("0"), r("0")])
            .unwrap_err()
            .code,
        "FCHEM-CLM-VERIFIER-DENY"
    );
    assert_eq!(
        check_secondary_farkas_certificate(
            &fam,
            0,
            &[r("1"), r("1"), r("1"), r("0"), r("0"), r("0")]
        )
        .unwrap_err()
        .code,
        "FCHEM-CLM-VERIFIER-DENY"
    );

    // Extremum query on infeasible family still validates target and reports infeasible cleanly.
    let ok_infeas = finalize_raw(
        single_infeas,
        Some(&ExtremumQuery {
            sense: ExtremumSense::Lowest,
            target: "cost".to_owned(),
        }),
        solve_raw(single_infeas).unwrap(),
    )
    .unwrap();
    assert!(ok_infeas.contains("\"status\":\"infeasible\""));
}

#[test]
fn a_large_numerator_does_not_hide_a_malformed_limits_document() {
    let dir = scratch("ratio-range");
    let huge = "9".repeat(41);
    for (name, divisor, exit, code) in [
        ("bad", "abc", 1, "FCHEM-IO-SCHEMA-INVALID"),
        ("zero", "-0", 1, "FCHEM-IO-SCHEMA-INVALID"),
        ("large", "1", 2, "FCHEM-NUM-OVERFLOW"),
    ] {
        let doc = format!(
            "schema = \"fchem.formulation-limits.v1\"\n[ingredients.a]\ncost = \"{huge}/{divisor}\"\n"
        );
        let path = write_file(&dir, &format!("{name}.toml"), &doc);
        let ran = fchem(&["formulate", "limits", &path]);
        assert_eq!((ran.exit, ran.code()), (exit, code), "{}", ran.line);
        if exit == 1 {
            let reason = ran.text("refusal.what").unwrap();
            assert!(reason.contains("ingredients.a.cost"), "{reason}");
        }
    }
}

#[test]
fn cli_usage_malformed_toml_and_size_budget_are_refused() {
    let dir = scratch("usage");
    let bad_toml = write_file(
        &dir,
        "bad.toml",
        "schema = \"fchem.formulation-limits.v1\"\n[broken",
    );
    let inverted = write_file(
        &dir,
        "inverted.toml",
        r#"
schema = "fchem.formulation-limits.v1"
[ingredients.a]
cost = "1"
[limits.a_share]
kind = "share"
ingredient = "a"
min = "3/4"
max = "1/4"
"#,
    );
    let collision = write_file(
        &dir,
        "collision.toml",
        r#"
schema = "fchem.formulation-limits.v1"
[ingredients.cost]
cost = "1"
"#,
    );
    let oversized = write_file(
        &dir,
        "huge.toml",
        &format!(
            "schema = \"fchem.formulation-limits.v1\"\n# {}\n",
            "x".repeat(260 * 1024)
        ),
    );

    let cases: [(&[&str], i32, &str); 9] = [
        (&["formulate", "limits"], 1, "FCHEM-IO-SCHEMA-INVALID"),
        (
            &["formulate", "limits", "--no-such-flag"],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (
            &["formulate", "limits", "--lowest", "cost_per_g", FOAM_LIMITS],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (
            &[
                "formulate",
                "limits",
                FOAM_LIMITS,
                "--lowest",
                "cost_per_g",
                "--highest",
                "mpcm",
            ],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (
            &[
                "formulate",
                "limits",
                FOAM_LIMITS,
                "--lowest",
                "nonexistent",
            ],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (
            &["formulate", "limits", &bad_toml],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (
            &["formulate", "limits", &inverted],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (
            &["formulate", "limits", &collision],
            1,
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        (&["formulate", "limits", &oversized], 3, "FCHEM-WK-BUDGET"),
    ];

    let mut lines = Vec::new();
    for (args, exit, code) in cases {
        let ran: Ran = fchem(args);
        assert_eq!(
            (ran.exit, ran.code()),
            (exit, code),
            "{args:?}: {}",
            ran.line
        );
        log(&ran, "usage-refusal");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn ratio_restoring_refuses_enough_when_another_ratio_denominator_stays_zero() {
    let dir = scratch("ratio-other-den-zero");
    // Every ingredient has n1/d1 >= 2, so r1 (max = 1) is the sole conflicting constraint.
    // However, only ingredient `c` carries `d2`, and `no_c` forces `c = 0`, so relaxing r1
    // to max = 2 still leaves ratio r2 with denominator d2 = 0 on every recipe.
    let blocked_doc = r#"
schema = "fchem.formulation-limits.v1"
scope = "relaxing r1 alone leaves r2 with zero denominator everywhere"

[ingredients.a]
n1 = "2"
d1 = "1"
n2 = "0"
d2 = "0"

[ingredients.b]
n1 = "3"
d1 = "1"
n2 = "0"
d2 = "0"

[ingredients.c]
n1 = "2"
d1 = "1"
n2 = "1"
d2 = "1"

[limits.r1]
kind = "ratio"
numerator = "n1"
denominator = "d1"
max = "1"

[limits.r2]
kind = "ratio"
numerator = "n2"
denominator = "d2"
min = "1/2"

[limits.no_c]
kind = "share"
ingredient = "c"
equal = "0"
"#;
    let blocked_file = write_file(&dir, "blocked.toml", blocked_doc);
    let ran = fchem(&["formulate", "limits", &blocked_file]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("payload.status"), Some("infeasible"));
    let conflicts = ran
        .payload()
        .get("conflicts")
        .and_then(Value::as_array)
        .unwrap();
    let r1 = conflicts
        .iter()
        .find(|c| c.get("limit").and_then(Value::as_str) == Some("r1"))
        .unwrap_or_else(|| panic!("missing r1 conflict in {}", ran.line));
    assert_eq!(
        r1.get("enough"),
        Some(&Value::Bool(false)),
        "relaxing r1 alone leaves r2 denominator d2=0 everywhere: {}",
        ran.line
    );
    assert_eq!(
        r1.get("required_change"),
        Some(&Value::Null),
        "{}",
        ran.line
    );
    assert_eq!(r1.get("restored_bound"), Some(&Value::Null), "{}", ran.line);
    let notes = ran
        .payload()
        .get("notes")
        .and_then(Value::as_array)
        .unwrap();
    assert!(
        notes.iter().filter_map(Value::as_str).any(|n| {
            n.contains("`r1`") && n.contains("`r2`") && n.contains("zero denominator `d2`")
        }),
        "expected zero-denominator note for r2 in {notes:?}"
    );

    // Control: applying max = "2" to the blocked file must indeed be refused for zero d2.
    let applied_blocked = write_file(
        &dir,
        "applied-blocked.toml",
        &blocked_doc.replace("max = \"1\"", "max = \"2\""),
    );
    let refused = fchem(&["formulate", "limits", &applied_blocked]);
    assert_eq!(
        (refused.exit, refused.code()),
        (2, "FCHEM-RUNG-OUT-OF-DOMAIN"),
        "{}",
        refused.line
    );

    // Positive counterpart: when c >= 1/4 keeps d2 strictly positive, relaxing r1 to max = 2
    // genuinely restores feasibility with enough = true and passes when applied.
    let positive_doc = blocked_doc.replace(
        "[limits.no_c]\nkind = \"share\"\ningredient = \"c\"\nequal = \"0\"",
        "[limits.c_floor]\nkind = \"share\"\ningredient = \"c\"\nmin = \"1/4\"",
    );
    let positive_file = write_file(&dir, "positive.toml", &positive_doc);
    let pos_ran = fchem(&["formulate", "limits", &positive_file]);
    assert_eq!(pos_ran.exit, 0, "{}", pos_ran.line);
    assert_eq!(pos_ran.text("payload.status"), Some("infeasible"));
    let pos_conflicts = pos_ran
        .payload()
        .get("conflicts")
        .and_then(Value::as_array)
        .unwrap();
    let pos_r1 = pos_conflicts
        .iter()
        .find(|c| c.get("limit").and_then(Value::as_str) == Some("r1"))
        .unwrap();
    assert_eq!(
        pos_r1.get("enough"),
        Some(&Value::Bool(true)),
        "{}",
        pos_ran.line
    );
    assert_eq!(
        r(pos_r1
            .get("restored_bound")
            .and_then(Value::as_str)
            .unwrap()),
        r("2")
    );
    assert_eq!(
        r(pos_r1
            .get("required_change")
            .and_then(Value::as_str)
            .unwrap()),
        r("1")
    );
    let applied_positive = write_file(
        &dir,
        "applied-positive.toml",
        &positive_doc.replace("max = \"1\"", "max = \"2\""),
    );
    let feas = fchem(&["formulate", "limits", &applied_positive]);
    assert_eq!(feas.exit, 0, "{}", feas.line);
    assert_eq!(feas.text("payload.status"), Some("feasible"));

    assert_valid(&[ran.line, refused.line, pos_ran.line, feas.line]);
}
