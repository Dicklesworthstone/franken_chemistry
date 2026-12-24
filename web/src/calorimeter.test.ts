import { expect, test } from "bun:test";
import { sourceRows } from "./calorimeter";
import { readCatalog, reviewedCatalog } from "./catalog";
import { heatingInputs, initial, scan, type Request, type Result } from "./scan-model";

const raw = readCatalog(), data = reviewedCatalog(raw), inputs = heatingInputs(data);
function run(settings: Partial<Request> = {}) {
  const answer = scan(inputs, { ...initial, ...settings });
  if (!answer.ok) throw Error(answer.reason);
  return answer;
}
function near(actual: number, wanted: number) {
  if (!(Math.abs(actual - wanted) <= Math.abs(wanted) * 1e-10)) throw Error(`${actual} vs ${wanted}`);
}

// Separately transcribed from the four table columns, in K and J/kg.
const expected: Record<string, number[]> = {
  PCM: [297.02, 299.31, 300.66, 103389.1],
  "PUF-PCM2.5": [297.10, 298.46, 299.31, 2598.9],
  "PUF-PCM5.0": [296.72, 298.49, 299.63, 5242.0],
  "PUF-PCM7.5": [296.92, 298.56, 299.28, 7617.7],
  "PUF-PCM10.0": [297.26, 298.93, 299.89, 10381.1],
  "PUF-EG1.00-PCM5.0": [297.44, 299.06, 299.95, 5149.9],
};

test("the same four printed summaries are used for each material, with source, units and spread", () => {
  expect(inputs.samples.map(s => s.specimen)).toEqual(Object.keys(expected));
  expect(inputs.source.attribution).toContain("CC-BY-4.0");
  expect(inputs.source.doi).toBe("10.3390/ma11101896");
  expect(inputs.source.exclusions[0]).toContain("cp_apparent");
  for (const { specimen, heat, onset, peak, end } of inputs.samples) {
    const rows = [onset, peak, end, heat];
    expect(new Set(rows.map(r => r.observation)).size).toBe(1);
    expect(new Set(rows.map(r => r.claim)).size).toBe(4);
    expect(rows.every(r => r.specimen === specimen)).toBe(true);
    expect(rows.map(r => Number(r.value))).toEqual(expected[specimen]!);
    expect(rows.map(r => r.unit)).toEqual(["K", "K", "K", "m^2*s^-2"]);
    expect(rows.slice(0, 3).every(r => r.uncertainty === null)).toBe(true);
  }
  expect(run().published.heat.uncertainty?.half_width).toBe("126.6");
  expect(run({ specimen: "PCM" }).published.heat.uncertainty).toBeNull();
});

test("changed heat, mixed observations, missing values, protocol drift and model replacements cannot render", () => {
  expect(() => reviewedCatalog(raw.replace('"5242.0"', '"5243.0"'))).toThrow("Unreviewed");
  for (const change of [
    { observation: "obs-1" }, { method: "cooling" }, { unit: "J" }, { model: "fit" },
    { property: "different" }, { context: "20 K/min" }, { value: "NaN" }, { value: "293.0" },
  ]) {
    const copy = structuredClone(data);
    Object.assign(copy.sources.find(p => p.pmcid === "PMC6212961")!.rows.find(r => r.claim === "claim-64")!, change);
    expect(() => heatingInputs(copy)).toThrow(/heating/);
  }
  const copy = structuredClone(data);
  const paper = copy.sources.find(p => p.pmcid === "PMC6212961")!;
  paper.rows.push(paper.rows.find(r => r.claim === "claim-49")!);
  expect(() => heatingInputs(copy)).toThrow(/heating/);
});

// Integrate the unsplit polygon by midpoint quadrature in temperature, without using emitted times,
// inserted cursor values or cumulative work. Midpoint quadrature integrates linear segments fully.
function areaTo(base: Result["early"], cutoff: number) {
  let work = 0;
  for (let j = 1; j < base.trace.length; j++) {
    const a = base.trace[j - 1]!, b = base.trace[j]!;
    const d = Math.min(b.temperature_C, cutoff) - a.temperature_C;
    if (d <= 0) break;
    const slope = (b.power_mW - a.power_mW) / (b.temperature_C - a.temperature_C);
    work += d * (a.power_mW + slope * d / 2);
  }
  return work * 60 / 5;
}

