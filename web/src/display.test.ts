/** FW-69.01: displays never round an interval inward. One formatter, `outward`, prints every range the site shows. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { exactOf, outward } from "./figures/shared";

type Q = [bigint, bigint];
const le = ([a, b]: Q, [c, d]: Q) => a * d <= c * b;
const parse = (s: string) => exactOf(s.replaceAll(",", ""));
const ends = (text: string): [string, string] => {
  const [a = "", b = a] = text.split("–");
  return [a, b];
};
/** True when the printed range contains the exact interval. */
const encloses = (text: string, lo: number | string, hi: number | string) => {
  const [a, b] = ends(text);
  return le(parse(a), exactOf(lo)) && le(exactOf(hi), parse(b));
};

function* cases(seed: number, n: number) {
  let s = seed >>> 0;
  const r = () => ((s = (s + 0x6d2b79f5) >>> 0), (((s ^ (s >>> 15)) * (s | 1)) >>> 0) / 2 ** 32);
  for (let i = 0; i < n; i++) {
    const d = Math.floor(r() * 7);
    if (i % 2) {
      const lo = (r() - 0.3) * 10 ** Math.floor(r() * 7);
      yield { lo, hi: lo + r() * 10 ** Math.floor(r() * 4 - 2), d } as { lo: number | string; hi: number | string; d: number };
    } else {
      const den = BigInt(1 + Math.floor(r() * 1e9));
      const a = BigInt(Math.floor(r() * 1e12)) - 10n ** 11n;
      yield { lo: `${a}/${den}`, hi: `${a + BigInt(Math.floor(r() * 1e6))}/${den}`, d };
    }
  }
}

test("exactOf reads doubles, decimals and fractions exactly", () => {
  expect(exactOf(0.5)).toEqual([1n, 2n]);
  expect(exactOf(0.1)).toEqual([3602879701896397n, 36028797018963968n]);
  expect(exactOf("-12.50")).toEqual([-1250n, 100n]);
  expect(exactOf("87151535349/2098471270")).toEqual([87151535349n, 2098471270n]);
  expect(exactOf("3e-2")).toEqual([3n, 100n]);
  expect(() => exactOf(Number.NaN)).toThrow();
  expect(() => exactOf("1/0")).toThrow();
});

test("every printed range encloses the exact interval it stands for", () => {
  let n = 0;
  for (const { lo, hi, d } of cases(69, 20000)) {
    const text = outward(lo, hi, d);
    if (!encloses(text, lo, hi)) throw Error(`inward: ${lo}..${hi} at ${d} printed ${text}`);
    n++;
  }
  expect(n).toBe(20000);
  expect(outward(44.04, 45.21, 1)).toBe("44.0–45.3");
  expect(outward("1/3", "1/3", 2)).toBe("0.33–0.34");
  expect(outward("1/4", "1/4", 2)).toBe("0.25");
  expect(outward(-0.05, 0.05, 1)).toBe("-0.1–0.1");
  expect(outward(1234.5, 1234.5, 1, { group: true })).toBe("1,234.5");
  expect(outward("2.5000", "2.7500", 4, { trim: true })).toBe("2.5–2.75");
});

test("the property fails on the two inward formatters the site used before", () => {
  // Planted negatives: rounding to nearest, and floor/ceil done in floating point. Each must be caught.
  const num = (v: number | string) => Number(exactOf(v)[0]) / Number(exactOf(v)[1]);
  const nearest = (lo: number | string, hi: number | string, d: number) => `${num(lo).toFixed(d)}–${num(hi).toFixed(d)}`;
  const floaty = (lo: number, hi: number, d: number) =>
    `${(Math.floor(lo * 10 ** d) / 10 ** d).toFixed(d)}–${(Math.ceil(hi * 10 ** d) / 10 ** d).toFixed(d)}`;
  let nearestCaught = 0;
  for (const { lo, hi, d } of cases(70, 5000)) {
    const text = nearest(lo, hi, d);
    if (!encloses(text, lo, hi)) nearestCaught++;
  }
  expect(nearestCaught).toBeGreaterThan(100);
  // A double just below a four-decimal value: floating-point scaling lands on the integer above it.
  let floatyCaught = 0;
  for (let k = 1; k < 200000 && floatyCaught === 0; k++) {
    const x = k / 1e4;
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, x);
    view.setBigUint64(0, view.getBigUint64(0) - 1n);
    const below = view.getFloat64(0); // the double just under x
    if (below < x && !encloses(floaty(below, below, 4), below, below)) floatyCaught++;
    if (!encloses(outward(below, below, 4), below, below)) throw Error(`outward failed at ${below}`);
  }
  expect(floatyCaught).toBe(1);
});

test("no range is assembled outside the formatter", () => {
  // A template that joins two interpolations with an en dash bypasses `outward`. Two reviewed exceptions remain.
  const allowed = [
    "Math.log10(1 / (2 * Math.PI * 5e-9)).toFixed(1)}–${", // a schematic order-of-magnitude band, not an engine interval
    "range ${lo}–${hi}", // a cost record's own integers, printed unrounded in a tooltip
    "return a === b ? a : `${a}–${b}`;", // the formatter itself
  ];
  const root = join(import.meta.dir);
  const found: string[] = [];
  for (const name of new Bun.Glob("**/*.ts").scanSync({ cwd: root })) {
    if (name.endsWith(".test.ts")) continue;
    readFileSync(join(root, name), "utf8")
      .split("\n")
      .forEach((line, i) => {
        if (line.includes("}–${") && !allowed.some((a) => line.includes(a))) found.push(`${name}:${i + 1}`);
      });
  }
  expect(found).toEqual([]);
});
