//! The exact one-sided binomial test behind every empirical grant condition (GR-2's ranking-risk contract, GR-3's
//! ordinal and magnitude arms; G-CLM-01's "exact one-sided lower bound on the success probability reaches p₀ at its
//! allocated α", §25.8, §50.2).
//!
//! The Clopper–Pearson lower bound at level α reaches p₀ exactly when P[X ≥ k | n, p₀] ≤ α for X ~ Binomial(n, p₀)
//! (the bound and the test are dual), so the test is computed directly, in log space. Binary64 arithmetic: the tail is
//! a sum of positive terms evaluated the same way on every run of one ISA; a tail within rounding of α can fall either
//! side on another ISA (the determinism row says same-isa).

/// `P[X ≥ k]` for `X ~ Binomial(n, p)`, `0 < p < 1`.
pub(crate) fn upper_tail(n: u32, k: u32, p: f64) -> f64 {
    if k == 0 {
        return 1.0;
    }
    if k > n {
        return 0.0;
    }
    let (ln_p, ln_q) = (p.ln(), (1.0 - p).ln());
    // ln C(n, i) built incrementally from ln C(n, 0) = 0.
    let mut ln_choose = 0.0f64;
    let mut terms = Vec::with_capacity((n - k + 1) as usize);
    for i in 0..=n {
        if i > 0 {
            ln_choose += f64::from(n - i + 1).ln() - f64::from(i).ln();
        }
        if i >= k {
            terms.push(ln_choose + f64::from(i) * ln_p + f64::from(n - i) * ln_q);
        }
    }
    let max = terms.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let sum: f64 = terms.iter().map(|t| (t - max).exp()).sum();
    (max + sum.ln()).exp().min(1.0)
}

/// Whether `successes` out of `n` independent units clear success probability `p0` at one-sided level `alpha`: the
/// exact lower bound reaches `p0`, i.e. `P[X ≥ successes | n, p0] ≤ alpha`.
pub(crate) fn lower_bound_reaches(successes: u32, n: u32, p0: f64, alpha: f64) -> bool {
    n > 0 && successes <= n && upper_tail(n, successes, p0) <= alpha
}

#[cfg(test)]
mod tests {
    use super::{lower_bound_reaches, upper_tail};

    /// §50.2 G-CLM-01's worked numbers: at n = 20, α = 0.05 and p₀ = 0.75 the ordinal arm needs ≥ 19 correct signs.
    #[test]
    fn g_clm_01_worked_numbers_need_19_of_20() {
        assert!(lower_bound_reaches(19, 20, 0.75, 0.05));
        assert!(lower_bound_reaches(20, 20, 0.75, 0.05));
        assert!(!lower_bound_reaches(18, 20, 0.75, 0.05));
        // P[X ≥ 19] = 20·0.75¹⁹·0.25 + 0.75²⁰ = 0.0243126… and P[X ≥ 18] = 0.0912604… (exact sums, python3 comb).
        let tail = upper_tail(20, 19, 0.75);
        assert!((tail - 0.024_312_624_865_160_6).abs() < 1e-12, "{tail}");
        assert!((upper_tail(20, 18, 0.75) - 0.091_260_432_464_878_3).abs() < 1e-12);
    }

    #[test]
    fn tails_are_probabilities_and_monotone_in_k() {
        for n in [1u32, 5, 20, 37, 200] {
            let mut last = 1.0f64;
            for k in 0..=n + 1 {
                let t = upper_tail(n, k, 0.8);
                assert!((0.0..=1.0).contains(&t), "n {n} k {k}: {t}");
                assert!(t <= last + 1e-15, "n {n} k {k}: {t} > {last}");
                last = t;
            }
        }
        assert!(!lower_bound_reaches(0, 0, 0.75, 0.05), "no units, no pass");
    }
}
