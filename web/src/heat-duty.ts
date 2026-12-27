/** Conditional heat duty of one uniform slab, from a fresh Rust weighing result. See CALCULATOR.md. */
import { BadInput } from "./batch-input";
import { reactiveCapsuleProblem, type RecipeSlot } from "./capsule-balance";
import { cmp, decimal, half, minus, over, plus, quantity, reduced, text, times, type Fraction, type Quantity } from "./batch-math";
import type { Answer } from "./figures/engine";
import { exactOf } from "./figures/shared";
import { heatTargets, lateDiffusion, priorAbsorption } from "./reheat-bounds";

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

type MeltPoint = { rise: Fraction; low: Fraction; high: Fraction };

/** Bounds on cumulative first-melt uptake relative to the initial pad.
 * No monotone interpolation law is assumed. Overlapping bands are fine.
 */
function meltWindow(args: string[]): MeltPoint[] | undefined {
  if (!args.length) return;
  if (args[0] !== "--melt-window" || (args.length - 1) % 3 || args.length > 1 + 3 * 32)
    throw new BadInput("After --melt-window supply up to 32 triples of pad rise in K, lower fraction and upper fraction.");
  const points: MeltPoint[] = [];
  let floor = ZERO, previous = ZERO;
  for (let i = 1; i < args.length; i += 3) {
    const rise = decimal(args[i]!, "pad temperature rise in K");
    const low = decimal(args[i + 1]!, "lower fraction of full melting heat", true);
    const high = decimal(args[i + 2]!, "upper fraction of full melting heat", true);
    if (cmp(rise, previous) <= 0n)
      throw new BadInput("Use strictly increasing positive pad rises in K, relative to the same initial temperature.");
    if (cmp(low, high) > 0n || cmp(high, ONE) > 0n)
      throw new BadInput("Give ordered fractions between 0 and 1. Enter 30% as 0.30.");
    if (cmp(floor, high) > 0n)
      throw new BadInput("The later upper bound falls below an earlier lower bound. Check cumulative heat on the same heating run.");
    points.push({ rise, low, high });
    floor = max(floor, low);
    previous = rise;
  }
  return points;
}

function settings(fields: string[]) {
  if (fields.length < 8) throw new BadInput("Supply area, thickness, heat capacity, conductivity, resistance, temperature rise, flux and duration.");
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
    melt: meltWindow(fields.slice(8)),
  };
}

type Setting = ReturnType<typeof settings>;

function request(fields: string[]) {
  const dial = fields[8] === "--flux-step";
  if (dial && !fields[9]) throw new BadInput("Give the controller step in W/m² after --flux-step.");
  const low = dial ? [...fields.slice(0, 8), ...fields.slice(10)] : fields.slice();
  const high = low.slice();
  let ranged = false;
  for (const i of [1, 2, 3, 4]) {
    const ends = low[i]?.split("..");
    if (!ends || ends.length === 1) continue;
    if (ends.length !== 2 || !ends[0] || !ends[1])
      throw new BadInput("Give a single value or two loaded property limits as low..high.");
    low[i] = ends[0];
    high[i] = ends[1];
    ranged = true;
  }
  // Run BOTH endpoints through the ordinary unit and domain checks before reading either document.
  const lo = settings(low);
  const hi = ranged ? settings(high) : lo;
  for (const k of ["depth_mm", "cp_J_kgK", "k_W_mK", "resistance_m2K_W"] as const) {
    if (cmp(lo[k], hi[k]) > 0n) throw new BadInput("Lower limit exceeds upper limit for " + k + ".");
  }
  let controller;
  if (dial) {
    const step = decimal(fields[9]!, "controller step in W/m²");
    const [n, d] = reduced(over(lo.flux_W_m2, step));
    if (d !== 1n || n > 1_000_000_000_000n)
      throw new BadInput("Requested flux must be 1 to 10¹² whole controller steps above zero.");
    controller = { step, ticks: Number(n) };
  }
  return { lo, hi, ranged, controller };
}

const ZERO: Fraction = [0n, 1n];
const ONE: Fraction = [1n, 1n];
const max = (a: Fraction, b: Fraction) => cmp(a, b) > 0n ? a : b;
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

