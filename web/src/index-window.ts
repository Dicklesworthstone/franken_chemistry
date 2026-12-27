/** Invert a reviewed PU-CONV-1 index at fixed non-isocyanate masses. No ingredient model here. */
import { BadInput, validateDocument, weighingText } from "./batch-input";
import type { Answer, Engine } from "./figures/engine";
import { exactOf } from "./figures/shared";
import { indexProblem } from "./index-scale";
import { cmp, decimal, half, minus, over, plus, quantity, text, times, type Fraction, type Quantity } from "./batch-math";
import { checkedEvidence, weighingForIndex, type WeighingRecipe } from "./weighing-check";

type Recipe = WeighingRecipe & {
  input: { document_blake3: string }; formulation_id: string;
  target_index: { value: string }; entry_basis: { kind: string; amount_unit: string };
  achieved_index_nominal: { quantity: Quantity };
  achieved_index_range: { quantity: Quantity; receipt: { convention: { id: string } } };
};
type Feed = {
  command_match: { status: string }; weighing_record_blake3: string; origin: string;
  pu: { method: string; convention: string; residual_gap: string; achieved_index: Quantity; programmed_mass_index: Quantity };
};

function limits(fields: string[]) {
  if (fields.length !== 4) throw new BadInput("Supply LOW HIGH STEP_G ERROR_G in that order.");
  const low = decimal(fields[0]!, "lower index", true), high = decimal(fields[1]!, "upper index", true);
  return { low, high, step: decimal(fields[2]!, "display spacing in grams"),
    error: decimal(fields[3]!, "total half-error in grams", true) };
}

function assess(q: Quantity, band: ReturnType<typeof limits>, allowZero = false) {
  const [a, b] = quantity(q, "index", allowZero);
  const coverage = cmp(a, band.low) >= 0n && cmp(b, band.high) <= 0n ? "inside"
    : cmp(a, band.high) > 0n || cmp(b, band.low) < 0n ? "outside" : "overlap";
  return { lo: q.lo, hi: q.hi, coverage } as const;
}

function solve(mass: Fraction, index: Quantity, band: ReturnType<typeof limits>) {
  const [a, b] = quantity(index, "index");
  const { low, high, step, error } = band;
  // Every admissible index at mass m scales by x/m at true mass x.
  // Both limits hold for every assay iff low*m/a <= x <= high*m/b.
  const lower = over(times(low, mass), a), upper = over(times(high, mass), b);
  const span = minus(upper, lower);
  const physical = { at_least_g: text(lower), at_most_g: text(upper) };
  const failure = (reason: "assays" | "error" | "spacing", action: string, max: Fraction | null) => ({
    ...physical, reason, action, count: "0", first: null, last: null, max_grid_error_g: max && text(max),
  });
  if (span[0] < 0n)
    return failure("assays", "The assay ranges leave no common mass. Narrow the inputs with measurements or revisit the band.", null);

  // On a zero-based grid the tick nearest the interval midpoint has
  // the most room for symmetric error. A half-tick tie gives equal room.
  const [u, v] = over(half(plus(lower, upper)), step);
  const near = times(step, [(2n * u + v) / (2n * v), 1n]);
  const left = minus(near, lower), right = minus(upper, near);
  const room = cmp(left, right) <= 0n ? left : right;
  const max = room[0] < 0n ? null : room;
  if (cmp(error, half(span)) > 0n)
    return failure("error", "Even a continuous display cannot absorb this much error. Check the total uncertainty or the assay bounds.", max);
  if (!max)
    return failure("spacing", "The display skips the whole interval. Check a finer spacing and its total error.", null);
  if (cmp(error, max) > 0n)
    return failure("spacing", "A display step reaches the interval but leaves too little margin for the stated error. Check a finer spacing and its total error.", max);

  const [p, q] = over(plus(lower, error), step);
  const [r, s] = over(minus(upper, error), step);
  const first = (p + q - 1n) / q, last = r / s;
  if (first > last || first < 1n) throw Error("The midpoint and tick limits disagree.");
  function reading(k: bigint) {
    const at = times(step, [k, 1n]);
    const lo = over(times(minus(at, error), a), mass), hi = over(times(plus(at, error), b), mass);
    if (cmp(lo, low) < 0n || cmp(hi, high) > 0n) throw Error("A display endpoint misses the band.");
    return { g: text(at), index: { lo: text(lo), hi: text(hi) } };
  }
  return { ...physical, reason: null,
    action: "At each display step in this range the entire index interval fits. The other masses stay fixed.",
    count: String(last - first + 1n), first: reading(first), last: reading(last), max_grid_error_g: text(max) };
}

