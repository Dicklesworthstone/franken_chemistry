/**
 * The /uses/ page against fresh engine calls. Each check also runs on a planted change, so a check that cannot fail
 * would show up here.
 */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
import { gzipSync } from "fflate";
import { checkClaims, checkUses, landingPage, usesLanding } from "./claims";
import { layout, clashes, type Graph } from "./depict";
import { codes, recipeToml, rustAtBuild, wasmBytes } from "./facts";
import { ask, PRESETS } from "./figures/console-view";
import { historyText } from "./figures/shared";
import { balanced, CHARGE, fhtml, hill, INDUSTRIES, MOLECULES, REACTIONS, usesPage } from "./uses";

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
    if (!String(j.molecule_id).replace(/^fchem:[a-z-]+:/, "").startsWith(m[5]!)) problems.push(`${want.name}: ID ${m[5]} is not the engine's`);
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

test("a formula keeps its counts, labels and charge when it is put in Hill order", () => {
  // A display helper must never silently drop grouping, multipliers or separators.
  expect(hill("Mg(OH)2")).toBe("Mg(OH)2");
  expect(hill("CuSO4·5H2O")).toBe("CuSO4·5H2O");
  const cases: [string, string, string][] = [
    ["CC(=O)[O-]", "C2H3O2-", "C<sub>2</sub>H<sub>3</sub>O<sub>2</sub><sup>−</sup>"],
    ["[O-]S(=O)(=O)[O-]", "O4S-2", "O<sub>4</sub>S<sup>2−</sup>"],
    ["[NH4+]", "H4N+", "H<sub>4</sub>N<sup>+</sup>"],
    ["[13CH4]", "[13]CH4", "<sup>13</sup>CH<sub>4</sub>"],
    ["C[13CH2]C", "C2[13]CH8", "C<sub>2</sub><sup>13</sup>CH<sub>8</sub>"],
    ["CC(=O)[O-].[Na+]", "C2H3NaO2", "C<sub>2</sub>H<sub>3</sub>NaO<sub>2</sub>"],
  ];
  for (const [smiles, want, html] of cases) {
    const formula = hill(String((e.smiles(smiles).json as Json).formula));
    expect(formula, smiles).toBe(want);
    expect(fhtml(formula), smiles).toBe(html);
  }
});

