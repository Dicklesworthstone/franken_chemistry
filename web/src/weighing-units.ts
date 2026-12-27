/** Limits for editable records. Inspect the parsed Rust quantities, including both ends of each interval. */
import { cmp, quantity, type Quantity } from "./batch-math";
import { exactOf, outward, roundedText } from "./figures/shared";

type Extraction = { sample_mass: Quantity; correction_gain: Quantity; full: Quantity };
type Latent = {
  dsc: { enthalpy: Quantity; extraction?: Extraction };
  rest_repeat?: { specimen_temperature: Quantity; extraction: Extraction };
};

function reading(q: Quantity) {
  const shown = outward(q.lo, q.hi, 12, { trim: true });
  // A non-terminating point like 1/3 is still a single reading.
  return q.lo === q.hi && shown.includes("–") ? q.lo : shown;
}

// Keep an outside point and range visibly disjoint, preserving outward rounding
// even when both intervals expand toward each other.
export function readingBounds(programmed: string, corrected: { lo: string; hi: string }, minPlaces: 4 | 6 = 4) {
  const [a, b] = exactOf(programmed);
  const [loN, loD] = exactOf(corrected.lo);
  const [hiN, hiD] = exactOf(corrected.hi);
  const below = a * loD < loN * b;
  const above = a * hiD > hiN * b;
  let digits: number = minPlaces;
  if (below || above) {
    const d = below ? loD : hiD;
    const edge = below ? corrected.lo : corrected.hi;
    const separated = (places: number) => {
      const [pN, pD] = exactOf(roundedText(programmed, places, below));
      const [cN, cD] = exactOf(roundedText(edge, places, above));
      return below ? pN * cD < cN * pD : pN * cD > cN * pD;
    };
    const ladder = minPlaces === 6 ? [6, 9, 12] : [4, 6, 9, 12];
    digits = ladder.find(separated) ?? Math.max(minPlaces, 1 + b.toString().length + d.toString().length);
  }
  return {
    programmed: outward(programmed, programmed, digits, { trim: true }),
    corrected: outward(corrected.lo, corrected.hi, digits, { trim: true }),
  };
}

function factor(name: string, q: Quantity) {
  const [lo, hi] = quantity(q, "1");
  if (cmp(lo, [1n, 2n]) < 0n || cmp(hi, [2n, 1n]) > 0n)
    return `${name} (${reading(q)}) must be a multiplier from 0.5 to 2 in this calculator. ` +
      "Enter 100% as 1 and 99% to 101% as 0.99 to 1.01.";
}

function enthalpy(name: string, q: Quantity) {
  const [, hi] = quantity(q, "J/g-core", true);
  if (cmp(hi, [3000n, 1n]) > 0n)
    return `${name} enthalpy (${reading(q)} J/g-core) exceeds this calculator’s maximum of 3000 J/g-core. ` +
      "Check the units: enter 200000 J/kg as 200 J/g-core, sample mass in mg, and trace power in mW.";
}

function trace(name: string, data: Extraction) {
  const mass = data.sample_mass;
  const [lo] = quantity(mass, "mg");
  if (cmp(lo, [1n, 100n]) < 0n)
    return `${name} sample_mass_mg (${reading(mass)} mg) is below this calculator’s minimum of 0.01 mg. ` +
      "Enter 0.001 g as 1 mg.";
  return factor(name + " correction_gain", data.correction_gain);
}

export function weighingUnitProblem(report: Record<string, unknown>): string | undefined {
  const calibration = report.calibration as { scale: Quantity };
  const scale = factor("Balance scale", calibration.scale);
  if (scale) return scale;
  const article = report.article as { latent_capacity?: Latent } | undefined;
  const latent = article?.latent_capacity;
  if (!latent) return;
  if (latent.dsc.extraction) {
    const problem = trace("Reference DSC", latent.dsc.extraction);
    if (problem) return problem;
  }
  const refHeat = enthalpy("Reference DSC", latent.dsc.enthalpy);
  if (refHeat) return refHeat;
  const repeat = latent.rest_repeat;
  if (!repeat) return;
  const temp = repeat.specimen_temperature;
  const [lo] = quantity(temp, "K");
  if (cmp(lo, [100n, 1n]) < 0n)
    return `Rest temperature_k (${reading(temp)} K) is below this calculator’s minimum of 100 K. ` +
      "Enter 20 °C as 293.15 K.";
  return trace("Repeat DSC", repeat.extraction) ?? enthalpy("Repeat DSC", repeat.extraction.full);
}
