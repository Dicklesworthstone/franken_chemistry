import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import screen from "../../docs/delivery/BD-554/isotope/formate-screen.json";
import { fieldNotes, researchData, researchLink } from "./field-notes";
import { repo } from "./layout";

const root = join(import.meta.dir, "../..");
const source = (path: string) => readFileSync(join(root, path), "utf8");
const html = fieldNotes();

test("the drawn probe follows its computed geometry and marks the acetate carbonyl", () => {
  const {symbols, bonds, bohr, acetylCarbon} = researchData.isotope.geometry;
  expect(symbols.split("").sort().join("")).toBe("CCCCCHHHHHHHHOOOO");
  expect(bohr).toHaveLength(symbols.length);
  // Check all pairs, including missing edges, against nearest-neighbor distances in bohr.
  for (const [i, xyz] of bohr.entries()) {
    for (const [j, other] of bohr.entries()) {
      if (i >= j) continue;
      const distance = Math.hypot(...xyz.map((x, axis) => x - other[axis]!));
      const cutoff = symbols[i] === "H" || symbols[j] === "H" ? 2.4 : 3.2;
      expect(bonds.some(([a,b]) => a === i && b === j)).toBe(distance < cutoff);
    }
  }
  const neighbors = (i: number) => bonds.flatMap(([a,b]) => a === i ? [b] : b === i ? [a] : []);
  const attached = neighbors(acetylCarbon);
  expect(attached.map(i => symbols[i]).sort().join("")).toBe("COO");
  const methyl = attached.find(i => symbols[i] === "C")!;
  expect(neighbors(methyl).filter(i => symbols[i] === "H")).toHaveLength(3);
});

test("isotope placements retain both starts and the alternative calculation that reversed a decision", () => {
  const report = source(researchData.isotope.source).replaceAll("**", "");
  for (const {label, gap, gradient} of researchData.isotope.sites) {
    const [a, b, c, d] = [...gap, ...gradient].map(x => x.toFixed(2));
    expect(report).toContain(`| ${label} | ${a} | ${b} | ${c} / ${d} |`);
    expect(html).toContain(`${c} / ${d} cm⁻¹`);
  }
  expect(screen.selected).toBeNull();
  expect(screen.candidates).toHaveLength(2);
  const [ketone, formate] = screen.candidates;
  if (!ketone || !formate) throw Error("Missing carbonyl comparison");
  expect(formate.minimum_gap_cm).toBeGreaterThan(ketone.minimum_gap_cm);
  expect(formate.minimum_responsive_gap_cm).toBeLessThan(ketone.minimum_responsive_gap_cm);
  for (const {minimum_gap_cm, minimum_responsive_gap_cm} of screen.candidates) {
    expect(html).toContain(minimum_gap_cm.toFixed(2));
    expect(html).toContain(minimum_responsive_gap_cm.toFixed(2));
  }
});

test("gas chart retains the published rows including repeats, controls and failed studies", () => {
  const { rows, source: path } = researchData.gas;
  const scores = source(path).split("\n").filter(line => line.startsWith("| ["));
  expect(scores.length).toBe(rows.length);
  for (const property of ["Sound", "Density"]) {
    const count = rows.reduce((sum, row) => sum + (row[0] === property ? row[3] : 0), 0);
    expect(html).toContain(property === "Sound" ? `${count} published sound speeds` : `${count} density readings`);
  }
  const passes = [];
  for (const [i, [property, mixture, hits, total, model, ideal]] of rows.entries()) {
    expect(scores[i]).toContain(`| ${hits}/${total} | ${model.toFixed(3)}% | ${ideal.toFixed(3)}% |`);
    expect(html).toContain(`${hits}/${total}</td>`);
    if (hits / total >= .90 && model <= 1 && model < ideal) passes.push([property, mixture]);
  }
  expect(passes).toEqual([["Sound", "Ar + CO₂"]]);
});

test("both gas paths share a center and keep their model spans separate from the masked scores", () => {
  const { meter, source: path } = researchData.gas;
  const report = source(path);
  const row = (blend: typeof meter.center | typeof meter.paths[number]["lower" | "higher"]) => {
    const { co2, he, ar, speed, density } = blend;
    expect(co2 + he + ar).toBeCloseTo(100, 4);
    expect(report).toContain(`| ${co2.toFixed(5)} | ${he.toFixed(5)} | ${ar.toFixed(5)} | ${speed.toFixed(2)} | ${density.toFixed(5)} |`);
    expect(html).toContain(`${speed.toFixed(2)}</td><td>${density.toFixed(5)}`);
  };
  row(meter.center);
  expect(meter.paths).toHaveLength(2);
  for (const { lower, higher, hold, vary, minSpan, pr, heos } of meter.paths) {
    row(lower);
    row(higher);
    for (const gas of ["he", "ar", "co2"] as const)
      expect(Math.abs((lower[gas] + higher[gas]) / 2 - meter.center[gas])).toBeLessThanOrEqual(0.000011);
    expect(report).toContain(`| Hold ${hold}, ${vary} span | ${pr.span.toFixed(3)}% | ${heos.span.toFixed(3)}% | ≥${minSpan}% |`);
    expect(report).toContain(`| Maximum ${hold} drift | ${pr.drift.toFixed(hold === "speed" ? 3 : 4)}% | ${heos.drift.toFixed(3)}% | ≤${meter.maxDrift.toFixed(2)}% |`);
    // Temperatures and compositions stay fixed. Allow for the published rounding of the readings.
    const span = 100 * Math.abs(lower[vary] - higher[vary]) / meter.center[vary];
    expect(Math.abs(span - pr.span)).toBeLessThan(0.004);
    for (const estimate of [pr, heos]) {
      expect(estimate.span).toBeGreaterThanOrEqual(minSpan);
      expect(estimate.drift).toBeLessThanOrEqual(meter.maxDrift);
    }
  }
  for (const sample of meter.stress) {
    const formatted = sample.largest_sampled_drift_pct.toFixed(3) + "%";
    expect(report).toContain(`±${sample.error_mole_percentage_points.toFixed(2)}`);
    expect(report).toContain(formatted);
    expect(html).toContain(formatted);
  }
});

test("only the off-ratio test separates the deposits at 73 °C", () => {
  const { rows, source: path } = researchData.melting;
  const report = source(path);
  for (const {split, withAcid, without} of rows) {
    for (const [a, b] of [withAcid, without]) {
      const pair = [a, b].map(n => n.toFixed(2));
      expect(report).toContain(pair.join(split === "Nominal" ? " and " : "–") + " °C");
      expect(html).toContain(pair.join(" / ") + " °C");
    }
    expect(Math.max(...withAcid)).toBeLessThan(73);
  }
  expect(Math.min(...rows[0].without)).toBeGreaterThan(73);
  expect(Math.max(...rows[1].without)).toBeLessThan(73);
});

test("research notes have their own search entry and no archive verdict or trial", () => {
  expect(researchLink()).toContain('href="/research/"');
  expect(html).toContain("data-pagefind-body");
  expect(html).not.toContain("data-verdict");
  expect(html).not.toContain("data-trial");
  expect(existsSync(join(import.meta.dir, "notebook/cards/research.json"))).toBeFalse();
  for (const [, url] of html.matchAll(/href="([^"]+)"/g)) {
    if (!url?.startsWith(repo + "/blob/main/")) continue;
    const path = url.slice((repo + "/blob/main/").length).split("#")[0];
    if (!path) throw Error(`Missing source path in ${url}`);
    expect(existsSync(join(root, path))).toBeTrue();
  }
});
