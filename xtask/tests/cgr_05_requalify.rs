//! CGR-05 requalification (BD-060.02; plan §48.13): the exact-binomial OC recomputation reproduces the plan's computed
//! values, agrees with an independent floating-point oracle, a threshold change with no power analysis fails, and
//! numeric direction alone never decides: over at least 256 seeded edits (tightening and loosening, numerical and
//! statistical) CGR-05's verdict equals a first-principles oracle and each direction both passes and fails. The seed is
//! in each case's `inputs`; a failing case prints it.

mod ratchet_support;

use std::collections::BTreeMap;
use std::time::Instant;

use ratchet_support::{Rng, case_line, fixture, gates, swap, write_log};
use xtask::ratchet::bignum::Dec;
use xtask::ratchet::binomial::{Rate, recompute, upper_tail};
use xtask::ratchet::gate_tolerances::{TolInput, check_tolerances};
use xtask::ratchet::tol_file::TolFile;

fn rate(s: &str) -> Rate {
    Rate::from_dec(&Dec::parse(s).expect("decimal")).expect("rate")
}

/// `P[K > c]` for `K ~ Bin(n, p)` in f64, by the pmf recurrence: an oracle independent of the exact code.
fn tail_f64(n: u32, p: f64, c: u64) -> f64 {
    let mut pmf = (1.0 - p).powi(i32::try_from(n).expect("n fits"));
    let mut cdf = 0.0;
    for k in 0..=c.min(u64::from(n)) {
        cdf += pmf;
        let kf = k as f64;
        pmf *= (f64::from(n) - kf) / (kf + 1.0) * p / (1.0 - p);
    }
    (1.0 - cdf).max(0.0)
}

#[test]
fn plan_values_are_reproduced_exactly() {
    let cases = [
        (500, 11, "0.0052080443", "0.8192775417"),
        (500, 5, "0.3840378682", "0.9974894210"),
        (500, 12, "0.0019004932", "0.7361790820"),
        (1000, 18, "0.0069049948", "0.9880712339"),
    ];
    for (n, c, fr, det) in cases {
        let r = recompute(n, c, rate("0.01"), Some(rate("0.03"))).expect("recompute");
        assert_eq!(r.false_rejection.to_fixed(10), fr, "n={n} K<={c}");
        assert_eq!(r.detection.expect("alt").to_fixed(10), det, "n={n} K<={c}");
    }
}

#[test]
fn exact_tails_agree_with_the_float_oracle_and_are_monotone() {
    let mut rng = Rng(0x0BD0_6002);
    for case in 0..64 {
        let seed = rng.0;
        let n = 50 + u32::try_from(rng.below(550)).expect("fits");
        let places = 1 + u32::try_from(rng.below(3)).expect("fits");
        let num = 1 + rng.below(10u64.pow(places) / 5);
        let p_str = format!(
            "{:.*}",
            places as usize,
            num as f64 / 10f64.powi(places as i32)
        );
        let p = rate(&p_str);
        let c = rng.below(u64::from(n) / 4 + 1);
        let exact = upper_tail(n, p, c).expect("tail");
        let float = tail_f64(n, p_str.parse().expect("f64"), c);
        let got: f64 = exact.to_fixed(15).parse().expect("fixed");
        assert!(
            (got - float).abs() < 1e-9,
            "case {case} seed {seed:#x}: n={n} p={p_str} c={c}: exact {got} vs float {float}"
        );
        let next = upper_tail(n, p, c + 1).expect("tail");
        assert!(
            next <= exact,
            "case {case} seed {seed:#x}: tail must fall as K grows"
        );
    }
}

/// The OC record text for a generated region, stated from the exact recomputation.
fn record(n: u32, c: u64, power: bool) -> String {
    let r = recompute(n, c, rate("0.01"), Some(rate("0.03"))).expect("recompute");
    let mut s = format!(
        "schema = \"franken-chemistry-oc-record-v1\"\ngate = \"G-VV-CG5-05\"\nseeds = {n}\naccept_max_honest_failures = {c}\nnull_rate = 0.01\nmax_false_rejection = 0.01\nfalse_rejection = {}\n",
        r.false_rejection.to_fixed(10)
    );
    if power {
        s.push_str(&format!(
            "alternative_rate = 0.03\nmin_detection = 0.80\ndetection = {}\n",
            r.detection.expect("alt").to_fixed(10)
        ));
    }
    s.push_str("dependence = \"independent seeds\"\nmultiplicity = \"none at M0\"\n");
    s
}

const ROW: &str = "  { change = \"generated edit\", phase = \"M0\", bead = \"BD-060.02\", evidence = \"xtask/tests/cgr_05_requalify.rs\" },\n";

/// Bound `m * 10^-e` as an integer count of `10^-20`.
fn scaled(m: u64, e: u32) -> u128 {
    u128::from(m) * 10u128.pow(20 - e)
}

