import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { weighingText } from "./batch-input";
import { calculate, reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { wrap, type Answer } from "./figures/engine";
import { indexWindow } from "./index-window";

const pin = enginePins();
const bytes = readFileSync(pin.path);
const raw = wrap(new WebAssembly.Instance(new WebAssembly.Module(bytes)), "candidate");
const engine = reviewedEngine(bytes, pin);
const path = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml");
const recipe = readFileSync(path, "utf8");
const args = (index: string) => ["--index", index, "--polyol", "triol", "100", "54", "58",
  "--water", "3.5", "--nco", "48", "48.6"];
const document = (n: string) => recipe.replace('value = "105"', 'value = "' + n + '"');

/** The engine refuses a target below 10. The two ends of a band never reach it, so the site checks those. */
function refused(answer: Answer, field: string, code: string, rule: string) {
  expect(answer.status).toBe(2);
  expect(answer.json).toMatchObject({ schema: "fchem.refusal.v1", ok: false, code });
  expect(answer.json.reason).toContain(field);
  expect(answer.line).toContain(rule);
  expect(answer.line).toContain("1.05");
  expect(answer.line).toContain("105");
  expect(answer.line).not.toMatch(/"quantities"|"receipts"|"slots"|"window"/);
  expect(JSON.parse(answer.line)).toEqual(answer.json);
}

test("use the unrounded commanded index, irrespective of notation or flag position", () => {
  for (const value of ["0", "1.05", "21/20", "9.99", "9.99999999999999999"]) {
    const byEngine = ["target isocyanate index", "FCHEM-ID-COMPOSITION-UNCLOSED", "100 times the NCO:OH ratio"] as const;
    refused(calculate(["pu", ...args(value)]), ...byEngine);
    refused(raw.pu(args(value)), ...byEngine);
    if (value !== "0") refused(raw.recipe(document(value)), ...byEngine);
    expect(engine.recipe(document(value))).toEqual(raw.recipe(document(value)));
  }
  expect(engine.recipe(document("0")).status).toBe(2);
  // The recipe reader rejects this escape before there is a number to check.
  const bad = document("1.05").replace('value = "1.05"', 'value = "1.0\\u0035"');
  expect(engine.recipe(bad)).toEqual(raw.recipe(bad));
  expect(engine.recipe(bad).json.reason).toContain("unsupported string escape");
});

test("the original exact reports survive, including low achieved indices and high requested ones", () => {
  for (const n of ["10", "50", "105", "1000"]) {
    expect(engine.pu(args(n))).toEqual(raw.pu(args(n)));
    expect(engine.pu(args(n)).status).toBe(0);
    expect(engine.recipe(document(n))).toEqual(raw.recipe(document(n)));
    expect(engine.recipe(document(n)).status).toBe(0);
  }
  // Only a target has the scale check. A fixed mass can miss it by any amount.
  const low = '# target_index = { value = "1.05" }\n' + recipe.replace('"from_index"', '"1"');
  expect(engine.recipe(low)).toEqual(raw.recipe(low));
  expect(engine.recipe(low).status).toBe(0);
  for (const bad of [args("bad"), [...args("105"), "--index", "1.05"]]) {
    expect(engine.pu(bad)).toEqual(raw.pu(bad));
    expect(engine.pu(bad).status).toBe(2);
  }
});

test("each requested limit must be on the index scale before reading any recipe", () => {
  for (const n of ["0", "1.05", "9.999999999999"]) {
    const bySite = ["FCHEM-RUNG-OUT-OF-DOMAIN", "100 × NCO:OH"] as const;
    refused(calculate(["index-window", "missing", n, "110", "0.01", "0"]), "lower index", ...bySite);
    refused(calculate(["index-window", "missing", "100", n, "0.01", "0"]), "upper index", ...bySite);
  }
  expect(calculate(["index-window", path, "10", "1000", "0.01", "0"]).status).toBe(0);
});

test("editableEngine refuses unsupported mixed channels without caching and preserves supported recipes (fc-bd-001-stioq)", () => {
  const recordPath = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml");
  const record = readFileSync(recordPath, "utf8");
  const feedOnly = record.split("[pu]")[0]!;
  const mixedIso = recipe.replace(
    "nco_pct = [21.5, 22.1], nominal = 21.8",
    "nco_pct = [21.5, 22.1], nco_pct_nominal = 21.8, oh_number = [50, 60], oh_number_nominal = 55",
  );
  const mixedCatalyst = recipe.replace(
    'tier = "T-OPEN", amount = "0.05"',
    'tier = "T-OPEN", nco_pct = [15, 16], nominal = 15.5, amount = "0.05"',
  );

  // Calling weighed before recipe, recipe before weighed, or after caching a valid recipe must all refuse.
  for (const [doc, slot, kind] of [
    [mixedIso, "hdi_trimer", "oh_number"],
    [mixedCatalyst, "catalyst", "nco_pct"],
  ] as const) {
    const fresh = reviewedEngine(bytes, pin);
    for (const reply of [
      fresh.weighed(weighingText(doc, feedOnly)),
      fresh.recipe(doc),
      fresh.weighed(weighingText(doc, record)),
      indexWindow(fresh, doc, ["100", "110", "0.01", "0.01"]),
    ]) {
      expect(reply.status).toBe(2);
      expect(reply.json).toMatchObject({ schema: "fchem.refusal.v1", ok: false, code: "FCHEM-ID-COMPOSITION-UNCLOSED" });
      expect(reply.json.reason).toContain(`"${slot}"`);
      expect(reply.json.reason).toContain(kind);
      expect(reply.line).not.toMatch(/"window"|"formulation_id"|"quantities"|"receipts"/);
    }
    expect(fresh.recipe(recipe)).toEqual(raw.recipe(recipe));
    expect(fresh.weighed(weighingText(doc, feedOnly)).status).toBe(2);
  }
});
