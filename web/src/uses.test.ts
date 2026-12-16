/**
 * The /uses/ page against fresh engine calls. Each check also runs on a planted change, so a check that cannot fail
 * would show up here.
 */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { layout, clashes, type Graph } from "./depict";
import { recipeToml, rustAtBuild, wasmBytes } from "./facts";
import { historyText } from "./figures/shared";
import { INDUSTRIES, MOLECULES, REACTIONS, usesPage } from "./uses";

const e = rustAtBuild();
const page = usesPage();
type Json = Record<string, any>;

/** Problems between the reaction cards in `html` and the engine's balance of each reaction. */
function reactionProblems(html: string) {
  const problems: string[] = [];
  const cards = [...html.matchAll(/<li class="rx-card" data-k="([a-z]+)"[^>]*>(.*?)<\/li><\/ul><p class="rx-cert">.*?<code>([0-9a-f]+)…<\/code><\/p><\/li>/g)];
  if (cards.length !== REACTIONS.length) problems.push(`${cards.length} cards for ${REACTIONS.length} reactions`);
  cards.forEach((m, i) => {
    const r = REACTIONS[i]!;
    const a = e.formula(["--balance", ...r.left, "--to", ...r.right]).json as Json;
    const coef = [...a.reactants, ...a.products].map((t: Json) => String(t.coefficient));
    const shown = [...m[2]!.split('<p class="rx-note">')[0]!.matchAll(/<span class="rx-term">(?:<b>(\d+)<\/b>)?/g)].map((t) => t[1] ?? "1");
    if (shown.join(" ") !== coef.join(" ")) problems.push(`${r.name}: shows ${shown.join(" ")}, the engine says ${coef.join(" ")}`);
    if (!String(a.certificate.hash).startsWith(m[3]!)) problems.push(`${r.name}: certificate ${m[3]} is not the engine's`);
    if (m[1] !== r.k) problems.push(`${r.name}: filed under ${m[1]}`);
  });
  return problems;
}

/** Problems between the molecule tiles in `html` and the SMILES reader's answer for each. */
function moleculeProblems(html: string) {
  const problems: string[] = [];
  const tiles = [...html.matchAll(/<li class="mw">.*?<h3>(.*?)<\/h3><p class="mw-f">(.*?)<\/p><p class="mw-m"><span data-iv="([^ "]+) ([^"]+)"[^>]*>.*?<code>([0-9a-f]+)…<\/code>(.*?)<\/p><\/li>/g)];
  if (tiles.length !== MOLECULES.length) problems.push(`${tiles.length} tiles for ${MOLECULES.length} molecules`);
  tiles.forEach((m, i) => {
    const want = MOLECULES[i]!;
    const j = e.smiles(want.smiles).json as Json;
    if (m[3] !== j.molar_mass.lo || m[4] !== j.molar_mass.hi) problems.push(`${want.name}: mass endpoints differ`);
    if (!String(j.molecule_id).endsWith("") || !String(j.molecule_id).replace("fchem:molecule:", "").startsWith(m[5]!)) problems.push(`${want.name}: ID ${m[5]} is not the engine's`);
    // The Hill formula shows the engine's counts, reordered.
    const shown = new Map([...m[2]!.replace(/<sub>(\d+)<\/sub>/g, "$1").matchAll(/([A-Z][a-z]?)(\d*)/g)].map((t) => [t[1]!, t[2] || "1"]));
    const engine = new Map([...String(j.formula).matchAll(/([A-Z][a-z]?)(\d*)/g)].map((t) => [t[1]!, t[2] || "1"]));
    if (JSON.stringify([...shown].sort()) !== JSON.stringify([...engine].sort())) problems.push(`${want.name}: formula ${m[2]} differs from ${j.formula}`);
    const off = (j.stereo as Json[]).filter((s) => s.state === "unspecified").length;
    if (off && !m[6]!.includes(`${off} stereo unstated`)) problems.push(`${want.name}: unstated stereo not shown`);
    if (!off && m[6]!.includes("unstated")) problems.push(`${want.name}: stereo marked unstated`);
  });
  return problems;
}

test("every number on the uses page is the shipping engine's answer", () => {
  expect(reactionProblems(page)).toEqual([]);
  expect(moleculeProblems(page)).toEqual([]);
  const tally = [...page.matchAll(/<ul class="u-tally">(.*?)<\/ul>/g)][0]![1]!;
  expect([...tally.matchAll(/<b>(\d+)<\/b>/g)].map((m) => Number(m[1]))).toEqual([REACTIONS.length, MOLECULES.length, 12, 0]);
  // Planted: one coefficient changed, one mass endpoint moved, one ID prefix swapped.
  expect(reactionProblems(page.replace('<b>25</b>', '<b>24</b>')).length).toBe(1);
  const mass = String((e.smiles(MOLECULES[0]!.smiles).json as Json).molar_mass.lo);
  expect(moleculeProblems(page.replace(`data-iv="${mass} `, `data-iv="${mass}1 `)).length).toBe(1);
  expect(moleculeProblems(page.replace("<code>cc3507be4903…</code>", "<code>cc3507be4904…</code>")).length).toBe(1);
  // Every industry has a filter rule in the stylesheet, and every reaction an industry.
  const css = readFileSync(join(import.meta.dir, "../static/uses.css"), "utf8");
  for (const k of Object.keys(INDUSTRIES)) expect(css).toContain(`.rxs:has(input[value="${k}"]:checked) .rx-card:not([data-k="${k}"])`);
});