#[test]
fn numeric_direction_alone_never_decides_over_seeded_edits() {
    let base_text = fixture("cgr05_base.toml");
    let g = gates();
    let mut rng = Rng(0x0BD0_6020);
    let mut seen = BTreeMap::new();
    let mut lines = Vec::new();
    let cases = 320;
    for case in 0..cases {
        let seed = rng.next();
        let mut r = Rng(seed);
        let started = Instant::now();
        let with_row = r.below(4) != 0;
        let mut oc = BTreeMap::from([(
            "oc/cg5_05_n500_k11.toml".to_owned(),
            fixture("oc/cg5_05_n500_k11.toml"),
        )]);
        let (kind, direction, changed, oracle_ok, now_text, base_used);
        if r.below(2) == 0 {
            kind = "numerical";
            let enc_e = 11 + u32::try_from(r.below(6)).expect("fits");
            let (m, e) = (
                1 + r.below(9),
                7 + u32::try_from(r.below(10)).expect("fits"),
            );
            let bound = scaled(m, e);
            let old = scaled(1, 10);
            let enclosure = scaled(1, enc_e);
            let planted = scaled(4, 1);
            let wide = bound >= 10 * enclosure && planted >= 10 * bound;
            changed = bound != old;
            direction = if bound < old { "tighten" } else { "loosen" };
            oracle_ok = bound >= 10 * enclosure && (!changed || with_row);
            let ii = "bound            = 1e-10\nerror_enclosure  = 1e-14\nhonest_residual  = 0.0\nplanted_residual = 0.405465\nmargin_class     = \"wide\"\nhistory = [\n  { change = \"initial\", phase = \"M0\", bead = \"BD-060.05\", evidence = \"xtask/tests/cgr_05.rs\" },\n]\n\n[gate.\"G-VV-CG5-05\"]";
            let enc = format!("1e-{enc_e}");
            let base_ii = ii.replace(
                "error_enclosure  = 1e-14",
                &format!("error_enclosure  = {enc}"),
            );
            base_used = swap(&base_text, ii, &base_ii);
            let now_ii = base_ii
                .replace(
                    "bound            = 1e-10",
                    &format!("bound            = {m}e-{e}"),
                )
                .replace(
                    "\"wide\"",
                    if wide { "\"wide\"" } else { "\"thin-margin\"" },
                )
                .replace(
                    "evidence = \"xtask/tests/cgr_05.rs\" },\n]",
                    &format!(
                        "evidence = \"xtask/tests/cgr_05.rs\" }},\n{}]",
                        if with_row { ROW } else { "" }
                    ),
                );
            now_text = swap(&base_used, &base_ii, &now_ii);
        } else {
            kind = "statistical";
            let n = 300 + u32::try_from(r.below(901)).expect("fits");
            let c = r.below(31);
            let power = r.below(5) != 0;
            let fr = tail_f64(n, 0.01, c);
            let det = tail_f64(n, 0.03, c);
            if (fr - 0.01).abs() < 1e-7 || (det - 0.80).abs() < 1e-7 {
                continue;
            }
            changed = (n, c) != (500, 11);
            direction = if (c as f64) / f64::from(n) < 11.0 / 500.0 {
                "tighten"
            } else {
                "loosen"
            };
            oracle_ok = !changed || (fr <= 0.01 && det >= 0.80 && power && with_row);
            oc.insert("oc/gen.toml".to_owned(), record(n, c, power));
            base_used = base_text.clone();
            let mut t = swap(
                &base_text,
                "accept_max_honest_failures = 11\noc_record                  = \"oc/cg5_05_n500_k11.toml\"",
                &format!(
                    "accept_max_honest_failures = {c}\noc_record                  = \"oc/{}\"",
                    if changed {
                        "gen.toml"
                    } else {
                        "cg5_05_n500_k11.toml"
                    }
                ),
            );
            if with_row {
                t = swap(
                    &t,
                    "evidence = \"oc/cg5_05_n500_k11.toml\" },\n]",
                    &format!("evidence = \"oc/cg5_05_n500_k11.toml\" }},\n{ROW}]"),
                );
            }
            now_text = t;
        }
        if !changed {
            continue;
        }
        let b = TolFile::parse(&base_used)
            .unwrap_or_else(|e| panic!("case {case} seed {seed:#x}: base: {e}"));
        let n = TolFile::parse(&now_text)
            .unwrap_or_else(|e| panic!("case {case} seed {seed:#x}: candidate: {e}"));
        let v = check_tolerances(&TolInput {
            base: Some(&b),
            now: &n,
            base_oc: &oc,
            now_oc: &oc,
            gates: &g,
            live_default: &BTreeMap::new(),
            exists: None,
        });
        let fs: Vec<String> = v.findings().map(ToString::to_string).collect();
        assert_eq!(
            v.is_ok(),
            oracle_ok,
            "case {case} seed {seed:#x} ({kind}, {direction}, row {with_row}): oracle {oracle_ok}, CGR-05 {fs:?}\n{now_text}"
        );
        *seen.entry((direction, oracle_ok)).or_insert(0) += 1;
        lines.push(case_line(
            "BD-060.02",
            &format!("cgr-05/direction-property/{case}"),
            started,
            true,
            &[
                ("seed", &seed.to_le_bytes()),
                ("candidate", now_text.as_bytes()),
            ],
            &[
                ("seed", seed.to_string()),
                ("kind", format!("\"{kind}\"")),
                ("direction", format!("\"{direction}\"")),
                (
                    "verdict",
                    format!("\"{}\"", if oracle_ok { "PASS" } else { "FAIL" }),
                ),
            ],
        ));
    }
    assert!(lines.len() >= 256, "only {} changed cases", lines.len());
    for d in ["tighten", "loosen"] {
        for ok in [true, false] {
            assert!(
                seen.get(&(d, ok)).copied().unwrap_or(0) > 0,
                "no {d} case with verdict {ok}: {seen:?}"
            );
        }
    }
    write_log("cgr_05_requalify.jsonl", &lines);
}