test("both traces recover every reported integral and the moving cutoff conserves work on all six scans", () => {
  for (const specimen of Object.keys(expected)) {
    const base = run({ specimen, cutoff_C: 30 });
    const [onset, peak, end, heat] = expected[specimen]!;
    const total = heat! * 1e-5 * 1000;
    near(base.total_mJ, total);
    near(base.total_J_m2, total / 1000 / 1e-4);
    for (const curve of [base.early, base.late]) {
      expect(curve.trace).toHaveLength(7);
      expect(curve.trace.map(p => p.power_mW >= 0).every(Boolean)).toBe(true);
      const highest = Math.max(...curve.trace.map(p => p.power_mW));
      near(highest, base.peak_mW);
      near(curve.trace.find(p => p.power_mW === highest)!.temperature_C + 273.15, peak!);
      near(curve.trace[1]!.temperature_C + 273.15, onset!);
      near(curve.trace[5]!.temperature_C + 273.15, end!);
      expect(curve.trace.filter(p => !p.power_mW).map(p => p.temperature_C)).toEqual([15, base.onset_C, base.end_C, 30]);
      near(areaTo(curve, 30), total);
    }
    const stops = [...base.early.trace.map(p => p.temperature_C), ...Array.from({ length: 1501 }, (_, i) => 15 + i / 100)];
    const atPeak = run({ specimen, cutoff_C: base.peak_C });
    const largest = atPeak.early.partial_mJ - atPeak.late.partial_mJ;
    expect(largest).toBeGreaterThan(0);
    for (const cutoff_C of stops) {
      const r = run({ specimen, cutoff_C });
      for (const name of ["early", "late"] as const) {
        const part = r[name], cursor = part.trace[part.cutoff_index]!;
        near(cursor.temperature_C, cutoff_C);
        near(cursor.time_s, (cutoff_C - 15) * 12);
        near(part.partial_mJ, areaTo(base[name], cutoff_C));
        near(part.partial_J_m2, part.partial_mJ * 10);
        near(part.integral_mJ, total);
        near(cursor.cumulative_mJ, part.partial_mJ);
      }
      const delta = r.early.partial_mJ - r.late.partial_mJ;
      if (cutoff_C <= base.onset_C || cutoff_C >= base.end_C) near(delta, 0);
      else if (delta < -1e-10 * total || delta > largest + 1e-10 * total) throw Error("Peak separation");
    }
  }
}, 30_000);

test("a 10 mg sample on 100 mm² gives the same full heat but different amounts at 25 °C", () => {
  const r = run();
  expect(r.classification).toBe("Estimated");
  expect(r.grants).toEqual([]);
  near(r.total_mJ, 52.42);
  near(r.total_J_m2, 524.2);
  expect(r.early.partial_mJ).toBeCloseTo(26.596, 3);
  expect(r.late.partial_mJ).toBeCloseTo(15.027, 3);
  for (const { specimen } of inputs.samples) {
    const a = run({ specimen }), b = run({ specimen, mass_mg: 30 }), c = run({ specimen, area_mm2: 50 });
    near(b.total_mJ, 3 * a.total_mJ);
    near(c.total_mJ, a.total_mJ);
    near(b.total_J_m2, 3 * a.total_J_m2);
    near(c.total_J_m2, 2 * a.total_J_m2);
    for (const k of ["early", "late"] as const) {
      near(b[k].partial_mJ, 3 * a[k].partial_mJ);
      near(c[k].partial_J_m2, 2 * a[k].partial_J_m2);
      near(c[k].partial_mJ, a[k].partial_mJ);
    }
  }
});

test("no trace for unsupported protocols, missing data, invalid geometry or out-of-scan temperatures", () => {
  function reject(options: Partial<Request>, suffix = "OUT-OF-BOX") {
    const r = scan(inputs, { ...initial, ...options });
    expect(r).toMatchObject({ ok: false, code: "FCHEM-PROT-" + suffix });
    if (r.ok) throw Error("Unexpected trace");
    expect(r.next_actions[0]!.length).toBeGreaterThan(10);
    expect("early" in r || "late" in r || "total_mJ" in r).toBe(false);
  }
  reject({ direction: "cooling" }, "SUPERCOOL-UNMODELLED");
  reject({ direction: "reheating" });
  reject({ specimen: "PUF" });
  for (const x of [1, 10, NaN, 5.0001]) reject({ rate_K_min: x }, "RATE-EXTRAPOLATION");
  for (const x of [-2, 0, NaN, Infinity, Number.MAX_VALUE, Number.MIN_VALUE]) {
    reject({ mass_mg: x });
    reject({ area_mm2: x, mass_mg: 0.00001 });
  }
  for (const x of [14.99, 30.01, Infinity, NaN]) reject({ cutoff_C: x });
});

test("sourceRows labels Kelvin temperature spreads in K and refuses unknown spread units (fc-bd-001-augko)", () => {
  const r = structuredClone(run());
  const htmlDefault = sourceRows(r, "/research/measurements/catalog/");
  expect(htmlDefault).toContain("± 126.6 J/kg");
  expect(htmlDefault).toContain("Spread unstated");

  r.published.onset.uncertainty = { half_width: "0.15", confidence: "0.68", unit: "K" };
  const htmlKelvin = sourceRows(r, "/research/measurements/catalog/");
  expect(htmlKelvin).toContain("± 0.15 K");
  expect(htmlKelvin).not.toContain("± 0.15 J/kg");

  for (const unit of ["Pa", "constructor", "__proto__", "m^2*s^-2"]) {
    r.published.peak.uncertainty = { half_width: "0.2", confidence: "0.68", unit };
    expect(() => sourceRows(r, "/research/measurements/catalog/")).toThrow(`Unsupported spread unit ${unit} for Peak`);
  }

  r.published.peak.uncertainty = null;
  r.published.heat.uncertainty = { half_width: "0.2", confidence: "0.68", unit: "K" };
  expect(() => sourceRows(r, "/research/measurements/catalog/")).toThrow("Unsupported spread unit K for Latent heat");
});
