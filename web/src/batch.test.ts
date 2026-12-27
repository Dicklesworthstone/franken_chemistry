import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { decodeDocument, fileLimit, weighingText } from "./batch-input";
import { batchPage, batchTools } from "./batch";
import { batchView } from "./batch-view";
import { calculate, reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import type { Answer } from "./figures/engine";

const pin = enginePins();
const engine = reviewedEngine(readFileSync(pin.path), pin);
const recipePath = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml");
const recordPath = resolve(import.meta.dir, "../examples/paired-melt.toml");
const recipe = readFileSync(recipePath, "utf8");
const record = readFileSync(recordPath, "utf8");
const run = (doc: string) => engine.weighed(weighingText(recipe, doc));
const answer = run(record);
const core = (a: Answer) => (a.json.article as Record<string, unknown>).latent_capacity;
const q = (unit: string, lo: string, hi = lo) => ({ unit, lo, hi });

test("the website and local batch pages run the same scripts on the original data and Rust module", async () => {
  expect(batchTools.map(t => t.path)).toEqual(["/research/measurements/pad/", "/research/measurements/index-window/"]);
  for (const tool of batchTools) {
    const local = await batchPage(tool.index);
    const page = await batchPage(tool.index, { src: "/share.jpg", alt: "Measurements" });
    const same = (pattern: RegExp) => {
      const match = page.match(pattern);
      if (!match) throw Error("Missing batch page component " + pattern);
      expect(match[0] === local.match(pattern)?.[0]).toBe(true);
      return match[1]!;
    };
    expect(page).toContain(`rel="canonical" href="https://frankenchemistry.com${tool.path}"`);
    const csp = same(/http-equiv="Content-Security-Policy" content="([^"]+)"/);
    same(/<style>([\s\S]+?)<\/style>/);
    same(/<main>([\s\S]+?)<\/main>/);
    const code = same(/<script>([\s\S]+?)<\/script>/);
    expect(csp).toContain(`'sha256-${Bun.SHA256.hash(code, "base64")}'`);
    expect(csp).toContain("default-src 'none'");
    expect(page).not.toMatch(/<script[^>]*\bsrc=/);
    const wasm = Buffer.from(same(/id="module">([^<]+)<\/script>/), "base64");
    expect(wasm.equals(readFileSync(pin.path))).toBe(true);
    const data = JSON.parse(same(/id="example">([^<]+)<\/script>/));
    const pu = (folder: string) => readFileSync(resolve(recipePath, "../../", folder, "illustrative-2k-pu-a.toml"), "utf8");
    expect(data).toEqual(tool.index ? { recipe: pu("recipes"), record: pu("weighings") } : { recipe, record });
  }
});

test("integrate both records independently before transferring the reference heat to the whole pad", () => {
  expect(answer.status).toBe(0);
  expect(calculate(["weighed", recipePath, recordPath]).line).toBe(answer.line);
  // Two trapezoids and an equilibrated first-order return. Use the original rows, not the Rust report.
  function integral(rows: string[][], tau: number) {
    const power = (row: string[]) => Number(row[1]) - Number(row[2]);
    let area = 0;
    for (let i = 1; i < rows.length; ++i) {
      const a = rows[i-1]!, b = rows[i]!;
      area += (Number(b[0]) - Number(a[0])) * (power(a) + power(b)) / 2;
    }
    return [area, area + tau * power(rows.at(-1)!)];
  }
  const heat = [...record.matchAll(/^samples = (.+)$/gm)].map(row => integral(JSON.parse(row[1]!), 5));
  expect(heat).toEqual([[160, 180], [80, 90]]);
  expect(answer.json).toMatchObject({
    admitted: false, corrected_total: q("g", "165"),
    article: { admitted: false, corrected_mass: q("g", "162") },
  });
  // Gain 99/100..101/100, pan mass 1..101/100 mg, retained core 15 times 4/5..9/10.
  expect(core(answer)).toMatchObject({
    status: "Estimated", authority: "unadmitted", grants: [],
    retained_core_mass: q("g", "12", "27/2"), core_fraction_in_article: q("1", "2/27", "1/12"),
    total: q("J/article", "213840/101", "24543/10"), per_finished_mass: q("J/g-finished-article", "1320/101", "303/20"),
    dsc: { enthalpy: q("J/g-core", "17820/101", "909/5"), extraction: { trapezoid_mj: "160" } },
    rest_repeat: {
      admitted: false, duration: q("s", "1800"), specimen_temperature: q("K", "289", "291"),
      reference_indicated_heat: q("mJ", "180"), repeat_indicated_heat: q("mJ", "90"),
      repeat_over_reference: q("1", "1/2"),
      extraction: { trapezoid_mj: "80", full: q("J/g-core", "8910/101", "909/10") },
    },
  });
  const view = batchView(answer);
  for (const expected of ["2,117.22–2,454.3 J", "13.06–15.15 J/g", "50%", "180 mJ", "90 mJ", "No admission"])
    expect(view).toContain(expected);
});

