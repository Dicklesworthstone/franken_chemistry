import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pullCases } from "./experiments";
import { checkPulls, checkTrace, pullExercise, pullFile, pullView, type Pulls } from "./pull";

const data = pullCases();
const fw = join(import.meta.dir, "../../docs/delivery/FW-82");
const original = readFileSync(join(fw, "dry-strip.tack"), "utf8");

test("the standard pull and its companions are the reviewed synthetic files", async () => {
  await checkTrace(data);
  for (const name of ["dry-strip.tack", "glass-step.toml", "instrument-shear.csv"])
    expect(data.sources[name]).toBe(createHash("sha256").update(readFileSync(join(fw, name))).digest("hex"));
  expect(pullFile(data, 2000)).toBe(original);
  const staticView = pullExercise(data, "method");
  expect(staticView).toContain("23.625 to 28.875");
  expect(staticView).toContain("Synthetic");
  expect(staticView).toContain("Above the trial maximum");
  expect(staticView).toContain("data-edit-pull hidden");
});

test("each download changes just the end of the falling ramp, retaining the signed forces", () => {
  for (const row of data.rows) {
    const text = pullFile(data, row.end_um);
    const samples = text.split("\n").filter(s => s.startsWith("sample=")).map(s => s.slice(7).split(",").map(Number));
    expect(samples).toEqual([[0, -1], [0.001, 3], [row.end_um / 1e6, 0]]);
    expect(text.replace(/^sample=.*?,0$/m, "sample=0.002,0")).toBe(original);
  }
  expect(data.trace).toBe(original);
});

test("compare the full slider grid to two tensile triangles and the gain limits", () => {
  const counts = { inside: 0, outside: 0, unresolved: 0 };
  for (let end = 1200; end <= 2400; end += 50) {
    // Compression ends a quarter millimetre into the 1 mm rise.
    const first = 3 * 750 / 2;
    const last = 3 * (end - 1000) / 2;
    const nominal = (first + last) * 10; // N µm per 100 mm² in mJ/m²
    const lo = nominal / 10 * 9, hi = nominal / 10 * 11;
    for (let max = 10000; max <= 36000; max += 125) {
      const v = pullView(data, end, max);
      expect(v.work).toBe(String(nominal / 1000));
      expect(v.range).toBe(lo / 1000 + " to " + hi / 1000);
      expect(v.side).toBe(lo > max ? "outside" : max < hi ? "unresolved" : "inside");
      expect(v.replay).toEndWith("--work-max " + max / 1000);
      if (max === 20000) counts[v.side]++;
    }
  }
  expect(counts).toEqual({ inside: 6, unresolved: 5, outside: 14 });
  expect(pullView(data, 2000, 28875).side).toBe("inside");
  expect(pullView(data, 2000, 23625).side).toBe("unresolved");
  expect(pullView(data, 2000, 23500).side).toBe("outside");
});

test("a changed pull, claim, endpoint or uncertainty stops the interactive comparison", async () => {
  for (const patch of [
    { origin: "instrument" }, { claim_class: "Verified" }, { grants: ["tack"] }, { admitted: 0 },
    { sources: {} }, { trace: "" }, { rows: data.rows.slice(1) }, { rows: data.rows.toReversed() },
  ]) expect(() => checkPulls({ ...data, ...patch } as Pulls)).toThrow();
  for (const patch of [
    { end_um: 2001 }, { work_mJ_m2: 26249 }, { range_mJ_m2: [23625, 28874] },
    { range_mJ_m2: ["23625", "28875"] }, { at_20: "unresolved" },
  ]) {
    const copy = structuredClone(data);
    Object.assign(copy.rows[16]!, patch);
    expect(() => checkPulls(copy)).toThrow();
  }
  await expect(checkTrace({ ...data, trace: data.trace.replace("0.001,3", "0.001,1") })).rejects.toThrow();
  for (const end of [1150, 1251, 2450, NaN]) expect(() => pullFile(data, end)).toThrow();
  for (const limit of [0, 10001, 36125, NaN]) expect(() => pullView(data, 2000, limit)).toThrow();
});
