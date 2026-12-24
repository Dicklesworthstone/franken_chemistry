import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { experimentData, experiments } from "./experiments";
import { FOAM_PATH } from "./foam-decision";

const docs = join(import.meta.dir, "../../docs");
const notebook = (path: string) => readFileSync(join(docs, "lab-notebook", path));
const report = (name: string) => readFileSync(join(docs, "delivery/BD-554", name), "utf8");
const data = experimentData(notebook);
const html = experiments(data);

test("matching early temperatures on both articles recovers the published cross-grid scores", () => {
  const text = notebook("cooling-rate/PROBES.md").toString();
  const rows = ["First probe trace", "First probe at 60 s and first rest face", "Both earlier probe traces and rest faces"];
  for (const [i, s] of data.foam.comparisons.entries()) {
    expect(s.cases).toHaveLength(132);
    expect(s.correct + s.ambiguous + s.wrong).toBe(132);
    expect(text).toContain(`| ${rows[i]} | ${s.correct} | ${s.wrong} | ${s.ambiguous} | ${s.outside} |`);
  }
  expect(data.foam.comparisons.map((s) => s.readings)).toEqual([6, 4, 16]);
  const [, short, full] = data.foam.comparisons;
  if (!short || !full) throw Error("Missing probe schedules");
  expect(short.cases.map((c) => c.outcome)).toEqual(full.cases.map((c) => c.outcome));
  expect(data.foam.example.map((c) => [c.freezing_s, c.probe_60s_K.toFixed(3), c.rested_K.toFixed(3), c.third_gain_J_m2.toFixed(2)])).toEqual([
    [60, "302.454", "293.573", "11.92"], [600, "302.454", "293.449", "-5.96"],
  ]);
  expect(html.match(/class="correct"/g)).toHaveLength(60 + 88 + 88);
  expect(html.match(/class="ambiguous"/g)).toHaveLength(72 + 44 + 44);
});

test("incomplete or malformed public histories stop rendering with the source location", () => {
  expect(() => experimentData(() => Buffer.from(""))).toThrow("Missing record in cooling-rate/probe.jsonl:4");
  expect(() => experimentData(() => Buffer.from("\n\n\n{"))).toThrow("Invalid JSON in cooling-rate/probe.jsonl:4");
});

test("both grids retain every possible sign and one intact history per article pair", () => {
  const records = notebook(data.foam.path).toString().split("\n");
  // Independent enumeration. Match whole rows, then intersect paired error
  // intervals directly on each remaining channel, without the planner's masks.
  const grids = [3, 4].map((line) => {
    const grid = JSON.parse(records[line]!);
    type Sample = { trace: { time_s: number; probe_center_K: number }[]; after_rest_face_K: number };
    type Case = { contacts: Sample[]; uniform_index: number; gain_J_m2: number[] };
    function temperatures(record: Case) {
      return record.contacts.slice(0, 2).flatMap((contact) => [
        ...contact.trace.filter((r) => [10, 60, 300].includes(r.time_s)).map((r) => r.probe_center_K),
        contact.after_rest_face_K,
      ]);
    }
    return (grid.cases as Case[]).map((c) => ({
      layered: temperatures(c), uniform: temperatures(grid.uniform[c.uniform_index]), gain: c.gain_J_m2[2]!,
    }));
  });
  type History = typeof grids[number][number];
  const error = data.foam.error_K;
  const plans = data.foam.plans;
  expect(plans).toMatchObject({ colour: "Estimated", admitted: false, grants: [] });
  expect(plans.cases).toHaveLength(132);
  expect(html.split('href="' + FOAM_PATH + '"')).toHaveLength(2);
  for (const row of plans.cases) {
    const observed = grids[1]![row.index]!;
    for (const last of [1, 3]) {
      const plan = last === 1 ? row.probe : row.rest;
      const reading = row.readings[last === 1 ? 0 : 1];
      expect(reading.candidate_K).toBe(observed.layered[last]!);
      expect(reading.uniform_K).toBe(observed.uniform[last]!);
      const matches = new Map<number, History[]>();
      for (const grid of grids) grid.forEach((h, i) => {
        if (!(last === 1 ? [1] : [1, 3]).every((k) =>
          Math.abs(h.layered[k]! - observed.layered[k]!) <= error &&
          Math.abs(h.uniform[k]! - observed.uniform[k]!) <= error)) return;
        matches.set(i, [...(matches.get(i) ?? []), h]);
      });
      const keep = [...matches.keys()].sort((a, b) => a - b);
      const positive = keep.filter((i) => grids.some((g) => g[i]!.gain > 0));
      const nonpositive = keep.filter((i) => grids.some((g) => g[i]!.gain <= 0));
      expect(plan.case_indices).toEqual(keep);
      const gains = keep.flatMap((i) => grids.map((g) => g[i]!.gain));
      expect(plan.minimum_gain_J_m2).toBe(Math.min(...gains));
      expect(plan.maximum_gain_J_m2).toBe(Math.max(...gains));
      expect(plan.sign_changes).toEqual(positive.filter((i) => nonpositive.includes(i)));
      expect(plan.last_use).toBe(!positive.length ? "nonpositive" : !nonpositive.length ? "positive" : "ambiguous");
      const remaining = [2, 3, 4, 5, 6, 7].filter((i) => i > last);
      const overlaps = (i: number, j: number, slots: number[]) => matches.get(i)!.some((a) =>
        matches.get(j)!.some((b) => slots.every((k) =>
          Math.abs(a.layered[k]! - b.layered[k]!) <= 2 * error &&
          Math.abs(a.uniform[k]! - b.uniform[k]!) <= 2 * error)));
      let unresolved = 0;
      for (const i of positive) for (const j of nonpositive) {
        if (overlaps(i, j, remaining)) unresolved++;
        else {
          expect(last).toBe(1);
          expect(overlaps(i, j, [3])).toBeFalse();
        }
      }
      expect(plan.opposite_pairs).toBe(positive.length * nonpositive.length);
      expect(plan.indistinguishable_pairs).toBe(unresolved);
      expect(plan.samples).toEqual(unresolved === plan.opposite_pairs ? [] : [{ use: 1, channel: "rest_face", time_s: 300 }]);
    }
  }
  expect(plans.cases.filter((r) => r.rest.last_use === "ambiguous")).toHaveLength(50);
  expect(plans.cases[49]!.probe).toEqual(plans.cases[51]!.probe);
  expect(plans.cases[49]!.rest.sign_changes).toEqual([61, 67]);
  expect(plans.cases[51]!.rest.sign_changes).toEqual([]);
});

