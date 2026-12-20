import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fieldNotes } from "./field-notes";
import { hydrogenData, readHydrogen } from "./hydrogen";
import score from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-score.json";
import gas from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-gas.json";
import raw from "../../docs/delivery/BD-554/origin/diagnostics/H2.triple.json";
import lock from "../../docs/delivery/BD-554/origin/diagnostics/H2.triple-lock.json";
import tiltRaw from "../../docs/delivery/BD-554/origin/diagnostics/H2.tilt.json";
import tiltPlan from "../../docs/delivery/BD-554/origin/diagnostics/H2.tilt-lock.json";

test("the hydrogen section refuses changes to the forecast, its score or the gas", () => {
  const read = (name: string) => readFileSync(join(import.meta.dir, "../../docs/delivery/BD-554/origin/diagnostics", name));
  expect(readHydrogen(read)).toEqual(hydrogenData);
  for (const changed of Object.keys(hydrogenData.sources_sha256)) {
    expect(() => readHydrogen(name => name === changed ? Buffer.concat([read(name), Buffer.from(" ")]) : read(name)))
      .toThrow("Changed hydrogen input " + changed);
  }
});

test("the 92-orbital pointwise failure survives the near pass on the mean", () => {
  const test = hydrogenData.basisTest;
  expect(test.passed).toBeFalse();
  expect(test.tests).toEqual({ negative: true, poses: false, well: true });
  expect(test.rows.filter(r => !r.hit).map(r => [r.r_A, r.pose])).toEqual([[2.7, 2], [3.32, 2]]);
  expect(test.rows.length).toBe(15);
  expect(test.hits).toBe(13);
  expect(test.required).toBe(14);
  const changes = raw.rows.filter(r => r.job[0] === "tz").map(({hartree}) =>
    hartree.reduce((s, f) => s + (f.electrons === 4 ? 1 : -1) * (f.energies[3]! - f.energies[2]!), 0)
    * lock.hartree_K);
  let well = 0;
  for (const [i, row] of test.rows.entries()) {
    expect(row.actual_K).toBeCloseTo(changes[i]!, 8);
    expect(row.forecast_K).toBe(lock.forecast_K[i]!);
    if (row.r_A === 3.32) well += lock.orientations[row.pose - 1]![3]! * changes[i]!;
  }
  expect(well).toBeCloseTo(test.well_actual_K, 8);
  expect(Math.abs(well - test.well_forecast_K)).toBeLessThan(lock.limits.well_K);
  expect(test).not.toHaveProperty("B2");
});

test("compare both distance tests to the twelve unassisted twists in the fragment ledger", () => {
  const result = hydrogenData.tiltTest;
  expect(result.radii.map(r => r.r_A)).toEqual([2.95, 3.96]);
  for (const r of result.radii) {
    const jobs = tiltRaw.rows.slice(8, 20).filter(x => x.job[2] === r.r_A);
    expect(jobs.map(j => j.job[1])).toEqual([0, 2, 3, 5, 6, 8]);
    const targets = jobs.map(x => x.hartree.reduce((s, f) =>
      s + (f.electrons === 4 ? 1 : -1) * (f.energies[3]! - f.energies[2]!), 0) * tiltPlan.hartree_K);
    const other = r.rows.filter(x => !x.anchor);
    for (const key of ["dz_K", "pooled_K", "polar_K", "radial_K"] as const) {
      const errors = targets.map((x, j) => Math.abs(x - other[j]![key]));
      expect(r.methods[key].mae_K).toBeCloseTo(errors.reduce((a,b) => a+b) / 6, 8);
      expect(r.methods[key].max_K).toBeCloseTo(Math.max(...errors), 8);
    }
    expect(r.methods.polar_K.mean_K).toBeCloseTo(r.methods.pooled_K.mean_K, 12);
    expect(r.methods.radial_K.shell.map(x => x.T_K)).toEqual(tiltPlan.T_K);
  }
  expect(result.passed).toBe(result.radii.every(r => Object.values(r.tests).every(Boolean)));
  expect(result.radial_passed).toBe(result.radii.every(r => Object.values(r.radial.tests).every(Boolean)));
});

test("every signed quantum gas change has a paired SE", () => {
  const html = fieldNotes();
  expect(html).toContain('href="#hydrogen"');
  expect(html).toContain('href="/research/hydrogen.json"');
  expect(html).toContain("still misses its experimental target");
  expect(hydrogenData.admitted).toBeFalse();
  expect(hydrogenData.grants).toEqual([]);
  for (const method of ["fitting", "excitation"] as const) {
    const e = score.errors[method];
    const hits = e.within.flat().filter(Boolean).length;
    expect(html).toContain(hits + " of " + e.within.flat().length);
    expect(hits).toBeLessThan(hydrogenData.poses.required);
  }
  expect(hydrogenData.rows.map(r => r.T_K)).toEqual([100, 150, 200, 250, 300, 400]);
  for (const [i, r] of hydrogenData.rows.entries()) {
    const raw = gas.rows[i]!;
    expect(Object.keys(r.blocks)).toEqual(["fitted", "conventional", "ci"]);
    for (const [step, a, b] of [
      ["fitting", "fitted", "conventional"], ["excitation", "conventional", "ci"], ["total", "fitted", "ci"],
    ] as const) {
      const differences = raw.blocks[b].map((block, j) => block[2]! - raw.blocks[a][j]![2]!);
      const means = differences.map((_, drop) => differences.reduce((s, x, j) => s + (j === drop ? 0 : x), 0) / 7);
      const change = raw.quantum[b].mean - raw.quantum[a].mean;
      const se = Math.sqrt(7 / 8 * means.reduce((s, x) => s + (x - change) ** 2, 0));
      expect(r[step].mean).toBeCloseTo(change, 12);
      expect(r[step].SE).toBeCloseTo(se, 12);
    }
    expect(r.excitation.mean).toBeLessThan(r.fitting.mean);
    expect(r.total.mean).toBeCloseTo(r.excitation.mean + r.fitting.mean, 12);
  }
});
