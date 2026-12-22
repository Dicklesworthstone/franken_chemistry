import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { FOAM_PATH, foamDecision } from "./foam-decision";
import { blob, origin } from "./layout";
import { researchShare } from "./site-assets";

const read = (path: string) => readFileSync(resolve(import.meta.dir, "../..", path));
const chart = "docs/delivery/FW-73/decision.html";
const grid = "docs/delivery/FW-77/touch_grid.json";
const offline = read(chart).toString();
const page = foamDecision(researchShare());

test("the J-A comparison links back to the probe study and names its sources and limits", () => {
  expect(page).toContain('href="/research/measurements/#foam"');
  expect(page).toContain('<link rel="canonical" href="' + origin + FOAM_PATH + '">');
  expect(page).toContain("J-A / Estimated · no admission");
  expect(page).toContain("Touching the target leaves recharge uncertain.");
  expect(page).toContain("No material, product or safety approval.");
  for (const file of [chart, grid, "docs/delivery/FW-73/scenario.toml", "docs/delivery/FW-73/ACCURACY.md"])
    expect(page).toContain('href="' + blob(file) + '"');
  expect(page).toContain("https://doi.org/10.3390/ma11101896");
  expect(page).toContain("https://creativecommons.org/licenses/by/4.0/");
});

test("the site preserves the offline CSP, data and calculator code byte for byte", () => {
  const scripts = (s: string) => s.match(/<script\b[\s\S]*?<\/script>/g) ?? [];
  const csp = (s: string) => s.match(/<meta http-equiv="Content-Security-Policy"[^>]*>/g);
  expect(csp(page)).toHaveLength(1);
  expect(csp(page)).toEqual(csp(offline));
  expect(scripts(page)).toHaveLength(2);
  expect(scripts(page)).toEqual(scripts(offline));
  expect(scripts(page)[0]).toBe('<script id="data" type="application/json">\n' + read(grid).toString() + "</script>");
});

test("changed code, missing limits, grant injection and stale grid inputs stop the build", () => {
  const change = (target: string, from: string, to: string) => () =>
    foamDecision(researchShare(), path => {
      const bytes = read(path);
      if (path !== target) return bytes;
      const edited = bytes.toString().replace(from, to);
      if (edited === bytes.toString()) throw Error("Missing test anchor");
      return Buffer.from(edited);
    });
  expect(change(chart, "if(low>0)", "if(low>=0)")).toThrow("Unreviewed cooling chart");
  expect(change(chart, "No material, product or safety approval.", "")).toThrow("Unreviewed cooling chart");
  expect(change(chart, '"allowance": 0.048', '"allowance": 0')).toThrow("grid disagree");
  expect(change(grid, '"grants": []', '"grants": [{}]')).toThrow("Unreviewed cooling grid");
  expect(change("docs/delivery/FW-73/scenario.toml", "0.025", "0.050")).toThrow("Stale cooling grid input");
  expect(change("docs/delivery/BD-554/slab.py", "\n", "\n\n")).toThrow("Stale cooling grid input");
});
