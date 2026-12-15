/** Check the geometry shown by the figure. Rust alone decides the batch verdict.
 * Cross products keep every comparison exact, even when two scales render as the same decimal.
 */
import type { CommandConflict, OffsetLine, ScaleBound } from "./engine";

type Q = readonly [bigint, bigint];
function q(s: string): Q {
  if (typeof s !== "string" || !/^-?\d{1,39}(?:\/[1-9]\d{0,38})?$/.test(s)) throw Error("Invalid weighing fraction");
  const [n, d = "1"] = s.split("/");
  return [BigInt(n!), BigInt(d)];
}
const diff = ([a, b]: Q, [c, d]: Q): Q => [a * d - b * c, b * d];
const add = ([a, b]: Q, [c, d]: Q): Q => [a * d + b * c, b * d];
const mul = ([a, b]: Q, [c, d]: Q): Q => [a * c, b * d];
const cmp = (x: Q, y: Q) => diff(x, y)[0];
export const isMilligrams = (grams: string, mg: number) => cmp(q(grams), [BigInt(mg), 1000n]) === 0n;
function ratio([a, b]: Q, [c, d]: Q) {
  let n = a * d, m = b * c;
  if (!m) throw Error("Parallel weighing constraints");
  if (m < 0n) { m = -m; n = -n; }
  let x = n < 0n ? -n : n, y = m;
  while (y) [x, y] = [y, x % y];
  return m === x ? String(n / x) : `${n / x}/${m / x}`;
}

type Interval = { lo: string; hi: string };
type Slot = { slot: string; programmed_g: string; indicated: Interval };
type Limits = { scale: Interval; offset: Interval };
export type Explanation = { source: "engine" | "geometry"; conflict: CommandConflict };

function validate(ok: boolean) {
  if (!ok) throw Error("The weighing evidence disagrees with the record");
}

/** For an older module, explain a flagged reading only when a single point or two point
 * readings visibly contradict the balance. This never finds or changes a batch verdict.
 * In particular, no search over the interval-valued ingredients is performed here. */
function pointConflict(slots: Slot[], cal: Limits): CommandConflict {
  const points = slots.filter((r) => r.indicated.lo === r.indicated.hi)
    .map((r) => ({ slot: r.slot, mass_g: r.programmed_g, reading_g: r.indicated.lo }));
  const edge = (mass_g: string): OffsetLine => ({ slot: null, mass_g, reading_g: "0" });
  const pairs: [OffsetLine, OffsetLine][] = [];
  for (const point of points) pairs.push([edge(cal.offset.lo), point], [point, edge(cal.offset.hi)]);
  if (points.length === 2) pairs.push([points[0]!, points[1]!], [points[1]!, points[0]!]);
  for (const [lower, upper] of pairs) {
    const names = [lower.slot, upper.slot].filter((id): id is string => id !== null);
    const gap = diff(q(upper.mass_g), q(lower.mass_g));
    const slope = diff(q(upper.reading_g), q(lower.reading_g));
    if (slope[0] === 0n) {
      if (gap[0] < 0n) return { kind: "parallel", slots: names, lower, upper };
      continue;
    }
    const bound: ScaleBound = { source: "pair", scale: ratio(gap, slope), lower, upper };
    if (slope[0] > 0n && cmp(q(bound.scale), q(cal.scale.lo)) < 0n)
      return { kind: "crossing", slots: names, floor: { source: "calibration", scale: cal.scale.lo }, ceiling: bound };
    if (slope[0] < 0n && cmp(q(bound.scale), q(cal.scale.hi)) > 0n)
      return { kind: "crossing", slots: names, floor: bound, ceiling: { source: "calibration", scale: cal.scale.hi } };
  }
  throw Error("The engine must supply the conflicting constraints for this record");
}

/** Re-read both sides of each citation and substitute the claimed bound into the original lines. */
function checkConflict(c: CommandConflict, rows: Map<string, Slot>, cal: Limits) {
  const cited = new Set<string>();
  function line(l: OffsetLine, lower: boolean) {
    if (l.slot === null) {
      validate(l.reading_g === "0" && l.mass_g === (lower ? cal.offset.lo : cal.offset.hi));
    } else {
      const row = rows.get(l.slot);
      validate(!!row && row.programmed_g === l.mass_g && l.reading_g === (lower ? row.indicated.hi : row.indicated.lo));
      cited.add(l.slot);
    }
  }
  function bound(b: ScaleBound, floor: boolean) {
    const s = q(b.scale);
    if (b.source === "calibration") {
      validate(b.scale === (floor ? cal.scale.lo : cal.scale.hi));
    } else {
      validate(b.source === "pair");
      line(b.lower, true);
      line(b.upper, false);
      const slope = cmp(q(b.lower.reading_g), q(b.upper.reading_g));
      validate(floor ? slope > 0n : slope < 0n);
      const offset = (l: OffsetLine) => diff(q(l.mass_g), mul(q(l.reading_g), s));
      validate(cmp(offset(b.lower), offset(b.upper)) === 0n);
    }
    return s;
  }
  if (c.kind === "parallel") {
    line(c.lower, true);
    line(c.upper, false);
    validate(cmp(q(c.lower.reading_g), q(c.upper.reading_g)) === 0n && cmp(q(c.lower.mass_g), q(c.upper.mass_g)) > 0n);
  } else {
    validate(c.kind === "crossing");
    validate(cmp(bound(c.floor, true), bound(c.ceiling, false)) > 0n);
  }
  validate(Array.isArray(c.slots) && cited.size > 0 && c.slots.length === cited.size &&
    [...cited].every((name, i) => c.slots[i] === name));
}

