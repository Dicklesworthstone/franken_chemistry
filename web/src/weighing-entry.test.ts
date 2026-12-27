import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { BadInput, weighingText } from "./batch-input";
import { reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { exactOf } from "./figures/shared";
import { indexWindow, type IndexReport } from "./index-window";
import { checkEntry, type Sheet } from "./weighing-entry";
import { prepareWeighing, weighingForm } from "./weighing-form";
import { windowView } from "./window-view";

const pin = enginePins();
const engine = reviewedEngine(readFileSync(pin.path), pin);
const data = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data");
const read = (path: string) => readFileSync(resolve(data, path), "utf8");
const coating = read("recipes/illustrative-2k-pu-a.toml");
const pad = read("recipes/illustrative-visco-pcm-b.toml");
const example = (pu: boolean) => (pu ? read("weighings/illustrative-2k-pu-a.toml")
  : readFileSync(resolve(import.meta.dir, "../examples/paired-melt.toml"), "utf8")).split("[article]")[0]!;

function sheetFor(recipe: string, pu: boolean) {
  const { sheet } = prepareWeighing(engine, recipe, pu);
  if (!sheet) throw Error("Expected a complete sheet");
  return sheet;
}

// Independent source values in the order printed on each blank, including the two distinct uses of "solvent".
const coatingValues = ["illustrative", "illustrative coating batch A", "illustrative common balance",
  "0.99 .. 1.01", "-0.01..0.01", "0.05", "41.4..41.6", "69.9..70.1", "39.9..40.1", "9.9..10.1", "0.06",
  "0", "assume no additional moisture", "assume no active sites", "assume no active sites"];
const padValues = ["illustrative", "165", "illustrative foam dispenses", "synthetic balance",
  "1", "0", "0.3", "0.5", "15", "46.4", "70", "30", "1", "1.8"];
const full = (sheet: Sheet, values: string[]) => {
  const result = checkEntry(engine, sheet, values);
  if (!result.toml || !result.evidence) throw Error(result.answer.line.slice(0, 240));
  return result;
};

test("typed feed readings reproduce the independent records and the command check, without inventing an article", () => {
  for (const [pu, recipe, values] of [[false, pad, padValues], [true, coating, coatingValues]] as const) {
    const sheet = sheetFor(recipe, pu);
    const before = weighingForm(engine, recipe, pu);
    const completed = full(sheet, values);
    const control = example(pu);
    expect(Bun.TOML.parse(completed.toml!)).toEqual(Bun.TOML.parse(control));
    const answer = engine.weighed(weighingText(recipe, control) + "--check-command");
    expect(answer.status).toBe(0);
    for (const key of ["origin", "formulation_id", "calibration", "corrected_total", "command_match", "slots", "pu"])
      expect(completed.answer.json[key]).toEqual(answer.json[key]);
    expect(completed.answer.json.article).toBeUndefined();
    expect(completed.answer.json.admitted).toBe(false);
    expect(weighingForm(engine, recipe, pu)).toEqual(before);
  }
  const coatingSheet = sheetFor(coating, true);
  const revised = coatingValues.with(coatingSheet.fields.findIndex(f => f.name === "water"), "0.061");
  expect(full(coatingSheet, coatingValues).evidence?.command_match.status).toBe("compatible");
  expect(full(coatingSheet, revised).evidence?.command_match.status).toBe("incompatible");
});

test("new entry requires all readings and declarations before a record may be saved", () => {
  const sheet = sheetFor(coating, true);
  for (let i = 0; i < sheet.fields.length; i++)
    expect(() => checkEntry(engine, sheet, coatingValues.with(i, " "))).toThrow(BadInput);
  for (const bad of [coatingValues.slice(1), [...coatingValues, "extra"], coatingValues.with(0, "measured"),
    coatingValues.with(1, "sample\n[article]"), coatingValues.with(1, "a".repeat(262145)),
    ...["..", "1..", "1...2", "1..2..3"].map(n => coatingValues.with(5, n))])
    expect(() => checkEntry(engine, sheet, bad)).toThrow(BadInput);
  for (const invalid of ["71 .. 69", "1/0", "not a mass", "-1", '1" # extra']) {
    const result = checkEntry(engine, sheet, coatingValues.with(5, invalid));
    expect(result.answer.status).toBe(2);
    expect(result.toml).toBeUndefined();
    expect(result.evidence).toBeUndefined();
  }
  expect(() => checkEntry(engine, sheetFor(pad, false), padValues.with(1, "165..166"))).toThrow("single");
});

test("a fractional recipe, exact masses and punctuation survive entry without becoming TOML syntax", () => {
  const name = 'Sample "A" \\ α.µ #[Z]\n[article]\tX';
  const doc = `schema = "fchem.recipe.v1"
values = "specification"
conversions = "PU-CONV-1"
entry_basis = "mass_fraction"
slot = [{ name = ${JSON.stringify(name)}, role = "solvent", smiles = "CCO", volatile = false, amount = "1" }]`;
  const source = 'reading \\ # " ${literal} <img src=x> [article]';
  const values = ["batch_record", "7/3", source, "certificate A", "1", "0", "7/3"];
  const sheet = sheetFor(doc, false);
  const result = full(sheet, values);
  expect(Bun.TOML.parse(result.toml!)).toMatchObject({ source, origin: "batch_record", indicated_g: { [name]: "7/3" } });
  expect(result.answer.json.corrected_total).toEqual({ lo: "7/3", hi: "7/3", unit: "g" });
  for (const change of [{ recipe_blake3: "bad" }, { formulation_id: "other" }, { origin: "illustrative" },
    { article: {} }, { admitted: true }]) {
    const fake = { weighed: () => ({ ...result.answer, json: { ...result.answer.json, ...change } }) };
    expect(() => checkEntry(fake, sheet, values)).toThrow();
  }
});

test("entered coating records with exact zero, lower-zero and near-positive isocyanate round-trip into indexWindow (fc-bd-001-ylli1)", () => {
  const sheet = sheetFor(coating, true);
  const isoIdx = sheet.fields.findIndex(f => f.name === "hdi_trimer");
  const offsetIdx = sheet.fields.findIndex(f => f.name === "offset_g");
  expect(isoIdx >= 0 && offsetIdx >= 0).toBeTrue();
  const band = ["100", "110", "0.01", "0.01"];

  const nearEntered = full(sheet, coatingValues.with(isoIdx, "0.0102 .. 41.6"));
  expect(nearEntered.evidence!.command_match.status).toBe("compatible");
  const nearAssessed = indexWindow(engine, coating, band, nearEntered.toml!);
  expect(nearAssessed.status).toBe(0);
  const near = (nearAssessed.json as IndexReport).weighed!;
  expect(exactOf(near.achieved_index.lo)[0] > 0n).toBeTrue();
  expect(near.achieved_index.coverage).toBe("overlap");

  const lowerEntered = full(sheet, coatingValues.with(isoIdx, "1/99 .. 41.6"));
  expect(lowerEntered.evidence!.command_match.status).toBe("compatible");
  const lowerAssessed = indexWindow(engine, coating, band, lowerEntered.toml!);
  expect(lowerAssessed.status).toBe(0);
  const lower = (lowerAssessed.json as IndexReport).weighed!;
  expect(lower.command_match).toBe("compatible");
  expect(lower.achieved_index.lo).toBe("0");
  expect(lower.achieved_index.coverage).toBe("overlap");
  expect(windowView(lowerAssessed)).toContain("<h3>Recorded batch</h3><span>0–");

  const zeroEntered = full(sheet, coatingValues.with(offsetIdx, "0").with(isoIdx, "0"));
  expect(zeroEntered.evidence!.command_match.status).toBe("incompatible");
  const zeroAssessed = indexWindow(engine, coating, band, zeroEntered.toml!);
  expect(zeroAssessed.status).toBe(0);
  const zero = (zeroAssessed.json as IndexReport).weighed!;
  expect(zero.command_match).toBe("incompatible");
  expect(zero.achieved_index).toEqual({ lo: "0", hi: "0", coverage: "outside" });
  const html = windowView(zeroAssessed);
  expect(html).toContain("Incompatible weighing.");
  expect(html).toContain("<h3>Recorded batch</h3><span>0</span>");
  expect(html).toContain('<strong class="outside">Outside</strong>');
});
