//! Dilute gas second virial from rigid dimer energies (BD-554, origin/PROTOCOL.md).
//!
//! Classical rotations and translations. The tabulated potential is in units of
//! k_B K. We interpolate *each* orientation before applying the Mayer transform.
//! Positive weights allow us to keep the two contributions separately. They can
//! change together even when their difference looks fully converged.
//!
//! Estimates only. Neither a dense fluid model nor an error certificate.

use crate::domain;
use fchem_elements::Result;
use fchem_elements::enclosure::Interval;
use std::f64::consts::PI;

/// N_A times 10^-24 cm³ per cubic angstrom. The Avogadro constant is exact in SI.
const MOLAR: f64 = 0.602_214_076;
const MESH: &str = "Check radii in angstroms, normalized orientation weights and the complete repulsive inner shell. Recompute any missing pair energies.";
const TEMPERATURE: &str =
    "Supply a resolvable positive temperature in kelvin and check the attractive well depths.";

/// One orientation, with its full angular weight and one U/k_B per radius.
#[derive(Debug, Clone)]
pub struct Curve {
    pub weight: f64,
    pub energies_k: Vec<f64>,
}

/// Nodes per radial interval. The issued study uses 16. Keep 32 as a separate diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Order {
    Issued,
    Refined,
}

/// All fields in cm³/mol. Repulsion includes the closed core. Attraction is a magnitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Virial {
    pub repulsion: f64,
    pub attraction: f64,
    pub b2: f64,
    /// Counterfactual B₂ with the angular mean taken *before* the exponential.
    pub mean_energy_b2: f64,
}

/// e^x - 1 from the middle of an enclosure. Near zero it goes through tanh(x/2), because a difference from 1 would lose the small
/// terms of a weak tail.
fn expm1(x: f64) -> f64 {
    if x.abs() < 1.0 {
        let half = Interval::point(0.5 * x).tanh().midpoint();
        2.0 * half / (1.0 - half)
    } else {
        Interval::point(x).exp().midpoint() - 1.0
    }
}

#[derive(Default, Clone, Copy)]
struct Sum {
    main: f64,
    lost: f64,
}

impl Sum {
    fn add(&mut self, x: f64) {
        let next = self.main + x;
        self.lost += if self.main.abs() >= x.abs() {
            (self.main - next) + x
        } else {
            (x - next) + self.main
        };
        self.main = next;
    }

    fn total(self) -> f64 {
        self.main + self.lost
    }
}

// Evaluate P_n(x) and its derivative by the three-term Legendre recurrence.
fn legendre(n: i32, x: f64) -> (f64, f64) {
    let (mut a, mut b) = (1.0, x);
    for i in 2..=n {
        let k = f64::from(i);
        (a, b) = (b, ((2.0 * k - 1.0) * x * b - (k - 1.0) * a) / k);
    }
    (b, f64::from(n) * (a - x * b) / (1.0 - x * x))
}

// Fixed even orders. Reflect each converged positive root. No contribution from a knot edge.
fn rule(order: Order) -> Result<Vec<(f64, f64)>> {
    let n = match order {
        Order::Issued => 16,
        Order::Refined => 32,
    };
    let mut pairs = Vec::new();
    let mut previous = 1.0;
    for i in 1..=n / 2 {
        let angle = PI * (f64::from(i) - 0.25) / (f64::from(n) + 0.5);
        let mut x = Interval::point(angle).cos().midpoint();
        for _ in 0..10 {
            let (p, dp) = legendre(n, x);
            let dx = p / dp;
            x -= dx;
            if dx.abs() <= f64::EPSILON {
                break;
            }
        }
        let (p, dp) = legendre(n, x);
        let w = 2.0 / ((1.0 - x * x) * dp * dp);
        if !(0.0 < x && x < previous && (p / dp).abs() < 1e-14 && w.is_finite() && w > 0.0) {
            return Err(domain(
                "unresolved radial quadrature",
                "Check the Legendre roots and reproduce the frozen integration rule.",
            ));
        }
        previous = x;
        pairs.extend([(-x, w), (x, w)]);
    }
    Ok(pairs)
}

// Shape-preserving cubic Hermite interpolation, matching origin/fluid.py.
// A change of slope sign (including a plateau) forces a horizontal tangent.
fn endpoint(h: f64, next_h: f64, d: f64, next_d: f64) -> f64 {
    let raw = ((2.0 * h + next_h) * d - h * next_d) / (h + next_h);
    if raw.signum() != d.signum() || d == 0.0 {
        0.0
    } else if d.signum() != next_d.signum() && raw.abs() > 3.0 * d.abs() {
        3.0 * d
    } else {
        raw
    }
}