function recordResult(answer: Answer, recipe: Recipe, band: ReturnType<typeof limits>) {
  const j = answer.json;
  if (answer.status !== 0 || j.schema !== "fchem.weighed-feed.v1" || j.ok !== true || j.admitted !== false ||
      j.recipe_blake3 !== recipe.input.document_blake3 || j.formulation_id !== recipe.formulation_id)
    throw Error("The weighing and recipe replies do not agree on identity or scope.");
  const { pu, origin, command_match, weighing_record_blake3 } = j as Feed;
  if (pu?.method !== "shared-calibration-linear-fractional-extrema" || pu.convention !== "PU-CONV-1" ||
      pu.residual_gap !== "0" || !["compatible", "incompatible"].includes(command_match?.status))
    throw new BadInput("Use a dispensed feed with one shared calibration and an exact PU index comparison.");
  const { evidence, moisture } = checkedEvidence(j, recipe);
  return { weighing_record_blake3, origin, method: pu.method, command_match: evidence.command_match.status,
    implied_residual_water_g: moisture, programmed_mass_index: assess(pu.programmed_mass_index, band),
    achieved_index: assess(pu.achieved_index, band, true), evidence };
}

export type IndexReport = {
  request: { low: string; high: string; step_g: string; error_g: string };
  programmed: { slot: string; mass_g: string; target: string; nominal: ReturnType<typeof assess>; range: ReturnType<typeof assess> };
  window: ReturnType<typeof solve>;
  weighed: ReturnType<typeof recordResult> | null;
};

/** Both calls consume the original document. The hypothetical display error never enters the recorded batch. */
export function indexWindow(engine: Pick<Engine, "recipe" | "weighed">, recipe: string,
    fields: string[], record?: string): Answer {
  const run = prepareIndexWindow(fields);
  return typeof run === "function" ? run(engine, recipe, record) : run;
}

export function prepareIndexWindow(fields: string[]) {
  const band = limits(fields);
  const problem = indexProblem("lower index", band.low) ?? indexProblem("upper index", band.high);
  if (problem) return problem;
  if (cmp(band.low, band.high) > 0n) throw new BadInput("The lower index exceeds the upper index. Check the band.");
  return (engine: Pick<Engine, "recipe" | "weighed">, recipe: string, record?: string) =>
    compare(engine, recipe, band, record);
}

function compare(engine: Pick<Engine, "recipe" | "weighed">, recipe: string,
    band: ReturnType<typeof limits>, record?: string): Answer {
  validateDocument(recipe);
  const compiled = engine.recipe(recipe);
  if (compiled.status === 2) return compiled;
  const j = compiled.json;
  if (compiled.status !== 0 || j.schema !== "fchem.recipe.report.v1" || j.ok !== true ||
      j.admitted !== false || j.authority !== "unadmitted") throw Error("Unexpected recipe response.");
  const r = j as Recipe;
  const slots = r.slots.filter(s => s.role === "isocyanate");
  const amount = slots[0]?.commanded_amount;
  if (r.entry_basis.kind !== "mass_g" || r.entry_basis.amount_unit !== "g" || slots.length !== 1 ||
      amount?.unit !== "g" || !r.target_index || r.achieved_index_range?.receipt.convention.id !== "PU-CONV-1")
    throw new BadInput("Use a mass_g recipe with one isocyanate slot and a declared PU-CONV-1 target index.");
  const mass = exactOf(amount.value);
  const index = r.achieved_index_range.quantity;
  const [ew0, ew1] = quantity(r.balance_range.quantities.nco_equivalent_weight, "g/eq");
  const [eq0, eq1] = quantity(r.balance_range.quantities.total_active_h_equivalents, "eq");
  const [a, b] = quantity(index, "index");
  const numerator = times(mass, [100n, 1n]);
  if (mass[0] <= 0n || cmp(numerator, times(a, times(ew1, eq1))) || cmp(numerator, times(b, times(ew0, eq0))))
    throw Error("The recipe report does not support a single index proportional to this mass.");

  let weighed = null;
  if (record !== undefined) {
    const reply = weighingForIndex(engine, weighingText(recipe, record));
    if (reply.status === 2) return reply;
    weighed = recordResult(reply, r, band);
  }
  const json: IndexReport & Record<string, unknown> = {
    ok: true, calculation: "index-window", origin: "computed", authority: "unadmitted", admitted: false, grants: [],
    formulation_id: r.formulation_id, recipe_blake3: r.input.document_blake3, convention: "PU-CONV-1",
    request: { low: text(band.low), high: text(band.high), step_g: text(band.step), error_g: text(band.error) },
    programmed: { slot: slots[0]!.name, mass_g: amount.value, target: r.target_index.value,
      nominal: assess(r.achieved_index_nominal.quantity, band), range: assess(index, band) },
    window: solve(mass, index, band), weighed,
    scope: "Conditional arithmetic for one variable mass. All other masses stay fixed. Independent assay intervals. " +
      "Positive multiples of the spacing with total absolute error including rounding. " +
      "The display window uses the original recipe and excludes residual water in the weighing record. " +
      "The weighing uses its own joint calibration. No recipe change, manufacturing instruction or material approval.",
  };
  return { status: 0, json, line: JSON.stringify(json) };
}
