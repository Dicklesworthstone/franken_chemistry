/** Independent controls for the weighing evidence that accompanies an index window. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { weighingText } from "./batch-input";
import { calculate, reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { exactOf } from "./figures/shared";
import { indexWindow, type IndexReport } from "./index-window";
import { checkedEvidence, type WeighingRecipe } from "./weighing-check";
import { windowView } from "./window-view";

const pins = enginePins();
const engine = reviewedEngine(readFileSync(pins.path), pins);
const base = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data");
const paths = ["recipes", "weighings"].map(dir => resolve(base, dir, "illustrative-2k-pu-a.toml"));
const recipe = readFileSync(paths[0]!, "utf8"), record = readFileSync(paths[1]!, "utf8");
const settings = ["100", "110", "0.01", "0.01"];
const ask = (text: string) => indexWindow(engine, recipe, settings, text);
const water = (mg: number) => record.replace('water = "0.06"', 'water = "' + mg / 1000 + '"');
const article = (mass: string) => record.replace('["124", "126"]', '"' + mass + '"');
const residual = (lo: string, hi: string) => record.replace('residual_water_g = "0"', `residual_water_g = ["${lo}", "${hi}"]`)
  .replace("assume no additional moisture", "assume the stated residual moisture interval");
function result(text: string) {
  const answer = ask(text);
  expect(answer.status).toBe(0);
  const { weighed } = answer.json as IndexReport;
  expect(weighed).not.toBeNull();
  return { html: windowView(answer), evidence: weighed!.evidence, command: weighed!.evidence.command_match };
}

test("displayed evidence comes from the same Rust command, including the joint scale witness", () => {
  const { evidence, command, html } = result(record);
  const args = ["weighed", ...paths, "--check-command", "--check-co2"];
  expect(JSON.stringify(evidence)).toBe(calculate(args).line.trimEnd());
  expect(command).toMatchObject({ status: "compatible", witness: { scale: "1", offset_g: "0" } });
  expect(html).toContain("scale 1");
  expect(html).toContain("offset 0 g");
  expect(html).toContain("At least 34.687 g");
  expect(html).toContain("Estimated");
  expect(html).toContain("0.121 g");
  expect(html).not.toContain("Verified");
  expect(evidence.co2_check).toMatchObject({
    model_status: "Estimated", admitted: false, used_in_prediction: false, status: "water-co2-alone-insufficient",
    scale: "99/100", offset_g: "-1/100", water_g: "247/5000",
  });
  // The scale/offset of the mass-loss minimum is different from the command witness.
  // Six dispenses and one article give five net offsets. Work entirely in units of 0.1 mg.
  const net = (6990n + 990n + 3990n + 5n + 6n + 4140n - 12600n) * 99n - 5n * 100n;
  const limit = (6n * 99n - 100n) * 44009n;
  const { net_loss_g, co2_ceiling_g, excess_loss_lower_g } = evidence.co2_check!;
  for (const [reported, numerator, denominator] of [
    [net_loss_g, net, 10000n], [co2_ceiling_g, limit, 10000n * 18015n],
    [excess_loss_lower_g, net * 18015n - limit, 10000n * 18015n],
  ] as const) {
    const [a, b] = exactOf(reported);
    expect(a * denominator).toBe(b * numerator);
  }
});

test("show joint, parallel and individual failures without deciding from rounded intervals", () => {
  const crossing = result(water(61));
  expect(crossing.command).toMatchObject({ status: "incompatible", all_slots_individually_compatible: true,
    conflict: { kind: "crossing", slots: ["catalyst", "water"],
      floor: { source: "calibration", scale: "99/100" }, ceiling: { source: "pair", scale: "10/11" } } });
  for (const text of ["fits on its own", "catalyst", "water", "≥ 99/100", "≤ 10/11", "0.061"])
    expect(crossing.html).toContain(text);
  const parallel = result(water(50));
  expect(parallel.command).toMatchObject({ conflict: { kind: "parallel" } });
  expect(parallel.html).toContain("same indication");
  const single = result(water(78));
  expect(single.command.all_slots_individually_compatible).toBe(false);
  expect(single.html).toContain("outside its own");
  expect(single.html).toContain("water");
  expect(single.html).not.toContain("fits on its own");
});

test("a positive sub-milligram lower bound stays positive, zero stays inconclusive, mass gain is refused", () => {
  const tiny = result(article("161.0375"));
  const [n, d] = exactOf(tiny.evidence.co2_check!.excess_loss_lower_g);
  expect(n > 0n && 1000n * n < d).toBeTrue();
  expect(tiny.html).toContain("positive lower bound");
  expect(tiny.html).not.toContain("At least 0.000 g");
  for (const mass of ["161.0376", "161.1"]) {
    const zero = result(article(mass));
    expect(zero.evidence.co2_check).toMatchObject({status: "inconclusive", excess_loss_lower_g: "0"});
    expect(zero.html).toContain("Inconclusive");
    expect(zero.html).not.toContain("At least");
  }
  const refused = ask(article("161.16"));
  expect(refused.status).toBe(2);
  expect(refused.json.code).toBe("FCHEM-DATA-COMPOSITION-ENCLOSURE");
  expect(refused.json.weighed).toBeUndefined();
  expect(windowView(refused)).not.toContain('id="loss-check"');
});

test("the optional record and article stay optional, without a second interpretation of its TOML", () => {
  const only = record.split("[article]")[0]! + "# [article] is a comment\n";
  const check = result(only);
  expect(JSON.stringify(check.evidence)).toBe(engine.weighed(weighingText(recipe, only) + "--check-command").line.trimEnd());
  expect(check.html).toContain("No article weighing");
  expect(check.html).not.toContain('id="loss-check"');
  const bare = indexWindow(engine, recipe, settings);
  expect(bare.json.weighed).toBeNull();
  expect(windowView(bare)).not.toContain('id="loss-check"');
});

test("residual moisture changes the record chemistry but never the original six ticks or command", () => {
  const control = ask(record).json as IndexReport;
  const text = residual("0.01", "0.02");
  const wet = ask(text);
  expect(wet.status).toBe(0);
  const { weighed, programmed, window } = wet.json as IndexReport;
  expect(window).toEqual(control.window);
  expect(programmed).toEqual(control.programmed);
  expect(weighed!.evidence.command_match).toEqual(control.weighed!.evidence.command_match);
  expect(weighed!.implied_residual_water_g).toEqual({lo: "1/100", hi: "1/50", unit: "g"});
  expect(weighed!.evidence.co2_check!.residual_water_upper_g).toBe("1/50");
  expect(windowView(wet)).toContain("Same masses with residual moisture");
  expect(windowView(wet)).toContain("Recipe only");
  // From the two OH assays and the explicit 60 mg dispense. Use the low NCO
  // content and high OH and moisture for the lower endpoint, and vice versa.
  const [m, d] = exactOf(programmed.mass_g);
  for (const [end, nco, diol, triol, waterMg] of [
    ["lo", 215n, 116n, 340n, 80n], ["hi", 221n, 108n, 320n, 70n],
  ] as const) {
    const [n, q] = exactOf(weighed!.programmed_mass_index[end]);
    const eq = (70n * diol + 10n * triol) * 18015n + 2n * waterMg * 56105n;
    expect(n * d * 42017n * eq).toBe(q * m * 100n * nco * 56105n * 18015n);
  }
  const feed = ask(text.split("[article]")[0]!).json as IndexReport;
  expect(feed.weighed!.achieved_index).toEqual(weighed!.achieved_index);
  expect(feed.weighed!.programmed_mass_index).toEqual(weighed!.programmed_mass_index);
  expect(feed.weighed!.evidence.co2_check).toBeUndefined();
});

test("the optimistic gas ceiling switches from water to NCO, including an interior water mass", () => {
  for (const text of [residual("0", "3"), record.replace('water = "0.06"', 'water = ["2", "3"]'),
      record.replace('water = "0.06"', 'water = ["1.5", "3"]')]) {
    const gas = result(text).evidence.co2_check!;
    const [n, d] = exactOf(gas.max_water_extent_mol);
    const [a, b] = exactOf(gas.co2_ceiling_g);
    // 41.4 g at scale 0.99, offset -0.01 g, 22.1% NCO at 42.017 g/eq.
    expect(n * 1000n * 42017n * 2n).toBe(d * 40976n * 221n);
    expect(a * d * 1000n).toBe(b * n * 44009n);
    if (text.includes('["1.5", "3"]')) {
      const [w, v] = exactOf(gas.water_g);
      expect(w * 1000n * d).toBe(v * n * 18015n);
      expect(w * 1000n > 1475n * v && w * 1000n < 2960n * v).toBeTrue();
    }
  }
});

test("two separately weighed water slots share one balance, and names stay literal", () => {
  const label = "<b>" + "secondary_water_".repeat(6) + "&</b>";
  const doc = recipe.replace('name = "water", role = "water", package = "A", amount = "0.06"',
    `name = "${label}", role = "water", package = "A", amount = "0.02" },
  { name = "water", role = "water", package = "A", amount = "0.04"`);
  const compiled = engine.recipe(doc);
  expect(compiled.status).toBe(0);
  const text = record.replace(/fchem:formulation:[a-f0-9]+/, String(compiled.json.formulation_id))
    .replace('water = "0.06"', `water = "0.04"\n"${label}" = "0.02"`);
  const answer = indexWindow(engine, doc, settings, text);
  expect(answer.status).toBe(0);
  const { evidence } = (answer.json as IndexReport).weighed!;
  expect(evidence.slots.length).toBe(7);
  // Two offsets on 60 mg total give 39.4 mg at the shared loss minimum.
  expect(evidence.co2_check!.water_g).toBe("197/5000");
  const html = windowView(answer);
  expect(html).not.toContain(label);
  expect(html).toContain("&lt;b&gt;secondary_water_");
  expect(html).toContain("&amp;&lt;/b&gt;");
});

test("altered certificates and inconsistent loss evidence do not become an index explanation", () => {
  const compiled = engine.recipe(recipe).json as WeighingRecipe;
  const raw = (text: string) => engine.weighed(weighingText(recipe, text) + "--check-command\n--check-co2").json;
  const good = raw(record), bad = raw(water(61));
  expect(good).toEqual(checkedEvidence(good, compiled).evidence);
  const corrupt = (source: typeof good, change: (copy: any) => void) => {
    const copy = structuredClone(source);
    change(copy);
    expect(() => checkedEvidence(copy, compiled)).toThrow();
  };
  corrupt(good, j => j.command_match.witness.offset_g = "1/1000");
  corrupt(bad, j => { j.command_match = { ...j.command_match, conflict: undefined }; });
  corrupt(bad, j => j.command_match.conflict.ceiling.scale = "9/10");
  corrupt(good, j => j.command_match.projections[0].corrected.unit = "mg");
  corrupt(good, j => j.slots[0].programmed_g = "1");
  corrupt(good, j => j.article.admitted = true);
  corrupt(good, j => j.co2_check = null);
  corrupt(good, j => j.pu.programmed_mass_index.lo = "99");
  corrupt(good, j => j.pu.programmed_mass_index.hi = "111");
  corrupt(good, j => j.pu.achieved_index.lo = "101");
  const zero = raw(article("161.1"));
  corrupt(zero, j => j.co2_check.co2_ceiling_g = "1");
  corrupt(zero, j => j.co2_check.max_water_extent_mol = "1");
  corrupt(zero, j => j.co2_check.residual_water_upper_g = "1");
  for (const change of [{ model_status: "Verified" }, { admitted: true }, { used_in_prediction: true },
    { status: "inconclusive" }, { excess_loss_lower_g: "0" }, { net_loss_g: "35" }, { co2_ceiling_g: "1" },
    { scale: "1" }, { offset_g: "1" }, { water_g: "0" }, { isocyanate_g: "41" }])
    corrupt(good, j => Object.assign(j.co2_check, change));
  const docs = weighingText(recipe, record);
  const shifted = engine.weighed(weighingText(recipe, water(61)) + "--check-command\n--check-co2");
  const fake = { recipe: engine.recipe, weighed: (s: string) =>
    s === docs + "--check-command" ? engine.weighed(s) : shifted };
  expect(() => indexWindow(fake, recipe, settings, record)).toThrow("changed the weighing");
  const refused = engine.weighed(docs + "--not-a-check");
  expect(refused.status).toBe(2);
  const blocked = { ...fake, weighed: (s: string) => s.endsWith("--check-co2") ? refused : engine.weighed(s) };
  expect(indexWindow(blocked, recipe, settings, record)).toEqual(refused);
});
