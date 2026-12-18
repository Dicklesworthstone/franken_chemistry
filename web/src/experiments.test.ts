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