fn slopes(h: &[f64], u: &[f64]) -> Vec<f64> {
    let d: Vec<f64> = u
        .windows(2)
        .zip(h)
        .map(|(p, dx)| (p[1] - p[0]) / dx)
        .collect();
    let mut m = Vec::with_capacity(u.len());
    m.push(endpoint(h[0], h[1], d[0], d[1]));
    for (step, pair) in h.windows(2).zip(d.windows(2)) {
        let (a, b) = (pair[0], pair[1]);
        m.push(if a == 0.0 || b == 0.0 || a.signum() != b.signum() {
            0.0
        } else {
            let p = 2.0 * step[1] + step[0];
            let q = step[1] + 2.0 * step[0];
            (p + q) / (p / a + q / b)
        });
    }
    let j = h.len() - 1;
    m.push(endpoint(h[j], h[j - 1], d[j], d[j - 1]));
    m
}

fn interpolate(u: &[f64], m: &[f64], i: usize, h: f64, x: f64) -> f64 {
    let step = u[i + 1] - u[i];
    let left = h * m[i];
    let right = h * m[i + 1];
    u[i] + x * (left + x * (3.0 * step - 2.0 * left - right + x * (left + right - 2.0 * step)))
}

#[derive(Clone, Copy, Debug)]
struct Sample {
    energy: f64,
    volume: f64,
}

/// Compiled radial and angular nodes, reusable across temperatures. The potential
/// is infinite below the first radius and zero beyond the last.
#[derive(Debug)]
pub struct Pair {
    core: f64,
    samples: Vec<Sample>,
    means: Vec<Sample>,
    minimum_k: f64,
}

impl Pair {
    /// Prepare a bounded mesh of 3..=128 knots and 1..=128 orientations.
    ///
    /// # Errors
    /// Refuses incoherent, nonfinite, unnormalized or unclosed surfaces and
    /// radius or energy scales outside this small-molecule calculation.
    pub fn compile(radii_a: &[f64], curves: &[Curve], order: Order) -> Result<Self> {
        let r = radii_a;
        if !(3..=128).contains(&r.len())
            || !(1..=128).contains(&curves.len())
            || r.iter().any(|x| !(0.01..=1_000.0).contains(x))
            || r.windows(2).any(|p| p[1] - p[0] < 1e-9)
            || curves.iter().any(|c| {
                !(c.weight > 0.0 && c.weight.is_finite())
                    || c.energies_k.len() != r.len()
                    || c.energies_k[0] <= 0.0
                    || c.energies_k
                        .iter()
                        .any(|u| !u.is_finite() || u.abs() > 1.0e10)
            })
        {
            return Err(domain("invalid or unclosed dimer mesh", MESH));
        }
        let norm = curves.iter().map(|c| c.weight).sum::<f64>();
        if (norm - 1.0).abs() > 1e-12 {
            return Err(domain("dimer orientation weights must sum to one", MESH));
        }
        let h: Vec<f64> = r.windows(2).map(|p| p[1] - p[0]).collect();
        let tangents: Vec<_> = curves.iter().map(|c| slopes(&h, &c.energies_k)).collect();
        let nodes = rule(order)?;
        let count = h.len() * nodes.len();
        let mut pair = Self {
            core: 2.0 * PI * r[0] * r[0] * r[0] * MOLAR / 3.0,
            samples: Vec::with_capacity(count * curves.len()),
            means: Vec::with_capacity(count),
            minimum_k: 0.0,
        };
        for (i, &step) in h.iter().enumerate() {
            for &(node, weight) in &nodes {
                let x = (1.0 + node) / 2.0;
                let radius = r[i] + step * x;
                let shell = PI * step * weight * radius * radius * MOLAR;
                let mut mean = Sum::default();
                for (curve, m) in curves.iter().zip(&tangents) {
                    let energy = interpolate(&curve.energies_k, m, i, step, x);
                    let fraction = curve.weight / norm;
                    let volume = shell * fraction;
                    if !energy.is_finite() || volume <= 0.0 {
                        return Err(domain("unresolved dimer quadrature weight or energy", MESH));
                    }
                    pair.minimum_k = pair.minimum_k.min(energy);
                    mean.add(fraction * energy);
                    pair.samples.push(Sample { energy, volume });
                }
                pair.means.push(Sample {
                    energy: mean.total(),
                    volume: shell,
                });
            }
        }
        Ok(pair)
    }

