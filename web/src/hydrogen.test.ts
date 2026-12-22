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
import edgePlan from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-lock.json";
import edges from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior.json";
import contrast from "../../docs/delivery/BD-554/origin/diagnostics/H2.exterior-contrast.json";
import windowScore from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-score.json";
import windowNoise from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-noise.json";
import windowAnchor from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-anchor.json";
import blend from "../../docs/delivery/BD-554/origin/diagnostics/H2.window-blend.json";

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

test("independent paired differences retain the outcome of each new distance", () => {
  const ledger = hydrogenData.exterior;
  const delta = (x: typeof edges.rows[number]) => {
    const term = (i: number) => x.hartree.map(f => f.energies[i]!);
    const interaction = (e: number[]) => e[2]! - e[0]! - e[1]!;
    return (interaction(term(3))-interaction(term(2))) * edgePlan.hartree_K;
  };
  const get = (basis: string, pose: number, r: number) =>
    delta(edges.rows.find(e => e.job[0] === basis && e.job[1] === pose-1 && e.job[2] === r)!);
  expect(edgePlan.forecasts).toHaveLength(39);
  expect(ledger.distances.map(x=>x.count)).toEqual([9,9,9,6,6]);
  for (const row of ledger.distances) {
    const forecasts = edgePlan.forecasts.filter(x => x.r_A===row.r_A);
    expect(forecasts.length).toBe(row.count);
    const differences = forecasts.map(x => get("tz",x.pose,x.r_A)-get("dz",x.pose,x.r_A));
    const errors = differences.map((v,i) => Math.abs(v-forecasts[i]!.D_K));
    expect(errors.reduce((a,b) => a+b,0)/errors.length).toBeCloseTo(row.mae_K,8);
    expect(row.directions.unresolved).toBe(differences.filter(x => Math.abs(x)<=ledger.noise_K).length);
    expect(row.tests.mae).toBe(row.mae_K * row.r_A**6 <= edgePlan.limits.mae_K_A6);
    expect(row.tests.maximum).toBe(Math.max(...errors) * row.r_A**6 <= edgePlan.limits.max_K_A6);
    expect(row.passed).toBe(Object.values(row.tests).every(Boolean));
  }
  expect(ledger.passed).toBe(ledger.distances.every(x => x.passed));
  expect(hydrogenData.basisTest.passed).toBeFalse();
});

test("the mean failure and the later paired examples are separate from the forecast", () => {
  const ledger = hydrogenData.exterior;
  const misses = ledger.distances.filter(r => !r.tests.mean);
  expect(misses.map(r => r.r_A)).toEqual([6.7]);
  const miss = misses[0]!;
  const predicted = edgePlan.forecasts.filter(x => x.r_A === miss.r_A)
    .reduce((v, x) => v + x.D_K * edgePlan.orientations[x.pose - 1]![3]!, 0);
  expect(miss.scaled_mean_error_K_A6).toBeCloseTo((predicted - miss.mean_K) * miss.r_A ** 6, 9);
  expect(miss.scaled_mean_error_K_A6).toBeLessThan(-ledger.limits.mean_K_A6);
  expect(miss.sensitivity_K_A6.high).toBeGreaterThan(-ledger.limits.mean_K_A6);
  expect(miss.sensitivity_K_A6.low).toBeLessThan(-ledger.limits.mean_K_A6);
  expect(ledger.passed).toBeFalse();
  expect(ledger.omission_order_A).toEqual(ledger.radii_A.slice(1, -1));
  for (const {native_scaled_omissions: test} of ledger.rows) {
    const { example, ranges } = test;
    expect(test.verdict).toBe("reversed");
    expect(ranges.map(v => v.omit_A)).toEqual(ledger.omission_order_A);
    expect(example.offset_thresholds).toHaveLength(ledger.radii_A.length);
    expect(example.offset_thresholds.every(x => Math.abs(x) <= 1)).toBeTrue();
    expect(example.changes).toHaveLength(ranges.length);
    expect(example.gap).toBeGreaterThan(2e-10);
    for (const [i, change] of example.changes.entries()) {
      expect(change).toBeGreaterThanOrEqual(ranges[i]!.low - 1e-11);
      expect(change).toBeLessThanOrEqual(ranges[i]!.high + 1e-11);
    }
  }
});

test("direct outer mean and endpoints reproduce the Python pose sum without the older pivots", () => {
  const result = hydrogenData.exterior.outer_contrast;
  expect(result.range_A).toEqual(contrast.coefficients.range_A);
  expect(result.unit).toBe(contrast.coefficients.unit);
  for (const key of ["signed", "low", "high"] as const)
    expect(result[key]).toBeCloseTo(contrast.coefficients[key], 10);
  expect(result.post_reveal).toBeTrue();
  expect(result.original_forecast_passed).toBeFalse();
  expect(result.high).toBeLessThan(-edgePlan.limits.mean_K_A6);
  expect(result.low).toBeGreaterThan(-2 * edgePlan.limits.mean_K_A6);
});

test("the closest allowed orientation mix still misses and the references separate at 300 K", () => {
  const { angular, outer_contrast: direct } = hydrogenData.exterior;
  const gap = angular.weights.map(w => contrast.coefficients.poses.reduce((sum, pose, i) =>
    sum + w[i]! * pose.high, 0));
  expect(gap.length).toBe(16);
  expect(Math.max(...gap)).toBeCloseTo(direct.angular_high, 10);
  expect(direct.angular_high).toBeLessThan(-edgePlan.limits.mean_K_A6);
  expect(direct.first_contact_K).toBeCloseTo(20.6419815e-6, 12);
  expect(angular.tests.direct_joint_reaches_minus_30).toBeFalse();
  expect(angular.original_forecast_passed).toBeFalse();
  const separations = angular.rows.filter(r => (["scaled","linear"] as const).every(key =>
    r.native[key].joint[1]! < -angular.guard && r.transfer[key].joint[0]! > angular.guard));
  expect(separations.map(r => r.T_K)).toEqual([300]);
  expect(fieldNotes()).toContain("At 300 K the tail contributes more");
});