/** At first contact with the permitted face rise H, heat flux anywhere
 * in the pad is in [0,q]. At fractional depth x, rise >= max(0,H-qdx/k).
 * Integrate this ramp for sensible heat. Each new lower bound on cumulative
 * melting is guaranteed through the depth where the ramp reaches its rise.
 */
function atCeiling(points: MeltPoint[], terms: {
  head: Fraction; gradientDrop: Fraction; sensible: Fraction; minimum: Fraction; full: Fraction;
  sensibleCap: Fraction; requiredCapacity: Fraction; demand: Fraction;
}, linear: boolean) {
  const { head, gradientDrop, sensible, minimum, full, sensibleCap, requiredCapacity, demand } = terms;
  const depth = (rise: Fraction) => min(ONE, max(ZERO, over(minus(head, rise), gradientDrop)));
  // Depth average of max(head − gradientDrop*x − at, 0).
  const ramp = (at: Fraction) => {
    const span = depth(at);
    return times(span, minus(minus(head, at), half(times(gradientDrop, span))));
  };
  const base = times(sensible, ramp(ZERO));
  let previous = ZERO, floor = ZERO, cap = linear ? ZERO : ONE;
  let priorRise = ZERO;
  const depths = points.map(({ rise, low, high }) => {
    const through = depth(rise);
    const next = max(previous, low);
    if (linear) {
      // A linear segment [a,b] adds ΔF times clamp((T−a)/(b−a), 0, 1).
      // Integrate the two positive parts exactly along T(x) = head − gradientDrop*x.
      const width = minus(rise, priorRise);
      const portion = minus(next, previous);
      const mean = over(minus(ramp(priorRise), ramp(rise)), width);
      const face = min(ONE, max(ZERO, over(minus(head, priorRise), width)));
      floor = reduced(plus(floor, times(portion, mean)));
      cap = reduced(plus(cap, times(portion, face)));
      priorRise = rise;
    } else {
      floor = reduced(plus(floor, times(through, minus(next, previous))));
      if (cmp(rise, head) >= 0n) cap = min(cap, high);
    }
    previous = next;
    return text(through);
  });
  const latent = times(minimum, floor);
  const lower = plus(base, latent);
  const upper = times(full, cap);

  // Even the most generous mass and latent budget must satisfy BOTH
  // necessary conditions. A lower bound at an earlier rise can suffice
  // independently. Suggest one such reading, only when it is attainable.
  const needed = max(ZERO, minus(requiredCapacity, sensibleCap));
  const necessary = full[0] > 0n && cmp(needed, full) <= 0n ? text(over(needed, full)) : null;
  const rise = cmp(head, gradientDrop) > 0n ? minus(head, gradientDrop) : half(head);
  const potential = times(minimum, depth(rise));
  const deficit = minus(demand, base);
  let sufficient = null;
  if (!linear && deficit[0] > 0n && cmp(deficit, potential) <= 0n) {
    const target = over(deficit, potential);
    if (points.every(p => cmp(p.rise, rise) < 0n || cmp(p.high, target) >= 0n))
      sufficient = { by_pad_rise_K: text(rise), fraction_at_least: text(target) };
  }
  return {
    lower, upper, base, floor, cap,
    report: {
      face_rise_K: text(head), across_pad_drop_upper_K: text(gradientDrop),
      depth_fractions_at_least: depths,
      accessible_latent_upper_J_m2: text(upper), sensible_at_ceiling_lower_J_m2: text(base),
      latent_at_ceiling_lower_J_m2: text(latent), total_at_ceiling_lower_J_m2: text(lower),
      necessary_fraction_at_face_ceiling: necessary, one_sufficient_reading: sufficient,
    },
  };
}

/** The recharge reader supplies a checked, continuous, piecewise-linear chart.
 * A first-use window only gives inequalities at individual temperatures. */
