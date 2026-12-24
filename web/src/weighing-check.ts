/** Keep the Rust weighing evidence with the index result, including the article when supplied. */
import { cmp, minus, over, plus, quantity, text, times, type Fraction, type Quantity } from "./batch-math";
import type { Answer, CommandConflict, Engine } from "./figures/engine";
import { exactOf } from "./figures/shared";
import { explanation } from "./figures/weigh-evidence";

export type RecipeSlot = { name: string; role: string; commanded_amount: { unit: string; value: string } };
export type WeighingRecipe = {
  slots: RecipeSlot[];
  balance_range: { quantities: { nco_equivalent_weight: Quantity; total_active_h_equivalents: Quantity } };
};
// PU-CONV-1, §31.2. Two NCO equivalents per mole of water, one mole of CO₂.
const waterPerEq: Fraction = [18015n, 2000n];
const co2PerMol: Fraction = [44009n, 1000n];
type Projection = { slot: string; contains_programmed: boolean; corrected: Quantity };
type Match = { all_slots_individually_compatible: boolean; projections: Projection[] } & (
  | { status: "compatible"; feasible_scale: Quantity; witness: { scale: string; offset_g: string } }
  | { status: "incompatible"; conflict: CommandConflict }
);
type Loss = {
  model_status: string; admitted: boolean; used_in_prediction: boolean; assumption: string;
  status: "water-co2-alone-insufficient" | "inconclusive";
  excess_loss_lower_g: string; net_loss_g: string; co2_ceiling_g: string;
  scale: string; offset_g: string; water_g: string; residual_water_upper_g: string;
  isocyanate_g: string; max_water_extent_mol: string;
};
export type CommandEvidence = {
  calibration: { scale: Quantity; offset: Quantity };
  slots: { slot: string; programmed_g: string; indicated: Quantity }[];
  command_match: Match;
};
export type WeighingEvidence = CommandEvidence & {
  pu: { programmed_mass_index: Quantity; achieved_index: Quantity };
  article?: {
    admitted: boolean; method: string; residual_gap: string; basis: string;
    indicated: Quantity; unassigned_net_loss: Quantity;
  };
  co2_check?: Loss;
};

/** Ask Rust whether an article exists. Do not parse the TOML again or retry a refused loss check without it. */
export function weighingForIndex(engine: Pick<Engine, "weighed">, documents: string): Answer {
  const request = documents + "--check-command";
  const feed = engine.weighed(request);
  if (feed.status !== 0 || !feed.json.pu || !("article" in feed.json)) return feed;
  const checked = engine.weighed(request + "\n--check-co2");
  if (checked.status !== 0) return checked;
  // Both reports are serialized by the same pinned Rust executable, in the same field order.
  const { co2_check, ...sameFeed } = checked.json;
  if (JSON.stringify(sameFeed) !== JSON.stringify(feed.json))
    throw Error("The article check changed the weighing, its inputs or its scope.");
  return checked;
}

function inside(value: Fraction, range: Quantity) {
  return cmp(value, exactOf(range.lo)) >= 0n && cmp(value, exactOf(range.hi)) <= 0n;
}

/** The weighing may add moisture already present in other feeds (recipe/bound.rs).
 * Invert the index at the unchanged commands, with the same assay endpoints.
 * The low index uses the highest EW and the most active hydrogen, and conversely. */
function recordMoisture(feed: WeighingEvidence, recipe: WeighingRecipe, mass: Fraction) {
  const q = recipe.balance_range.quantities;
  const [ewLo, ewHi] = quantity(q.nco_equivalent_weight, "g/eq");
  const [eqLo, eqHi] = quantity(q.total_active_h_equivalents, "eq");
  const [a, b] = quantity(feed.pu.programmed_mass_index, "index");
  const n = times(mass, [100n, 1n]);
  const lo = times(minus(over(n, times(b, ewLo)), eqLo), waterPerEq);
  const hi = times(minus(over(n, times(a, ewHi)), eqHi), waterPerEq);
  if (lo[0] < 0n || cmp(lo, hi) > 0n)
    throw Error("The recorded index is inconsistent with additional moisture at the programmed masses.");
  // A command witness puts the entire programmed interval, at the record's
  // moisture, inside the achieved interval. It need not include the dry recipe.
  const achieved = feed.pu.achieved_index;
  quantity(achieved, "index");
  if (feed.command_match.status === "compatible" && (!inside(a, achieved) || !inside(b, achieved)))
    throw Error("The recorded index excludes a compatible programmed batch.");
  return { lo: text(lo), hi: text(hi), unit: "g" };
}

