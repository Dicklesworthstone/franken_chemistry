import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { plateCases } from "./experiments";
import { frac } from "./figures/shared";
import { checkPlates, plateExercise, plateFile, selectPlate } from "./plate";

const data = plateCases();
const source = readFileSync(join(import.meta.dir, "../../docs/delivery/FW-82/foam-plate.json"));
const sample = JSON.parse(source.toString());

test("the plate example keeps the original trial and scope in every download", () => {
  expect(createHash("sha256").update(source).digest("hex")).toBe(data.source_sha256);
  expect(JSON.parse(plateFile(data, false, 25))).toEqual(sample);
  for (const wide of [false, true]) {
    for (let q = 20; q <= 80; q++) {
      const doc = JSON.parse(plateFile(data, wide, q));
      const update = structuredClone(sample);
      if (wide) {
        update.plate.wet_blank_W_m2 = ["50", "100"];
        update.plate.wet_gain = ["0.8", "1.2"];
      }
      update.candidate.wet_W_m2 = [String(q), String(q)];
      expect(doc).toEqual(update);
    }
  }
  expect(data.record).toEqual(sample);
  expect(plateExercise(data)).toContain("Synthetic");
});

test("all 122 Python results agree with direct resistance differences for the paired plate", () => {
  const compare = (band: string[], a: number, b: number) => {
    expect(frac(band[0]!)).toBeCloseTo(Math.min(a, b), 11);
    expect(frac(band[1]!)).toBeCloseTo(Math.max(a, b), 11);
  };
  for (const wide of [false, true]) {
    // Max sweat loss is 200 W/m². These readings never reach it, so only the
    // bare plate can restrict the sweep. The same blank drops out of the change.
    const low = wide ? 0.8 : 1, high = wide ? 1.2 : 1;
    const rows = data.settings[wide ? 1 : 0].rows;
    expect(rows.length).toBe(61);
    for (const r of rows) {
      const q = r.indicated, blank = wide ? Math.max(50, q) : 100;
      compare(r.reference, (20 - 1000 / blank) / high, 10 / low);
      compare(r.candidate, (1000 / q - 1000 / blank) / high, (1000 / q - 10) / low);
      compare(r.change, (1000 / q - 20) / high, (1000 / q - 20) / low);
      compare(r.evaporation, q * low, q * high);
      expect(r.restricted).toBe(wide && q > 50);
      const view = selectPlate(data, wide, q, 20);
      expect(view.sign).toBe(q < 50 ? "higher" : q === 50 ? "equal" : "lower");
      for (const key of ["reference", "candidate", "change", "evaporation"] as const) {
        const printed = view[key];
        const bounds = (typeof printed === "string" ? printed : printed.label).split(" to ").map(Number);
        expect(bounds[0]!).toBeLessThanOrEqual(frac(r[key][0]));
        expect(bounds.at(-1)!).toBeGreaterThanOrEqual(frac(r[key][1]));
      }
    }
  }
});

test("an absolute limit and an ordering answer different questions, including exact contact", () => {
  const overlap = selectPlate(data, true, 40, 10);
  expect(overlap.reference.label).toBe("0 to 12.5");
  expect(overlap.candidate.label).toBe("4.16 to 18.75");
  expect(overlap.change).toBe("4.16 to 6.25");
  expect(overlap.reference.result).toBe("Touches or crosses limit");
  expect(overlap.candidate.result).toBe("Touches or crosses limit");
  expect(overlap.sign).toBe("higher");
  const same = selectPlate(data, true, 50, 0);
  expect(same.reference).toEqual(same.candidate);
  expect(same.change).toBe("0");
  expect(same.reference.result).toBe("Touches or crosses limit");
  expect(selectPlate(data, false, 50, 10).candidate.result).toBe("At limit");
  expect(selectPlate(data, true, 65, 10).change).toBe("-5.77 to -3.84");
  expect(selectPlate(data, true, 80, 50).note).toContain("too low");
  expect(selectPlate(data, true, 20, 50).candidate.result).toBe("Touches or crosses limit");
  expect(selectPlate(data, false, 25, 29).candidate.result).toBe("Above limit");
  expect(selectPlate(data, false, 25, 31).candidate.result).toBe("Below limit");
});

test("bad scope, source, intervals, order, blank restriction and controls fail closed", () => {
  const reject = (mutate: (d: typeof data) => void) => {
    const copy = structuredClone(data);
    mutate(copy);
    expect(() => checkPlates(copy)).toThrow();
  };
  reject(d => { Object.assign(d, { admitted: true }); });
  reject(d => { Object.assign(d, { grants: ["product"] }); });
  reject(d => { d.record.origin = "reported"; });
  reject(d => { d.source_sha256 = "f".repeat(64); });
  reject(d => { d.record.reference.wet_W_m2 = ["25", "25"]; });
  reject(d => { d.settings[1].gain.reverse(); });
  reject(d => { d.settings[1].rows.pop(); });
  reject(d => { d.settings[0].rows.reverse(); });
  reject(d => { d.settings[1].rows[0]!.change = ["-40", "-30"]; });
  reject(d => { d.settings[1].rows[60]!.restricted = false; });
  for (const s of ["Infinity", "1/0", "3/00001", "1.5", "100", "-1", "<script>"])
    reject(d => { d.settings[0].rows[3]!.reference[0] = s; });
  for (const q of [19, 20.5, 81, NaN]) {
    expect(() => selectPlate(data, false, q, 20)).toThrow();
    expect(() => plateFile(data, false, q)).toThrow();
  }
  for (const limit of [-1, 0.5, 51, Infinity]) expect(() => selectPlate(data, true, 40, limit)).toThrow();
});