export function bounds(config: Setting, mass: Quantity, melt: Quantity,
  law: "window" | "linear-reheat" = "window", targets = false) {
  const { area_m2: area, depth_mm, cp_J_kgK: cp, k_W_mK: k, resistance_m2K_W: r,
    source_rise_K: delta, flux_W_m2: q, duration_s: t } = config;
  if (law === "linear-reheat") {
    const points = config.melt;
    if (!points || points.length < 2 || points.length > 32 || points[0]!.low[0] !== 0n ||
        cmp(points.at(-1)!.high, ONE) !== 0n ||
        points.some(({ rise, low, high }, i) => cmp(high, low) !== 0n ||
          cmp(rise, i ? points[i - 1]!.rise : ZERO) <= 0n || (i && cmp(low, points[i - 1]!.low) < 0n)))
      throw Error("Expected increasing temperatures and a continuous nondecreasing melting chart from zero to one.");
  }
  const d = over(depth_mm, THOUSAND);
  const [m0, m1] = quantity(mass, "g");
  const [minimumHeat, full] = quantity(melt, "J/article", true);
  if (targets && (law !== "linear-reheat" || cmp(m0, m1) !== 0n))
    throw Error("Heat targets need a fixed article mass and a continuous reheat chart.");
  const sensible = (g: Fraction) => over(times(over(g, THOUSAND), cp), area);
  const drop = times(q, r);
  const head = minus(delta, drop);
  const blocked = head[0] <= 0n;

  // Necessary. A uniform slab with 0 <= u <= U/d and areal energy E has
  // first moment >= d E²/(2U). Its rate of increase is k(T_front - T_back).
  // The two upper extrema may occur in different batches. This only relaxes the cap.
  const sensibleCap = blocked ? ZERO : times(sensible(m1), head);
  const latentCap = over(full, area);
  const demand = times(q, t);
  const dropAcross = over(times(q, d), k);
  const curve = !config.melt || blocked ? null : atCeiling(config.melt, {
    head, gradientDrop: dropAcross, sensible: sensible(m0), minimum: over(minimumHeat, area), full: latentCap,
    sensibleCap, requiredCapacity: max(demand, over(times(demand, dropAcross), times([2n, 1n], head))), demand,
  }, law === "linear-reheat");
  const storage = plus(sensibleCap, curve?.upper ?? latentCap);
  const capacityTime = over(storage, q);
  const rateTime = blocked ? ZERO : over(times(times(k, head), storage), half(times(d, times(q, q))));
  const diffusion = law === "linear-reheat" && config.melt && !blocked ?
    lateDiffusion(config.melt, { d, k, head, capacity: sensible(m1), full: latentCap, storageTime: capacityTime }) : null;
  const upper = min(diffusion?.time ?? capacityTime, rateTime);
  const limits: string[] = [];
  if (blocked) limits.push("contact");
  else {
    if (cmp(capacityTime, t) < 0n) limits.push("storage");
    if (cmp(rateTime, t) < 0n) limits.push("conduction");
    if (diffusion && cmp(diffusion.time, t) < 0n) limits.push("diffusion");
  }

  // Sufficient. Extend the comparison temperature flat beyond the cut. Its
  // time derivative is nonnegative, so ignoring all additional heat is conservative.
  const layer = comparisonLayer(d, k, sensible(m0), t);
  const resistance = plus(r, layer.risePerFlux);
  const sufficient = over(delta, resistance);
  const upperRise = times(q, resistance);
  const sensibleAlone = cmp(upperRise, delta) <= 0n;
  const atLimit = curve !== null && cmp(demand, curve.lower) <= 0n;
  const earlier = law === "linear-reheat" && config.melt && !blocked && !sensibleAlone && !atLimit ?
    priorAbsorption(config.melt, { q, t, d, k, head, capacity: sensible(m0), minimum: over(minimumHeat, area) }) : null;
  const works = sensibleAlone || atLimit || earlier !== null;
  if ((works && limits.length) || cmp(times(sufficient, resistance), delta) !== 0n)
    throw Error("Inconsistent slab limits.");

  // Two curves with identical full heat. One starts above the accessible
  // window. The other spreads half the budget uniformly over the source rise.
  // Only show a split if the first fails and the second succeeds for all
  // allowed masses and full heats, without assuming any two extrema coexist.
  let opposing_curves = null;
  if (!config.melt?.length && !works && !limits.length && cmp(demand, sensibleCap) > 0n) {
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
    ...(config.melt && { melt_window: {
      basis: law === "linear-reheat" ? "Piecewise-linear equilibrium fraction of the available next melt." :
        "Conditional cumulative fraction of the first full melting heat absorbed since the initial temperature. Equilibrium heating only.",
      readings: config.melt.map(p => ({ pad_rise_K: text(p.rise), fraction: [text(p.low), text(p.high)] })),
      at_ceiling: curve?.report ?? null,
      ...(targets && { heat_targets: heatTargets(config.melt, { q, t, d, k, head, capacity: sensible(m0) },
        area, sensibleAlone, curve) }),
      sufficient_by: sensibleAlone ? "sensible" : atLimit ? "first reaching the face ceiling" :
        earlier ? "earlier absorption" : null,
      ...(earlier && { earlier }),
    } }),
    required_J_m2: text(demand), contact_drop_K: text(drop),
    rear_export_J_m2: "0", full_latent_upper_J_m2: text(latentCap),
    // With no available rise there is no positive heating interval: don't show
    // an apparent storage allowance based on latent credit at an unreachable temperature.
    positive_drive: blocked ? null : {
      pad_rise_upper_K: text(head), sensible_upper_J_m2: text(sensibleCap), storage_upper_J_m2: text(storage),
      capacity_time_upper_s: text(capacityTime), conduction_time_upper_s: text(rateTime),
      ...(diffusion && { late_diffusion: diffusion.report }),
    },
    duration_upper_s: text(upper), duration_shortfall_lower_s: text(limits.length ? minus(t, upper) : ZERO),
    comparison_depth_mm: text(times(layer.depth, THOUSAND)),
    source_rise_sufficient_K: text(upperRise), sufficient_flux_W_m2: text(sufficient),
    lower_duty: works ? null : { flux_W_m2: text(sufficient), duration_s: text(t),
      source_rise_sufficient_K: text(times(sufficient, resistance)), edit: "Change only flux. No minimality claim." },
  };
}

