/** Credit only latent heat that must have been taken up early enough for
 * diffusion to cool the source face. See the proof in CALCULATOR.md.
 * One uniform pad, one mass and a continuous, piecewise linear heating law.
 */
import { cmp, half, minus, over, plus, reduced, text, times, type Fraction } from "./batch-math";

const ZERO: Fraction = [0n, 1n];
const ONE: Fraction = [1n, 1n];
const FLOOR: Fraction = [19n, 20n];

/** Integral of max(0, b - T) for the steepest linear profile with a
 * specified mean. This dominates the same integral for any actual profile
 * with at least this mean and a dimensionless-depth slope in [-B, 0].
 */
function deficit(b: Fraction, mean: Fraction, B: Fraction) {
  const mid = minus(b, mean);
  const end = plus(mid, half(B));
  if (end[0] <= 0n) return ZERO;
  return cmp(mid, half(B)) >= 0n ? mid : over(half(times(end, end)), B);
}

type Chart = readonly { rise: Fraction; low: Fraction }[];
type Thermal = { q: Fraction; t: Fraction; d: Fraction; k: Fraction; head: Fraction; capacity: Fraction };

function priorTerms(chart: Chart, { q, t, d, k, head, capacity }: Thermal, minimum?: Fraction) {
  const lag = times([4n, 9n], over(times(capacity, d), k));
  if (cmp(t, lag) <= 0n || minimum?.[0] === 0n) return null;
  const B = over(times(q, d), k);
  const sensible = plus(over(times(q, t), capacity), times([1n, 3n], B));
  if (cmp(sensible, head) <= 0n) return null;

  // Absorbing target by (t - lag) subtracts at least the excess from
  // the sensible-only face temperature at t. Anything later only helps.
  const target = reduced(over(times(capacity, minus(sensible, head)), FLOOR));
  if (minimum && cmp(target, minimum) > 0n) return null;
  const early = reduced(minus(t, lag));
  const cutoff = minus(times(q, early), target);
  if (cutoff[0] <= 0n) return null;
  const mean = reduced(over(cutoff, capacity));

  // Below this mean, conservation alone implies the target. At or above
  // it, a segment from a to b contributes at least the positive part of
  // 1 - integral(max(0, b - T))/(b - a), weighted by its height.
  let fraction = ZERO;
  for (let i = 1; i < chart.length; i++) {
    const a = chart[i - 1]!, b = chart[i]!;
    const width = minus(b.rise, a.rise);
    const loss = deficit(b.rise, mean, B);
    if (cmp(loss, width) < 0n) {
      const part = minus(ONE, over(loss, width));
      fraction = reduced(plus(fraction, times(minus(b.low, a.low), part)));
    }
  }
  return { early, lag, target, mean, fraction };
}

export function priorAbsorption(chart: Chart, input: Thermal & { minimum: Fraction }) {
  const terms = priorTerms(chart, input, input.minimum);
  if (!terms) return null;
  const { early, lag, target, mean, fraction } = terms;
  const credit = times(input.minimum, fraction);
  if (cmp(credit, target) < 0n) return null;
  return {
    by_s: text(early), lag_s: text(lag), kernel_lower: text(FLOOR),
    required_early_absorption_J_m2: text(target),
    split_mean_rise_K: text(mean), latent_lower_if_mean_at_least_J_m2: text(credit),
  };
}

/** Steepest segment slope overlapping [0, head] with positive width.
 * A segment starting at or above head meets [0, head] in at most one point,
 * so it cannot contribute along any feasible trajectory with 0 <= T <= head.
 * A segment straddling head contributes its full slope unchanged.
 */
function maxSlope(chart: Chart, head: Fraction) {
  let steepest = ZERO;
  for (let i = 1; i < chart.length; i++) {
    const a = chart[i - 1]!, b = chart[i]!;
    if (cmp(a.rise, head) >= 0n) continue;
    const slope = over(minus(b.low, a.low), minus(b.rise, a.rise));
    if (cmp(slope, steepest) > 0n) steepest = slope;
  }
  return reduced(steepest);
}