test("common gain and sample weighing cancel only in the ratio, even above one", () => {
  const wider = run(record.replaceAll('["0.99", "1.01"]', '["1", "2"]').replaceAll('["1", "1.01"]', '["1", "3"]'));
  expect(core(wider)).toMatchObject({ total: q("J/article", "720", "4860"),
    rest_repeat: { repeat_over_reference: q("1", "1/2") } });
  const high = run(record.replace('["10","9","2"]', '["10","23","2"]').replace('["20","5","3"]', '["20","9","3"]'));
  expect(core(high)).toMatchObject({ total: q("J/article", "213840/101", "24543/10"),
    rest_repeat: { repeat_over_reference: q("1", "3/2") } });
  expect(batchView(high)).toContain("150%");
  expect(batchView(high)).toContain("exceed");
  const uncertain = run(record.replace('tau_s = "5"', 'tau_s = ["4","6"]'));
  expect(core(uncertain)).toMatchObject({ rest_repeat: { repeat_over_reference: q("1", "45/92", "45/88") } });
  expect(batchView(uncertain)).toContain("48.91–51.14%");
});

test("the installed module refuses broken pairings, missing tails, and impossible retained mass", () => {
  for (const mutation of [
    record.replace('cycle_index = "3"', 'cycle_index = "1"'),
    record.replace('scan_rate_k_per_min = "5"', 'scan_rate_k_per_min = "6"'),
    record.replace('["1", "1.01"]', '["1", "1.02"]'),
    record.replace('["0.99", "1.01"]', '["0.99", "1.02"]'),
    record.replace("ingredient:0bb", "ingredient:1bb"),
    record.replace('basis = "J/g-core"', 'basis = "J/g-article"'),
    record.split("[article.latent.repeat.dsc.trace.tail]")[0]!,
    record.replace('duration_s = "1800"', 'duration_s = "0"'),
    record.replace('mpcm = "15"', 'mpcm = "350"'),
  ]) {
    const result = run(mutation);
    expect(result.status).toBe(2);
    const view = batchView(result);
    expect(view).toContain("FCHEM-");
    expect(view).not.toContain('id="ratio"');
    expect(view).not.toContain("Estimated heat");
  }
});

test("a single reported enthalpy, an unpaired trace and feed alone are distinct results", () => {
  const only = record.split("[article.latent.repeat]")[0]!;
  const single = run(only);
  const slot = (core(single) as { capsule_slot: string }).capsule_slot;
  expect(slot.trim()).toBeTruthy();
  const fromTrace = batchView(single);
  expect(fromTrace).toContain("2,117.22–2,454.3 J");
  expect(fromTrace).toContain("One scan only");
  const reported = batchView(run(only.split("[article.latent.dsc.trace]")[0] + 'enthalpy = "180"\n'));
  expect(reported).toContain("2,160–2,430 J");
  expect(reported).toContain("No original trace");
  for (const view of [fromTrace, reported]) {
    expect(view).toContain(`Retained slot ${slot} · full transition`);
    expect(view).toContain(`covers only the retained capsule slot ${slot}`);
    expect(view).toContain("does not include any other capsule slots");
    expect(view).toContain("<h3>Scan · cycle");
    expect(view).not.toContain("<h3>Reference");
    expect(view).not.toContain("These two scans");
  }
  const bare = batchView(run(only.split("[article]")[0]!));
  expect(bare).toContain("No finished article");
  for (const view of [fromTrace, reported, bare]) expect(view).not.toContain('id="ratio"');
});

test("the retained slot stays legible even when both rosters agree on an unusual key", () => {
  function renamed(slot: string) {
    const altered = structuredClone(answer);
    const data = altered.json as {
      slots: { slot: string }[];
      article: { retained: { slot: string }[]; latent_capacity: { capsule_slot: string } };
    };
    for (const rows of [data.slots, data.article.retained])
      rows.find(r => r.slot === "mpcm")!.slot = slot;
    data.article.latent_capacity.capsule_slot = slot;
    return batchView(altered);
  }
  for (const bad of ["\u200b", "\u2060", "\u2800", "\u0308", "mp\u202ecm", "x\u0085", "α".repeat(257)])
    expect(() => renamed(bad)).toThrow("retained capsule slot");
  expect(renamed("α1")).toContain("Retained slot α1 ·");
  expect(renamed("café")).toContain("Retained slot café ·");
  expect(renamed("cafe\u0301")).toContain("Retained slot &quot;cafe\\u0301&quot; ·");
  expect(renamed("mp\u2800")).toContain("Retained slot &quot;mp\\u2800&quot; ·");
  expect(renamed("α🧪  p")).toContain("Retained slot &quot;\\u03b1\\ud83e\\uddea\\u0020\\u0020p&quot; ·");
  expect(renamed("mp cm")).toContain("Retained slot mp cm ·");
  expect(renamed("mp  cm")).toContain("Retained slot &quot;mp\\u0020\\u0020cm&quot; ·");
  expect(renamed("mpcm ")).toContain("Retained slot &quot;mpcm\\u0020&quot; ·");
  expect(renamed('"mpcm\\u0020"')).not.toContain("Retained slot &quot;mpcm\\u0020&quot; ·");
});