// 0 and count+1 are sentinels, never evaluated. Index sums are at most 2×10¹²+1.
export function lastTick(count: number, passes: (i: number) => boolean) {
  let a = 0, b = count + 1;
  while (b - a > 1) {
    const i = Math.floor((a + b) / 2);
    if (passes(i)) a = i;
    else b = i;
  }
  return a;
}

type Point = ReturnType<typeof bounds>;

function exclusion(r: Point) {
  const ceiling = r.melt_window?.at_ceiling;
  return {
    at_ceiling: ceiling && {
      face_rise_K: ceiling.face_rise_K, accessible_latent_upper_J_m2: ceiling.accessible_latent_upper_J_m2,
      necessary_fraction_at_face_ceiling: ceiling.necessary_fraction_at_face_ceiling,
    },
    limits: r.limits, required_J_m2: r.required_J_m2, contact_drop_K: r.contact_drop_K,
    positive_drive: r.positive_drive, duration_upper_s: r.duration_upper_s,
    duration_shortfall_lower_s: r.duration_shortfall_lower_s,
  };
}

function sufficiency(r: Point) {
  const ceiling = r.melt_window?.at_ceiling;
  return {
    required_J_m2: r.required_J_m2, comparison_depth_mm: r.comparison_depth_mm,
    source_rise_sufficient_K: r.source_rise_sufficient_K,
    at_ceiling: ceiling && {
      face_rise_K: ceiling.face_rise_K, across_pad_drop_upper_K: ceiling.across_pad_drop_upper_K,
      depth_fractions_at_least: ceiling.depth_fractions_at_least,
      sensible_at_ceiling_lower_J_m2: ceiling.sensible_at_ceiling_lower_J_m2,
      latent_at_ceiling_lower_J_m2: ceiling.latent_at_ceiling_lower_J_m2,
      total_at_ceiling_lower_J_m2: ceiling.total_at_ceiling_lower_J_m2,
      one_sufficient_reading: ceiling.one_sufficient_reading,
    },
    sufficient_by: r.verdict === "Sufficient" ? r.melt_window?.sufficient_by ?? "sensible" : null,
  };
}

// The decimal input grammar has a twelve-digit limit. Keep large integral settings
// replayable using the existing exact-fraction form, without widening that grammar.
export function fluxInput(value: string) {
  return /^[1-9]\d{12,}$/.test(value) ? value + "/1" : value;
}