    fn split(&self, t: f64) -> Result<(f64, f64)> {
        if !(t > 0.0 && t < 1.0e5 && self.minimum_k > -600.0 * t) {
            return Err(domain("unresolved Boltzmann weights", TEMPERATURE));
        }
        let mut rep = Sum::default();
        rep.add(self.core);
        let mut attr = Sum::default();
        for s in &self.samples {
            let term = s.volume * expm1(-s.energy / t);
            if s.energy >= 0.0 {
                rep.add(-term);
            } else {
                attr.add(term);
            }
        }
        Ok((rep.total(), attr.total()))
    }

    /// Evaluate the full classical orientational integral and the mean-energy diagnostic.
    ///
    /// # Errors
    /// Requires 0 < T < 100000 K and -U/k_BT < 600 at every quadrature point.
    pub fn at(&self, t: f64) -> Result<Virial> {
        let (repulsion, attraction) = self.split(t)?;
        let mut mean = Sum::default();
        mean.add(self.core);
        for s in &self.means {
            mean.add(-s.volume * expm1(-s.energy / t));
        }
        Ok(Virial {
            repulsion,
            attraction,
            b2: repulsion - attraction,
            mean_energy_b2: mean.total(),
        })
    }

    /// Numerical Boyle temperature on a closed search interval. With b = 1/T,
    /// B₂(b)/b is strictly decreasing. The core contributes C/b and every
    /// remaining term (1-exp(-b u))/b is nonincreasing for either sign of u.
    /// Thus opposite signs bracket the only root. No root in range gives None.
    ///
    /// # Errors
    /// Refuses unordered temperatures and unresolved Boltzmann weights.
    pub fn boyle(&self, mut low: f64, mut high: f64) -> Result<Option<f64>> {
        if low >= high {
            return Err(domain("unordered Boyle search temperatures", TEMPERATURE));
        }
        let value = |t| self.split(t).map(|(a, b)| a - b);
        let a = value(low)?;
        let b = value(high)?;
        if a > 0.0 || b < 0.0 {
            return Ok(None);
        }
        if a == 0.0 {
            return Ok(Some(low));
        }
        if b == 0.0 {
            return Ok(Some(high));
        }
        for _ in 0..64 {
            let mid = low.midpoint(high);
            if mid == low || mid == high {
                return Ok(Some(mid));
            }
            let y = value(mid)?;
            if y == 0.0 {
                return Ok(Some(mid));
            }
            if y < 0.0 {
                low = mid;
            } else {
                high = mid;
            }
        }
        Err(domain(
            "Boyle temperature unresolved on this interval",
            "Narrow the search interval around the sign change.",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_gauss_rule_integrates_through_degree_two_n_minus_one() {
        for order in [Order::Issued, Order::Refined] {
            let nodes = rule(order).unwrap();
            assert_eq!(nodes.len(), if order == Order::Issued { 16 } else { 32 });
            let mut powers = vec![1.0; nodes.len()];
            for d in 0..2 * nodes.len() {
                let mut value = 0.0;
                for ((x, w), p) in nodes.iter().zip(&mut powers) {
                    value += w * *p;
                    *p *= x;
                }
                let target = if d % 2 == 0 {
                    2.0 / (d + 1) as f64
                } else {
                    0.0
                };
                assert!(
                    (value - target).abs() < 4e-15,
                    "{order:?} degree {d}: {value}"
                );
            }
        }
    }

    #[test]
    fn cubic_tracks_turns_plateaus_and_limited_endpoints() {
        let h = [0.1, 1.7, 0.5, 0.25, 2.0, 3.0];
        let u = [1.0, 1.2, -1.0, -1.0, -0.2, 20.0, 19.0];
        let m = slopes(&h, &u);
        assert_eq!(&m[1..4], &[0.0; 3]);
        assert_eq!(m[6], -1.0);
        for (i, p) in u.windows(2).enumerate() {
            for j in 0..=100 {
                let y = interpolate(&u, &m, i, h[i], f64::from(j) / 100.0);
                assert!(y >= p[0].min(p[1]) - 1e-13 && y <= p[0].max(p[1]) + 1e-13);
            }
        }
        assert_eq!(slopes(&[1.0, 1.0], &[2.0, 2.1, 7.0])[0], 0.0);
        assert_eq!(slopes(&[1.0, 1.0], &[2.0, 3.0, 6.0])[1], 1.5);
    }
}
