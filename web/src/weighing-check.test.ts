/** Independent controls for the weighing evidence that accompanies an index window. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { weighingText } from "./batch-input";
import { calculate, reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { exactOf } from "./figures/shared";
import { indexWindow, type IndexReport } from "./index-window";
import { padWeighing } from "./pad-weighing";
import { checkedEvidence, type WeighingRecipe } from "./weighing-check";
import { readingBounds, windowView } from "./window-view";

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
  // With the rounded-down loss 34.8079 g the displayed gap must still cover 34.687 g.
  expect(html).toContain("≤ 0.1207 g");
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
  const controlReply = ask(record);
  expect(controlReply.status).toBe(0);
  const control = controlReply.json as IndexReport;
  const text = residual("0.01", "0.02");
  const wet = ask(text);
  expect(wet.status).toBe(0);
  const { weighed, programmed, window } = wet.json as IndexReport;
  expect(control.window.count).toBe("6");
  expect(window).toEqual(control.window);
  expect(JSON.parse(wet.line)).toEqual(wet.json);
  expect(wet.line).toContain("The display window uses the original recipe and excludes residual water in the weighing record.");
  expect(wet.json.scope).toBe(controlReply.json.scope);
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

test("zero achieved index bounds survive the calculator and display while programmed positivity stays strict (fc-bd-001-ylli1)", () => {
  const feedOnly = record.split("[article]")[0]!;
  const controlAnswer = ask(feedOnly);
  expect(controlAnswer.status).toBe(0);
  const control = controlAnswer.json as IndexReport;
  expect(control.weighed!.command_match).toBe("compatible");
  expect(exactOf(control.weighed!.achieved_index.lo)[0] > 0n).toBeTrue();

  const nearPositive = feedOnly.replace('hdi_trimer = ["41.4", "41.6"]', 'hdi_trimer = ["0.0102", "41.6"]');
  const nearAnswer = ask(nearPositive);
  expect(nearAnswer.status).toBe(0);
  const near = nearAnswer.json as IndexReport;
  expect(near.weighed!.command_match).toBe("compatible");
  expect(near.weighed!.achieved_index.coverage).toBe("overlap");
  expect(exactOf(near.weighed!.achieved_index.lo)[0] > 0n).toBeTrue();
  expect(JSON.stringify(near.weighed!.evidence)).toBe(
    engine.weighed(weighingText(recipe, nearPositive) + "--check-command").line.trimEnd());

  const lowerZero = feedOnly.replace('hdi_trimer = ["41.4", "41.6"]', 'hdi_trimer = ["1/99", "41.6"]');
  const lowerAnswer = ask(lowerZero);
  expect(lowerAnswer.status).toBe(0);
  const lower = lowerAnswer.json as IndexReport;
  expect(lower.window).toEqual(control.window);
  expect(lower.weighed!.command_match).toBe("compatible");
  expect(lower.weighed!.achieved_index).toEqual({
    lo: "0", hi: control.weighed!.achieved_index.hi, coverage: "overlap",
  });
  expect(JSON.stringify(lower.weighed!.evidence)).toBe(
    engine.weighed(weighingText(recipe, lowerZero) + "--check-command").line.trimEnd());
  const lowerHtml = windowView(lowerAnswer);
  expect(lowerHtml).toContain("Compatible weighing.");
  expect(lowerHtml).toContain("<h3>Recorded batch</h3><span>0–");
  expect(lowerHtml).toContain("Partly outside");
  expect(lowerHtml).not.toContain("Verified");

  const missingIso = feedOnly
    .replace('offset_g = ["-0.01", "0.01"]', 'offset_g = "0"')
    .replace('hdi_trimer = ["41.4", "41.6"]', 'hdi_trimer = "0"');
  const zeroAnswer = ask(missingIso);
  expect(zeroAnswer.status).toBe(0);
  const zero = zeroAnswer.json as IndexReport;
  expect(zero.window).toEqual(control.window);
  expect(zero.weighed!.command_match).toBe("incompatible");
  expect(zero.weighed!.programmed_mass_index).toEqual(control.weighed!.programmed_mass_index);
  expect(zero.weighed!.achieved_index).toEqual({ lo: "0", hi: "0", coverage: "outside" });
  expect(JSON.stringify(zero.weighed!.evidence)).toBe(
    engine.weighed(weighingText(recipe, missingIso) + "--check-command").line.trimEnd());
  const zeroHtml = windowView(zeroAnswer);
  expect(zeroHtml).toContain("Incompatible weighing.");
  expect(zeroHtml).toContain("<h3>Recorded batch</h3><span>0</span>");
  expect(zeroHtml).toContain('<strong class="outside">Outside</strong>');
  expect(zeroHtml).not.toContain("Verified");

  const compiled = engine.recipe(recipe);
  const compiledRecipe = compiled.json as WeighingRecipe;
  const zeroRaw = engine.weighed(weighingText(recipe, missingIso) + "--check-command").json;
  const lowerRaw = engine.weighed(weighingText(recipe, lowerZero) + "--check-command").json;
  for (const [source, edit] of [
    [zeroRaw, (j: any) => { j.pu.achieved_index = { lo: "-1", hi: "0", unit: "index" }; }],
    [zeroRaw, (j: any) => { j.pu.achieved_index = { lo: "10", hi: "0", unit: "index" }; }],
    [zeroRaw, (j: any) => { j.pu.achieved_index = { lo: "0", hi: "0", unit: "1" }; }],
    [lowerRaw, (j: any) => { j.pu.achieved_index = { lo: "0", hi: "105", unit: "index" }; }],
    [zeroRaw, (j: any) => { j.pu.programmed_mass_index = { lo: "0", hi: "105", unit: "index" }; }],
    [zeroRaw, (j: any) => { j.pu.programmed_mass_index = { lo: "-1", hi: "105", unit: "index" }; }],
    [zeroRaw, (j: any) => { j.pu.programmed_mass_index = { lo: "110", hi: "100", unit: "index" }; }],
  ] as const) {
    const copy = structuredClone(source);
    edit(copy);
    expect(() => checkedEvidence(copy, compiledRecipe)).toThrow();
    const swapped = {
      recipe: engine.recipe,
      weighed: () => ({ status: 0, json: copy, line: JSON.stringify(copy) }),
    };
    expect(() => indexWindow(swapped, recipe, settings, missingIso)).toThrow();
  }
  const zeroIsoRecipe = recipe.replace('package = "B"', 'package = "A"').replace('"from_index"', '"0"');
  expect(engine.recipe(zeroIsoRecipe).status).toBe(0);
  expect(() => indexWindow(engine, zeroIsoRecipe, settings)).toThrow();
  for (const field of ["achieved_index_nominal", "achieved_index_range"] as const) {
    const copy = structuredClone(compiled.json);
    (copy[field] as { quantity: { lo: string; hi: string } }).quantity.lo = "0";
    const swapped = {
      recipe: () => ({ ...compiled, json: copy, line: JSON.stringify(copy) }),
      weighed: engine.weighed,
    };
    expect(() => indexWindow(swapped, recipe, settings)).toThrow();
  }
});

test("conditional partial retention verifies and displays total net loss separately from unassigned loss (fc-bd-001-ylli1)", () => {
  const baseCheck = result(record);
  expect(baseCheck.html).not.toContain("Unassigned net loss");
  expect(baseCheck.html).not.toContain("Total net loss (whole support)");

  const halfSolvent = record + '\n[article.partial_retention.solvent]\nfraction = "1/2"\nsource = "assume half of solvent retained"\n';
  const half = result(halfSolvent);
  const rawHalf = engine.weighed(weighingText(recipe, halfSolvent) + "--check-command\n--check-co2");
  expect(rawHalf.status).toBe(0);
  expect(JSON.stringify(half.evidence)).toBe(rawHalf.line.trimEnd());
  expect(half.evidence.co2_check).toEqual(baseCheck.evidence.co2_check);
  expect(half.evidence.article!.net_loss).toEqual({ lo: "348079/10000", hi: "384401/10000", unit: "g" });
  expect(half.evidence.article!.unassigned_net_loss).toEqual({ lo: "9414/625", hi: "90923/5000", unit: "g" });
  for (const snippet of [
    "At least 34.687 g of total net loss remains beyond water CO₂",
    "Total net loss at the minimizing setting",
    "Total net loss (whole support)",
    "34.8079–38.4401 g",
    "Unassigned net loss (after conditional partial retention)",
    "15.0624–18.1846 g",
    "without crediting declared partial retention",
    "Estimated",
  ])
    expect(half.html).toContain(snippet);
  expect(half.html).not.toContain("Verified");

  const fullSolvent = record + '\n[article.partial_retention.solvent]\nfraction = "1"\nsource = "assume all solvent retained"\n';
  const fullRetained = result(fullSolvent);
  expect(fullRetained.evidence.article!.net_loss).toEqual({ lo: "348079/10000", hi: "384401/10000", unit: "g" });
  expect(fullRetained.evidence.article!.net_loss).toEqual(fullRetained.evidence.article!.unassigned_net_loss);
  expect(fullRetained.evidence.co2_check).toEqual(baseCheck.evidence.co2_check);

  const zeroTriol = record.replace('triol = "assume all triol mass retained"', "") +
    '\n[article.partial_retention.triol]\nfraction = "0"\nsource = "assume no triol retained"\n';
  const zeroRetained = result(zeroTriol);
  expect(zeroRetained.evidence.article!.net_loss).toEqual({ lo: "348079/10000", hi: "384401/10000", unit: "g" });
  expect(zeroRetained.evidence.article!.unassigned_net_loss).toEqual({ lo: "250169/10000", hi: "282291/10000", unit: "g" });
  expect(zeroRetained.evidence.co2_check).toEqual(baseCheck.evidence.co2_check);

  const compiled = engine.recipe(recipe).json as WeighingRecipe;
  const good = engine.weighed(weighingText(recipe, record) + "--check-command\n--check-co2").json;
  for (const [source, edit] of [
    [rawHalf.json, (j: any) => { delete j.article.net_loss; }],
    [rawHalf.json, (j: any) => { j.article.net_loss = null; }],
    [rawHalf.json, (j: any) => { j.article.net_loss.hi = "39"; }],
    [rawHalf.json, (j: any) => { j.article.net_loss.unit = "mg"; }],
    [rawHalf.json, (j: any) => { j.article.unassigned_net_loss = structuredClone(j.article.net_loss); }],
    [rawHalf.json, (j: any) => { j.article.unassigned_net_loss.lo = "15"; }],
    [rawHalf.json, (j: any) => { j.article.retained.find((r: any) => r.conditional).retained_input_fraction = "1/3"; }],
    [rawHalf.json, (j: any) => { j.article.retained.find((r: any) => r.conditional).retained_input_fraction = "2"; }],
    [rawHalf.json, (j: any) => { j.article.retained.find((r: any) => r.conditional).conditional = false; }],
    [good, (j: any) => { j.article.net_loss = structuredClone(j.article.unassigned_net_loss); }],
    [good, (j: any) => { j.article.unassigned_net_loss.lo = "34"; }],
    [good, (j: any) => { delete j.article.retained; }],
  ] as const) {
    const copy = structuredClone(source);
    edit(copy);
    expect(() => checkedEvidence(copy, compiled)).toThrow();
  }
});

test("minimizing-setting loss and CO2 ceiling display keep outward direction and a positive gap (g0lb3)", () => {
  const cmp = ([a, b]: [bigint, bigint], [c, d]: [bigint, bigint]) => a * d - c * b;
  const displayedBounds = (html: string) => {
    const net = html.match(/<dt>(?:Total net|Net) loss at the minimizing setting<\/dt>\s*<dd>≥\s*([^<]+?)\s*g<\/dd>/);
    const co2 = html.match(/<dt>CO₂ ceiling at that setting<\/dt>\s*<dd>≤\s*([^<]+?)\s*g<\/dd>/);
    expect(net).not.toBeNull();
    expect(co2).not.toBeNull();
    return [exactOf(net![1]!.replace(/,/g, "")), exactOf(co2![1]!.replace(/,/g, ""))] as const;
  };
  const wet = article("161.0362")
    .replace('residual_water_g = "0"', 'residual_water_g = "0.00014"')
    .replace("assume no additional moisture", "assume 0.14 mg residual moisture");
  for (const [text, headline, expectedResidual, atLeastOneMg] of [
    [article("161.0375"), "positive lower bound", "0", false],
    [wet, "At least 0.001 g", "7/50000", true],
  ] as const) {
    const { html, evidence, command } = result(text);
    const check = evidence.co2_check!;
    expect(command.status).toBe("compatible");
    expect(check.status).toBe("water-co2-alone-insufficient");
    expect(check.residual_water_upper_g).toBe(expectedResidual);
    expect(html).toContain(headline);
    expect(html).not.toContain("At least 0.000 g");
    expect(html).not.toContain("Verified");
    const exactNet = exactOf(check.net_loss_g);
    const exactCo2 = exactOf(check.co2_ceiling_g);
    const exactExcess = exactOf(check.excess_loss_lower_g);
    expect(cmp(exactExcess, [0n, 1n]) > 0n).toBeTrue();
    expect(cmp(exactExcess, [1n, 1000n]) >= 0n).toBe(atLeastOneMg);
    const [shownNet, shownCo2] = displayedBounds(html);
    expect(cmp(shownNet, exactNet) <= 0n).toBeTrue();
    expect(cmp(shownCo2, exactCo2) >= 0n).toBeTrue();
    const [a, b] = shownNet, [c, d] = shownCo2;
    expect(a * d > c * b).toBeTrue();
    if (atLeastOneMg) expect((a * d - c * b) * 1000n >= b * d).toBeTrue();
  }
  const inconclusive = result(article("161.0376"));
  const incCheck = inconclusive.evidence.co2_check!;
  expect(incCheck.status).toBe("inconclusive");
  const [incNet, incCo2] = displayedBounds(inconclusive.html);
  expect(cmp(incNet, exactOf(incCheck.net_loss_g)) <= 0n).toBeTrue();
  expect(cmp(incCo2, exactOf(incCheck.co2_ceiling_g)) >= 0n).toBeTrue();
  expect(cmp(incNet, incCo2) < 0n).toBeTrue();
});

test("outside-range programmed and corrected displays stay outward and disjoint across both UI paths (g0lb3)", () => {
  const cmp = ([a, b]: [bigint, bigint], [c, d]: [bigint, bigint]) => a * d - c * b;
  const span = (text: string) => {
    const parts = text.split("–");
    expect(parts.length === 1 || parts.length === 2).toBeTrue();
    return [exactOf(parts[0]!), exactOf(parts[1] ?? parts[0]!)] as const;
  };
  const assertDisjointOutward = (
    programmedText: string, correctedText: string,
    exactProgrammed: string, exactCorrected: { lo: string; hi: string },
  ) => {
    const [pLo, pHi] = span(programmedText);
    const [cLo, cHi] = span(correctedText);
    const prog = exactOf(exactProgrammed), lo = exactOf(exactCorrected.lo), hi = exactOf(exactCorrected.hi);
    expect(cmp(pLo, prog) <= 0n && cmp(prog, pHi) <= 0n).toBeTrue();
    expect(cmp(cLo, lo) <= 0n && cmp(hi, cHi) <= 0n).toBeTrue();
    if (cmp(prog, lo) < 0n) expect(cmp(pHi, cLo) < 0n).toBeTrue();
    else expect(cmp(cHi, pLo) < 0n).toBeTrue();
  };
  const readingCard = (html: string, slot: string) => {
    const match = html.match(new RegExp(
      `<h3>${slot}(?: · cited in conflict)?<\\/h3>\\s*<dl><dt>Indicated<\\/dt><dd>[^<]+ g<\\/dd>\\s*` +
      `<dt>Programmed<\\/dt><dd>([^<]+) g<\\/dd>\\s*<dt>Corrected<\\/dt><dd>([^<]+) g<\\/dd><\\/dl>\\s*<strong>([^<]+)<\\/strong>`,
    ));
    expect(match).not.toBeNull();
    return { programmed: match![1]!, corrected: match![2]!, status: match![3]! };
  };
  const discrepancyLine = (html: string, slot: string) => {
    const match = html.match(new RegExp(`<p>${slot} · Programmed ([^<]+) g\\.\\s*Corrected reading ([^<]+) g\\.</p>`));
    expect(match).not.toBeNull();
    return { programmed: match![1]!, corrected: match![2]! };
  };

  // Coating sub-gram water misses on both sides (below corrected.lo and above corrected.hi) and beyond 12 dp.
  const tightBeyond12 = record
    .replace('scale = ["0.99", "1.01"]', 'scale = "1"')
    .replace('offset_g = ["-0.01", "0.01"]', 'offset_g = "0"')
    .replace('water = "0.06"', 'water = "60000000000001/1000000000000000"');
  for (const [doc, expectedCorrected] of [
    [record.replace('water = "0.06"', 'water = "0.07072"'), "0.060012–0.081428"],
    [record.replace('water = "0.06"', 'water = "0.04949"'), "0.038995–0.059985"],
    [tightBeyond12, "0.060000000000001"],
  ] as const) {
    const win = result(doc);
    const slot = win.evidence.slots.find(s => s.slot === "water")!;
    const proj = win.command.projections.find(p => p.slot === "water")!;
    expect(win.command.status).toBe("incompatible");
    expect(proj.contains_programmed).toBeFalse();
    const winCard = readingCard(win.html, "water");
    expect(winCard).toEqual({ programmed: "0.06", corrected: expectedCorrected, status: "Outside range" });
    assertDisjointOutward(winCard.programmed, winCard.corrected, slot.programmed_g, proj.corrected);

    const pad = padWeighing(engine, recipe, doc);
    expect(pad.weighing.status).toBe(0);
    const padDisc = discrepancyLine(pad.html, "water");
    const padCard = readingCard(pad.html, "water");
    expect(padDisc).toEqual({ programmed: "0.06", corrected: expectedCorrected });
    expect(padCard).toEqual(winCard);
    assertDisjointOutward(padDisc.programmed, padDisc.corrected, slot.programmed_g, proj.corrected);
  }

  // Real paired-melt pmdi non-terminating programmed mass overlapping corrected at 4 dp.
  const padRecipe = readFileSync(resolve(base, "recipes/illustrative-visco-pcm-b.toml"), "utf8");
  const padRecord = readFileSync(resolve(import.meta.dir, "../examples/paired-melt.toml"), "utf8");
  const pmdiMiss = padRecord.replace('pmdi = "46.4"', 'pmdi = "45.91536"');
  const padOut = padWeighing(engine, padRecipe, pmdiMiss);
  expect(padOut.weighing.status).toBe(0);
  const padJson = JSON.parse(padOut.check);
  const pmdiSlot = padJson.slots.find((s: { slot: string }) => s.slot === "pmdi");
  const pmdiProj = padJson.command_match.projections.find((p: { slot: string }) => p.slot === "pmdi");
  expect(pmdiProj.contains_programmed).toBeFalse();
  const pmdiDisc = discrepancyLine(padOut.html, "pmdi");
  const pmdiCard = readingCard(padOut.html, "pmdi");
  expect(pmdiDisc).toEqual({ programmed: "45.915343–45.915344", corrected: "45.91536" });
  expect(pmdiCard).toEqual({ programmed: "45.915343–45.915344", corrected: "45.91536", status: "Outside range" });
  assertDisjointOutward(pmdiDisc.programmed, pmdiDisc.corrected, pmdiSlot.programmed_g, pmdiProj.corrected);

  // Fallback digits = 1 + digits(b) + digits(d) separates repeating fractions narrower than 10^-12,
  // while fitting controls remain at 4 dp.
  for (const [prog, corr] of [
    ["1/3", { lo: "1000000000000001/3000000000000000", hi: "1" }],
    ["1/3", { lo: "0", hi: "999999999999999/3000000000000000" }],
  ] as const) {
    const shown = readingBounds(prog, corr);
    assertDisjointOutward(shown.programmed, shown.corrected, prog, corr);
  }
  expect(readingBounds("3/50", { lo: "494/10000", hi: "706/10000" }))
    .toEqual({ programmed: "0.06", corrected: "0.0494–0.0706" });
});