function dialBounds(step: Fraction, ticks: number, evaluate: (q: Fraction, optimistic: boolean) => Point) {
  // With increasing flux, head and reachable fractions only fall while demand rises.
  // Keep the two cutoffs separate. Failure of the sufficient test cannot exclude a duty.
  const flux = (tick: number) => times(step, [BigInt(tick), 1n]);
  const setting = (i: number) => fluxInput(text(flux(i)));
  const safe = lastTick(ticks, i => evaluate(flux(i), false).verdict === "Sufficient");
  const possible = lastTick(ticks, i => evaluate(flux(i), true).verdict !== "Excluded");
  const proof = safe ? evaluate(flux(safe), false) : null;
  const failure = possible < ticks ? evaluate(flux(possible + 1), true) : null;
  if (safe > possible || (proof && proof.verdict !== "Sufficient") || (failure && failure.verdict !== "Excluded"))
    throw Error("Inconsistent controller bounds.");
  return {
    step_W_m2: text(step), requested_tick: ticks,
    sufficient_through: proof && { tick: safe, flux_W_m2: setting(safe), ...sufficiency(proof) },
    unresolved_ticks: safe < possible ? [safe + 1, possible] as const : null,
    excluded_from: failure && { tick: possible + 1, flux_W_m2: setting(possible + 1), ...exclusion(failure) },
    decrease: proof && safe < ticks ? {
      ticks: ticks - safe, by_W_m2: text(flux(ticks - safe)), to_W_m2: setting(safe),
      minimum_on_this_dial: safe === possible ? ticks - safe : null,
      necessary_at_least_ticks: ticks - possible,
    } : null,
  };
}

type Request = ReturnType<typeof request>;

function familyBounds({ lo, hi, controller }: Request, mass: Quantity, melt: Quantity) {
  // The largest storage and penetration caps use the largest sensible capacity,
  // least contact drop and least d/k. The smallest first-arrival heat and the
  // greatest comparison rise use the opposite corner, for every cut depth 1/n.
  // Neither corner has to be jointly attainable.
  const best = { ...lo, cp_J_kgK: hi.cp_J_kgK, k_W_mK: hi.k_W_mK };
  const worst = { ...hi, cp_J_kgK: lo.cp_J_kgK, k_W_mK: lo.k_W_mK };
  const evaluate = (flux_W_m2: Fraction, optimistic: boolean) =>
    bounds({ ...(optimistic ? best : worst), flux_W_m2 }, mass, melt);
  const a = evaluate(lo.flux_W_m2, true), b = evaluate(lo.flux_W_m2, false);
  const excluded = a.verdict === "Excluded", works = b.verdict === "Sufficient";
  if (excluded && works) throw Error("Contradictory range bounds.");
  const properties = (v: Setting) => ({
    depth_mm: text(v.depth_mm), cp_J_kgK: text(v.cp_J_kgK),
    k_W_mK: text(v.k_W_mK), resistance_m2K_W: text(v.resistance_m2K_W),
  });
  const dial = controller && dialBounds(controller.step, controller.ticks, evaluate);
  return {
    duty: { area_m2: text(lo.area_m2), source_rise_K: text(lo.source_rise_K),
      flux_W_m2: text(lo.flux_W_m2), duration_s: text(lo.duration_s) },
    family: { low: properties(lo), high: properties(hi),
      scope: "Each property is constant during the duty and inside its closed range. " +
        "Excluded rules out every member. Sufficient covers every member. " +
        "The bound inputs need not coexist. No claim that any pad can be manufactured." },
    ...(a.melt_window && { melt_window: { basis: a.melt_window.basis, readings: a.melt_window.readings } }),
    verdict: excluded ? "Excluded" : works ? "Sufficient" : "Indeterminate",
    rear_export_J_m2: a.rear_export_J_m2, full_latent_upper_J_m2: a.full_latent_upper_J_m2,
    exclusion_bound: { at: properties(best), ...exclusion(a) },
    sufficiency_bound: { at: properties(worst), ...sufficiency(b) },
    controller: dial, lower_duty: dial ? undefined :
      b.lower_duty && { ...b.lower_duty, flux_W_m2: fluxInput(b.lower_duty.flux_W_m2) },
  };
}

