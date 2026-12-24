import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { BadInput, weighingText } from "./batch-input";
import { calculate, reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import type { Answer } from "./figures/engine";
import { exactOf } from "./figures/shared";
import { exampleDuty, heatDuty, prepareHeatDuty, type DutyReport } from "./heat-duty";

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
    capsule_slot: "mpcm", total: { unit: "J/article", hi: "8181/5" },
  } } });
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
