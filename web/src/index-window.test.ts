import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { calculate, reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { exactOf } from "./figures/shared";
import { indexWindow, type IndexReport } from "./index-window";
import { windowView } from "./window-view";

const pin = enginePins();
const engine = reviewedEngine(readFileSync(pin.path), pin);
const data = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data");
const input = data + "/recipes/illustrative-2k-pu-a.toml";
const weighing = data + "/weighings/illustrative-2k-pu-a.toml";
const recipe = readFileSync(input, "utf8"), record = readFileSync(weighing, "utf8");
const usual = ["100", "110", "0.01", "0.01"];

// One equivalent and EW_NCO = 100 g/eq. Every gram thus gives one index unit.
const single = `schema = "fchem.recipe.v1"
values = "illustrative"
entry_basis = "mass_g"
conversions = "PU-CONV-1"
target_index = { value = "100", count_water = true, count_amines = true }
slot = [
  { name = "extender", role = "extender", smiles = "OCCCCO", eq_weight = "44.25", amount = "44.25" },
  { name = "water", role = "water", amount = "0" },
  { name = "iso", role = "isocyanate", smiles = "O=C=NCCCCCCN=C=O", nco_pct = [42.017, 42.017], nominal = 42.017, amount = "from_index" },
]
`;
function ask(fields = usual, doc = recipe, rec?: string) {
  const result = indexWindow(engine, doc, fields, rec);
  expect(result.status).toBe(0);
  return result.json as IndexReport;
}

test("enumerate the eight assay corners and both true masses, then replay the neighboring misses in Rust", () => {
  const answer = ask(usual, recipe, record);
  expect(answer.programmed.nominal).toEqual({ lo: "105", hi: "105", coverage: "inside" });
  expect(answer.programmed.range.coverage).toBe("overlap");
  expect(answer.weighed?.achieved_index.coverage).toBe("overlap");
  expect(answer.weighed?.command_match).toBe("compatible");
  const forward = new Map<number, {lo: string; hi: string}>();
  for (let t = 4142; t <= 4151; t++) {
    const fixed = engine.recipe(recipe.replace('"from_index"', `"${(t / 100).toFixed(2)}"`));
    expect(fixed.status).toBe(0);
    const bounds = (fixed.json.achieved_index_range as {quantity: {lo: string; hi: string}}).quantity;
    forward.set(t, bounds);
    const [lo, ld] = exactOf(bounds.lo), [hi, hd] = exactOf(bounds.hi);
    let reachedLow = false, reachedHigh = false;
    for (const diol of [108n, 116n]) for (const triol of [320n, 340n]) for (const nco of [215n, 221n]) {
      // From 70 g and 10 g polyols, 60 mg water (two equivalents per mole).
      // Index at t centigrams, NCO in tenths of a percent. Cross multiply without reading any reported input.
      const n = BigInt(t) * nco * 56105n * 1201n;
      const d = 42017n * ((70n * diol + 10n * triol) * 1201n + 8n * 56105n);
      expect(lo * d <= n * ld && n * hd <= hi * d).toBe(true);
      reachedLow ||= lo * d === n * ld;
      reachedHigh ||= hi * d === n * hd;
    }
    expect(reachedLow && reachedHigh).toBe(true);
  }
  const accepted = [];
  for (let t = 4143; t <= 4150; t++) {
    const [a, b] = exactOf(forward.get(t - 1)!.lo), [c, d] = exactOf(forward.get(t + 1)!.hi);
    if (a >= 100n * b && c <= 110n * d) accepted.push(t);
  }
  expect(accepted).toEqual([4144, 4145, 4146, 4147, 4148, 4149]);
  expect(answer.window).toMatchObject({
    reason: null, count: "6",
    first: { g: "1036/25", index: { lo: forward.get(4143)!.lo, hi: forward.get(4145)!.hi } },
    last: { g: "4149/100", index: { lo: forward.get(4148)!.lo, hi: forward.get(4150)!.hi } },
  });
});

test("the limits distinguish an assay obstruction, excessive error, and missing the display grid", () => {
  for (const [limits, reason] of [
    [["101", "109", "0.01", "0"], "assays"],
    [["100", "110", "0.01", "0.05"], "error"],
    [["100", "110", "1", "0"], "spacing"],
  ] as const) {
    const result = ask([...limits], recipe, record);
    expect(result.window).toMatchObject({ first: null, last: null, count: "0", reason });
    expect(result.weighed?.command_match).toBe("compatible");
  }
  const first = ask();
  const lower = ask(usual, recipe.replace('"from_index"', '"1"'));
  expect(lower.programmed.range.coverage).toBe("outside");
  expect(lower.window).toEqual(first.window);
  expect(first.weighed).toBeNull();
});

test("a single admissible reading keeps its nonzero error allowance and stays inside the band", () => {
  const limits = ["100", "109.810373", "0.01", "0.0000001"];
  const answer = indexWindow(engine, recipe, limits);
  expect(answer.status).toBe(0);
  const w = (answer.json as IndexReport).window;
  expect(w).toMatchObject({count: "1", first: {g: "4143/100"}, max_grid_error_g: "1034229789/3722861301250000"});
  const panel = windowView(answer);
  expect(panel).toContain("100.002795069–109.810372529");
  expect(panel).toContain("rounded down · ±0.000000277 g");
  const [n, d] = exactOf(w.max_grid_error_g!);
  expect(277n * d <= n * 1000000000n).toBe(true);
  expect(ask(["100", "109.810373", "0.01", "0.000000278"]).window.count).toBe("0");
  const zero = windowView(indexWindow(engine, single, ["100", "100", "1", "0"]));
  expect(zero).toContain("rounded down · ±0.000000 g");
});

test("spacing refusals distinguish a reached interval with insufficient margin from a true grid miss", () => {
  const marginAction = "A display step reaches the interval but leaves too little margin for the stated error. Check a finer spacing and its total error.";
  const skippedAction = "The display skips the whole interval. Check a finer spacing and its total error.";

  const boundary = indexWindow(engine, recipe, ["100", "119.13156164", "5.618345172", "0.01"]);
  expect(boundary.status).toBe(0);
  expect((boundary.json as IndexReport).window).toMatchObject({
    reason: "spacing", count: "0", first: null, last: null,
    at_least_g: "120037190824/2897430515", at_most_g: "1404586293/31250000",
    max_grid_error_g: "0", action: marginAction,
  });
  const boundaryHtml = windowView(boundary);
  expect(boundaryHtml).toContain(marginAction);
  expect(boundaryHtml).toContain("rounded down · ±0.000000 g");
  expect(boundaryHtml).not.toContain("skips the whole interval");
  expect(ask(["100", "119.13156164", "5.618345172", "0"]).window).toMatchObject({
    reason: null, count: "1",
    first: { g: "1404586293/31250000" }, last: { g: "1404586293/31250000" },
    max_grid_error_g: "0",
  });

  const tight = indexWindow(engine, recipe, ["100", "109.810373", "0.01", "0.000000278"]);
  expect(tight.status).toBe(0);
  expect((tight.json as IndexReport).window).toMatchObject({
    reason: "spacing", count: "0", first: null, last: null,
    max_grid_error_g: "1034229789/3722861301250000", action: marginAction,
  });
  const tightHtml = windowView(tight);
  expect(tightHtml).toContain(marginAction);
  expect(tightHtml).toContain("rounded down · ±0.000000277 g");
  expect(tightHtml).not.toContain("skips the whole interval");

  const missed = indexWindow(engine, recipe, ["100", "110", "1", "0"]);
  expect(missed.status).toBe(0);
  expect((missed.json as IndexReport).window).toMatchObject({
    reason: "spacing", count: "0", first: null, last: null,
    max_grid_error_g: null, action: skippedAction,
  });
  const missedHtml = windowView(missed);
  expect(missedHtml).toContain(skippedAction);
  expect(missedHtml).not.toContain("Largest error allowance on this grid");
});

test("equality is inclusive and tick counts retain digits beyond binary64", () => {
  const at = (l: string, h: string, q: string, e: string) => ask([l, h, q, e], single).window;
  expect(at("100","100","1","0")).toMatchObject({count:"1", max_grid_error_g:"0", first:{g:"100"}, last:{g:"100"}});
  expect(at("99","101","1","1")).toMatchObject({count:"1", max_grid_error_g:"1", first:{index:{lo:"99",hi:"101"}}});
  expect(at("99","101","1","1.000000000001").reason).toBe("error");
  expect(at("99","101","3","0.01")).toMatchObject({reason:"spacing", max_grid_error_g:"0"});
  expect(at("19","22","1","1")).toMatchObject({count:"2", max_grid_error_g:"1", first:{g:"20"},last:{g:"21"}});
  expect(at("10.1","10.2","1","0")).toMatchObject({reason:"spacing",max_grid_error_g:null});
  expect(at("10.000000000001","999999999999","0.000000000001","0")).toMatchObject({
    count:"999999999989000000000000", first:{g:"10000000000001/1000000000000"}, last:{g:"999999999999"},
  });
  for (const low of ["9", "0.1", "0.000000000001"])
    expect(indexWindow(engine, single, [low,"12","1","0"]).json.code).toBe("FCHEM-RUNG-OUT-OF-DOMAIN");
});

test("the recorded weighing keeps its own supports and command check", () => {
  const reported = indexWindow(engine, recipe, usual, record);
  expect(calculate(["index-window", input, ...usual, weighing]).line).toBe(reported.line);
  expect(reported.json).toMatchObject({ admitted:false, grants:[], authority:"unadmitted", convention:"PU-CONV-1" });
  const original = reported.json as IndexReport;
  const changed = ask(usual, recipe, record.replace('water = "0.06"', 'water = "0.061"'));
  expect(changed.weighed?.command_match).toBe("incompatible");
  expect(changed.weighed?.weighing_record_blake3).not.toBe(original.weighed?.weighing_record_blake3);
  expect(changed.window).toEqual(original.window);
  expect(ask(["100","110","0.5","0.4"], recipe, record).weighed).toEqual(original.weighed);
  const html = windowView(reported);
  for (const value of ["41.44 to 41.49 g", "6 values", "Compatible weighing", "Partly outside", "No admission"])
    expect(html).toContain(value);
  expect(indexWindow(engine, recipe.replace('"105"', '"106"'), usual, record).status).toBe(2);
});

test("invalid scopes, wrong input identities, malformed limits and partial answers never give a window", () => {
  for (const args of [
    [input, "110", "100", "1", "0"], [input, "0", "100", "1", "0"], [input, "1", "2", "0", "0"],
    [input, "1", "2", "1", "-1"], [input, "1e1", "2", "1", "1"], [input, "1","2","1","0.0000000000001"],
    [input, "100", "110", "1"], [input,...usual,weighing,"1"], ["-",...usual,"-"],
    [data + "/recipes/illustrative-visco-pcm-b.toml", ...usual], [input, ...usual, input],
  ]) {
    const result = calculate(["index-window", ...args]);
    expect(result.status).toBe(2);
    expect(result.json.code).toMatch(/^FCHEM-/);
    expect(result.json.window).toBeUndefined();
  }
  for (const bad of ["", "%%ARGS%%", "\udc00"]) expect(() => ask(usual, recipe, bad)).toThrow();
  const forged = engine.weighed(recipe + "\n%%RECORD%%\n" + record + "\n%%ARGS%%\n--check-command");
  for (const delta of [{ recipe_blake3:"other" }, { formulation_id:"other" }, { admitted:true }]) {
    const swapped = { recipe:engine.recipe, weighed:() => ({...forged, json:{ ...forged.json, ...delta }}) };
    expect(() => indexWindow(swapped, recipe, usual, record)).toThrow("identity or scope");
  }
  const noTarget = recipe.replace(/^target_index.*\n/m, "").replace('"from_index"', '"1"');
  expect(engine.recipe(noTarget).status).toBe(0);
  expect(() => ask(usual, noTarget)).toThrow("target index");
  const invalid = indexWindow(engine, single.replace('eq_weight = "44.25"', "eq_weight = 44.25"), usual);
  expect(invalid.status).toBe(2);
  expect(windowView(invalid)).toContain("eq_weight");
});

test("empty display windows mark empty and fail closed on zero count while positive windows mark available", () => {
  for (const limits of [["101", "109", "0.01", "0"], ["100", "110", "0.01", "0.05"], ["100", "110", "1", "0"]]) {
    const html = windowView(indexWindow(engine, recipe, limits, record));
    expect(html).toContain('<strong id="indications" data-window="empty">No display value</strong>');
  }
  for (const [doc, limits] of [[recipe, usual], [single, ["10.000000000001", "999999999999", "0.000000000001", "0"]]] as const) {
    const html = windowView(indexWindow(engine, doc, [...limits]));
    expect(html).toContain('<strong id="indications" data-window="available">');
    expect(html).not.toContain("No display value");
  }
  const broken = structuredClone(indexWindow(engine, recipe, usual));
  (broken.json as IndexReport).window.count = "0";
  expect(windowView(broken)).toContain('<strong id="indications" data-window="empty">No display value</strong>');
});

test("the displayed allowance stays on the right side of a trillionth of a gram", () => {
  const error = "0.000000000001";
  for (const [step, count, allowance] of [
    ["41.428841935145", "0", "30957987/115897220600000000000"],
    ["41.428841935146", "1", "367138019/289743051500000000000"],
  ] as const) {
    const answer = indexWindow(engine, recipe, ["100", "110", step, error]);
    expect(answer.status).toBe(0);
    expect((answer.json as IndexReport).window).toMatchObject({
      reason: count === "0" ? "spacing" : null, count, max_grid_error_g: allowance,
    });
    const shown = /rounded down · ±([0-9.]+) g/.exec(windowView(answer));
    expect(shown).not.toBeNull();
    const [n, d] = exactOf(shown![1]!);
    const [a, b] = exactOf(allowance);
    expect(n > 0n && n * b <= a * d).toBe(true);
    expect(count === "0" ? n * 10n ** 12n < d : n * 10n ** 12n > d).toBe(true);
  }
});