function resultFor(input: Request, mass: Quantity, melt: Quantity) {
  if (input.ranged || input.controller) return familyBounds(input, mass, melt);
  const { melt: _curve, ...duty } = input.lo;
  return {
    duty: Object.fromEntries(Object.entries(duty).map(([k, q]) => [k, text(q)])),
    ...bounds(input.lo, mass, melt),
  };
}

function assess(weighed: Answer, compiled: Answer, config: Request) {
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
  const { input, slots } = recipe as { input: { document_blake3: string }; slots: RecipeSlot[] };
  if (compiled.status !== 0 || recipe.schema !== "fchem.recipe.report.v1" || recipe.ok !== true ||
      recipe.admitted !== false || recipe.authority !== "unadmitted" || recipe.formulation_id !== formulation_id ||
      input.document_blake3 !== recipe_blake3) throw Error("Recipe and weighing do not identify the same source.");
  const pcm = slots.filter(s => s.role === "pcm_capsule" || s.ingredient.kind === "pcm-subassembly");
  if (pcm.length !== 1 || pcm[0]!.name !== c.capsule_slot)
    throw new BadInput("Use one PCM capsule slot matched to the scan. Account for every transition before combining slots.");
  const reactive = reactiveCapsuleProblem(pcm[0]!, recipe, j);
  if (reactive) throw new BadInput(reactive);
  const result = resultFor(config, article.corrected_mass, c.total);
  return {
    calculation: "heat-duty", ok: true, colour: "Estimated", origin: "computed", admitted: false, grants: [],
    product_verdict: "Indeterminate", product_threshold: "ThresholdUnset (OPEN-OWN-11)",
    article: { origin, formulation_id, recipe_blake3, weighing_record_blake3, capsule_slot: c.capsule_slot,
      dsc_document_blake3: c.dsc.document_blake3, mass: article.corrected_mass, full_melting: c.total,
      core_retention_source: c.core_retention_source, enthalpy_transfer_source: c.enthalpy_transfer_source },
    ...result,
    scope: "Constant inward heat flux into a homogeneous 1D pad from uniform initial temperature. " +
      "Insulated rear and sides. Fixed loaded geometry, contact resistance, conductivity and base specific heat. " +
      "Additional equilibrium heat is differentiable, nondecreasing and limited by the transferred full melt " +
      "of the single capsule slot. No other transitions. " +
      "No internal source, flow or mechanical work. The hot source can adjust up to its ceiling. " +
      "The first scan bounds storage. No repeat, comfort, product or service-life verdict.",
    next_measurement: (config.lo.melt ? "Bound cumulative latent uptake on first heating from the same initial state. " : "") +
      "Measure contact resistance, loaded geometry, conductivity and the enthalpy curve. " +
      "Check surface and rear temperatures and heat flux through the whole duty on that pad.",
  };
}

export type HeatReport = ReturnType<typeof assess>;
export type DutyReport = Extract<HeatReport, { positive_drive: unknown }>;
export type FamilyReport = Extract<HeatReport, { family: unknown }>;

/** Always recompute from the original two documents. A saved answer supplies no inputs. */
export function heatDuty(weighed: Answer, compiled: Answer, fields: string[], saved?: string): Answer {
  return report(weighed, compiled, fields, saved);
}

export function prepareHeatDuty(fields: string[]) {
  const config = request(fields);
  return (weighed: Answer, compiled: Answer, saved?: string) => report(weighed, compiled, config, saved);
}

function report(weighed: Answer, compiled: Answer, input: string[] | Request, saved?: string): Answer {
  if (weighed.status === 2) return weighed;
  if (compiled.status === 2) return compiled;
  const json = assess(weighed, compiled, Array.isArray(input) ? request(input) : input);
  const line = JSON.stringify(json);
  if (saved !== undefined && saved !== line && saved !== line + "\n") {
    const refusal = { schema: "fchem.refusal.v1", ok: false, code: "FCHEM-GYM-WITNESS-SCOPE",
      reason: "This report differs from the recomputed article, duty or result.",
      admitted: false, grants: [], next_actions: ["Use the original documents and duty, or compute a new report."] };
    return { status: 2, line: JSON.stringify(refusal), json: refusal };
  }
  return { status: 0, line, json };
}
