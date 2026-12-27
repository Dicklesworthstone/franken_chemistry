/** Exact fractions shared by the local batch calculations. */
import { BadInput } from "./batch-input";
import { exactOf } from "./figures/shared";

export type Fraction = [bigint, bigint];
export type Quantity = { lo: string; hi: string; unit: string };

export const plus = ([a, b]: Fraction, [c, d]: Fraction): Fraction => [a * d + c * b, b * d];
export const minus = ([a, b]: Fraction, [c, d]: Fraction): Fraction => [a * d - c * b, b * d];
export const times = ([a, b]: Fraction, [c, d]: Fraction): Fraction => [a * c, b * d];
export const over = ([a, b]: Fraction, [c, d]: Fraction): Fraction => [a * d, b * c];
export const cmp = ([a, b]: Fraction, [c, d]: Fraction) => a * d - c * b;
export const half = ([a, b]: Fraction): Fraction => [a, 2n * b];

export function reduced([n, d]: Fraction): Fraction {
  if (n < 0n || d <= 0n) throw Error("Invalid sign in the batch calculation.");
  let a = n, b = d;
  while (b) [a, b] = [b, a % b];
  return [n / a, d / a];
}

export function text(q: Fraction) {
  const [n, d] = reduced(q);
  return d === 1n ? String(n) : `${n}/${d}`;
}

export function decimal(s: string, label: string, allowZero = false) {
  if (!/^[0-9]{1,12}(?:\.[0-9]{1,12})?$/.test(s))
    throw new BadInput(`Give ${label} as a decimal with up to 12 digits on either side of the point.`);
  const q = exactOf(s);
  if (!allowZero && q[0] === 0n) throw new BadInput(`Give a positive ${label}.`);
  return q;
}

export function quantity(q: Quantity, unit: string, allowZero = false): [Fraction, Fraction] {
  if (q.unit !== unit || typeof q.lo !== "string" || typeof q.hi !== "string")
    throw Error(`Expected exact ${unit} bounds.`);
  const lo = exactOf(q.lo), hi = exactOf(q.hi);
  if (lo[0] < 0n || (!allowZero && lo[0] === 0n) || cmp(lo, hi) > 0n) throw Error(`Expected ordered ${unit} bounds in range.`);
  return [lo, hi];
}
