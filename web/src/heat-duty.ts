/** Conditional heat duty of one uniform slab, from a fresh Rust weighing result. See CALCULATOR.md. */
import { BadInput } from "./batch-input";
import { cmp, decimal, half, minus, over, plus, quantity, text, times, type Fraction, type Quantity } from "./batch-math";
import type { Answer } from "./figures/engine";
import { exactOf } from "./figures/shared";

type Weighed = {
  recipe_blake3: string; weighing_record_blake3: string; formulation_id: string; origin: string;
  article?: {
    admitted: boolean; method: string; residual_gap: string; basis: string; corrected_mass: Quantity;
    latent_capacity?: {
      status: string; authority: string; grants: unknown[]; branch: string; capsule_slot: string;
      total: Quantity; core_retention_source: string; enthalpy_transfer_source: string;
      dsc: { document_blake3: string; branch: string; basis: string };
    };
  };
};

export const exampleDuty = ["0.05", "25", "1620", "0.039", "0.03", "12", "50", "1800"];

function specificHeat(value: string) {
  const cp = decimal(value, "base specific heat in J/(kg·K)", true);
  // A pad input limit. Never infer the units of a small value or silently rescale it.
  if (cmp(cp, [50n, 1n]) < 0n)
    throw new BadInput(`Specific heat ${value} J/(kg·K) is below this calculator’s minimum of 50 J/(kg·K). ` +
      "Check the units. Enter 1.62 J/(g·K) as 1620 J/(kg·K).");
  return cp;
}

function settings(fields: string[]) {
  if (fields.length !== 8) throw new BadInput("Supply area, thickness, heat capacity, conductivity, resistance, temperature rise, flux and duration.");
  const flux = fields[6]!;
  // Accept an exact sufficient flux from a previous report without rounding it upwards.
  const q = /^[1-9]\d{0,399}\/[1-9]\d{0,399}$/.test(flux) ? exactOf(flux) : decimal(flux, "inward flux");
  return {
    area_m2: decimal(fields[0]!, "pad area"),
    depth_mm: decimal(fields[1]!, "loaded thickness"),
    cp_J_kgK: specificHeat(fields[2]!),
    k_W_mK: decimal(fields[3]!, "loaded conductivity"),
    resistance_m2K_W: decimal(fields[4]!, "contact resistance", true),
    source_rise_K: decimal(fields[5]!, "source temperature above the initial pad"),
    flux_W_m2: q, duration_s: decimal(fields[7]!, "duty duration"),
  };
}

const ZERO: Fraction = [0n, 1n];
const THOUSAND: Fraction = [1000n, 1n];
const min = (a: Fraction, b: Fraction) => cmp(a, b) < 0n ? a : b;

/** Use only the front 1/n of the base sensible layer, with an insulated cut.
 * The flux ratio is at most the linear profile 1−x/(d/n) by comparison.
 * Thus hot-face rise above the mean is at most q d/(3kn). See CALCULATOR.md.
 */
function comparisonLayer(d: Fraction, k: Fraction, capacity: Fraction, time: Fraction) {
  const mean = over(time, capacity);
  const excess = over(d, times([3n, 1n], k));
  // f(n) = n mean + excess/n stops decreasing when n(n+1) mean >= excess.
  const rising = (n: bigint) => cmp(times([n * (n + 1n), 1n], mean), excess) >= 0n;
  let left = 0n, right = 1n;
  while (!rising(right)) right *= 2n;
  while (right - left > 1n) {
    const mid = (left + right) / 2n;
    if (rising(mid)) right = mid;
    else left = mid;
  }
  const n: Fraction = [right, 1n];
  return { depth: over(d, n), risePerFlux: plus(times(mean, n), over(excess, n)) };
}

