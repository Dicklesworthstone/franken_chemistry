import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fieldNotes } from "./field-notes";
import { phaseData, readPhaseComparison } from "./phase-comparison";

test("the nitrogen page uses the actual reported laws and rejects edits to any one of them", () => {
  const read = (name: string) => readFileSync(join(import.meta.dir, "../../docs/delivery/BD-554/origin/diagnostics", name));
  const data = readPhaseComparison(read);
  expect(data).toEqual(phaseData);
  for (const changed of ["rounding.json", ...Object.keys(data.inputs)]) {
    expect(() => readPhaseComparison(name => name === changed ? Buffer.concat([read(name), Buffer.from(" ")]) : read(name)))
      .toThrow("Changed phase input " + changed);
  }
});

test("both curves show the same activity, independent errors and paired widths", () => {
  const [a, b] = phaseData.boxes;
  const html = fieldNotes();
  expect(html).toContain('href="#nitrogen"');
  expect(html).toContain('href="/research/nitrogen.json"');
  expect(html).toContain("both missed experimental targets");
  expect(html).toContain("Slow relaxation");
  for (const box of phaseData.boxes) {
    expect(box.width_J_mol).toBeCloseTo(8.31446261815324 * phaseData.T_K * Math.log(box.z90 / box.z10), 8);
    expect(html).toContain(box.width_J_mol.toFixed(2) + " J/mol");
    expect(box.liquid).toHaveLength(25);
    for (const [i, value] of box.liquid.entries()) {
      expect(value).toBeGreaterThan(i ? box.liquid[i-1]! : 0.10);
      expect(value).toBeLessThan(0.90);
    }
  }
  for (const i of phaseData.activity_A3_inv.keys()) {
    expect(phaseData.large_minus_small[i]).toBeCloseTo(b!.liquid[i]! - a!.liquid[i]!, 13);
    expect(phaseData.difference_se[i]).toBeCloseTo(Math.hypot(a!.se.liquid[i]!, b!.se.liquid[i]!), 13);
  }
});
