import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { heatCases } from "./experiments";
import { checkJointHeat, heatDigest, heatExercise, heatView, type JointHeat } from "./joint-heat";

const data = heatCases();
const fw = join(import.meta.dir, "../../docs/delivery/FW-82");
const hash = (item: JointHeat) => createHash("sha256").update(JSON.stringify(item)).digest("hex");

test("the two contacts are the reviewed examples, with no admission", () => {
  for (const name of ["gain-plate.json", "gain-balance.json"])
    expect(data.sources[name]).toBe(createHash("sha256").update(readFileSync(join(fw, name))).digest("hex"));
  expect(hash(data)).toBe(heatDigest);
  const html = heatExercise(data, "method");
  expect(html).toContain("Heat balance · Synthetic");
  expect(html).toContain("data-heat-controls hidden");
  expect(html).toContain("No pair meets both targets");
  expect(html).toContain("100 face · 0 melting");
  expect(html).toContain("Each falls short by 3 J/m²");
});

// The fixed indications imply x=100g and x+y=100+3r0-r1, with rear gain
// (x-40-r0)/60. Intersect the three intervals for r0, then enumerate all
// pairwise intersections of the eight resulting bounds. Units are mJ/m².
function extremes(t: number) {
  const walls: [number, number, number][] = [
    [1, 0, 105000], [-1, 0, -95000], [0, 1, 10000], [0, -1, 10000],
    [1, 1, 100000 + 4 * t], [-1, -1, -100000 + 4 * t],
    [2, -1, 218000 + t], [-2, 1, -182000 + t],
  ];
  const points = new Set<string>();
  for (const [a, b, c] of walls) {
    for (const [d, e, f] of walls) {
      const det = a * e - d * b;
      if (!det) continue;
      const x = c * e - f * b, y = a * f - d * c;
      if (walls.every(([p, q, r]) => Math.sign(det) * (p * x + q * y - r * det) <= 0)) {
        expect(Number.isInteger(x / det) && Number.isInteger(y / det)).toBeTrue();
        points.add([x / det, y / det].join());
      }
    }
  }
  return points;
}

test("all 201 closures match the original heat equations and the best common margin", () => {
  let count = 0, compatible = 0;
  for (let i = 0; i <= 200; ++i) {
    const { row, tolerance, command } = heatView(data, i);
    const t = i * 10;
    expect(row.t).toBe(t);
    expect(tolerance).toBe((i / 100).toFixed(2));
    expect(command).toEndWith(`--tolerance ${tolerance} --min-gains 103 3 --json`);
    const vertices = extremes(t);
    expect(row.polygon.length).toBe(vertices.size);
    for (const [k, [x, y]] of row.polygon.entries()) {
      expect(vertices.has([x, y].join())).toBeTrue();
      const [u, v] = row.polygon[(k + 1) % row.polygon.length]!;
      expect(row.polygon.every(([a, b]) => (u - x) * (b - y) >= (v - y) * (a - x))).toBeTrue();
    }
    count += row.polygon.length;
    expect(row.cuts).toEqual([[100000 + 2 * t, 60000 + t, 20000, 20000, t],
      [200000 + 4 * t, 180000 + 3 * t, 0, 20000 + 2 * t, t ? -t : 0]]);
    expect(row.best).toEqual([100000 + 2 * t, 2 * t]);
    expect(row.margin).toBe(2 * t - 3000);
    expect(row.status).toBe(t < 1500 ? "outside" : "unresolved");
    expect(row.compatible).toBe(t >= 1500);
    if (row.compatible) compatible++;
  }
  expect(count).toBe(1134);
  expect(compatible).toBe(51);
});

test("a single equality is distinguished from a miss, a strict fit and a universal pass", () => {
  expect(heatView(data, 149).reason).toContain("short by 0.02 J/m²");
  expect(heatView(data, 150).conclusion).toContain("Just one");
  expect(heatView(data, 150).pair).toBe("103 face · 3 melting");
  expect(heatView(data, 151).reason).toContain("by 0.02 J/m²");
  expect(heatView(data, 200).conclusion).toContain("Some pairs");
  for (const index of [-1, .5, NaN, 201]) expect(() => heatView(data, index)).toThrow();
});

test("missing cases, substituted sources, invented authority and changed balances fail closed", () => {
  for (const edit of [
    (d: JointHeat) => { d.rows.splice(99, 1); },
    (d: JointHeat) => { d.rows[5]!.polygon.reverse(); },
    (d: JointHeat) => { d.sources["gain-plate.json"] = "unreviewed"; },
    (d: JointHeat) => { Object.assign(d, { origin: "measured" }); },
    (d: JointHeat) => { Object.assign(d, { admitted: true, grants: ["comfort"] }); },
    (d: JointHeat) => { d.rows[150]!.cuts[1][3]++; },
    (d: JointHeat) => { d.rows[149]!.compatible = true; },
    (d: JointHeat) => { d.rows[199]!.margin--; },
  ]) {
    const copy = structuredClone(data);
    edit(copy);
    expect(() => checkJointHeat(copy, hash(copy))).toThrow();
  }
});
