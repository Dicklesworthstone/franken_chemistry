/** The intact mass transferred to the scan must still exist after PU accounting. */
import { cmp, minus, plus, quantity, reduced, text, times, type Fraction, type Quantity } from "./batch-math";
import { exactOf } from "./figures/shared";
import { readingBounds } from "./weighing-units";

export type RecipeSlot = {
  name: string; role: string; ingredient: { kind: string };
  commanded_amount?: { value: string; mode?: string };
  datasheet_inputs?: { kind: string; input?: { quantity?: Quantity } }[];
};

function countedCapsuleSites(slot: RecipeSlot, countAcids: boolean) {
  if (!Array.isArray(slot.datasheet_inputs)) throw Error("Unexpected recipe capsule assays.");
  return slot.datasheet_inputs.some(item => {
    if (!item || typeof item.kind !== "string") throw Error("Unexpected recipe capsule assays.");
    if (item.kind === "equivalent_weight") {
      if (!item.input?.quantity) throw Error("Unexpected recipe capsule assays.");
      quantity(item.input.quantity, "g/eq");
      return true;
    }
    if (item.kind !== "oh_number" && item.kind !== "acid_number") return false;
    if (!item.input?.quantity) throw Error("Unexpected recipe capsule assays.");
    const [, hi] = quantity(item.input.quantity, "mg KOH/g", true);
    return (item.kind === "oh_number" || countAcids) && hi[0] > 0n;
  });
}

type WeighedSlot = { slot: string; programmed_g: string; indicated: Quantity; fraction_projection: Quantity };
type Batch = {
  slots: WeighedSlot[];
  calibration: { scale: Quantity; offset: Quantity };
  article?: { latent_capacity?: { capsule_slot: string } };
  pu?: { convention: string };
  co2_check?: { residual_water_upper_g: string };
};
type Recipe = {
  slots: RecipeSlot[];
  target_index: { count_acids: boolean } | null;
  balance_range: { acid_convention: string } | null;
};

export function reactiveCapsuleProblem(slot: RecipeSlot, recipe: Record<string, unknown>, feed: Record<string, unknown>) {
  const { target_index, balance_range, slots } = recipe as Recipe;
  if (target_index === null) return;
  // An unused target cannot consume a capsule. A fixed feed with no
  // achieved-index measurement is independent of the PU balance.
  if (!(feed as Batch).pu && slots.length && slots.every(s => s.commanded_amount?.mode === "exact_command")) return;
  const row = (feed as Batch).slots.find(s => s.slot === slot.name);
  if (!row || typeof slot.commanded_amount?.value !== "string") throw Error("Unexpected capsule slot amount.");
  const commanded = exactOf(slot.commanded_amount.value);
  const [, dispensedHi] = quantity(row.fraction_projection, "1", true);
  if (!target_index || typeof target_index.count_acids !== "boolean" ||
      balance_range?.acid_convention !== (target_index.count_acids ? "count_active_hydrogen" : "excluded_declared"))
    throw Error("Unexpected recipe acid convention.");
  if (commanded[0] < 0n) throw Error("Unexpected capsule slot amount.");
  if ((commanded[0] > 0n || dispensedHi[0] > 0n) && countedCapsuleSites(slot, target_index.count_acids))
    return "A positive PCM capsule slot with counted PU reactive sites cannot supply a conserved intact latent inventory.";
}

/** Check the same physical residual on the commanded batch and the dispensed feed.
 * At the common low corner each contribution is minimal, including the part of
 * the isocyanate mass left after reserving its maximum NCO fraction. */
export function capsuleBalanceProblem(recipe: Record<string, unknown>, report: Record<string, unknown>) {
  const { slots, calibration, article, pu, co2_check } = report as Batch;
  const scan = article?.latent_capacity;
  if (!scan) return;
  const byName = new Map((recipe as Recipe).slots.map(s => [s.name, s]));
  const capsule = byName.get(scan.capsule_slot);
  if (!capsule) throw Error("Missing scanned capsule in recipe.");
  const reactive = reactiveCapsuleProblem(capsule, recipe, report);
  if (reactive || !pu) return reactive;
  if (pu.convention !== "PU-CONV-1" || typeof co2_check?.residual_water_upper_g !== "string")
    throw Error("Missing PU residual water bound.");
  const residual = exactOf(co2_check.residual_water_upper_g);
  const [scale] = quantity(calibration.scale, "1");
  if (calibration.offset.unit !== "g" || residual[0] < 0n) throw Error("Unexpected balance or moisture units.");
  const offset = exactOf(calibration.offset.lo);
  let programmed: Fraction = [0n, 1n], dispensed: Fraction = [0n, 1n];
  for (const row of slots) {
    const slot = byName.get(row.slot);
    if (!slot) throw Error("Missing weighed slot in recipe.");
    if (slot === capsule || slot.role === "water") continue;
    let available: Fraction = [1n, 1n];
    if (slot.role === "isocyanate") {
      const assay = slot.datasheet_inputs?.find(d => d.kind === "nco_pct")?.input?.quantity;
      if (!assay) throw Error("Missing NCO assay.");
      const [, high] = quantity(assay, "mass %");
      available = minus(available, times(high, [1n, 100n]));
    }
    const [reading] = quantity(row.indicated, "g", true);
    const corrected = plus(times(reading, scale), offset);
    programmed = reduced(plus(programmed, times(exactOf(row.programmed_g), available)));
    dispensed = reduced(plus(dispensed, times(corrected, available)));
  }
  for (const [name, room] of [["programmed batch", programmed], ["dispensed feed", dispensed]] as const) {
    if (cmp(residual, room) > 0) {
      const limit = text(room);
      const { programmed: water, corrected: left } = readingBounds(text(residual), { lo: limit, hi: limit }, 6);
      return `Residual water (${water} g) exceeds the ${left} g left in the ${name} ` +
        `after reserving the intact capsule ${JSON.stringify(capsule.name)}, separate water and NCO groups.`;
    }
  }
}