/** Invert the same necessary and sufficient tests at fixed q, mass and
 * chart. Each threshold is a recovered heat per article. A null threshold
 * means no finite heat reaches it. Equality passes the respective test.
 */
type Heat = Fraction | null;

function threshold(deficit: Fraction, perUnit: Fraction): Heat {
  if (deficit[0] <= 0n) return ZERO;
  return perUnit[0] > 0n ? reduced(over(deficit, perUnit)) : null;
}

function either(a: Heat, b: Heat): Heat {
  return !a || (b && cmp(b, a) < 0n) ? b : a;
}

export function heatTargets(chart: Chart, input: Thermal, area: Fraction, sensibleAlone: boolean,
  curve: { base: Fraction; floor: Fraction; cap: Fraction } | null) {
  if (!curve) return { necessary_J: null, sufficient_J: null };
  const { q, t, d, k, head, capacity } = input;
  const demand = times(q, t);
  const B = over(times(q, d), k);
  const sensible = times(capacity, head);
  const missing = minus(demand, sensible);
  const moment = over(times(demand, B), times([2n, 1n], head));
  const required = cmp(demand, moment) >= 0n ? demand : moment;
  const basic = threshold(minus(required, sensible), curve.cap);

  // The late cap is a maximum. Either the lag covers the experiment,
  // or storage time minus the diffusion penalty reaches t.
  const slope = maxSlope(chart, head);
  const lag = threshold(minus(over(times([6n, 1n], times(k, t)), d), capacity), slope);
  const late = threshold(plus(missing, times([1n, 4n], times(B, capacity))),
    plus(curve.cap, times([1n, 6n], times(B, slope))));
  const extra = either(lag, late);
  const necessary = basic && extra && (cmp(basic, extra) >= 0n ? basic : extra);

  let sufficient = sensibleAlone ? ZERO : threshold(minus(demand, curve.base), curve.floor);
  if (sufficient?.[0] !== 0n) {
    const early = priorTerms(chart, input);
    if (early) sufficient = either(sufficient, threshold(early.target, early.fraction));
  }
  if (sufficient && (!necessary || cmp(necessary, sufficient) > 0n))
    throw Error("Inconsistent recovered heat thresholds.");
  return { necessary_J: necessary && text(times(area, necessary)),
    sufficient_J: sufficient && text(times(area, sufficient)) };
}

/** Necessary comparison on the last M*d/(6*k) seconds. M bounds the
 * full areal heat capacity over the reachable interval [0, head], using
 * the steepest segment with positive-width overlap (including any crossing
 * segment unchanged). Even with that much capacity, the source face rises
 * above the earlier mean. As q rises, head cannot increase, so the reachable
 * slope and lag cannot increase, penalty cannot decrease and storageTime
 * falls, keeping min(storageTime, max(lag, storageTime - penalty))
 * nonincreasing in q.
 */
export function lateDiffusion(
  chart: Chart,
  { d, k, head, capacity, full, storageTime }: {
    d: Fraction; k: Fraction; head: Fraction; capacity: Fraction; full: Fraction; storageTime: Fraction;
  },
) {
  const extra = reduced(times(full, maxSlope(chart, head)));
  const maximum = plus(capacity, extra);
  const lag = times([1n, 6n], over(times(maximum, d), k));
  // Earlier mean >= [q(t - lag) - accessible latent]/capacity.
  // Face rise at t >= earlier mean + q(lag/M + d/(4k)).
  // For t below the lag itself, retain the original storage bound.
  const penalty = times(over(d, k), minus(times(capacity, [1n, 4n]), times(extra, [1n, 6n])));
  if (penalty[0] <= 0n || cmp(storageTime, lag) <= 0n) return null;
  const shortened = minus(storageTime, penalty);
  const time = cmp(shortened, lag) < 0n ? lag : shortened;
  return {
    time,
    report: { capacity_upper_J_m2K: text(maximum), lag_s: text(lag), duration_upper_s: text(time) },
  };
}
