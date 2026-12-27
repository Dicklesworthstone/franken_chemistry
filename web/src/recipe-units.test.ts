import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { calculate, reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { wrap, type Answer } from "./figures/engine";
import { heatDuty, exampleDuty } from "./heat-duty";
import { indexWindow } from "./index-window";
import { recipeChemistryProblem, recipeUnitProblem } from "./recipe-units";
import { weighingForm } from "./weighing-form";
import { weighingText } from "./batch-input";
import { windowView } from "./window-view";

const pin = enginePins();
const bytes = readFileSync(pin.path);
const raw = wrap(new WebAssembly.Instance(new WebAssembly.Module(bytes)), "candidate");
const engine = reviewedEngine(bytes, pin);
const data = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data");
const coatRecipePath = resolve(data, "recipes/illustrative-2k-pu-a.toml");
const coatRecordPath = resolve(data, "weighings/illustrative-2k-pu-a.toml");
const padRecipePath = resolve(data, "recipes/illustrative-visco-pcm-b.toml");
const padRecordPath = resolve(import.meta.dir, "../examples/paired-melt.toml");
const coatRecipe = readFileSync(coatRecipePath, "utf8");
const coatRecord = readFileSync(coatRecordPath, "utf8");
const padRecipe = readFileSync(padRecipePath, "utf8");
const padRecord = readFileSync(padRecordPath, "utf8");

function expectRefused(answer: Answer, expectedPieces: string[]) {
  expect(answer.status).toBe(2);
  expect(answer.json).toMatchObject({ schema: "fchem.refusal.v1", ok: false, code: "FCHEM-ID-COMPOSITION-UNCLOSED" });
  for (const piece of expectedPieces) expect(answer.line).toContain(piece);
  expect(answer.line).not.toMatch(/"quantities"|"receipts"|"formulation_id"|"window"|"toml"|"calculation":"heat-duty"/);
  expect(JSON.parse(answer.line)).toEqual(answer.json);
}

test("pu and recipe refuse NCO mass fractions below 1 mass % across all editable entry points (fc-bd-001-pa2ay)", () => {
  const puArgs = (lo: string, hi: string) =>
    ["--polyol", "triol", "100", "54", "58", "--water", "3.5", "--nco", lo, hi, "--index", "105"];
  for (const [lo, hi] of [["0.48", "0.486"], ["0.215", "0.221"], ["0.999999999999", "2"], ["21/100", "22/100"]] as const) {
    // A mass fraction read as a percentage would dose 100 times too much. The engine itself refuses it.
    expectRefused(raw.pu(puArgs(lo, hi)), ["NCO content", "mass fraction", "21.8"]);
    expect(calculate(["pu", ...puArgs(lo, hi)]).json).toEqual(raw.pu(puArgs(lo, hi)).json);
    expect(engine.pu(puArgs(lo, hi))).toEqual(raw.pu(puArgs(lo, hi)));
  }
  for (const [lo, hi] of [["1", "1"], ["1", "2"], ["21.5", "22.1"], ["48", "48.6"]] as const) {
    expect(engine.pu(puArgs(lo, hi))).toEqual(raw.pu(puArgs(lo, hi)));
    expect(engine.pu(puArgs(lo, hi)).status).toBe(0);
  }

  for (const [lo, hi, nom] of [["0.215", "0.221", "0.218"], ["0.999999999999", "2", "1"]] as const) {
    const badCoat = coatRecipe.replace("nco_pct = [21.5, 22.1], nominal = 21.8", `nco_pct = [${lo}, ${hi}], nominal = ${nom}`);
    expect(badCoat).not.toBe(coatRecipe);
    for (const answer of [raw.recipe(badCoat), engine.recipe(badCoat), weighingForm(engine, badCoat, true),
      indexWindow(engine, badCoat, ["100", "110", "0.01", "0.01"], coatRecord), engine.weighed(weighingText(badCoat, coatRecord))])
      expectRefused(answer, ["NCO content", "mass fraction", "21.8"]);
  }
  const badPad = padRecipe.replace("nco_pct = [30.5, 31.5], nominal = 31.0", "nco_pct = [0.305, 0.315], nominal = 0.31");
  expect(badPad).not.toBe(padRecipe);
  expectRefused(heatDuty(engine.weighed(weighingText(badPad, padRecord)), engine.recipe(badPad), exampleDuty), ["NCO content", "mass fraction"]);

  const boundary = coatRecipe.replace("nco_pct = [21.5, 22.1], nominal = 21.8", "nco_pct = [1, 2], nominal = 1");
  expect(engine.recipe(boundary)).toEqual(raw.recipe(boundary));
  expect(engine.recipe(boundary).status).toBe(0);
});

test("recipe refuses kg/m³ densities (> 25 g/cm³) and °C density temperatures (< 100 K) (fc-bd-001-pa2ay)", () => {
  const withDensity = (range: string, temp: string) =>
    coatRecipe.replace(
      'oh_number = [108, 116], nominal = 112, amount = "70"',
      `oh_number = [108, 116], nominal = 112, density = ${range}, density_temperature_k = ${temp}, amount = "70"`,
    );
  for (const [range, temp, pieces] of [
    ["[1080, 1120]", "298.15", ["density", "1120", "22.59", "1.1 g/cm³"]],
    ["[25, 25.000000000001]", "298.15", ["density", "22.59", "1.1 g/cm³"]],
    ["[1.1, 1.1]", "25", ["density temperature of 25 K", "298.15 K"]],
    ["[1.1, 1.1]", "99.999999999999", ["density temperature of", "298.15 K"]],
  ] as const) {
    const doc = withDensity(range, temp);
    expectRefused(raw.recipe(doc), [...pieces]);
    expect(engine.recipe(doc)).toEqual(raw.recipe(doc));
  }
  for (const [range, temp] of [["[0.6, 25]", "100"], ["[1.08, 1.12]", "298.15"], ["[22.59, 22.59]", "500"]] as const) {
    const doc = withDensity(range, temp);
    expect(engine.recipe(doc)).toEqual(raw.recipe(doc));
    expect(engine.recipe(doc).status).toBe(0);
  }
});

test("recipe refuses °C-sized process route temperatures (< 100 K) across direct ops and stream knots (fc-bd-001-pa2ay)", () => {
  for (const [from, to] of [
    ["flash 10 min 296 K", "flash 10 min 23 K"],
    ["cure 30 min 353 K", "cure 30 min 80 K"],
    ["cure 30 min 353 K", "cure 30 min 99.999999999999 K"],
    ["condition 7 d 296 K 0.5 RH", "condition 7 d 23 K 0.5 RH"],
  ] as const) {
    const doc = coatRecipe.replace(from, to);
    expect(doc).not.toBe(coatRecipe);
    expectRefused(raw.recipe(doc), ["temperature setpoint", "100 K", "353.15 K"]);
    expect(engine.recipe(doc)).toEqual(raw.recipe(doc));
  }
  const exact100 = coatRecipe.replace("cure 30 min 353 K", "cure 30 min 100 K");
  expect(engine.recipe(exact100)).toEqual(raw.recipe(exact100));
  expect(engine.recipe(exact100).status).toBe(0);

  // Also cover on_stream environment profile knots (crates/fchem-formulation/examples/recipe/report.rs:322).
  const streamProblem = recipeUnitProblem({
    slots: [],
    route: {
      operations: [{
        kind: "on_stream",
        stream: "coated",
        action: { kind: "cure", label: "oven", environment: { knots: [{ temperature_k: "80" }] } },
      }],
    },
  });
  expect(streamProblem).toContain('Route stream "coated" "oven" temperature_k');
  expect(streamProblem).toContain("80 K");
  expect(recipeUnitProblem({
    slots: [],
    route: {
      operations: [{
        kind: "on_stream",
        stream: "coated",
        action: { kind: "cure", label: "oven", environment: { knots: [{ temperature_k: "100" }] } },
      }],
    },
  })).toBeUndefined();

  // Preserve native Rust errors untouched.
  const malformed = coatRecipe.replace("nco_pct = [21.5, 22.1]", "nco_pct = [0.221, 0.215]");
  expect(engine.recipe(malformed)).toEqual(raw.recipe(malformed));
  expect(engine.recipe(malformed).status).toBe(2);
});

type CompiledSlot = {
  name: string;
  role: string;
  commanded_amount: { value: string };
  datasheet_inputs: { kind: string }[];
};

function slotOf(answer: Answer, name: string): CompiledSlot {
  const found = (answer.json.slots as CompiledSlot[]).find(s => s.name === name);
  if (!found) throw Error(`Missing slot ${name}`);
  return found;
}

test("target-index recipes refuse positive unsupported mixed reactive assays across recipe, index-window and weighing paths (fc-bd-001-stioq)", () => {
  const limits = ["100", "110", "0.01", "0.01"];
  const feedOnlyRecord = coatRecord.split("[pu]")[0]!;
  const rawBase = raw.recipe(coatRecipe);
  expect(rawBase.status).toBe(0);
  const rawPad = raw.recipe(padRecipe);
  expect(rawPad.status).toBe(0);
  // The previous module silently ignored some assays. Its replacement can
  // reject them directly. The editable path must refuse with either module.
  function checkModule(doc: string, role: string, slot: string, kind: string, reference: Answer, iso: string) {
    const result = raw.recipe(doc);
    if (result.status !== 0) {
      expectRefused(result, [role, slot, kind, "cannot account for"]);
      return;
    }
    expect(slotOf(result, slot).datasheet_inputs.some(d => d.kind === kind)).toBeTrue();
    expect(slotOf(result, iso).commanded_amount).toEqual(slotOf(reference, iso).commanded_amount);
    expect(result.json.achieved_index_range).toEqual(reference.json.achieved_index_range);
  }

  const isoWithOh = coatRecipe.replace(
    "nco_pct = [21.5, 22.1], nominal = 21.8",
    "nco_pct = [21.5, 22.1], nco_pct_nominal = 21.8, oh_number = [50, 60], oh_number_nominal = 55",
  );
  const catalystWithNco = coatRecipe.replace(
    'tier = "T-OPEN", amount = "0.05"',
    'tier = "T-OPEN", nco_pct = [15, 16], nominal = 15.5, amount = "0.05"',
  );
  const waterWithOh = coatRecipe.replace(
    'role = "water", package = "A", amount = "0.06"',
    'role = "water", package = "A", oh_number = [50, 60], nominal = 55, amount = "0.06"',
  );

  for (const [doc, role, slot, kind] of [
    [isoWithOh, "isocyanate", "hdi_trimer", "oh_number"],
    [catalystWithNco, "catalyst", "catalyst", "nco_pct"],
    [waterWithOh, "water", "water", "oh_number"],
  ] as const) {
    expect(doc).not.toBe(coatRecipe);
    checkModule(doc, role, slot, kind, rawBase, "hdi_trimer");
    expectRefused(raw.weighed(weighingText(doc, coatRecord)), [role, slot, "cannot account for"]);

    const expectedPieces = [role, slot, kind, "PU-CONV-1", "cannot account for", "explicit component model"];
    const recipeOnlyWindow = indexWindow(engine, doc, limits);
    for (const answer of [
      engine.recipe(doc),
      recipeOnlyWindow,
      indexWindow(engine, doc, limits, coatRecord),
      weighingForm(engine, doc, true),
      engine.weighed(weighingText(doc, coatRecord)),
      engine.weighed(weighingText(doc, feedOnlyRecord)),
    ]) {
      expectRefused(answer, expectedPieces);
      expect(answer.json.reason).toContain(`Positive ${role} slot "${slot}"`);
    }
    const html = windowView(recipeOnlyWindow);
    expect(html).toContain("FCHEM-ID-COMPOSITION-UNCLOSED");
    expect(html).toContain(slot);
    expect(html).not.toContain('id="indications"');
    expect(html).not.toContain("41.44 to 41.49 g");
  }

  const isoWithAcidExcluded = coatRecipe.replace(
    "nco_pct = [21.5, 22.1], nominal = 21.8",
    "nco_pct = [21.5, 22.1], nco_pct_nominal = 21.8, acid_number = [1, 3], acid_number_nominal = 2",
  );
  const isoWithAcidCounted = isoWithAcidExcluded.replace("count_water = true", "count_water = true, count_acids = true");
  const isoWithEw = coatRecipe
    .replace("count_water = true", "count_water = true, count_amines = true")
    .replace("nco_pct = [21.5, 22.1], nominal = 21.8", 'nco_pct = [21.5, 22.1], nominal = 21.8, eq_weight = "500"');
  const waterWithNco = coatRecipe.replace(
    'role = "water", package = "A", amount = "0.06"',
    'role = "water", package = "A", nco_pct = [15, 16], nominal = 15.5, amount = "0.06"',
  );
  const waterWithAcid = coatRecipe.replace(
    'role = "water", package = "A", amount = "0.06"',
    'role = "water", package = "A", acid_number = [1, 3], nominal = 2, amount = "0.06"',
  );
  const waterWithEw = coatRecipe.replace(
    'role = "water", package = "A", amount = "0.06"',
    'role = "water", package = "A", eq_weight = "9.0075", amount = "0.06"',
  );
  const polyolWithNco = coatRecipe.replace(
    "oh_number = [108, 116], nominal = 112",
    "oh_number = [108, 116], oh_number_nominal = 112, nco_pct = [15, 16], nco_pct_nominal = 15.5",
  );
  for (const [doc, role, slot, kind] of [
    [isoWithAcidExcluded, "isocyanate", "hdi_trimer", "acid_number"],
    [isoWithAcidCounted, "isocyanate", "hdi_trimer", "acid_number"],
    [isoWithEw, "isocyanate", "hdi_trimer", "equivalent_weight"],
    [waterWithNco, "water", "water", "nco_pct"],
    [waterWithAcid, "water", "water", "acid_number"],
    [waterWithEw, "water", "water", "equivalent_weight"],
    [polyolWithNco, "polyol", "polyester_diol", "nco_pct"],
  ] as const) {
    checkModule(doc, role, slot, kind, rawBase, "hdi_trimer");
    expectRefused(raw.weighed(weighingText(doc, coatRecord)), [role, slot, "cannot account for"]);
    for (const answer of [engine.recipe(doc), indexWindow(engine, doc, limits), engine.weighed(weighingText(doc, coatRecord))]) {
      expectRefused(answer, [role, slot, kind, "cannot account for"]);
      expect(answer.json.reason).toContain(`Positive ${role} slot "${slot}"`);
    }
  }

  // Also cover pphp entry basis and the heat-duty weighing path on the foam recipe.
  const padCatalystWithNco = padRecipe.replace(
    'tier = "T-OPEN", amount = "0.3"',
    'tier = "T-OPEN", nco_pct = [15, 16], nominal = 15.5, amount = "0.3"',
  );
  const padIsoWithOh = padRecipe.replace(
    "nco_pct = [30.5, 31.5], nominal = 31.0",
    "nco_pct = [30.5, 31.5], nco_pct_nominal = 31.0, oh_number = [50, 60], oh_number_nominal = 55",
  );
  for (const [doc, role, slot, kind] of [
    [padCatalystWithNco, "catalyst", "catalysts", "nco_pct"],
    [padIsoWithOh, "isocyanate", "pmdi", "oh_number"],
  ] as const) {
    checkModule(doc, role, slot, kind, rawPad, "pmdi");
    for (const answer of [
      engine.recipe(doc),
      weighingForm(engine, doc, true),
      engine.weighed(weighingText(doc, padRecord)),
      heatDuty(engine.weighed(weighingText(doc, padRecord)), engine.recipe(doc), exampleDuty),
    ]) {
      expectRefused(answer, [role, slot, kind, "cannot account for"]);
      expect(answer.json.reason).toContain(`Positive ${role} slot "${slot}"`);
    }
  }
});

test("zero contributions, bare declarations, valid supported recipes, density and acid conventions remain accepted (fc-bd-001-stioq)", () => {
  const limits = ["100", "110", "0.01", "0.01"];
  const feedOnlyRecord = coatRecord.split("[pu]")[0]!;

  // Shipped valid recipes stay unchanged.
  expect(engine.recipe(coatRecipe)).toEqual(raw.recipe(coatRecipe));
  expect(engine.recipe(padRecipe)).toEqual(raw.recipe(padRecipe));
  expect(indexWindow(engine, coatRecipe, limits).status).toBe(0);
  expect(indexWindow(engine, coatRecipe, limits, coatRecord).status).toBe(0);

  // Zero-amount slots carry no unmodeled reactive mass and remain allowed.
  const zeroCatalystWithNco = coatRecipe.replace(
    'tier = "T-OPEN", amount = "0.05"',
    'tier = "T-OPEN", nco_pct = [15, 16], nominal = 15.5, amount = "0"',
  );
  const zeroWaterWithOh = coatRecipe.replace(
    'role = "water", package = "A", amount = "0.06"',
    'role = "water", package = "A", oh_number = [50, 60], nominal = 55, amount = "0"',
  );
  const zeroIsoWithOh = coatRecipe
    .replace('package = "B"', 'package = "A"')
    .replace(
      'nco_pct = [21.5, 22.1], nominal = 21.8, amount = "from_index"',
      'nco_pct = [21.5, 22.1], nco_pct_nominal = 21.8, oh_number = [50, 60], oh_number_nominal = 55, amount = "0"',
    );
  for (const doc of [zeroCatalystWithNco, zeroWaterWithOh, zeroIsoWithOh]) {
    expect(engine.recipe(doc)).toEqual(raw.recipe(doc));
    expect(engine.recipe(doc).status).toBe(0);
  }
  expect(indexWindow(engine, zeroCatalystWithNco, limits).status).toBe(0);
  expect(indexWindow(engine, zeroWaterWithOh, limits).status).toBe(0);

  // Bare ingredient declarations (without target_index) compile and support feed-only weighing.
  const bare = (doc: string) =>
    doc.replace(/^target_index = .*\n/m, "").replace('"from_index"', '"87151535349/2098471270"');
  for (const doc of [
    bare(coatRecipe.replace(
      "nco_pct = [21.5, 22.1], nominal = 21.8",
      "nco_pct = [21.5, 22.1], nco_pct_nominal = 21.8, oh_number = [50, 60], oh_number_nominal = 55",
    )),
    bare(coatRecipe.replace(
      'tier = "T-OPEN", amount = "0.05"',
      'tier = "T-OPEN", nco_pct = [15, 16], nominal = 15.5, amount = "0.05"',
    )),
    bare(coatRecipe.replace(
      'role = "water", package = "A", amount = "0.06"',
      'role = "water", package = "A", oh_number = [50, 60], nominal = 55, amount = "0.06"',
    )),
  ]) {
    expect(engine.recipe(doc)).toEqual(raw.recipe(doc));
    expect(engine.recipe(doc).status).toBe(0);
    const weighed = engine.weighed(weighingText(doc, feedOnlyRecord));
    expect(weighed).toEqual(raw.weighed(weighingText(doc, feedOnlyRecord)));
    expect(weighed.status).toBe(0);
  }

  // Disjoint OH + acid_number stays supported under both count_acids = false and count_acids = true.
  const diolWithAcidExcluded = coatRecipe.replace(
    "oh_number = [108, 116], nominal = 112",
    "oh_number = [108, 116], oh_number_nominal = 112, acid_number = [1, 3], acid_number_nominal = 2",
  );
  const diolWithAcidCounted = diolWithAcidExcluded.replace("count_water = true", "count_water = true, count_acids = true");
  const excludedReply = engine.recipe(diolWithAcidExcluded);
  const countedReply = engine.recipe(diolWithAcidCounted);
  expect(excludedReply).toEqual(raw.recipe(diolWithAcidExcluded));
  expect(countedReply).toEqual(raw.recipe(diolWithAcidCounted));
  expect(excludedReply.status).toBe(0);
  expect(countedReply.status).toBe(0);
  expect(slotOf(excludedReply, "hdi_trimer").commanded_amount).toEqual(slotOf(raw.recipe(coatRecipe), "hdi_trimer").commanded_amount);
  expect(slotOf(countedReply, "hdi_trimer").commanded_amount).not.toEqual(slotOf(excludedReply, "hdi_trimer").commanded_amount);
  expect(indexWindow(engine, diolWithAcidExcluded, limits, coatRecord).status).toBe(0);
  expect(indexWindow(engine, diolWithAcidCounted, limits).status).toBe(0);

  // Density on water and isocyanate stays allowed.
  const withDensity = coatRecipe
    .replace(
      'role = "water", package = "A", amount = "0.06"',
      'role = "water", package = "A", density = [1.0, 1.0], density_temperature_k = 298.15, amount = "0.06"',
    )
    .replace(
      "nco_pct = [21.5, 22.1], nominal = 21.8",
      "nco_pct = [21.5, 22.1], nominal = 21.8, density = [1.15, 1.17], density_temperature_k = 298.15",
    );
  expect(engine.recipe(withDensity)).toEqual(raw.recipe(withDensity));
  expect(engine.recipe(withDensity).status).toBe(0);
  expect(indexWindow(engine, withDensity, limits, coatRecord).status).toBe(0);

  // Direct recipeChemistryProblem unit checks, including fail-closed malformed slot payloads.
  expect(recipeChemistryProblem({ target_index: null, slots: [] })).toBeUndefined();
  const multi = recipeChemistryProblem({
    target_index: { value: "105" },
    slots: [{
      name: "iso",
      role: "isocyanate",
      commanded_amount: { value: "40" },
      datasheet_inputs: [{ kind: "nco_pct" }, { kind: "oh_number" }, { kind: "acid_number" }],
    }],
  });
  expect(multi).toContain('Positive isocyanate slot "iso"');
  expect(multi).toContain("oh_number, acid_number");
  expect(() => recipeChemistryProblem({ target_index: { value: "105" }, slots: "bad" })).toThrow();
  expect(() => recipeChemistryProblem({ target_index: { value: "105" }, slots: [{ name: "x", role: "water" }] })).toThrow();
});
