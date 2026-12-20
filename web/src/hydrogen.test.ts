import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fieldNotes } from "./field-notes";
import { hydrogenData, readHydrogen } from "./hydrogen";
import score from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-score.json";
import gas from "../../docs/delivery/BD-554/origin/diagnostics/H2.excitation-gas.json";

test("the hydrogen section refuses changes to the forecast, its score or the gas", () => {
  const read = (name: string) => readFileSync(join(import.meta.dir, "../../docs/delivery/BD-554/origin/diagnostics", name));
  expect(readHydrogen(read)).toEqual(hydrogenData);
  for (const changed of Object.keys(hydrogenData.sources_sha256)) {
    expect(() => readHydrogen(name => name === changed ? Buffer.concat([read(name), Buffer.from(" ")]) : read(name)))
      .toThrow("Changed hydrogen input " + changed);
  }
});

test("only rigid quantum results reach the page and every signed change has a paired SE", () => {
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