test("record text cannot add markup or smuggle a second document, invalid responses fail closed", () => {
  const html = batchView(run(record.replace(
    "assume intact capsules", "<input onfocus='alert(1)'>")));
  expect(html).toContain("&lt;input");
  expect(html).not.toContain("<input");
  const altered = structuredClone(answer);
  const values = core(altered) as { total: { unit: string }; grants: string[] };
  values.total.unit = "J/g";
  expect(() => batchView(altered)).toThrow("units");
  values.grants = ["verified"];
  expect(() => batchView(altered)).toThrow("authority");
  type FeedJson = {
    slots?: { slot: string }[];
    article: { retained?: { slot: string }[]; latent_capacity: { capsule_slot: unknown } };
  };
  for (const mutate of [
    (j: FeedJson) => { j.slots = []; },
    (j: FeedJson) => { j.article.retained = []; },
    (j: FeedJson) => { j.slots = [...(j.slots ?? []), { slot: String(j.article.latent_capacity.capsule_slot) }]; },
    (j: FeedJson) => { j.article.retained = [...(j.article.retained ?? []), { slot: String(j.article.latent_capacity.capsule_slot) }]; },
    (j: FeedJson) => { j.article.latent_capacity.capsule_slot = " "; },
    (j: FeedJson) => { j.article.latent_capacity.capsule_slot = `${String(j.article.latent_capacity.capsule_slot)}\n`; },
    (j: FeedJson) => { j.article.latent_capacity.capsule_slot = "other_slot"; },
  ]) {
    const tampered = structuredClone(answer);
    mutate(tampered.json as FeedJson);
    expect(() => batchView(tampered)).toThrow("retained capsule slot");
  }
  for (const bad of ["", "\0", "%%RECORD%%", "a\r\n%%ARGS%%\r\nb", "\u001f", "\udc00", "π".repeat(fileLimit / 2 + 1)]) {
    expect(() => weighingText(bad, record)).toThrow();
    expect(() => weighingText(recipe, bad)).toThrow();
  }
  expect(() => decodeDocument(new Uint8Array([0xc3, 0x28]))).toThrow();
  expect(decodeDocument(new TextEncoder().encode("\ufeffx\r\n"))).toBe("\ufeffx\r\n");
});

test("repeat ratio classifies strictly positive bounded ratios, zero, zero-lower and >100% accurately", () => {
  const [before, repeat] = record.split("[article.latent.repeat]");
  const editRepeat = (from: string, to: string) => `${before!}[article.latent.repeat]${repeat!.replace(from, to)}`;
  const flat = run(editRepeat('[["0","1","1"], ["10","9","2"], ["20","5","3"]]', '[["0","1","1"], ["10","1","1"], ["20","1","1"]]'));
  const open = run(editRepeat('window_correction_mj = "0"', 'window_correction_mj = ["-90", "0"]'));
  const exactOne = run(editRepeat('[["0","1","1"], ["10","9","2"], ["20","5","3"]]', '[["0","1","1"], ["10","16","2"], ["20","7","3"]]'));
  const highRepeat = repeat!.replace('["10","9","2"]', '["10","23","2"]').replace('["20","5","3"]', '["20","9","3"]');
  const high = run(`${before!}[article.latent.repeat]${highRepeat}`);
  const spanning = run(`${before!}[article.latent.repeat]${highRepeat.replace('window_correction_mj = "0"', 'window_correction_mj = ["-270", "0"]')}`);
  for (const [reply, state, shown] of [
    [answer, "positive", "50%"],
    [exactOne, "positive", "100%"],
    [flat, "zero", "0%"],
    [open, "open", "0–50%"],
    [high, "exceeds", "150%"],
    [spanning, "exceeds", "0–150%"],
  ] as const) {
    const html = batchView(reply);
    expect(html).toContain(`data-ratio="${state}"`);
    expect(html).toContain(`<strong id="ratio">${shown}</strong>`);
  }
  for (const bad of [{ lo: "-1/2", hi: "1/2" }, { lo: "1/2", hi: "1/4" }]) {
    const tampered = structuredClone(answer);
    (core(tampered) as { rest_repeat: { repeat_over_reference: { lo: string; hi: string; unit: string } } }).rest_repeat.repeat_over_reference = { ...bad, unit: "1" };
    expect(() => batchView(tampered)).toThrow("ratio");
  }
});