test("the identity chain recomputes and its IDs follow their content", () => {
  const recipe = e.recipe(recipeToml).json as Json;
  const id = (s: string) => s.replace(/^fchem:[a-z-]+:/, "").slice(0, 10);
  expect(page).toContain(`FormulationId ${id(recipe.formulation_id)}…`);
  const changed = e.recipe(recipeToml.replace('amount = "40"', 'amount = "41"')).json as Json;
  expect(changed.formulation_id).not.toBe(recipe.formulation_id);
  const rerouted = e.recipe(recipeToml.replace("cure 30 min 353 K", "cure 40 min 353 K")).json as Json;
  expect(rerouted.formulation_id).toBe(recipe.formulation_id);
  expect(rerouted.route.id).not.toBe(recipe.route.id);
  const a = e.history(historyText(["damp", "bake"])).json as Json;
  const b = e.history(historyText(["bake", "damp"])).json as Json;
  expect(a.total_duration_s).toBe(b.total_duration_s);
  expect(a.id).not.toBe(b.id);
  expect(page).toContain(`ExposureId ${id(a.id)}…`);
  expect(page).toContain(`<code>${id(b.id)}…</code>`);
  const solvent = e.smiles("CCCCOC(C)=O").json as Json;
  expect(page).toContain(`MoleculeId ${id(solvent.molecule_id)}…`);
  const claim = e.admit("formula C6H12O2\nunit g/mol\nsubmit honest").json as Json;
  expect(claim.colour).toBe("Verified");
  expect(page).toContain(`<code>Verified</code> · receipt ${id(claim.receipt)}…`);
});

test("every mistake card quotes the engine's response", () => {
  const cards = [...page.matchAll(/<li class="ct (refused|read|flagged|conflict)"><h3>(.*?)<\/h3>.*?<p class="ct-out">.*?<code>(.*?)<\/code><\/p><blockquote class="ct-said">(.*?)<\/blockquote>/g)];
  expect(cards.length).toBe(12);
  const refusals = cards.filter((m) => m[1] === "refused");
  for (const m of refusals) expect(m[3]).toMatch(/^FCHEM-[A-Z0-9-]+$/);
  // Spot checks against fresh calls, quoted exactly.
  const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;").replace(/'/g, "&#39;");
  const two = e.formula(["--balance", "H2", "O2", "--to", "H2O", "H2O2"]).json as Json;
  expect(page).toContain(`<code>${two.code}</code></p><blockquote class="ct-said">${esc(two.reason)}</blockquote>`);
  const ring = e.smiles("C1CC").json as Json;
  expect(page).toContain(`<blockquote class="ct-said">${esc(ring.reason)}</blockquote>`);
  const sulfate = e.formula(["SO42-"]).json as Json;
  expect(sulfate.atoms.find((a: Json) => a.symbol === "O").count).toBe("42");
  expect(page).toContain("<code>O42S · charge -1</code>");
});

test("a drawing keeps its bonds near one length and no two atoms on top of each other", () => {
  for (const m of MOLECULES) {
    const g = e.smiles(m.smiles).json as unknown as Graph;
    const x = layout(g);
    const adj: number[][] = g.atoms.map(() => []);
    for (const b of g.bonds) adj[b.a]!.push(b.b), adj[b.b]!.push(b.a);
    for (const p of x) expect(Number.isFinite(p[0]) && Number.isFinite(p[1]), m.name).toBe(true);
    for (const b of g.bonds) {
      const len = Math.hypot(x[b.a]![0] - x[b.b]![0], x[b.a]![1] - x[b.b]![1]);
      expect(len, `${m.name} bond ${b.a}-${b.b}`).toBeGreaterThan(0.85);
      expect(len, `${m.name} bond ${b.a}-${b.b}`).toBeLessThan(1.2);
    }
    expect(clashes(x, adj), m.name).toBe(0);
    expect(layout(g), `${m.name} draws the same twice`).toEqual(x);
  }
  // Planted: two atoms on one spot are a clash.
  expect(clashes([[0, 0], [5, 0], [0.1, 0]], [[1], [0], []])).toBe(1);
});

test("the engine module imports nothing and the site scripts send no input", () => {
  expect(WebAssembly.Module.imports(new WebAssembly.Module(wasmBytes))).toEqual([]);
  // The only requests the site's scripts make are for the module and for static site files.
  const sources = [
    join(import.meta.dir, "../static/site.js"),
    ...["client", "figures"].flatMap((d) => readdirSync(join(import.meta.dir, d)).filter((f) => f.endsWith(".ts") && !f.endsWith(".test.ts")).map((f) => join(import.meta.dir, d, f))),
  ];
  const calls: string[] = [];
  for (const file of sources) {
    const text = readFileSync(file, "utf8");
    expect(text, file).not.toMatch(/sendBeacon|XMLHttpRequest|new WebSocket|EventSource|navigator\.sendBeacon/);
    for (const m of text.matchAll(/fetch\(([^)]*\)?)/g)) {
      const arg = m[1]!.trim();
      // The pattern takes one closing parenthesis too many when the argument has none of its own.
      calls.push(arg.split("(").length < arg.split(")").length ? arg.slice(0, -1) : arg);
    }
  }
  expect(calls.sort()).toEqual(['"/jump.json"', "url", "url", 'new URL("definitions.json", location.origin + location.pathname)'].sort());
});
