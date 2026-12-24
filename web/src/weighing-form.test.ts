import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { weighingText } from "./batch-input";
import { reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { weighingForm } from "./weighing-form";

const data = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data");
const coating = readFileSync(resolve(data, "recipes/illustrative-2k-pu-a.toml"), "utf8");
const record = readFileSync(resolve(data, "weighings/illustrative-2k-pu-a.toml"), "utf8");
const pad = readFileSync(resolve(data, "recipes/illustrative-visco-pcm-b.toml"), "utf8");
const pin = enginePins();
const engine = reviewedEngine(readFileSync(pin.path), pin);
const total = "3391989195887/20984712700";

function blank(recipe: string, pu = false) {
  const answer = weighingForm(engine, recipe, pu);
  expect(answer.status).toBe(0);
  expect(answer.json.admitted).toBe(false);
  expect(JSON.parse(answer.line)).toEqual(answer.json);
  const toml = String(answer.json.toml);
  expect(engine.weighed(weighingText(recipe, toml)).status).toBe(2);
  return { toml, form: Bun.TOML.parse(toml) as Record<string, unknown> };
}

test("a solved dose belongs in the programmed total, never in an observed reading", () => {
  const { form, toml } = blank(coating, true);
  const control = Bun.TOML.parse(record) as Record<string, unknown>;
  expect(form).toEqual({
    schema: "fchem.weighing.v1", origin: "", formulation_id: control.formulation_id, programmed_total_g: total,
    source: "", calibration_source: "", scale: "", offset_g: "",
    indicated_g: { polyester_diol: "", triol: "", water: "", solvent: "", catalyst: "", hdi_trimer: "" },
    pu: { residual_water_g: "", residual_water_source: "", inactive: { solvent: "", catalyst: "" } },
  });
  // Refill only the requested values, in template order, from a separate observation.
  const original = record.split("[article]")[0]!;
  let group = control;
  const completed = toml.split("\n").map(line => {
    if (line.startsWith("[")) group = line.slice(1, -1).split(".").reduce(
      (table, key) => table[key] as typeof control, control);
    return line.replace(/^([\w-]+) = ""$/, (_, key: string) => key + " = " + JSON.stringify(group[key]));
  }).join("\n");
  const check = (input: string, recipe = coating) => engine.weighed(weighingText(recipe, input) + "--check-command");
  const expected = check(original);
  expect(expected.status).toBe(0);
  const actual = check(completed);
  expect(actual.status).toBe(0);
  for (const k of ["pu", "calibration", "command_match", "slots", "formulation_id", "corrected_total"])
    expect(actual.json[k]).toEqual(expected.json[k]);
  expect(check(completed.replace(total, "161.64")).status).toBe(2);
  expect(check(completed.replace('residual_water_source = "assume no additional moisture"', 'residual_water_source = ""')).status).toBe(2);

  const revised = coating.replace('value = "105"', 'value = "108"');
  const changed = blank(revised, true);
  expect(changed.form.formulation_id).not.toBe(form.formulation_id);
  expect(changed.form.programmed_total_g).toBe("23918227441907/146892988900");
  expect(check(completed.replace(total, String(changed.form.programmed_total_g)), revised).status).toBe(2);
  expect(blank(coating).form.pu).toBeUndefined();
});

test("pphp and fractions never supply a gram batch size, even when a target is present", () => {
  const { form } = blank(pad);
  expect(form.programmed_total_g).toBe("");
  expect(form.pu).toBeUndefined();
  expect(form.indicated_g).toEqual({
    polyol_a: "", polyol_b: "", water: "", deoa: "", surfactant: "", catalysts: "", mpcm: "", pmdi: "",
  });
  expect(blank(pad, true).form.pu).toEqual({
    residual_water_g: "", residual_water_source: "", inactive: { catalysts: "", surfactant: "", mpcm: "" },
  });

  // The quoted name remains one TOML key even with punctuation, a quote, a tab and a header-like line.
  const name = 'Et "H" \\ α.µ #[Z]\n[article]\tx';
  const recipe = `schema = "fchem.recipe.v1"
values = "specification"
conversions = "PU-CONV-1"
entry_basis = "mass_fraction"
slot = [{ name = ${JSON.stringify(name)}, role = "solvent", smiles = "CCO", volatile = false, amount = "1" }]`;
  const result = blank(recipe);
  expect(result.form.programmed_total_g).toBe("");
  expect(result.form.indicated_g).toEqual({ [name]: "" });
  expect(result.form.article).toBeUndefined();
  const sample = result.toml.replace('origin = ""', 'origin = "illustrative"')
    .replace('source = ""', 'source = "synthetic"').replace('calibration_source = ""', 'calibration_source = "ideal"')
    .replace('scale = ""', 'scale = "1"').replace('offset_g = ""', 'offset_g = "0"').replaceAll(' = ""', ' = "8"');
  const answer = engine.weighed(weighingText(recipe, sample) + "--check-command");
  expect(answer.status).toBe(0);
  expect(answer.json.command_match).toMatchObject({ status: "compatible" });
  expect(() => weighingForm(engine, recipe, true)).toThrow("target_index");
});

test("refusals, altered authority, ambiguous keys and conflicting units cannot create a record", () => {
  expect(weighingForm(engine, "not a recipe", false)).toEqual(engine.recipe("not a recipe"));
  expect(() => weighingForm(engine, "x\n%%ARGS%%\n", true)).toThrow("delimiter");
  const compiled = engine.recipe(coating);
  const slots = compiled.json.slots as Record<string, unknown>[];
  for (const edit of [
    { authority: "validated" }, { admitted: true }, { formulation_id: "broken" },
    { slots: [slots[0], slots[0]] }, { slots: [{ ...slots[0], name: "x\r" }] },
    { entry_basis: { kind: "pphp", amount_unit: "pphp" } },
    { bases: { feed: { total: "10/0", amount_unit: "g" } } },
  ]) {
    const recipe = () => ({ ...compiled, json: { ...compiled.json, ...edit } });
    expect(() => weighingForm({ recipe }, coating, false)).toThrow();
  }
});