/** Check the reported minimizing point. Only Rust searches the joint support. */
function checkLoss(feed: WeighingEvidence, recipe: Map<string, RecipeSlot>, moisture: Quantity, ewLo: Fraction) {
  const { article, co2_check: loss, calibration } = feed;
  if (!article || article.admitted !== false || article.basis !== "whole-finished-article" ||
      article.method !== "shared-calibration-loss-and-retention-extrema" || article.residual_gap !== "0" ||
      !loss || loss.model_status !== "Estimated" || loss.admitted !== false || loss.used_in_prediction !== false ||
      loss.assumption !== "PU-CONV-1, two NCO per water, water first, unrestricted escape")
    throw Error("Unexpected article or water-derived CO₂ model scope.");
  const scale = exactOf(loss.scale), offset = exactOf(loss.offset_g);
  if (!inside(scale, calibration.scale) || !inside(offset, calibration.offset))
    throw Error("The loss check is outside the recorded calibration.");

  // At this extremum the article takes its highest reading and non-water feeds their lowest.
  // Water can be interior at the reagent switch. Apply the same offset once to each reading.
  const correct = (reading: Fraction) => plus(times(scale, reading), offset);
  let waterLo: Fraction = [0n, 1n], waterHi: Fraction = [0n, 1n], other: Fraction = [0n, 1n];
  for (const row of feed.slots) {
    const [lo, hi] = quantity(row.indicated, "g", true);
    const role = recipe.get(row.slot)!.role;
    if (role === "water") {
      waterLo = plus(waterLo, correct(lo));
      waterHi = plus(waterHi, correct(hi));
    } else {
      if (role === "isocyanate" && cmp(correct(lo), exactOf(loss.isocyanate_g)))
        throw Error("The loss check uses a different isocyanate mass.");
      other = plus(other, correct(lo));
    }
  }
  const water = exactOf(loss.water_g);
  const residual = exactOf(loss.residual_water_upper_g);
  const waterEq = over(plus(water, residual), waterPerEq);
  const ncoEq = over(exactOf(loss.isocyanate_g), ewLo);
  const extent = over(cmp(waterEq, ncoEq) <= 0n ? waterEq : ncoEq, [2n, 1n]);
  const net = minus(plus(other, water), correct(quantity(article.indicated, "g", true)[1]));
  const ceiling = exactOf(loss.co2_ceiling_g), excess = exactOf(loss.excess_loss_lower_g);
  const gap = minus(net, ceiling);
  quantity(article.unassigned_net_loss, "g", true);
  if (cmp(water, waterLo) < 0n || cmp(water, waterHi) > 0n || cmp(net, exactOf(loss.net_loss_g)) ||
      !inside(net, article.unassigned_net_loss) || ceiling[0] < 0n || cmp(residual, exactOf(moisture.hi)) ||
      cmp(extent, exactOf(loss.max_water_extent_mol)) || cmp(ceiling, times(extent, co2PerMol)) ||
      cmp(excess, gap[0] > 0n ? gap : [0n, 1n]) ||
      loss.status !== (gap[0] > 0n ? "water-co2-alone-insufficient" : "inconclusive"))
    throw Error("The loss bound disagrees with its joint weighing or gas ceiling.");
}

/** Check the units as well as the joint witness or separating constraints. No geometric fallback. */
export function checkedCommand(json: Record<string, unknown>): CommandEvidence {
  const feed = json as CommandEvidence;
  if (json.schema !== "fchem.weighed-feed.v1" || json.ok !== true || json.admitted !== false ||
      json.basis !== "dispensed-feed" || json.residual_gap !== "0" ||
      typeof json.weighing_record_blake3 !== "string" || !/^[a-f0-9]{64}$/.test(json.weighing_record_blake3) ||
      feed.calibration.scale.unit !== "1" || feed.calibration.offset.unit !== "g" ||
      feed.slots.some(row => row.indicated.unit !== "g") ||
      feed.command_match.projections.some(p => p.corrected.unit !== "g") ||
      (feed.command_match.status === "compatible" && feed.command_match.feasible_scale.unit !== "1"))
    throw Error("The weighing evidence does not match the recipe or its units.");
  explanation(json, true);
  return feed;
}

export function checkedEvidence(json: Record<string, unknown>, compiled: WeighingRecipe) {
  checkedCommand(json);
  const feed = json as WeighingEvidence;
  const { slots } = compiled;
  const recipe = new Map(slots.map(s => [s.name, s]));
  const iso = slots.filter(s => s.role === "isocyanate");
  if (iso.length !== 1 || recipe.size !== slots.length || feed.slots.length !== slots.length ||
      feed.slots.some(row => {
        const amount = recipe.get(row.slot)?.commanded_amount;
        return amount?.unit !== "g" || row.programmed_g !== amount.value;
      }))
    throw Error("The weighing evidence does not match the recipe or its units.");
  const moisture = recordMoisture(feed, compiled, exactOf(iso[0]!.commanded_amount.value));
  if ("article" in feed || "co2_check" in feed)
    checkLoss(feed, recipe, moisture, exactOf(compiled.balance_range.quantities.nco_equivalent_weight.lo));
  return { evidence: feed, moisture };
}