function bounds(config: ReturnType<typeof settings>, mass: Quantity, melt: Quantity) {
  const { area_m2: area, depth_mm, cp_J_kgK: cp, k_W_mK: k, resistance_m2K_W: r,
    source_rise_K: delta, flux_W_m2: q, duration_s: t } = config;
  const d = over(depth_mm, THOUSAND);
  const [m0, m1] = quantity(mass, "g");
  const [minimumHeat, full] = quantity(melt, "J/article", true);
  const sensible = (g: Fraction) => over(times(over(g, THOUSAND), cp), area);
  const drop = times(q, r);
  const head = minus(delta, drop);
  const blocked = head[0] <= 0n;

  // Necessary. A uniform slab with 0 <= u <= U/d and areal energy E has
  // first moment >= d E²/(2U). Its rate of increase is k(T_front - T_back).
  // The two upper extrema may occur in different batches. This only relaxes the cap.
  const sensibleCap = blocked ? ZERO : times(sensible(m1), head);
  const latentCap = over(full, area);
  const storage = plus(sensibleCap, latentCap);
  const demand = times(q, t);
  const capacityTime = over(storage, q);
  const rateTime = blocked ? ZERO : over(times(times(k, head), storage), half(times(d, times(q, q))));
  const upper = min(capacityTime, rateTime);
  const limits: string[] = [];
  if (blocked) limits.push("contact");
  else {
    if (cmp(capacityTime, t) < 0n) limits.push("storage");
    if (cmp(rateTime, t) < 0n) limits.push("conduction");
  }

  // Sufficient. Extend the comparison temperature flat beyond the cut. Its
  // time derivative is nonnegative, so ignoring all additional heat is conservative.
  const layer = comparisonLayer(d, k, sensible(m0), t);
  const resistance = plus(r, layer.risePerFlux);
  const sufficient = over(delta, resistance);
  const upperRise = times(q, resistance);
  const works = cmp(upperRise, delta) <= 0n;
  if ((works && limits.length) || cmp(times(sufficient, resistance), delta) !== 0n)
    throw Error("Inconsistent slab limits.");

  // Two curves with identical full heat. One starts above the accessible
  // window. The other spreads half the budget uniformly over the source rise.
  // Only show a split if the first fails and the second succeeds for all
  // allowed masses and full heats, without assuming any two extrema coexist.
  let opposing_curves = null;
  if (!works && !limits.length && cmp(demand, sensibleCap) > 0n) {
    const extra = half(over(minimumHeat, times(area, delta)));
    const early = comparisonLayer(d, k, plus(sensible(m0), extra), t);
    const rise = times(q, plus(r, early.risePerFlux));
    if (cmp(rise, delta) <= 0n) {
      opposing_curves = {
        delayed: { heat_through_source_ceiling: "none", storage_upper_J_m2: text(sensibleCap), verdict: "Excluded" },
        distributed: { heat_through_source_ceiling: "half, constant slope",
          additional_capacity_lower_J_m2K: text(extra), comparison_depth_mm: text(times(early.depth, THOUSAND)),
          source_rise_sufficient_K: text(rise), verdict: "Sufficient" },
        scope: "Same full heat. Two hypothetical equilibrium curves with different timing of uptake. " +
          "Measure cumulative heat versus pad temperature within the available rise.",
      };
    }
  }

  return {
    verdict: limits.length ? "Excluded" : works ? "Sufficient" : "Indeterminate", limits, opposing_curves,
    required_J_m2: text(demand), contact_drop_K: text(drop),
    rear_export_J_m2: "0", full_latent_upper_J_m2: text(latentCap),
    // With no available rise there is no positive heating interval: don't show
    // an apparent storage allowance based on latent credit at an unreachable temperature.
    positive_drive: blocked ? null : {
      pad_rise_upper_K: text(head), sensible_upper_J_m2: text(sensibleCap), storage_upper_J_m2: text(storage),
      capacity_time_upper_s: text(capacityTime), conduction_time_upper_s: text(rateTime),
    },
    duration_upper_s: text(upper), duration_shortfall_lower_s: text(limits.length ? minus(t, upper) : ZERO),
    comparison_depth_mm: text(times(layer.depth, THOUSAND)),
    source_rise_sufficient_K: text(upperRise), sufficient_flux_W_m2: text(sufficient),
    lower_duty: works ? null : { flux_W_m2: text(sufficient), duration_s: text(t),
      source_rise_sufficient_K: text(times(sufficient, resistance)), edit: "Change only flux. No minimality claim." },
  };
}

