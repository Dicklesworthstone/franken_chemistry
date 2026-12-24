import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { calculate, reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { wrap, type Answer } from "./figures/engine";
import { heatDuty, exampleDuty } from "./heat-duty";
import { indexWindow } from "./index-window";
import { recipeUnitProblem } from "./recipe-units";
import { weighingForm } from "./weighing-form";
import { weighingText } from "./batch-input";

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
  expect(answer.json).toMatchObject({ schema: "fchem.refusal.v1", ok: false, code: "FCHEM-RUNG-OUT-OF-DOMAIN" });
  for (const piece of expectedPieces) expect(answer.line).toContain(piece);
  expect(answer.line).not.toMatch(/"quantities"|"receipts"|"formulation_id"|"window"|"toml"|"calculation":"heat-duty"/);
  expect(JSON.parse(answer.line)).toEqual(answer.json);
}

test("pu and recipe refuse NCO mass fractions below 1 mass % across all editable entry points (fc-bd-001-pa2ay)", () => {
  const puArgs = (lo: string, hi: string) =>
    ["--polyol", "triol", "100", "54", "58", "--water", "3.5", "--nco", lo, hi, "--index", "105"];
  for (const [lo, hi] of [["0.48", "0.486"], ["0.215", "0.221"], ["0.999999999999", "2"], ["21/100", "22/100"]] as const) {
    // Raw WASM accepts mass fractions and overdoses 100x; editable engine refuses.
    expect(raw.pu(puArgs(lo, hi)).status).toBe(0);
    expectRefused(calculate(["pu", ...puArgs(lo, hi)]), ["--nco", "21.8"]);
    expectRefused(engine.pu(puArgs(lo, hi)), ["--nco", "21.8"]);
  }
  for (const [lo, hi] of [["1", "1"], ["1", "2"], ["21.5", "22.1"], ["48", "48.6"]] as const) {
    expect(engine.pu(puArgs(lo, hi))).toEqual(raw.pu(puArgs(lo, hi)));
    expect(engine.pu(puArgs(lo, hi)).status).toBe(0);
  }

  for (const [lo, hi, nom] of [["0.215", "0.221", "0.218"], ["0.999999999999", "2", "1"]] as const) {
    const badCoat = coatRecipe.replace("nco_pct = [21.5, 22.1], nominal = 21.8", `nco_pct = [${lo}, ${hi}], nominal = ${nom}`);
    expect(badCoat).not.toBe(coatRecipe);
    expect(raw.recipe(badCoat).status).toBe(0);
    expectRefused(engine.recipe(badCoat), ["hdi_trimer", "nco_pct", "21.8"]);
    expectRefused(weighingForm(engine, badCoat, true), ["hdi_trimer", "nco_pct"]);
    expectRefused(indexWindow(engine, badCoat, ["100", "110", "0.01", "0.01"], coatRecord), ["hdi_trimer", "nco_pct"]);
    expectRefused(engine.weighed(weighingText(badCoat, coatRecord)), ["hdi_trimer", "nco_pct"]);
  }
  const badPad = padRecipe.replace("nco_pct = [30.5, 31.5], nominal = 31.0", "nco_pct = [0.305, 0.315], nominal = 0.31");
  expect(badPad).not.toBe(padRecipe);
  expectRefused(heatDuty(engine.weighed(weighingText(badPad, padRecord)), engine.recipe(badPad), exampleDuty), ["pmdi", "nco_pct"]);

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
    ["[1080, 1120]", "298.15", ["polyester_diol", "density", "22.59", "1.1 g/cm³"]],
    ["[25, 25.000000000001]", "298.15", ["polyester_diol", "density", "25 g/cm³"]],
    ["[1.1, 1.1]", "25", ["polyester_diol", "density_temperature_k", "298.15 K"]],
    ["[1.1, 1.1]", "99.999999999999", ["polyester_diol", "density_temperature_k", "100 K"]],
  ] as const) {
    const doc = withDensity(range, temp);
    expect(raw.recipe(doc).status).toBe(0);
    expectRefused(engine.recipe(doc), [...pieces]);
  }
  for (const [range, temp] of [["[0.6, 25]", "100"], ["[1.08, 1.12]", "298.15"], ["[22.59, 22.59]", "500"]] as const) {
    const doc = withDensity(range, temp);
    expect(engine.recipe(doc)).toEqual(raw.recipe(doc));
    expect(engine.recipe(doc).status).toBe(0);
  }
});

test("recipe refuses °C-sized process route temperatures (< 100 K) across direct ops and stream knots (fc-bd-001-pa2ay)", () => {
  for (const [from, to, step] of [
    ["flash 10 min 296 K", "flash 10 min 23 K", "flash"],
    ["cure 30 min 353 K", "cure 30 min 80 K", "cure"],
    ["cure 30 min 353 K", "cure 30 min 99.999999999999 K", "cure"],
    ["condition 7 d 296 K 0.5 RH", "condition 7 d 23 K 0.5 RH", "condition"],
  ] as const) {
    const doc = coatRecipe.replace(from, to);
    expect(doc).not.toBe(coatRecipe);
    expect(raw.recipe(doc).status).toBe(0);
    expectRefused(engine.recipe(doc), [step, "100 K", "353.15 K"]);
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