test("every displayed range follows from one resistance and four independent thermometer offsets", () => {
  const records = notebook(data.foam.path).toString().split("\n");
  const grids = [3, 4].map(line => {
    const grid = JSON.parse(records[line]!);
    type Article = { contacts: { trace: { time_s: number; probe_center_K: number }[];
      after_rest_face_K: number; front_J_m2: number }[] };
    const trace = (a: Article) => a.contacts.slice(0, 2).flatMap(c =>
      [...[10, 60, 300].map(t => c.trace.find(s => s.time_s === t)!.probe_center_K), c.after_rest_face_K]);
    return (grid.cases as (Article & { uniform_index: number })[]).map(c => {
      const u = grid.uniform[c.uniform_index] as Article;
      return { y: [...trace(c), ...trace(u)], gain: c.contacts[2]!.front_J_m2 - u.contacts[2]!.front_J_m2 };
    });
  });
  const plans = data.foam.plans;
  const schedules = [[1, 3, 6], [0, 1, 3, 5, 6], [0, 1, 2, 3, 4, 5, 6, 7]];
  const keys = [1, 2].flatMap(use => [
    ...[10, 60, 300].map(time_s => ({ use, channel: "probe_center", time_s })),
    { use, channel: "rest_face", time_s: 300 },
  ]);
  // In the raw records, corresponding variants repeat every twelve rows.
  // Intersect signed linear constraints without using the Python matcher.
  function bounds(i: number, slots: number[], stable: boolean) {
    const observed = grids[1]![i]!.y;
    const sampled: number[] = [], continuous: number[] = [];
    const sensors = [0, 8].flatMap(side => [[0, 1, 2, 4, 5, 6], [3, 7]].map(cols =>
      cols.filter(k => slots.includes(k)).map(k => side + k)));
    // Residuals are affine in the resistance fraction. Entry zero is the
    // zero line for absolute errors. Reuse the two columns across segments.
    const intercept = [0], slope = [0];
    for (const grid of grids) {
      let fits = false;
      for (let j = 0; j < 120; j++) {
        let lo = 0, hi = 1;
        function constrain(a: number, b: number, limit: number) {
          // a + b * fraction <= limit
          if (b > 0) hi = Math.min(hi, (limit - a) / b);
          else if (b < 0) lo = Math.max(lo, (limit - a) / b);
          else if (a > limit) lo = 2;
        }
        for (const sensor of sensors) {
          for (let n = 0; n < sensor.length; n++) {
            const k = sensor[n]!;
            const first = grid[j]!.y[k]!;
            intercept[n + 1] = observed[k]! - first;
            slope[n + 1] = first - grid[j + 12]!.y[k]!;
          }
          for (let u = 0; u <= sensor.length; u++) for (let v = 0; v <= sensor.length; v++) {
            if (u !== v) constrain(intercept[u]! - intercept[v]!, slope[u]! - slope[v]!,
              !u || !v ? .01 : stable ? .004 : .02);
          }
          if (lo > hi) break;
        }
        if (lo > hi) continue;
        fits = true;
        for (const g of grids) {
          const a = g[j]!.gain, b = g[j + 12]!.gain;
          if (lo === 0) sampled.push(a);
          if (hi === 1) sampled.push(b);
          continuous.push(a + lo * (b - a), a + hi * (b - a));
        }
      }
      expect(fits).toBeTrue();
    }
    return [sampled, continuous].map(values => [Math.min(...values), Math.max(...values)] as const);
  }
  function check(row: typeof plans.cases[number]["rest"]["between"], pair: readonly [number, number]) {
    const [lo, hi] = pair;
    expect(row.gain_range_J_m2[0]).toBeCloseTo(lo, 6);
    expect(row.gain_range_J_m2[1]).toBeCloseTo(hi, 6);
    expect(row.last_use).toBe(lo > 0 ? "positive" : hi <= 0 ? "nonpositive" : "ambiguous");
  }
  for (const row of plans.cases) {
    check(row.probe.between, bounds(row.index, [1], false)[1]!);
    check(row.rest.between, bounds(row.index, [1, 3], false)[1]!);
  }
  for (const [index, schedule] of plans.schedules.entries()) {
    for (const assumption of ["free", "stable"] as const) {
      const comparison = schedule[assumption], lost: number[] = [];
      expect(comparison.samples).toEqual(schedules[index]!.map(i => keys[i]!));
      for (const row of comparison.cases) {
        const limits = bounds(row.index, schedules[index]!, assumption === "stable");
        check(row.points, limits[0]!);
        check(row.between, limits[1]!);
        if (row.points.last_use !== "ambiguous" && row.between.last_use === "ambiguous") lost.push(row.index);
      }
      expect(comparison.lost).toEqual(lost);
    }
  }
  expect(plans.schedules.map(s => [s.free.lost.length, s.stable.lost.length])).toEqual([[12, 6], [10, 4], [10, 4]]);
  expect(html.match(/<div data-band>/g)).toHaveLength(12);
  expect(html).toContain("Allowing resistances between samples reduces those counts to 48 and 70.");
  expect(html).toContain("Both outcomes fit between sampled points");
});

