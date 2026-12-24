/** Two possible baseline-subtracted heating traces. Neither is a digitized scan. */
import type { Extract as Catalog, Row } from "./catalog";

export const SCAN_PATH = "/research/measurements/calorimeter/";
export const initial = { specimen: "PUF-PCM5.0", cutoff_C: 25, mass_mg: 10, area_mm2: 100,
  rate_K_min: 5, direction: "heating" };
export type Request = typeof initial;
const specimens = ["PCM", "PUF-PCM2.5", "PUF-PCM5.0", "PUF-PCM7.5", "PUF-PCM10.0", "PUF-EG1.00-PCM5.0"];
const protocol = "PMC6212961 Table 2; 15-30 C heating scan at 5 C/min; base/middle/top avg";
const method = "DSC_PerkinElmer_Diamond_5K_per_min";
const celsius = (row: Row) => (Math.round(100 * Number(row.value)) - 27315) / 100;

/** Call with the hash-checked public extract. Never join by temperature, row number or loading. */
export function heatingInputs(data: Catalog) {
  const paper = data.sources.find(s => s.pmcid === "PMC6212961");
  if (!paper || data.grants.length) throw Error("Expected a publication extract with no grants");
  const { rows, ...credit } = paper;
  const samples = specimens.map(specimen => {
    const take = (property: string, unit = "K") => {
      const matches = rows.filter(r => r.specimen === specimen && r.property === property);
      const r = matches[0];
      if (matches.length !== 1 || !r || r.method !== method || r.context !== protocol || r.model !== null ||
          r.unit !== unit || (r.uncertainty && r.uncertainty.unit !== unit) || !r.observation ||
          !(Number(r.value) > 0 && Number.isFinite(Number(r.value)))) {
        throw Error(`Review ${specimen} ${property} for the heating scan`);
      }
      return r;
    };
    const heat = take("latent_heat_melting_dsc", "m^2*s^-2");
    const onset = take("melting_onset_temperature_dsc");
    const peak = take("melting_peak_temperature_dsc");
    const end = take("melting_end_temperature_dsc");
    if (![onset, peak, end].every(r => r.observation === heat.observation) ||
        !(15 < celsius(onset) && celsius(onset) < celsius(peak) && celsius(peak) < celsius(end) && celsius(end) < 30)) {
      throw Error(`Inconsistent heating observation for ${specimen}`);
    }
    return { specimen, heat, onset, peak, end };
  });
  return { source: { ...credit, catalog_seal: data.seal, scope: data.scope }, samples };
}
export type HeatingInputs = ReturnType<typeof heatingInputs>;
export type Sample = HeatingInputs["samples"][number];

type Point = { temperature_C: number; time_s: number; power_mW: number };
const secondsPerK = 60 / 5;
const point = (temperature_C: number, power_mW: number): Point =>
  ({ temperature_C, time_s: (temperature_C - 15) * secondsPerK, power_mW });

/** Split a linear segment at the requested temperature. Integrate power in mW over seconds. */
function integrate(knots: Point[], cutoff: number, total: number, area: number) {
  const end = knots.at(-2)!.temperature_C;
  const i = knots.findIndex(k => k.temperature_C >= cutoff);
  const right = knots[i]!;
  if (right.temperature_C !== cutoff) {
    const left = knots[i - 1]!;
    const f = (cutoff - left.temperature_C) / (right.temperature_C - left.temperature_C);
    knots.splice(i, 0, point(cutoff, left.power_mW * (1 - f) + right.power_mW * f));
  }
  let sum = 0;
  const trace = knots.map((k, j) => {
    if (j) {
      const prev = knots[j - 1]!;
      sum += (k.time_s - prev.time_s) * (prev.power_mW + k.power_mW) / 2;
    }
    return { ...k, cumulative_mJ: sum };
  });
  if (!Number.isFinite(sum) || Math.abs(sum - total) > 1e-10 * total)
    throw Error("Integrated power disagrees with input heat");
  // Keep the raw integral for inspection. Beyond the last melting segment the entire heat is available.
  const partial = cutoff >= end ? total : trace[i]!.cumulative_mJ;
  return { trace, cutoff_index: i, partial_mJ: partial, partial_J_m2: partial * 1000 / area, integral_mJ: sum };
}

function refusal(code: string, reason: string, next: string) {
  return { ok: false as const, code, reason, next_actions: [next] };
}
export function scan(inputs: HeatingInputs, request: Request) {
  const { cutoff_C, area_mm2, mass_mg, rate_K_min, direction, specimen } = request;
  if (direction === "cooling")
    return refusal("FCHEM-PROT-SUPERCOOL-UNMODELLED", "Melting data cannot determine freezing or recharge.",
      "Measure a cooling, hold and reheat cycle for this material and thermal history.");
  if (rate_K_min !== 5)
    return refusal("FCHEM-PROT-RATE-EXTRAPOLATION", "The reported heating rate is 5 K/min.",
      "Use 5 K/min or measure a new heating scan at the requested rate.");
  const sample = inputs.samples.find(s => s.specimen === specimen);
  const outside = "FCHEM-PROT-OUT-OF-BOX";
  if (!sample || direction !== "heating" || !(Number.isFinite(cutoff_C) && cutoff_C >= 15 && cutoff_C <= 30))
    return refusal(outside, "Outside the published heating scan.", "Choose a listed material and a temperature from 15 to 30 °C.");
  const { heat, onset, peak, end } = sample;
  const a = celsius(onset), b = celsius(peak), c = celsius(end);
  const total_mJ = Number(heat.value) * mass_mg / 1000;
  const total_J_m2 = total_mJ * 1000 / area_mm2;
  if (![area_mm2, mass_mg, total_mJ, total_J_m2, total_mJ * 1000].every(x => Number.isFinite(x) && x >= 2 ** -1022))
    return refusal(outside, "Mass and face area must give finite, positive readings.",
      "Enter the sample mass in milligrams and the area of one face in square millimetres.");
  const width = c - a;
  const height = 2 * total_mJ / (width * secondsPerK);
  // Raising the left midpoint by P*R/(2W) adds P*R*L/(4W) in mW·K.
  // Lowering the right by P*L/(2W) removes the same amount. Reverse both signs for the other trace.
  const curve = (sign: 1 | -1) => integrate([
    point(15, 0), point(a, 0),
    point((a + b) / 2, height * (0.5 + sign * (c - b) / (2 * width))),
    point(b, height),
    point((b + c) / 2, height * (0.5 - sign * (b - a) / (2 * width))),
    point(c, 0), point(30, 0),
  ], cutoff_C, total_mJ, area_mm2);
  return {
    ok: true as const, classification: "Estimated", grants: [],
    assumptions: "Illustrative linear segments. Zero excess power outside onset to end. No thermal lag. Nominal values only.",
    limit: "Neither a measured power trace nor bounds. No prediction of cooling, recharge or in-use performance.",
    source: inputs.source, published: sample, request,
    onset_C: a, peak_C: b, end_C: c, peak_mW: height, total_mJ, total_J_m2,
    early: curve(1), late: curve(-1),
  };
}
export type Result = Extract<ReturnType<typeof scan>, { ok: true }>;