function assess(weighed: Answer, compiled: Answer, config: ReturnType<typeof settings>) {
  const j = weighed.json;
  if (weighed.status !== 0 || j.schema !== "fchem.weighed-feed.v1" || j.ok !== true ||
      j.admitted !== false || j.basis !== "dispensed-feed" || j.residual_gap !== "0")
    throw Error("Unexpected weighing response.");
  const { article, formulation_id, recipe_blake3, weighing_record_blake3, origin } = j as Weighed;
  const c = article?.latent_capacity;
  if (!article || !c || c.branch !== "melting")
    throw new BadInput("Provide the whole finished article with a retained capsule slot and a melting scan.");
  if (article.basis !== "whole-finished-article" || article.admitted !== false || article.residual_gap !== "0" ||
      article.method !== "shared-calibration-loss-and-retention-extrema" || c.authority !== "unadmitted" ||
      c.status !== "Estimated" || c.grants.length !== 0 || c.dsc.branch !== "melting" || c.dsc.basis !== "J/g-core" ||
      !recipe_blake3 || !weighing_record_blake3 || !formulation_id || !c.dsc.document_blake3)
    throw Error("Unexpected article identity or scope.");
  // A complete weighing can still describe only one of several transition inventories.
  // Bind this scan to the only PCM slot, even when the record omits another from "retained".
  const recipe = compiled.json;
  const { input, slots } = recipe as {
    input: { document_blake3: string };
    slots: { name: string; role: string; ingredient: { kind: string } }[];
  };
  if (compiled.status !== 0 || recipe.schema !== "fchem.recipe.report.v1" || recipe.ok !== true ||
      recipe.admitted !== false || recipe.authority !== "unadmitted" || recipe.formulation_id !== formulation_id ||
      input.document_blake3 !== recipe_blake3) throw Error("Recipe and weighing do not identify the same source.");
  const pcm = slots.filter(s => s.role === "pcm_capsule" || s.ingredient.kind === "pcm-subassembly");
  if (pcm.length !== 1 || pcm[0]!.name !== c.capsule_slot)
    throw new BadInput("Use one PCM capsule slot matched to the scan. Account for every transition before combining slots.");
  const result = bounds(config, article.corrected_mass, c.total);
  return {
    calculation: "heat-duty", ok: true, colour: "Estimated", origin: "computed", admitted: false, grants: [],
    product_verdict: "Indeterminate", product_threshold: "ThresholdUnset (OPEN-OWN-11)",
    article: { origin, formulation_id, recipe_blake3, weighing_record_blake3, capsule_slot: c.capsule_slot,
      dsc_document_blake3: c.dsc.document_blake3, mass: article.corrected_mass, full_melting: c.total,
      core_retention_source: c.core_retention_source, enthalpy_transfer_source: c.enthalpy_transfer_source },
    duty: Object.fromEntries(Object.entries(config).map(([k, q]) => [k, text(q)])),
    ...result,
    scope: "Constant inward heat flux into a homogeneous 1D pad from uniform initial temperature. " +
      "Insulated rear and sides. Fixed loaded geometry, contact resistance, conductivity and base specific heat. " +
      "Additional equilibrium heat is differentiable, nondecreasing and limited by the transferred full melt " +
      "of the single capsule slot. No other transitions. " +
      "No internal source, flow or mechanical work. The hot source can adjust up to its ceiling. " +
      "The first scan bounds storage. No repeat, comfort, product or service-life verdict.",
    next_measurement: "Measure contact resistance, loaded geometry, conductivity and the enthalpy curve. " +
      "Check surface and rear temperatures and heat flux through the whole duty on that pad.",
  };
}

export type DutyReport = ReturnType<typeof assess>;

/** Always recompute from the original two documents. A saved answer supplies no inputs. */
export function heatDuty(weighed: Answer, compiled: Answer, fields: string[], saved?: string): Answer {
  return report(weighed, compiled, fields, saved);
}

export function prepareHeatDuty(fields: string[]) {
  const config = settings(fields);
  return (weighed: Answer, compiled: Answer, saved?: string) => report(weighed, compiled, config, saved);
}

function report(weighed: Answer, compiled: Answer, input: string[] | ReturnType<typeof settings>, saved?: string): Answer {
  if (weighed.status === 2) return weighed;
  if (compiled.status === 2) return compiled;
  const json = assess(weighed, compiled, Array.isArray(input) ? settings(input) : input);
  const line = JSON.stringify(json);
  if (saved !== undefined && saved !== line && saved !== line + "\n") {
    const refusal = { schema: "fchem.refusal.v1", ok: false, code: "FCHEM-GYM-WITNESS-SCOPE",
      reason: "This report differs from the recomputed article, duty or result.",
      admitted: false, grants: [], next_actions: ["Use the original documents and duty, or compute a new report."] };
    return { status: 2, line: JSON.stringify(refusal), json: refusal };
  }
  return { status: 0, line, json };
}