test("the visible heat interval encloses both binary endpoints even when scaling rounds inward", () => {
  const altered = structuredClone(data);
  const range = altered.foam.plans.schedules[0]!.stable.cases[39]!.between;
  // Binary64 0.1 is just above one tenth, even though multiplying by 100 gives exactly 10.
  range.gain_range_J_m2 = [-0.1, 0.1];
  expect(experiments(altered)).toContain('<span data-span>−0.11 to +0.11</span>');
  range.last_use = "positive";
  expect(() => experiments(altered)).toThrow("Recheck the heat scale and sign");
});

test("the probe planner rejects mismatched grids and cannot see third-contact temperatures", () => {
  const path = data.foam.path;
  const records = notebook(path).toString().split("\n");
  const fine = JSON.parse(records[4]!);
  const render = () => experimentData((file) => file === path
    ? Buffer.from([...records.slice(0, 4), JSON.stringify(fine)].join("\n")) : notebook(file));
  fine.cases[49].contacts[2].trace[1].probe_center_K += 100;
  expect(render().foam.plans).toEqual(data.foam.plans);
  fine.admitted = true;
  expect(render).toThrow("expected unadmitted simulations");
  fine.admitted = false;
  const original = fine.uniform[1].contacts[0].rest_s;
  fine.uniform[1].contacts[0].rest_s = original - 1;
  expect(render).toThrow("misaligned probe sampling times");
  fine.uniform[1].contacts[0].rest_s = original;
  const hot = fine.base_test.hot_K;
  fine.base_test.hot_K = hot + 1;
  expect(render).toThrow("grid refinement changed the physical test");
  fine.base_test.hot_K = hot;
  fine.cases[49].interface_m2K_W += 0.1;
  expect(render).toThrow("unaligned surface or control");
}, 20_000);

test("the coating scatter excludes pooled controls and keeps every interrupted layered case", () => {
  const text = notebook("coating-mechanics/RESULTS.md").toString();
  for (const s of data.coatings) {
    expect(text).toContain(`| ${s.total} | ${s.points.length} | ${s.retained} | ${(s.bestSkin * 100).toFixed(1)}% | ${s.both} |`);
    expect(s.points.some((p) => p.body >= 0.1 && p.skin >= 0.5)).toBeFalse();
  }
});

test("solvent and resolution sensitivities remain traceable to the post-reveal calculations", () => {
  expect(report("ROUTE_ORDER.md")).toContain("| **190** | **65** | **36** | **49** | **6** |");
  expect(report("ROUTE_OFFSETS.md")).toContain("1.385022 J/mol");
  expect(html).toContain("1.385 J/mol");
  const heat = report("ROUTE_HEAT_PANEL.md");
  for (const value of ["−471.83", "+541.29", "−0.210487", "−0.289513", "+0.500000"]) {
    expect(heat).toContain(value);
    expect(html).toContain(value);
  }
  for (const r of data.pressure.precision)
    expect(report(data.pressure.source)).toContain(`| ${r.density} | ${r.capacity} | ${r.separated} |`);
  expect(html).not.toMatch(/data-verdict|data-trial/);
});
