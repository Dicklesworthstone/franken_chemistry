import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { BadInput, weighingText } from "./batch-input";
import { batchView } from "./batch-view";
import { calculate, reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { wrap, type Answer } from "./figures/engine";
import { dutyLower, dutyUpper } from "./duty-view";
import { exactOf } from "./figures/shared";
import { exampleDuty, heatDuty, prepareHeatDuty, type DutyReport, type FamilyReport } from "./heat-duty";

const root = resolve(import.meta.dir, "../..");
const recipe = root + "/crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";
const record = root + "/web/examples/paired-melt.toml";
const cmd = ["heat-duty", recipe, record, ...exampleDuty];
const pins = enginePins();
const engine = reviewedEngine(readFileSync(pins.path), pins);
const doc = readFileSync(record, "utf8");
const recipeText = readFileSync(recipe, "utf8");
const load = (s: string) => engine.weighed(weighingText(recipeText, s));
const feed = load(doc);
const compiled = engine.recipe(recipeText);
const pad = (fields: string[], data = feed) => {
  const result = heatDuty(data, compiled, fields);
  expect(result.status).toBe(0);
  return result.json as DutyReport;
};
function change(slot: number, value: string, settings = exampleDuty) {
  return settings.map((v, i) => i === slot ? value : v);
}
const thin = ["0.324", "10", ...exampleDuty.slice(2)];
const toNumber = (s: string) => {
  const [n, d] = exactOf(s);
  return Number(n) / Number(d);
};

test("outward duty ceilings retain strict exclusions, equality and sufficient rise", () => {
  const conduction = pad(change(6, "44.108"));
  expect(conduction.limits).toEqual(["conduction"]);
  expect(dutyUpper(conduction.duration_upper_s, "1800")).toBe("1,799.9906");
  const storage = pad(change(6, "9.48035", thin));
  expect(storage.limits).toEqual(["storage"]);
  expect(dutyUpper(storage.duration_upper_s, "1800")).toBe("1,799.9998");
  expect(dutyUpper(storage.positive_drive!.storage_upper_J_m2, storage.required_J_m2)).toBe("17,064.6275");
  const enough = pad(change(5, "12.001", change(6, "20.458")));
  expect(enough.verdict).toBe("Sufficient");
  expect(dutyUpper(enough.source_rise_sufficient_K, "12.001")).toBe("12.0009");
  const split = pad(change(6, "5.328072", thin));
  expect(split.opposing_curves!.delayed.verdict).toBe("Excluded");
  expect(dutyUpper(split.positive_drive!.sensible_upper_J_m2, split.required_J_m2)).toBe("9,590.5279");
  const face = pad([...change(7, "1818.586519", change(6, "6", thin)), "--melt-window", "8", "0.30", "1"]);
  expect(face.melt_window!.sufficient_by).toBe("first reaching the face ceiling");
  expect(dutyLower(face.melt_window!.at_ceiling!.total_at_ceiling_lower_J_m2, face.required_J_m2)).toBe("10,911.519116");
  expect(dutyLower("10000000000001/10000000000000", "1")).toBe("10000000000001/10000000000000");
  expect(dutyUpper("1800", "1800")).toBe("1,800");
  expect(dutyUpper("9999999999999/10000000000000", "1")).toBe("9999999999999/10000000000000");
});

test("the same article can clear a storage-only check but fail the spatial moment bound", () => {
  const a = pad(exampleDuty);
  expect(calculate(cmd).json).toEqual(a);
  expect(a).toMatchObject({
    admitted: false, grants: [], colour: "Estimated", verdict: "Excluded", limits: ["conduction"],
    product_verdict: "Indeterminate", product_threshold: "ThresholdUnset (OPEN-OWN-11)",
    required_J_m2: "90000", full_latent_upper_J_m2: "49086", rear_export_J_m2: "0",
    positive_drive: { sensible_upper_J_m2: "275562/5", storage_upper_J_m2: "520992/5" },
    contact_drop_K: "3/2", duration_upper_s: "106673112/78125",
  });
  expect(a.article.mass).toEqual({ lo: "162", hi: "162", unit: "g" });
  expect(a.article.full_melting).toEqual({ lo: "213840/101", hi: "24543/10", unit: "J/article" });
  expect(a.article.weighing_record_blake3).toBe("02b722332fd36e233e7d0dce8c4a73d2ae7b1ca44c3a2a40b5152caeb4faf250");
  expect(a.article.recipe_blake3).toBe("5ada06bd1d5ea5978e2673cc292437ddc8188876076b0c0fb7088cbc9943e533");
  expect(feed.json).toMatchObject({ weighing_record_blake3: a.article.weighing_record_blake3,
    recipe_blake3: a.article.recipe_blake3 });
  expect(a.scope).toContain("Insulated rear");
  expect(a.next_measurement).toContain("contact resistance");
  // Full latent cap uses all 15 g, 90% core, 180 mJ, gain 1.01, 1 mg. No 50% repeat multiplier.
  const capacity = (162 * 1.62 * 10.5 + 15 * 0.9 * 180 * 1.01) / 0.05;
  expect(capacity).toBeGreaterThan(50 * 1800);
  const meanDepth = 0.025 * 50 * 1800 / (2 * capacity);
  expect(meanDepth * 50 * 1800).toBeGreaterThan(0.039 * 10.5 * 1800);
  expect(pad(thin)).toMatchObject({ limits: ["storage", "conduction"], duration_upper_s: "1608/5" });
  expect(pad(change(4, "0.24"))).toMatchObject({ limits: ["contact"], positive_drive: null, duration_upper_s: "0" });
  expect(pad(change(4, "0.25")).limits).toEqual(["contact"]);
  expect(pad(change(6, "35")).verdict).toBe("Indeterminate");
  expect(pad(change(6, "10")).verdict).toBe("Sufficient");
});

test("same ultimate transition heat, opposite conditional outcomes, no promotion of either", () => {
  const r = pad(change(6, "6", thin));
  expect(r).toMatchObject({ verdict: "Indeterminate", required_J_m2: "10800", limits: [],
    opposing_curves: {
      delayed: { verdict: "Excluded", storage_upper_J_m2: "47871/5" },
      distributed: { verdict: "Sufficient", additional_capacity_lower_J_m2K: "27500/101" },
    },
  });
  expect(toNumber(r.opposing_curves!.distributed.source_rise_sufficient_K)).toBeLessThan(12);
  expect(pad(change(6, "35")).opposing_curves).toBeNull();
  const wider = load(doc.replace('indicated_g = "162"', 'indicated_g = ["161", "163"]'));
  const interval = pad(exampleDuty, wider);
  expect(interval.article.mass).toEqual({ lo: "161", hi: "163", unit: "g" });
  const endpoint = (m: string) => pad(exampleDuty, load(doc.replace('indicated_g = "162"', 'indicated_g = "' + m + '"')));
  expect(interval.positive_drive).toEqual(endpoint("163").positive_drive);
  expect(interval.sufficient_flux_W_m2).toBe(endpoint("161").sufficient_flux_W_m2);
});

test("exact equality at either necessary limit stays open. The constructive flux includes equality", () => {
  // One square metre. 0.162 kg at 1000 J/kg/K. One K of rise, no drop.
  // Heat cap = 162 + 2454.3 J/m². With k=1, d=0.01 m and q=1, capacity binds first.
  const capacity = ["1", "10", "1000", "1", "0", "1", "1", "2616.3"];
  expect(pad(capacity).verdict).toBe("Indeterminate");
  expect(pad(change(7, "2616.300000000001", capacity)).limits).toEqual(["storage"]);
  const rate = ["1", "10", "1000", "0.0025", "0", "1", "1", "1308.15"];
  expect(pad(rate).verdict).toBe("Indeterminate");
  expect(pad(change(7, "1308.150000000001", rate)).limits).toEqual(["conduction"]);
  for (const values of [capacity, rate, exampleDuty, thin, change(6, "35"), change(4, "0.25")]) {
    const suggested = pad(values).lower_duty!;
    const changed = pad(change(6, suggested.flux_W_m2, values));
    expect(changed.verdict).toBe("Sufficient");
    expect(changed.lower_duty).toBeNull();
    expect(changed.source_rise_sufficient_K).toBe(changed.duty.source_rise_K!);
    expect(changed.duty.duration_s).toBe(suggested.duration_s);
    const [n, d] = exactOf(suggested.flux_W_m2);
    expect(pad(change(6, `${n * 10n ** 18n + 1n}/${d * 10n ** 18n}`, values)).verdict).not.toBe("Sufficient");
  }
  // n=1 and n=2 tie exactly when d/(3k) = 2t/C. Prefer the deeper comparison layer.
  const tie = ["1", "10", "1000", "0.27", "0", "12", "1", "1"];
  expect(pad(tie).comparison_depth_mm).toBe("10");
  expect(pad(change(7, "0.999999999999", tie)).comparison_depth_mm).toBe("5");
});

// Independent cosine solution for a constant volumetric heat capacity. The remaining
// sum is at most exp(-pi² n² Fo)/n. Exercise both short transients and long holds.
function hotRise(c: number, d: number, k: number, q: number, t: number, r: number) {
  const decay = Math.PI ** 2 * k * t / (d * c);
  let sum = 0;
  for (let n = 1; n <= 128; n++) sum += Math.exp(-decay * n * n) / (n * n);
  expect(Math.exp(-decay * 128 ** 2) / 128).toBeLessThan(1e-14);
  return q * (r + t / c + d / k * (1 / 3 - 2 * sum / Math.PI ** 2));
}

test("neither side contradicts direct transient solutions at the same mass, geometry, duty and boundary", () => {
  const tags = new Set<string>();
  for (const area of [0.05, 0.324]) for (const mm of [10, 25]) for (const k of [0.022, 0.039])
  for (const flux of [6, 10, 25, 50, 100]) for (const t of [10, 60, 1800]) {
    const fields = [area, mm, 1620, k, 0.03, 12, flux, t].map(String);
    const a = pad(fields);
    tags.add(a.verdict);
    const c = 0.162 * 1620 / area, d = mm / 1000;
    const reference = (f: number, q: number) => hotRise(c + f * (213840 / 101) / (area * 12), d, k, q, t, 0.03);
    for (const f of [0, 0.5, 1]) {
      const rise = reference(f, flux);
      if (a.verdict === "Sufficient") expect(rise).toBeLessThanOrEqual(12 + 1e-10);
      if (a.verdict === "Excluded") expect(rise).toBeGreaterThan(12);
      if (a.lower_duty) expect(reference(f, toNumber(a.lower_duty.flux_W_m2))).toBeLessThanOrEqual(12 + 1e-10);
    }
    if (a.opposing_curves) {
      expect(reference(0, flux)).toBeGreaterThan(12);
      expect(reference(0.5, flux)).toBeLessThan(12);
    }
    const candidates = Array.from({ length: 128 }, (_, j) => 0.03 + t * (j + 1) / c + d / (3 * k * (j + 1)));
    expect(toNumber(a.source_rise_sufficient_K)).toBeCloseTo(flux * Math.min(...candidates), 9);
  }
  expect(tags).toEqual(new Set(["Sufficient", "Excluded", "Indeterminate"]));
});

const comparison = change(6, "6", thin);
const readings = (...points: string[]) => [...comparison, "--melt-window", ...points];

test("full heat alone is ambiguous but a single equilibrium window can resolve either way", () => {
  const plain = pad(comparison), guide = pad(readings());
  expect(plain).not.toHaveProperty("melt_window");
  expect(guide.verdict).toBe("Indeterminate");
  expect(guide.opposing_curves).toEqual(plain.opposing_curves);
  // Head 11.82 K. The greatest drop through 10 mm at 6 W/m² is 20/13 K.
  // Minimum sensible storage at first ceiling is 810 × (11.82 − 10/13).
  expect(guide.melt_window!.at_ceiling).toMatchObject({
    face_rise_K: "591/50", across_pad_drop_upper_K: "20/13", sensible_at_ceiling_lower_J_m2: "581823/65",
    necessary_fraction_at_face_ceiling: "2043/12625",
    one_sufficient_reading: { by_pad_rise_K: "6683/650", fraction_at_least: "4045959/14300000" },
  });
  const early = pad(readings("8", "0.30", "1")), late = pad(readings("12", "0", "0.15"));
  expect(early.article).toEqual(plain.article);
  expect(late.article).toEqual(plain.article);
  expect(early).toMatchObject({
    verdict: "Sufficient", lower_duty: null, opposing_curves: null, full_latent_upper_J_m2: "7575",
    melt_window: { sufficient_by: "first reaching the face ceiling", at_ceiling: {
      depth_fractions_at_least: ["1"], latent_at_ceiling_lower_J_m2: "198000/101",
      total_at_ceiling_lower_J_m2: "71634123/6565" } },
  });
  expect(late).toMatchObject({
    verdict: "Excluded", limits: ["storage"], opposing_curves: null, full_latent_upper_J_m2: "7575",
    positive_drive: { storage_upper_J_m2: "214209/20" },
    melt_window: { sufficient_by: null, at_ceiling: {
      accessible_latent_upper_J_m2: "4545/4", one_sufficient_reading: null } },
  });
  for (const a of [guide, early, late]) {
    expect(a).toMatchObject({ admitted: false, colour: "Estimated", grants: [], product_verdict: "Indeterminate" });
  }
  // The same upper fraction just below the ceiling cannot cap later uptake.
  expect(pad(readings("11.819999999999", "0", "0.15")).verdict).toBe("Indeterminate");
  expect(pad(readings("11.82", "0", "0.15")).verdict).toBe("Excluded");
  expect(pad(readings("11.82", "1", "1")).verdict).toBe("Indeterminate");
  expect(pad(readings("3", "0", "1", "14", "0", "1")).verdict).toBe("Indeterminate");
  expect(pad(readings("10.28", "0.283", "1")).verdict).toBe("Sufficient");
  expect(pad(readings("11.82", "0", "0.1618")).verdict).toBe("Excluded");
  expect(pad(readings("10.28", "0.2829", "1")).verdict).toBe("Indeterminate");
  expect(pad(readings("11.82", "0", "0.1619")).verdict).toBe("Indeterminate");
});

test("count only incremental heat and only through the depth each reading must reach", () => {
  // 1 m², 162 J/K, k=1, d=0.01 m. At 100 W/m² the drop across the pad is at most 1 K.
  const load = ["1", "10", "1000", "1", "0", "2", "100", "10", "--melt-window"];
  const a = pad([...load, "1", "0.2", "0.4", "1.25", "0.1", "0.7", "1.5", "0.4", "1", "2", "0.5", "0.5"]);
  // The guaranteed fraction is 0.2 × 1 + 0.2 × 1/2. The second reading adds nothing.
  expect(a.melt_window!.at_ceiling).toMatchObject({
    depth_fractions_at_least: ["1", "3/4", "1/2", "0"], sensible_at_ceiling_lower_J_m2: "243",
    latent_at_ceiling_lower_J_m2: "64152/101", accessible_latent_upper_J_m2: "24543/20",
  });
  expect(a.verdict).toBe("Indeterminate");
  // The first-contact argument includes equality. One extra picosecond breaks this proof.
  const equality = [...load, "1", "0.101", "0.5"];
  expect(pad(change(7, "4.5684", equality)).verdict).toBe("Sufficient");
  expect(pad(change(7, "4.568400000001", equality)).verdict).toBe("Indeterminate");
  const shallow = pad([...change(5, "0.5", load), "0.25", "0.2", "0.5"]);
  expect(shallow.melt_window!.at_ceiling).toMatchObject({
    depth_fractions_at_least: ["1/4"], sensible_at_ceiling_lower_J_m2: "81/4",
    latent_at_ceiling_lower_J_m2: "10692/101",
  });
  expect(pad([...change(4, "0.02", load), "1", "0", "1"])).toMatchObject({
    verdict: "Excluded", limits: ["contact"], positive_drive: null, melt_window: { at_ceiling: null },
  });
  // For this thick slab the spatial moment, not just demand, sets the required storage.
  const thick = pad([...change(6, "35"), "--melt-window"]);
  const need = (1800 * 35 ** 2 * 0.025 / (2 * 0.039 * 10.95) - 0.162 * 1620 * 10.95 / 0.05) / 49086;
  expect(toNumber(thick.melt_window!.at_ceiling!.necessary_fraction_at_face_ceiling!)).toBeCloseTo(need, 11);
});

test("monotone bands need no interpolation, and contradictions are refused before file access", () => {
  const many = Array.from({ length: 32 }, (_, j) => [String(j + 1), "0.1", "0.8"]).flat();
  expect(pad(readings(...many)).melt_window!.readings).toHaveLength(32);
  for (const pts of [
    ["1"], ["1", "0"], ["0", "0", "1"], ["1", "0", "30"], ["5", "0.4", "0.3"],
    ["1", "0", "1.000000000001"], ["2", "1e-9", "1"], ["2", "-0.1", "1"], ["NaN", "0", "1"],
    ["1", "0.4", "0.5", "3", "0", "0.399999999999"], ["2", "0", "1", "2.0", "0", "1"],
    ["3", "0", "1", "2", "0.5", "1"], [...many, "33", "0", "1"], ["--melt-window"],
  ]) {
    expect(() => prepareHeatDuty(readings(...pts))).toThrow(BadInput);
    expect(calculate(["heat-duty", "missing-recipe", "missing-feed", ...readings(...pts)]).status).toBe(2);
  }
  const union = pad(readings("1", "0.1", "0.6", "2", "0", "0.2", "3", "0.2", "0.5"));
  expect(union.melt_window!.readings).toHaveLength(3);
  const fields = readings("8", "0.30", "1");
  const answer = calculate(["heat-duty", recipe, record, ...fields]);
  expect(answer.json).toEqual(pad(fields));
  expect(heatDuty(feed, compiled, fields, answer.line + "\n").status).toBe(0);
  for (const changed of [comparison, readings(), readings("8", "0.31", "1"), readings("9", "0.3", "1")])
    expect(heatDuty(feed, compiled, changed, answer.line).json.code).toBe("FCHEM-GYM-WITNESS-SCOPE");
  const edited = answer.line.replace("71634123/6565", "12000");
  expect(heatDuty(feed, compiled, fields, edited).status).toBe(2);
  expect(heatDuty(load(doc + "\n# other pad\n"), compiled, fields, answer.line).status).toBe(2);
});

test("the same curve bounds contain the independently solved constant-capacity trajectories", () => {
  const tags = new Set<string>();
  for (const area of [0.05, 0.324]) for (const d of [0.01, 0.025]) for (const flux of [6, 15, 35, 50, 80])
  for (const r of [0, 0.03]) for (const seconds of [20, 300, 1800]) for (const slope of [0, 0.025, 0.05]) {
    // Up to the source ceiling take F(T) = slope × rise. No continuation is needed to test first passage.
    const rows = [2, 6, 10, 12].flatMap(x => [String(x), (x * slope).toFixed(3), (x * slope).toFixed(3)]);
    const duty = [area, d * 1000, 1620, 0.039, r, 12, flux, seconds].map(String);
    const a = pad([...duty, "--melt-window", ...rows]);
    tags.add(a.verdict);
    for (const heat of [213840 / 101, 2454.3]) {
      const capacity = (0.162 * 1620 + slope * heat) / area;
      const rise = hotRise(capacity, d, 0.039, flux, seconds, r);
      if (a.verdict === "Excluded") expect(rise).toBeGreaterThan(12);
      if (a.verdict === "Sufficient") expect(rise).toBeLessThanOrEqual(12 + 1e-10);
    }
    const base = pad(duty);
    if (base.verdict !== "Indeterminate") expect(a.verdict).toBe(base.verdict);
  }
  expect(tags).toEqual(new Set(["Sufficient", "Excluded", "Indeterminate"]));
});

test("one retained scan cannot bound two PCM inventories, even with the same recipe total", () => {
  const slot = recipeText.split("\n").find(l => l.includes('name = "mpcm"'))!;
  const two = recipeText.replace(slot, slot.replace('"15"', '"10"') + "\n" +
    slot.replace('"mpcm"', '"more"').replace('"15"', '"5"'));
  const both = engine.recipe(two);
  expect(both.status).toBe(0);
  const id = both.json.formulation_id;
  expect(typeof id).toBe("string");
  const split = doc.replace(/fchem:formulation:[0-9a-f]{64}/, String(id))
    .replace('mpcm = "15"', 'mpcm = "10"\nmore = "5"');
  const partial = engine.weighed(weighingText(two, split));
  expect(partial.status).toBe(0);
  expect(partial.json).toMatchObject({ article: { latent_capacity: {
    capsule_slot: "mpcm", total: { unit: "J/article", lo: "142560/101", hi: "8181/5" },
  } } });
  const wholeView = batchView(feed);
  for (const expected of [
    "<h2>Retained slot mpcm · full transition</h2>",
    "covers only the retained capsule slot mpcm",
    "does not include any other capsule slots",
    "whole-article total",
    "2,117.22–2,454.3 J",
    "13.06–15.15 J/g",
    "12–13.5 g",
    "162 g",
    "176.43–181.8 J per gram of core",
    "assume intact capsules",
    "No admission",
  ]) expect(wholeView).toContain(expected);
  expect(wholeView).not.toContain("Finished article · full transition");

  const splitView = batchView(partial);
  for (const expected of [
    "<h2>Retained slot mpcm · full transition</h2>",
    "covers only the retained capsule slot mpcm",
    "does not include any other capsule slots",
    "whole-article total",
    "1,411.48–1,636.2 J",
    "8.71–10.1 J/g",
    "8–9 g",
    "162 g",
    "176.43–181.8 J per gram of core",
    "50%",
    "No admission",
  ]) expect(splitView).toContain(expected);
  expect(splitView).not.toContain("Finished article · full transition");
  expect(splitView).not.toContain("2,117.22");
  expect(splitView).not.toMatch(/\bmore\b/);

  const rawSlot = 'mpcm<1>&"a"';
  const tomlSlot = JSON.stringify(rawSlot);
  const escapedRecipe = two.replace('name = "mpcm"', `name = ${tomlSlot}`);
  const escapedCompiled = engine.recipe(escapedRecipe);
  expect(escapedCompiled.status).toBe(0);
  const escapedRecord = split
    .replace(/fchem:formulation:[0-9a-f]{64}/, String(escapedCompiled.json.formulation_id))
    .replace('mpcm = "10"', `${tomlSlot} = "10"`)
    .replace('mpcm = "assume complete capsule retention"', `${tomlSlot} = "assume complete capsule retention"`)
    .replace('capsule_slot = "mpcm"', `capsule_slot = ${tomlSlot}`);
  const escapedPartial = engine.weighed(weighingText(escapedRecipe, escapedRecord));
  expect(escapedPartial.status).toBe(0);
  expect(escapedPartial.json).toMatchObject({ article: { latent_capacity: { capsule_slot: rawSlot } } });
  const escapedView = batchView(escapedPartial);
  const safeSlot = "mpcm&lt;1&gt;&amp;&quot;a&quot;";
  expect(escapedView).toContain(`<h2>Retained slot ${safeSlot} · full transition</h2>`);
  expect(escapedView).toContain(`covers only the retained capsule slot ${safeSlot}`);
  expect(escapedView).not.toContain("<1>");
  expect(() => heatDuty(escapedPartial, escapedCompiled, exampleDuty)).toThrow("one PCM capsule slot");

  // "more" and "water" exist in the feed, but only mpcm has a retention record.
  for (const name of [undefined, "", "   ", "mpcm\n", 123, "ghost", "more", "water"]) {
    const broken = structuredClone(partial);
    const { latent_capacity } = broken.json.article as { latent_capacity: Record<string, unknown> };
    if (name === undefined) delete latent_capacity.capsule_slot;
    else latent_capacity.capsule_slot = name;
    expect(() => batchView(broken)).toThrow("retained capsule slot");
  }
  for (const roster of ["feed", "retained"]) {
    const broken = structuredClone(partial);
    const rows = roster === "feed" ? broken.json : broken.json.article as Record<string, unknown>;
    const key = roster === "feed" ? "slots" : "retained";
    const slots = rows[key] as { slot: string }[];
    slots.push(slots.find(row => row.slot === "mpcm")!);
    expect(() => batchView(broken)).toThrow("retained capsule slot");
    delete rows[key];
    expect(() => batchView(broken)).toThrow("retained capsule slot");
  }

  expect(() => heatDuty(partial, both, exampleDuty)).toThrow("one PCM capsule slot");
  expect(() => heatDuty(partial, compiled, exampleDuty)).toThrow("same source");
  const comment = engine.recipe(recipeText + "\n# same formulation, different document\n");
  expect(comment.json.formulation_id).toBe(compiled.json.formulation_id);
  expect(() => heatDuty(feed, comment, exampleDuty)).toThrow("same source");
  const refused = engine.recipe("invalid");
  expect(refused.status).toBe(2);
  expect(heatDuty(feed, refused, exampleDuty)).toEqual(refused);
});

function pipeToCalculator(args: string[], input: string, status: number) {
  const child = Bun.spawnSync([process.execPath, resolve(import.meta.dir, "calculate.ts"), ...args], {
    cwd: dirname(root), stdin: Buffer.from(input), stdout: "pipe", stderr: "pipe", timeout: 60000,
  });
  expect(child.stderr.toString()).toBe("");
  expect(child.exitCode).toBe(status);
  return child.stdout.toString();
}

test("specific heat uses kilograms and refuses likely per-gram values before reading documents", () => {
  for (const cp of ["0", "1.62", "4.18", "49.999999999999", "00001.6200"]) {
    const values = change(2, cp);
    expect(() => prepareHeatDuty(values)).toThrow(BadInput);
    expect(() => heatDuty(feed, compiled, values)).toThrow(BadInput);
    const refused = calculate(["heat-duty", "missing-recipe.toml", record, ...values]);
    expect(refused.status).toBe(2);
    expect(refused.json).toMatchObject({ ok: false, code: "FCHEM-IO-BRIDGE" });
    for (const part of [cp, "50", "1.62 J/(g·K)", "1620 J/(kg·K)"]) expect(refused.json.reason).toContain(part);
  }
  const slip = pipeToCalculator(["heat-duty", "-", record, ...change(2, "1.62")], "invalid recipe", 2);
  expect(JSON.parse(slip).reason).toContain("1620 J/(kg·K)");
});

for (const [cp, sensible] of [["50", "1701"], ["129", "219429/50"], ["1000", "34020"], ["1620", "275562/5"]] as const) {
  test(`specific heat of ${cp} J/(kg·K) preserves the exact sensible energy`, () => {
    const values = change(2, cp);
    const result = pad(values);
    expect(result.duty.cp_J_kgK).toBe(cp);
    // 0.162 kg × cp × 10.5 K of available rise over 0.05 m².
    expect(result.positive_drive!.sensible_upper_J_m2).toBe(sensible);
    expect(calculate([...cmd.slice(0, 3), ...values]).json).toEqual(result);
    if (cp === "50") expect(pad(change(2, "50.000000000000"))).toEqual(result);
  });
}

test("reject the wrong basis, unsupported, unverifiable or malformed inputs", () => {
  for (const option of [exampleDuty.slice(1), [...exampleDuty, "0"], ...exampleDuty.map((_, i) => change(i, "-1")),
    change(1, "1e-30"), change(2, "0"), change(3, "NaN"), change(6, "0/1"), change(6, "1/0"),
    change(6, "1/" + "9".repeat(401)), change(7, "0")]) {
    expect(() => heatDuty(feed, compiled, option)).toThrow(BadInput);
    expect(calculate([...cmd.slice(0, 3), ...option]).status).toBe(2);
  }
  const ordinary = feed.json.article as Record<string, unknown>;
  const latent = ordinary.latent_capacity as Record<string, unknown>;
  for (const mutation of [{admitted:true}, {residual_gap:"1"}, {method:"not-joint"}, {basis:"core"},
    {corrected_mass:{lo:"160",hi:"120",unit:"g"}}, {corrected_mass:{lo:"0",hi:"160",unit:"g"}},
    ...[{branch:"freezing"}, {grants:["approval"]}, {total:{lo:"1",hi:"2",unit:"J/g"}},
      {authority:"admitted"}].map(x => ({latent_capacity:{...latent,...x}}))]) {
    const altered: Answer = { ...feed, json:{...feed.json, article:{...ordinary,...mutation}} };
    expect(() => heatDuty(altered, compiled, exampleDuty)).toThrow();
  }
  const noArticle = load(doc.split("[article]")[0]!);
  expect(noArticle.status).toBe(0);
  expect(() => heatDuty(noArticle, compiled, exampleDuty)).toThrow("whole finished article");
  const broken = load(doc.replace('cycle_index = "3"', 'cycle_index = "1"'));
  expect(broken.status).toBe(2);
  expect(heatDuty(broken, compiled, exampleDuty)).toEqual(broken);
  expect(calculate([...cmd, "--check"]).status).toBe(2);
  expect(calculate([...cmd, "--extra", "foo"]).status).toBe(2);
  expect(calculate(["heat-duty","-","-",...exampleDuty]).status).toBe(2);
});

test("check by fresh computation from the documents and every duty parameter, never a saved verdict", () => {
  const original = calculate(cmd);
  const saved = original.line + "\n";
  expect(pipeToCalculator([...cmd, "--check", "-"], saved, 0)).toBe(saved);
  expect(pipeToCalculator(["heat-duty", "-", record, ...exampleDuty], recipeText, 0)).toBe(saved);
  const tampered = saved.replace("Excluded", "Sufficient");
  const denied = JSON.parse(pipeToCalculator([...cmd, "--check", "-"], tampered, 2));
  expect(denied).toMatchObject({ ok:false, code:"FCHEM-GYM-WITNESS-SCOPE", grants:[], admitted:false });
  for (let i = 0; i < exampleDuty.length; i++) {
    const replay = heatDuty(feed, compiled, change(i, i === 2 ? "1420" : "42"), saved);
    expect(replay.status).toBe(2);
    expect(replay.json.code).toBe("FCHEM-GYM-WITNESS-SCOPE");
  }
  const relabel = load(doc + "\n# different bytes\n");
  expect(relabel.status).toBe(0);
  expect(heatDuty(relabel, compiled, exampleDuty, saved).json.code).toBe("FCHEM-GYM-WITNESS-SCOPE");
  expect(heatDuty(feed, compiled, exampleDuty, saved + saved).status).toBe(2);
});

const spread = ["0.324", "9..11", "1500..1800", "0.034..0.046", "0.02..0.05", "12", "50", "1800"];
const narrow = ["0.324", "9..11", "1650..1700", "0.036..0.042", "0.02..0.04", "12", "50", "1800"];
const family = (v: string[], step?: string, rows: string[] = []) => {
  const fields = [...v, ...(step ? ["--flux-step", step] : []), ...rows];
  const result = heatDuty(feed, compiled, fields);
  expect(result.status).toBe(0);
  const r = result.json as FamilyReport;
  expect(r.family).toBeDefined();
  return r;
};

test("a sufficient range keeps its worst face-limit floor above demand", () => {
  const fixture = change(7, "1833.97575", change(6, "5.5", spread));
  const r = family(fixture, "0.25", ["--melt-window", "8", "0.30", "1"]);
  expect(r.verdict).toBe("Sufficient");
  const worst = r.sufficiency_bound;
  expect(worst.at_ceiling!.total_at_ceiling_lower_J_m2).toBe("17319150/1717");
  expect(dutyLower(worst.at_ceiling!.total_at_ceiling_lower_J_m2, worst.required_J_m2)).toBe("10,086.866627");
});

test("a whole loaded range can miss the duty while the smallest change is still unresolved", () => {
  const r = family(spread, "1");
  expect(r).toMatchObject({
    verdict: "Excluded", product_verdict: "Indeterminate", admitted: false, grants: [],
    exclusion_bound: {
      at: { depth_mm: "9", cp_J_kgK: "1800", k_W_mK: "23/500", resistance_m2K_W: "1/50" },
      limits: ["storage", "conduction"], duration_upper_s: "699/2", duration_shortfall_lower_s: "2901/2",
    },
    sufficiency_bound: { at: { depth_mm: "11", cp_J_kgK: "1500", k_W_mK: "17/500", resistance_m2K_W: "1/20" } },
    controller: {
      sufficient_through: { tick: 4 }, unresolved_ticks: [5, 10], excluded_from: { tick: 11 },
      decrease: { ticks: 46, necessary_at_least_ticks: 40, minimum_on_this_dial: null, to_W_m2: "4" },
    },
  });
  expect(family(change(6, "4", spread), "1").verdict).toBe("Sufficient");
  for (const q of [5, 10]) expect(family(change(6, String(q), spread)).verdict).toBe("Indeterminate");
  expect(family(change(6, "11", spread)).verdict).toBe("Excluded");
  const any = family(spread);
  expect(any.controller).toBeUndefined();
  expect(family(change(6, any.lower_duty!.flux_W_m2, spread)).verdict).toBe("Sufficient");
  expect(family(spread, "25").controller).toMatchObject({
    sufficient_through: null, unresolved_ticks: null, excluded_from: { tick: 1 }, decrease: null,
  });
  expect(family(spread, "10").controller).toMatchObject({
    sufficient_through: null, unresolved_ticks: [1, 1], excluded_from: { tick: 2 }, decrease: null,
  });
});

test("only adjacent proofs justify the closest controller setting, and every premise is replayed", () => {
  const full = [...narrow, "--flux-step", "5"];
  const cli = calculate(["heat-duty", recipe, record, ...full]);
  expect(cli.json).toEqual(family(narrow, "5"));
  // 5 × (0.04 + 1800/825 + 0.011/(3 × 0.036)) < 12 K.
  // At 10, even 850 × 11.8 + 7575 = 17605 < 18000 J/m².
  expect(cli.json.controller).toMatchObject({
    sufficient_through: { tick: 1, source_rise_sufficient_K: "69013/5940" },
    excluded_from: { tick: 2, positive_drive: { storage_upper_J_m2: "17605" }, limits: ["storage"] },
    unresolved_ticks: null, decrease: { ticks: 9, minimum_on_this_dial: 9, by_W_m2: "45", to_W_m2: "5" },
  });
  expect(heatDuty(feed, compiled, full, cli.line).status).toBe(0);
  for (const bad of [change(1, "9.001..11", full), change(2, "1650..1701", full), change(3, "0.036..0.043", full),
    change(4, "0.02..0.041", full), change(9, "2.5", full), [...full, "--melt-window", "8", "0", "1"]]) {
    expect(heatDuty(feed, compiled, bad, cli.line).json.code).toBe("FCHEM-GYM-WITNESS-SCOPE");
  }
  const forged = cli.line.replace('"minimum_on_this_dial":9', '"minimum_on_this_dial":8');
  expect(heatDuty(feed, compiled, full, forged).json.code).toBe("FCHEM-GYM-WITNESS-SCOPE");
  expect(heatDuty(load(doc + "\n# different feed\n"), compiled, full, cli.line).status).toBe(2);
});

test("compare all positive settings and all sixteen corners, including a melt limit crossed as flux changes", () => {
  for (const shape of [spread, change(4, "0..1.25", spread), change(1, "10..10", thin)])
  for (const rows of [[], ["--melt-window", "8", "0.3", "0.4", "11.9", "0.45", "0.6"]]) {
    const v = change(6, "12", shape);
    const c = family(v, "0.5", rows).controller!;
    const flux = (i: number) => String(i / 2);
    for (let tick = 1; tick <= 24; tick++) {
      const point = change(6, flux(tick), v);
      const cases = Array.from({ length: 16 }, (_, mask) => {
        const values = point.map((x, i) => i > 0 && i <= 4 ? (x.split("..")[(mask >> (i - 1)) & 1] ?? x) : x);
        return pad([...values, ...rows]).verdict;
      });
      const expected = cases.every(x => x === "Excluded") ? "Excluded" :
        cases.every(x => x === "Sufficient") ? "Sufficient" : "Indeterminate";
      const recorded = tick <= (c.sufficient_through?.tick ?? 0) ? "Sufficient" :
        tick >= (c.excluded_from?.tick ?? 25) ? "Excluded" : "Indeterminate";
      expect(recorded).toBe(expected);
    }
  }
});

test("range conclusions hold on independent heat-equation solutions inside and along the box", () => {
  const seen = new Set<string>();
  for (const flux of [4, 6, 8, 10, 40]) for (const slope of [0, 0.025, 0.06]) {
    const readings = [2, 7, 10, 12].flatMap(t => [String(t), (slope * t).toFixed(3), (slope * t).toFixed(3)]);
    const a = family(change(6, String(flux), spread), "1", ["--melt-window", ...readings]);
    seen.add(a.verdict);
    for (const mm of [9, 10, 11]) for (const k of [0.034, 0.041, 0.046])
    for (const cp of [1500, 1660, 1800]) for (const r of [0.02, 0.036, 0.05])
    for (const heat of [213840 / 101, 2454.3]) {
      const capacity = (0.162 * cp + slope * heat) / 0.324;
      const rise = (q: number) => hotRise(capacity, mm / 1000, k, q, 1800, r);
      if (a.verdict === "Excluded") expect(rise(flux)).toBeGreaterThan(12);
      if (a.verdict === "Sufficient") expect(rise(flux)).toBeLessThanOrEqual(12 + 1e-10);
      const { sufficient_through, excluded_from } = a.controller!;
      if (sufficient_through) expect(rise(sufficient_through.tick)).toBeLessThanOrEqual(12 + 1e-10);
      if (excluded_from) expect(rise(excluded_from.tick)).toBeGreaterThan(12);
    }
  }
  expect(seen).toEqual(new Set(["Sufficient", "Indeterminate", "Excluded"]));
});

test("the dial includes exact ties, respects contact, and searches up to one trillion ticks", () => {
  const tie = ["1", "10", "1000", "1", "0", "2", "100", "4.5684"];
  const rows = ["--melt-window", "1", "0.101", "0.5"];
  expect(family(tie, "1", rows).controller!.sufficient_through?.tick).toBe(100);
  expect(family(change(7, "4.568400000001", tie), "1", rows).controller!.sufficient_through?.tick).toBe(99);
  const large = family(spread, "0.00000000005").controller!;
  expect(large.requested_tick).toBe(1_000_000_000_000);
  for (const p of [large.excluded_from!, large.sufficient_through!]) {
    const r = family(change(6, p.flux_W_m2, spread), "0.00000000005");
    expect(r.verdict).toBe(p === large.excluded_from ? "Excluded" : "Sufficient");
  }
  expect(family(change(4, "0.24..0.25", spread)).exclusion_bound).toMatchObject({
    limits: ["contact"], positive_drive: null, duration_upper_s: "0",
  });
  expect(family(change(4, "0.01..0.24", change(6, "50", change(0, "0.03", spread)))).verdict).toBe("Indeterminate");
});

test("an exact large integer controller change can be used verbatim as input", () => {
  // Numeric boundary only. This geometry is deliberately artificial.
  const v = ["0.000000000001", "0.000000000001", "1000", "1", "0", "10", "200000000000000/1", "10"];
  const step = "100000000000";
  const c = family(v, step).controller!;
  expect(c.decrease!.to_W_m2).toBe("161100000000000/1");
  expect(family(change(6, c.decrease!.to_W_m2, v), step).verdict).toBe("Sufficient");
});

test("invalid property ranges, units and dial settings fail before reading an article", () => {
  for (const fields of [change(0, "0.1..0.4", spread), change(1, "11..9", spread), change(2, "1.62..1600", spread),
    change(2, "1500..1.62", spread), change(3, "0..1", spread), change(3, "1...2", spread),
    change(4, "..0.3", spread), change(4, "0..1..2", spread), change(5, "10..12", spread),
    ...["0", "-1", "3", "51", "0.000000000001", "1/2"].map(s => [...spread, "--flux-step", s]),
    [...spread, "--flux-step"], [...spread, "--flux-step", "1", "--flux-step", "1"]]) {
    expect(() => prepareHeatDuty(fields)).toThrow(BadInput);
    const response = calculate(["heat-duty", "no-such-recipe.toml", "no-such-record.toml", ...fields]);
    expect(response.status).toBe(2);
    expect(response.json.reason).not.toContain("no-such");
  }
});

test("heatDuty refuses positive PCM capsules supplying counted PU reactive sites while keeping zero and uncounted controls", () => {
  const mpcm = '{ name = "mpcm", role = "pcm_capsule", subassembly = "mpcm-core-shell", amount = "15" }';
  const base = pad(exampleDuty);
  const run = (extra: string, countAcids = false, zeroCapsule = false) => {
    let nextRecipe = recipeText.replace(mpcm, mpcm.replace('amount = "15"', `${extra}, amount = "${zeroCapsule ? "0" : "15"}"`));
    if (countAcids) nextRecipe = nextRecipe.replace("count_amines = true", "count_amines = true, count_acids = true");
    expect(nextRecipe).not.toBe(recipeText);
    const nextCompiled = engine.recipe(nextRecipe);
    expect(nextCompiled.status).toBe(0);
    let nextDoc = doc.replace(/fchem:formulation:[0-9a-f]{64}/, String(nextCompiled.json.formulation_id));
    if (zeroCapsule) nextDoc = nextDoc.replace('mpcm = "15"', 'mpcm = "0"').replace('indicated_g = "162"', 'indicated_g = "147"');
    const request = weighingText(nextRecipe, nextDoc);
    return { nextFeed: engine.weighed(request), nextCompiled, request };
  };
  const raw = wrap(new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array(readFileSync(pins.path))), {}));
  for (const [extra, countAcids] of [["oh_number = [54, 58], nominal = 56", false], ["oh_number = [0, 1], nominal = 0", false],
      ['eq_weight = "100"', false], ["acid_number = [10, 20], nominal = 15", true]] as const) {
    const { nextFeed, nextCompiled, request } = run(extra, countAcids);
    expect(nextFeed.status).toBe(2);
    expect(nextFeed.json.code).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
    expect(heatDuty(nextFeed, nextCompiled, exampleDuty)).toEqual(nextFeed);
    // A caller with a result from the previous module also gets no duty answer.
    const native = raw.weighed(request);
    if (native.status === 0)
      expect(() => heatDuty(native, nextCompiled, exampleDuty)).toThrow("counted PU reactive sites");
    else expect(native.json.code).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
  }
  for (const [extra, countAcids] of [["oh_number = [0, 0], nominal = 0", false],
      ["acid_number = [10, 20], nominal = 15", false], ["acid_number = [0, 0], nominal = 0", true]] as const) {
    const { nextFeed, nextCompiled } = run(extra, countAcids);
    const control = heatDuty(nextFeed, nextCompiled, exampleDuty);
    expect(control.status).toBe(0);
    const report = control.json as DutyReport;
    expect({ ...report, article: { ...report.article, recipe_blake3: base.article.recipe_blake3 } }).toEqual(base);
  }
  const zero = run("oh_number = [54, 58], nominal = 56", false, true);
  expect(heatDuty(zero.nextFeed, zero.nextCompiled, exampleDuty).json).toMatchObject({
    calculation: "heat-duty", full_latent_upper_J_m2: "0", verdict: "Excluded",
  });
  // A zero command still has to exclude material actually present in the weighing.
  const uncertain = zero.request.replace('mpcm = "0"', 'mpcm = ["0","0.5"]');
  expect(engine.weighed(uncertain).json.code).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
});

