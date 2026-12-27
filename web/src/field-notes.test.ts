import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import screen from "../../docs/delivery/BD-554/isotope/formate-screen.json";
import { fieldNotes, researchData, researchLink } from "./field-notes";
import { repo } from "./layout";
import { readNotebookRecord } from "./notebook";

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

test("chain-length melting summary keeps failed odd-acid scores and excluded family decline", () => {
  const { bradley, webbook } = JSON.parse(readNotebookRecord("thermal-memory/extension/transfer-checks.json").toString()).series;
  for (const collection of [bradley, webbook]) {
    expect([collection.alkane.passes, collection.alkane.scores.damped.within_3K, collection.alkane.scores.damped.n]).toEqual([true, 11, 11]);
    expect([collection.alcohol.passes, collection.alcohol.scores.damped.within_3K, collection.alcohol.scores.damped.n]).toEqual([true, 4, 4]);
    expect(collection.acid.passes).toBeFalse();
    expect(collection.acid.scores.damped.mae_K).toBeGreaterThan(collection.acid.scores.linear.mae_K);
  }
  expect([bradley.acid.scores.damped.within_3K, bradley.acid.scores.damped.n, bradley.acid.scores.damped.mae_K.toFixed(2)]).toEqual([3, 4, "2.26"]);
  expect([webbook.acid.scores.damped.within_3K, webbook.acid.scores.damped.n, webbook.acid.scores.damped.mae_K.toFixed(2)]).toEqual([2, 4, "4.12"]);
  expect(source("docs/lab-notebook/thermal-memory/extension/TRANSFER.md")).toContain("The calculator now declines odd-acid predictions.");
  expect(html).toContain("Odd-chain acids failed both screens (3/4 on Bradley at 2.26 K mean error, 2/4 on WebBook at 4.12 K, trailing a straight line in both), so the calculator declines odd-chain acid predictions.");

  const run = (inputs: object) => Bun.spawnSync(["python3", "-IB", "-Werror", "docs/delivery/BD-554/thermal.py", "-"], {
    cwd: root, stdin: Buffer.from(JSON.stringify({ operation: "melting", inputs })),
  });
  const refused = run({ smiles: "CCCCCCC(=O)O", references_K: { "CCCCCCCCC(=O)O": 285.5, "CCCCCCCCCCCCC(=O)O": 314.7 }, exploratory: true });
  expect(refused.exitCode).toBe(2);
  expect(JSON.parse(refused.stdout.toString()).cause).toBe("odd acids failed the held-out melting comparison");
  const control = run({ smiles: "CCCCCCCO", references_K: { CCCCCCCCCO: 268.2, CCCCCCCCCCCCCO: 304.0 }, exploratory: true });
  expect(control.exitCode, control.stderr.toString()).toBe(0);
  const parsed = JSON.parse(control.stdout.toString());
  expect([parsed.colour, parsed.admitted, parsed.grants]).toEqual(["Estimated", false, []]);
  expect(Number.isFinite(parsed.tm_K)).toBeTrue();
});

test("triglyceride, wax and pressure-heat-capacity summaries retain subgroup misses and pure controls", () => {
  const triesters = source("docs/delivery/BD-554/TRIESTERS.md");
  expect(triesters).toContain("| **Primary, two references** | **1.957** | **87** |");
  expect(triesters).toContain("38/54 on triolein, below 75%. It hit 49/55 on trilaurin.");
  expect(triesters).toContain("The alternative hit 43/54 and 53/55.");
  expect(triesters).toContain("UNIFAC on 98/109");
  expect(87 / 109 >= 0.75 && 38 / 54 < 0.75 && 49 / 55 >= 0.75).toBeTrue();
  expect(html).toContain("primary ideal model got 87/109 temperatures within 3 K overall but missed the 75% bar on triolein (38/54 against 49/55 on trilaurin). UNIFAC reached 96/109 (43/54 and 53/55) but missed 11 crystal identities.");

  const lipid = source("docs/delivery/BD-554/LIPID.md");
  expect(lipid).toContain("| **Primary, both in toluene** | **13** | **17.70** | **2.25** | **0 → 9** |");
  expect(lipid).toContain("required at least 11 of 13 within 3 K");
  expect(html).toContain("wax transfer missed its target (9/13 in toluene, needing 11)");

  const bath = source("docs/delivery/BD-554/BATH.md");
  expect(bath).toContain("| Second, pure Cp changes plus excess volume | **25/27** | 0.353 | 22 |");
  expect(bath).toContain("| Second, pure Cp changes alone | 24/27 | 0.603 | 24 |");
  expect(bath).toContain("| Second, full density response | 0/27 | 3.515 | 27 |");
  expect(bath).toContain("| Pure Cp changes plus excess volume | **11/27** | 1.952 | **15/27** | 1.106 |");
  expect(bath).toContain("| Pure Cp changes alone | 12/27 | 1.794 | 15/27 | 1.165 |");
  const contrasts = [
    ["20/21", 21, 0.3383, 0.3132],
    ["13/18", 18, 0.7484, 0.6799],
    ["16/18", 18, 0.3962, 0.3951],
  ] as const;
  expect(contrasts.reduce((sum, row) => sum + row[1], 0)).toBe(57);
  for (const [hits, , densityMae, zeroMae] of contrasts) {
    expect(bath).toContain(`| ${hits} |`);
    expect(bath).toContain(`| ${densityMae.toFixed(4)} | ${zeroMae.toFixed(4)} |`);
    expect(zeroMae).toBeLessThan(densityMae);
  }
  expect(html).toContain("got 25/27 on another panel, where pure changes alone already got 24/27 (full density got 0/27)");
  expect(html).toContain("failed at both temperatures (11/27 and 15/27; sources disagree about which hydrocarbon was present), and on 57 pure-shift-free contrasts zero curvature beat density on mean error in all three panels.");
});