test("each ledger recounts atoms and net charge on both sides", () => {
  const titration = balanced(e, REACTIONS.find((r) => r.name === "Dichromate titration")!);
  expect(titration.ledger).toContainEqual([CHARGE, 24n]);
  // Ions whose charges cancel on one side balance against a neutral product, with no charge row.
  const salt = balanced(e, { name: "salt", left: ["Na+1", "Cl-1"], right: ["NaCl"] });
  expect(salt.coef).toEqual(["1", "1", "1"]);
  expect(salt.ledger.map(([k]) => k).sort()).toEqual(["Cl", "Na"]);
  // Rows in Hill order, each isotope label after its element, net charge last.
  const rows = (r: { name: string; left: string[]; right: string[] }) => balanced(e, r).ledger.map(([k]) => k);
  expect(titration.ledger.map(([k]) => k)).toEqual(["Cr", "Fe", "H", "O", CHARGE]);
  expect(rows(REACTIONS[0]!)).toEqual(["C", "H", "N", "O"]);
  expect(rows(REACTIONS.find((r) => r.name === "Haber-Bosch ammonia")!)).toEqual(["H", "N"]);
  expect(rows({ name: "labelled propane", left: ["C2[13]CH8", "O2"], right: ["CO2", "[13]CO2", "H2O"] })).toEqual(["C", "[13]C", "H", "O"]);
  // The corrected cement reaction is shown as the engine balanced it.
  expect(page).toContain("it balances: 2&nbsp;Ca<sub>3</sub>SiO<sub>5</sub> + 7&nbsp;H<sub>2</sub>O → Ca<sub>3</sub>Si<sub>2</sub>O<sub>7</sub>·4H<sub>2</sub>O + 3&nbsp;Ca(OH)<sub>2</sub>.");
  // Planted: a reaction the engine refuses is not drawn.
  expect(() => balanced(e, { name: "planted", left: ["C9H6N2O2", "H2O"], right: ["C7H10N2"] })).toThrow("did not balance");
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

test("every mistake card shows the engine's response", () => {
  const cards = [...page.matchAll(/<li class="ct ct-(refused|read|flagged|conflict)"><h3>(.*?)<\/h3>.*?<p class="ct-out">.*?<code>(.*?)<\/code><\/p><blockquote class="ct-said">(.*?)<\/blockquote>/g)];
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
  // Paste the exact correction on each card into the same console a reader uses.
  for (const [input, symbol, count, isotope, charge] of [
    ["SO42-", "O", "4", null, "-2"], ["D2O", "H", "2", 2, "0"],
  ] as const) {
    const card = page.split("</li>").find(part => part.includes('<code>' + input + '</code>'));
    const correction = card?.match(/class="ct-fix">.*?<code>([^<]+)<\/code>/)?.[1];
    expect(correction, input).toBeDefined();
    const response = ask(e, correction!);
    expect(response.kind).toBe("formula");
    expect(response.ok).toBe(true);
    expect(response.json?.charge).toBe(charge);
    expect(response.json?.atoms).toContainEqual({ symbol, count, isotope });
  }
});

test("no class on the page picks up styles written for another page", () => {
  // The page loads the home and site stylesheets for these shared parts. Any other class of the page that those
  // sheets name is a clash: .read, the home page's reading tiles, once restyled a mistake card.
  const shared = new Set([
    "btn", "cs", "computed", "measured", "refused", "verified", "cta", "d1", "d2", "g", "go", "joint", "on", "kick",
    "lattice", "lede", "libcta", "micro", "sr", "wrap", "sec-head", "wide", "pill",
    // Named only together with .tagged there, which this page never uses.
    "example", "live",
  ]);
  const sheets = ["home.css", "site.css"].map((f) => readFileSync(join(import.meta.dir, "../static", f), "utf8").replace(/\/\*[\s\S]*?\*\//g, ""));
  const styled = new Set(sheets.flatMap((css) => [...css.matchAll(/([^{}]+)\{/g)].flatMap((m) => [...m[1]!.matchAll(/\.([A-Za-z][\w-]*)/g)].map((c) => c[1]!))));
  const clashes = (html: string) =>
    [...new Set([...html.matchAll(/class="([^"]+)"/g)].flatMap((m) => m[1]!.split(/\s+/)))].filter((c) => styled.has(c) && !shared.has(c)).sort();
  expect(clashes(page)).toEqual([]);
  // Planted: a mistake card named like the home page's reading tiles.
  expect(clashes(page.replace('class="ct ct-read"', 'class="ct read"'))).toEqual(["read"]);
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

test("the molecule wall keeps reviewed hydrogen labels across symmetric layout ties", () => {
  // Urea's three outer atoms have no preferred principal axis. Its first
  // nitrogen belongs on the left, with the hydrogens pointing outwards.
  const urea = e.smiles("NC(=O)N").json as unknown as Graph;
  const [first, centre] = layout(urea);
  expect(first![0]).toBeLessThan(centre![0]);
  expect(first![1]).toBeCloseTo(centre![1], 10);

  const html = "<main>" + usesLanding() + "</main>";
  const drawings = html.match(/<svg class="skel".*?<\/svg>/g) ?? [];
  expect(drawings).toHaveLength(MOLECULES.length);
  for (const svg of drawings) expect(svg).not.toMatch(/(?:[" ])-0\.0[" ]/);
  checkUses(html);
  // Reversing the label leaves the formula and ID intact but changes the
  // reviewed figure. Publication must still notice the difference.
  const altered = html.replace(">NH₂</text>", ">H₂N</text>");
  expect(altered).not.toBe(html);
  expect(() => checkUses(altered)).toThrow("/uses/#wall");
});

test("the refusal inventory and the browser example each have their own evidence", () => {
  expect(page).toContain("refusal codes in Rust");
  const preset = PRESETS.find(p => p.label === "Two reactions in one")!;
  expect(page).toContain(`Try “${preset.label}”`);
  const response = ask(e, preset.input);
  expect(response.ok).toBeFalse();
  const refusal = response.json!;
  expect(refusal.code).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
  expect(codes.has(refusal.code)).toBeTrue();
  expect(response.html).toContain(refusal.code);
  expect(response.html).toContain(refusal.next_actions[0]);
  const html = "<main>" + usesLanding() + "</main>";
  expect(() => checkUses(html.replace("refusal codes in Rust", "refusal codes in the browser"))).toThrow("/uses/#company");
});

test("the reviewed size is the gzip size of the downloadable module on both pages", () => {
  const packed = gzipSync(wasmBytes, { level: 6, mtime: 0 });
  expect(gunzipSync(packed).equals(wasmBytes)).toBeTrue();
  const size = Math.round(packed.length / 1024) + " KiB";
  const home = "<main>" + landingPage() + "</main>";
  const company = "<main>" + usesLanding() + "</main>";
  expect(home).toContain(size + "</b><strong>compressed module");
  expect(company).toContain(size + " compressed with gzip");
  expect(() => checkClaims(home.replace(size, "9" + size))).toThrow("/#stats");
  expect(() => checkUses(company.replace(size, "9" + size))).toThrow("/uses/#company");
}, 20000);

test("the engine module imports nothing and the site scripts send no input", () => {
  expect(WebAssembly.Module.imports(new WebAssembly.Module(wasmBytes))).toEqual([]);
  const site = join(import.meta.dir, "../static/site.js");
  const loader = join(import.meta.dir, "figures/engine.ts");
  const sources = [
    site,
    ...["client", "figures"].flatMap((d) => readdirSync(join(import.meta.dir, d)).filter((f) => f.endsWith(".ts") && !f.endsWith(".test.ts")).map((f) => join(import.meta.dir, d, f))),
  ];
  // A streaming fallback uses the body of the first response. Only the loader
  // can request the module, and the site script may read two static indices.
  const expected = new Map([
    [site, ['"/jump.json"', 'new URL("definitions.json", location.origin + location.pathname)']],
    [loader, ["url"]],
  ]);
  expect(sources).toContain(loader);
  for (const file of sources) {
    const text = readFileSync(file, "utf8");
    expect(text, file).not.toMatch(/sendBeacon|XMLHttpRequest|new WebSocket|EventSource|navigator\.sendBeacon/);
    const calls: string[] = [];
    for (const m of text.matchAll(/\bfetch\s*\(([^)]*\)?)/g)) {
      const arg = m[1]!.trim();
      // The pattern takes one closing parenthesis too many when the argument has none of its own.
      calls.push(arg.split("(").length < arg.split(")").length ? arg.slice(0, -1) : arg);
    }
    expect(calls.sort(), file).toEqual(expected.get(file) ?? []);
  }
});