test("an explicit feed uses capsule assays only when the weighing requests a PU balance", () => {
  const fixed = recipeText.replace('amount = "from_index"', 'amount = "40"')
    .replace('amount = "15" }', 'oh_number = [54, 58], nominal = 56, amount = "15" }');
  const recipe = engine.recipe(fixed);
  expect(recipe.status).toBe(0);
  const weighing = doc.replace(/fchem:formulation:[0-9a-f]{64}/, String(recipe.json.formulation_id));
  const plain = engine.weighed(weighingText(fixed, weighing));
  expect(plain.status).toBe(0);
  const answer = heatDuty(plain, recipe, exampleDuty);
  expect(answer.status).toBe(0);
  expect(answer.json.article).toMatchObject({
    formulation_id: recipe.json.formulation_id, capsule_slot: "mpcm",
    mass: { lo: "162", hi: "162", unit: "g" },
    full_melting: { lo: "213840/101", hi: "24543/10", unit: "J/article" },
  });

  const measured = weighing + '\n[pu]\nresidual_water_g = "0"\nresidual_water_source = "dry"\n' +
    '[pu.inactive]\nsurfactant = "inactive"\ncatalysts = "inactive"\n';
  const withIndex = engine.weighed(weighingText(fixed, measured));
  expect(withIndex.status).toBe(2);
  expect(withIndex.json.code).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
  expect(heatDuty(withIndex, recipe, exampleDuty)).toEqual(withIndex);
});