test("classical comparisons stop at their sampled boundaries and keep both rules", () => {
  const ledger = hydrogenData.exterior;
  expect(ledger.scope).toContain("2.40–6.70 Å");
  expect(ledger.rows.map(row=>row.T_K)).toEqual(edgePlan.T_K);
  const order = [];
  for (const row of ledger.rows) {
    for (const model of [row.native,row.transfer]) for (const rule of [model.scaled,model.linear]) {
      const b = rule.bands;
      expect(b.outer.signed).toBeCloseTo(b.near.signed+b.far.signed,12);
      expect(b.covered.signed).toBeCloseTo(b.inner.signed+b.window.signed+b.outer.signed,12);
      for (const entry of Object.values(b)) {
        expect(entry.poses.length).toBe(9);
        expect(entry.poses.reduce((a,v)=>a+v,0)).toBeCloseTo(entry.signed,12);
        expect(entry.sign).toBe(entry.high < 0 ? "negative" : entry.low > 0 ? "positive" : "unresolved");
      }
    }
    for (const rule of [row.native.scaled,row.native.linear]) {
      const {inner,outer} = rule.bands;
      if (row.T_K===100) order.push(outer.high<inner.low && inner.high<0);
      if (row.T_K===400) order.push(inner.high<outer.low && outer.high<0);
    }
    expect(row).not.toHaveProperty("quantum");
  }
  expect(order).toHaveLength(4);
  expect(ledger.ordering_passed).toBe(order.every(Boolean));
  expect(fieldNotes()).toContain("cannot give a full gas prediction");
});

test("the finite perturbation separates references, sampling uncertainty and starting-distance errors", () => {
  const data = hydrogenData.quantumRange;
  expect(data.edges_A).toEqual([2.4, 2.7, 4.55, 5.1, 6.7]);
  expect(data.slices).toEqual([16, 32, 64]);
  expect(data.blocks).toBe(8);
  expect(data.unit).toBe("cm3/mol");
  expect(data.rows.map(r => r.T_K)).toEqual([100,150,200,250,300,400]);
  const uncertain = [], reversals = [];
  for (const [i, row] of data.rows.entries()) {
    for (const m of ["native","transfer"] as const) for (const rule of ["scaled","linear"] as const) {
      const item = row[m][rule];
      const q = windowScore.rows[i]![m][rule].scenarios.signed.quantum;
      const status = windowNoise.rows[i]![m][rule].controlled;
      const audit = windowAnchor.rows[i]![m][rule];
      expect(item.tail_minus_inner).toBeCloseTo(q.outer.mean-q.inner.mean, 12);
      expect(item.total).toBeCloseTo(item.inner + q.window.mean + item.tail, 12);
      expect(item.total_SE).toBe(q.total.SE);
      expect(item.SE).toBeCloseTo(q.outer_minus_inner.SE, 12);
      expect(item.status).toBe(status.status);
      expect(item.lower_margin).toBe(status.lower_margin);
      expect(item.direct).toEqual(audit.direct);
      expect(item.start).toEqual(audit.first);
      expect(item.all_starts).toEqual(audit.cyclic);
      if (item.lower_margin <= 0) uncertain.push([row.T_K, m, rule]);
      if (item.direct.mean * item.all_starts.mean < 0) reversals.push([row.T_K, m, rule]);
      if (row.T_K === 300) expect(item.tail_minus_inner > 0).toBe(m === "transfer");
    }
  }
  expect(uncertain).toEqual([[250,"transfer","scaled"]]);
  expect(reversals).toEqual([[300,"transfer","scaled"],[300,"transfer","linear"],[400,"native","linear"]]);
});

test("local interpolation retains the 250 K reversal and the 300 K miss", () => {
  const data = hydrogenData.quantumRange;
  expect(data.localChecks).toEqual({ tested: 82, passed: 81 });
  expect(blend.passed).toBeFalse();
  for (const [i, row] of data.rows.entries()) {
    for (const m of ["native", "transfer"] as const) {
      const e = blend.rows[i]![m].envelope;
      expect(row[m].allBlends).toBe(e.joint.status);
      for (const [mask, x] of [[1, row[m].innerLinear], [64, row[m].farLinear], [96, row[m].bothTailLinear]] as const) {
        expect(x.mean).toBeCloseTo(e.mean[mask]!, 13);
        expect(x.SE).toBeCloseTo(e.SE[mask]!, 13);
        const margin = Math.abs(e.mean[mask]!) - 3*e.SE[mask]! - e.node_cost[mask]! - blend.limits.pad;
        expect(x.step).toBeLessThan(blend.limits.slices);
        expect(x.order).toBe(margin > 0 ? x.mean < 0 ? "tail" : "inner" : "unresolved");
      }
    }
  }
  const cool = data.rows[3]!.transfer, warm = data.rows[4]!.transfer;
  expect(cool.innerLinear.order).toBe("inner");
  expect(cool.farLinear.order).toBe("tail");
  expect(warm.farLinear.mean).toBeGreaterThan(3*warm.farLinear.SE);
  expect(warm.farLinear.order).toBe("unresolved");
  expect(warm.bothTailLinear.order).toBe("unresolved");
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