function inside(x: Q, interval: Interval) {
  return cmp(q(interval.lo), x) <= 0n && cmp(x, q(interval.hi)) <= 0n;
}

// An interior endpoint needs tight lines which separate in the direction of extension.
// Evaluate only the two reported endpoints, with no scale search.
function checkEndpoint(s: Q, minimum: boolean, rows: Slot[], cal: Limits) {
  validate(inside(s, cal.scale));
  const low = [{ offset: q(cal.offset.lo), r: q("0") }];
  const high = [{ offset: q(cal.offset.hi), r: q("0") }];
  for (const row of rows) {
    const line = (r: Q) => ({ offset: diff(q(row.programmed_g), mul(s, r)), r });
    low.push(line(q(row.indicated.hi)));
    high.push(line(q(row.indicated.lo)));
  }
  let blocked = cmp(s, q(minimum ? cal.scale.lo : cal.scale.hi)) === 0n;
  for (const l of low) for (const h of high) {
    const gap = cmp(h.offset, l.offset);
    validate(gap >= 0n);
    if (gap === 0n && (minimum ? cmp(l.r, h.r) : cmp(h.r, l.r)) > 0n) blocked = true;
  }
  validate(blocked);
}

export function explanation(j: Record<string, any>, requireCertificate = false): Explanation | undefined {
  if (j.ok === false) return;
  validate(j.ok === true);
  const slots: Slot[] = j.slots;
  const rows = new Map(slots.map((row) => [row.slot, row]));
  const cm = j.command_match;
  const cal: Limits = j.calibration;
  validate(rows.size === slots.length && slots.length > 0 && q(cal.scale.lo)[0] > 0n &&
    cmp(q(cal.scale.lo), q(cal.scale.hi)) <= 0n && cmp(q(cal.offset.lo), q(cal.offset.hi)) <= 0n);
  const seen = new Set<string>();
  let allFit = true;
  for (const projection of cm.projections) {
    const row = rows.get(projection.slot);
    if (!row || seen.has(row.slot)) throw Error("Missing or duplicate weighing slot");
    seen.add(row.slot);
    validate(q(row.indicated.lo)[0] >= 0n && cmp(q(row.indicated.lo), q(row.indicated.hi)) <= 0n);
    const mass = q(row.programmed_g);
    const min = add(mul(q(cal.scale.lo), q(row.indicated.lo)), q(cal.offset.lo));
    const max = add(mul(q(cal.scale.hi), q(row.indicated.hi)), q(cal.offset.hi));
    validate(cmp(min, q(projection.corrected.lo)) === 0n && cmp(max, q(projection.corrected.hi)) === 0n);
    const fits = cmp(min, mass) <= 0n && cmp(mass, max) <= 0n;
    validate(projection.contains_programmed === fits);
    allFit &&= fits;
  }
  validate(seen.size === slots.length && allFit === cm.all_slots_individually_compatible);
  if (cm.status === "compatible") {
    const w = cm.witness;
    validate(allFit && !("conflict" in cm) && w.scale === cm.feasible_scale.lo && Object.keys(w.indicated_g).length === rows.size);
    const scale = q(w.scale), offset = q(w.offset_g);
    const end = q(cm.feasible_scale.hi);
    validate(cmp(scale, end) <= 0n && inside(offset, cal.offset));
    checkEndpoint(scale, true, slots, cal);
    checkEndpoint(end, false, slots, cal);
    for (const row of slots) {
      const reading = q(w.indicated_g[row.slot]);
      validate(inside(reading, row.indicated) && cmp(diff(q(row.programmed_g), mul(scale, reading)), offset) === 0n);
    }
    return;
  }
  validate(cm.status === "incompatible" && cm.witness === null && cm.feasible_scale === null);
  const fromEngine = "conflict" in cm;
  if (!fromEngine && requireCertificate) throw Error("Missing engine conflict certificate");
  const conflict: CommandConflict = fromEngine ? cm.conflict : pointConflict(slots, cal);
  checkConflict(conflict, rows, cal);
  return { source: fromEngine ? "engine" : "geometry", conflict };
}
