import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { experimentData, experiments } from "./experiments";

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