test("an intact capsule cannot also supply residual water to the programmed or dispensed PU batch", () => {
  const coupled = readFileSync(root + "/docs/examples/recipe_coupled_weighing.toml", "utf8");
  for (const [offset, polyol, water, status] of [
    ["0", "10", "56.85", 0], ["0", "10", "56.86", 2],
    ["-1", "10", "51.165", 0], ["-1", "10", "51.166", 2],
    // Extra dispensed polyol leaves room for 66 g. Only the programmed check catches this.
    ["0", "20", "66", 2],
  ] as const) {
    const record = coupled.replace('offset_g = "0"', `offset_g = ["${offset}", "0"]`)
      .replace('polyol_a = "10"', `polyol_a = "${polyol}"`)
      .replace('residual_water_g = "1"', `residual_water_g = "${water}"`);
    for (const flag of ["", "--check-command", "--check-co2", "--check-command\n--check-co2"]) {
      const result = engine.weighed(weighingText(recipeText, record) + flag);
      expect(result.status).toBe(status);
      if (status === 2) {
        expect(result.json.code).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
        expect(result.json.reason).toContain("water");
        expect(heatDuty(result, compiled, exampleDuty)).toEqual(result);
      } else {
        expect("co2_check" in result.json).toBe(flag.includes("--check-co2"));
        expect("command_match" in result.json).toBe(flag.includes("--check-command"));
        expect(heatDuty(result, compiled, exampleDuty).status).toBe(0);
      }
    }
  }
  const less = ([a, b]: [bigint, bigint], [c, d]: [bigint, bigint]) => a * d < c * b;
  const span = (s: string): [[bigint, bigint], [bigint, bigint]] =>
    s.includes("–") ? (s.split("–").map(exactOf) as [[bigint, bigint], [bigint, bigint]]) : [exactOf(s), exactOf(s)];
  for (const [polyol, exactRoom, over] of [
    ["10", "56.85", "56.86"],
    ["10.0000001", "56.8500001", "56.8500002"],
    ["10.0000000000001", "56.8500000000001", "56.8500000000002"],
  ] as const) {
    const withPolyol = coupled.replace('polyol_a = "10"', `polyol_a = "${polyol}"`);
    const equal = engine.weighed(weighingText(recipeText, withPolyol.replace('residual_water_g = "1"', `residual_water_g = "${exactRoom}"`)));
    expect(equal.status).toBe(0);
    expect(heatDuty(equal, compiled, exampleDuty).status).toBe(0);
    const refused = engine.weighed(weighingText(recipeText, withPolyol.replace('residual_water_g = "1"', `residual_water_g = "${over}"`)));
    expect(refused.status).toBe(2);
    expect(refused.json.code).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
    const match = String(refused.json.reason).match(/^Residual water \(([^)]+) g\) exceeds the ([^)]+) g left in the dispensed feed/);
    expect(match).not.toBeNull();
    expect([match![1], match![2]]).toEqual([over, exactRoom]);
    const [wLo, wHi] = span(match![1]!), [rLo, rHi] = span(match![2]!);
    expect(!less(exactOf(over), wLo) && !less(wHi, exactOf(over))).toBeTrue();
    expect(!less(exactOf(exactRoom), rLo) && !less(rHi, exactOf(exactRoom))).toBeTrue();
    expect(less(rHi, wLo)).toBeTrue();
    expect(heatDuty(refused, compiled, exampleDuty)).toEqual(refused);
  }
});
