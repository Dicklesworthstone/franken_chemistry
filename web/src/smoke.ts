/**
 * Drives a running site in Chrome: every figure mounts, the Rust in the page answers and refuses as the CLI does, the
 * notebook filters and opens its reports, search and the palette work, nothing overflows on a phone, and every share
 * card is an image of the size it claims.
 *
 *   bun run smoke                                                     # the local preview
 *   bun run smoke https://frankenchemistry.com                        # a deployment
 *   bun run smoke --release-check --offline-dir <OUT_DIR> --from-repo-review
 *   bun run smoke --release-check --url http://127.0.0.1:8787 --approval <FILE>
 */
import assert from "node:assert/strict";
import { chromium, type Page } from "playwright-core";
import { checkNotebook } from "./check-notebook";
import robot from "../../docs/lab-notebook/contact/robot.json";
import { rustAtBuild } from "./facts";
import { FOAM, foamArgs } from "./figures/shared";
import { checkPage, heroProblems } from "./page-check";
import { runReleaseCheckCli } from "./release-check";

if (process.argv.includes("--release-check")) {
  const code = await runReleaseCheckCli(process.argv.slice(2));
  process.exit(code);
}

const base = new URL(process.argv[2] ?? "http://localhost:8787").origin;
const browser = await chromium.launch({ channel: "chrome", headless: true });
const errors: string[] = [];
const watch = (page: Page) => {
  page.on("pageerror", (e) => errors.push(`${page.url()}: ${e.message}`));
  page.on("response", (r) => {
    if (r.status() >= 400 && !r.url().endsWith("/no-such-page/")) errors.push(`${r.status()} ${r.url()}`);
  });
  return page;
};
const overflow = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
/** FW-69.02 on live values: what the page shows now against the engine answers it carries, and the engine run here. */
const agrees = (html: string, where: string, floor = 1) => {
  const r = checkPage(html, where);
  assert.deepEqual(r.problems, [], `${where} disagrees with the engine`);
  assert(r.intervals + r.verdicts + r.refusals >= floor, `${where}: nothing checked`);
  return r;
};

try {
  const page = watch(await browser.newPage({ baseURL: base, viewport: { width: 1440, height: 900 } }));
  /* Sections far from the window are skipped by content-visibility, and Chrome's innerText is empty there until a
     frame has drawn them, so a figure is brought into view and drawn before it is read, as a reader would see it. */
  const look = async (figure: ReturnType<typeof page.locator>) => {
    await figure.scrollIntoViewIfNeeded();
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  };

  /* The hero: the dose comes from the Rust, and leaving the water out is refused. */
  await page.goto("/");
  await page.locator("#fig-hero[data-ready]").waitFor({ timeout: 20_000 });
  const hero = page.locator("#fig-hero");
  assert.match(await hero.locator("[data-n=iso]").innerText(), /^\d+\.\d–\u2060?\d+\.\d$/);
  // The 3D scene draws, and its pins carry the same dose.
  await hero.locator(".hero-stage[data-live]").waitFor({ timeout: 20_000 });
  assert.match(await hero.locator('[data-pin="iso"] b').innerText(), /^\d+\.\d–\u2060?\d+\.\d g$/);
  // The four receipts carry the calculator's numbers until the recipe is refused.
  assert.deepEqual(
    (await hero.locator(".receipts [data-v]").allInnerTexts()).map((t) => /\d/.test(t)),
    [true, true, true, true],
  );
  // Water equivalents are 20000/90075 and 35000/90075. Each displayed
  // interval must bracket that rational at four decimal places.
  const slide = (name: string, value: string) =>
    hero.locator(`[data-range="${name}"] input`).evaluate((el: HTMLInputElement, v) => {
      el.value = v;
      el.dispatchEvent(new Event("input", { bubbles: true }));
    }, value);
  const engine = rustAtBuild();
  /** The hero now, against the engine run here for the same recipe. */
  const heroAgrees = async (water: number | null, index: number, iso: string) => {
    const html = await hero.evaluate((el) => el.outerHTML);
    assert.deepEqual(heroProblems(html, engine.pu(foamArgs(water, index, iso)), `live hero ${water} g, ${index}, ${iso}`), []);
    agrees(html, "live hero");
  };
  await heroAgrees(FOAM.water, FOAM.index, "tdi");
  await slide("water", "2");
  assert.equal(await hero.locator('.receipts [data-r="1"] [data-v]').innerText(), "0.2220–0.2221");
  await heroAgrees(2, FOAM.index, "tdi");
  await slide("water", "3.5");
  assert.equal(await hero.locator('.receipts [data-r="1"] [data-v]').innerText(), "0.3885–0.3886");
  // Below index 100 the pins are bounds; the numbers behind them are still the engine's.
  await slide("index", "95");
  await heroAgrees(3.5, 95, "tdi");
  await hero.locator("[data-toggle=dry]").click();
  await heroAgrees(null, 95, "tdi");
  assert.equal(await hero.locator("[data-refusal] [data-code]").innerText(), "FCHEM-ID-MISSING-AXIS");
  assert.equal(await hero.getAttribute("data-refused"), "");
  assert.equal(await hero.locator(".receipts li.off").count(), 4);
  assert.deepEqual(await hero.locator(".receipts [data-v]").allTextContents(), ["—", "—", "—", "—"]);
  assert.equal(await hero.locator("[data-iv]").count(), 0);
  assert.equal(await hero.locator(".receipts-head .cs.refused").innerText(), "Refused");
  assert.equal(await hero.locator("[data-n=iso]").textContent(), "—");
  // A different recipe chosen during refusal must not restore the old dose.
  await slide("index", "105");
  await heroAgrees(null, 105, "tdi");
  await hero.locator("[data-toggle=dry]").click();
  assert.equal(await hero.getAttribute("data-refused"), null);
  await heroAgrees(3.5, 105, "tdi");
  assert.equal(await hero.locator(".receipts li.off").count(), 0);
  assert.equal(await hero.locator(".receipts-head .cs.computed").count(), 1);
  await slide("index", "95");
  await hero.locator("[data-seg=iso] button", { hasText: "MDI" }).click();
  assert.equal(await hero.locator("[data-refusal]").isVisible(), false);
  await heroAgrees(3.5, 95, "mdi");
  await slide("index", String(FOAM.index));

  /* Each ladder ends in a proof over rationals. The implementation keeps its own evidence class. */
  const rigor = page.locator("#rigor");
  assert.equal(await rigor.locator(".rg-ladder").count(), 2);
  assert.equal(await rigor.locator(".rg-ladder li.today").count(), 8);
  assert.equal(await rigor.locator(".rg-ladder li.bench").count(), 0);
  assert.deepEqual(await rigor.locator(".rg-ladder li.today [data-rung]").evaluateAll(nodes =>
    nodes.map(n => n.getAttribute("data-rung"))), [
    "certified", "certified", "independent", "lean",
    "consistency", "consistency", "consistency", "lean",
  ]);
  assert.deepEqual(await rigor.locator(".rg-ladder li:last-child a").evaluateAll(nodes =>
    nodes.map(n => n.getAttribute("href"))), [
    "/evidence/#proof-molar-mass-enclosure", "/evidence/#proof-weighing-command-match",
  ]);
  assert.deepEqual(await rigor.locator(".rg-bead").allTextContents(), ["FW-56", "FW-57", "FW-58", "FW-59", "FW-60", "FW-61", "FW-62"]);
  assert.equal(await page.locator('header nav.chapters a[data-spy="rigor"]').count(), 1);
  // Round two: one tile per program FW-63 to FW-70.
  assert.deepEqual(await rigor.locator(".rg-hunt-bead").allTextContents(), ["FW-63", "FW-64", "FW-65", "FW-66", "FW-67", "FW-68", "FW-69", "FW-70"]);

  /* Every figure mounts when it comes on screen, without an error. */
  // Restore a value before this offscreen figure has attached its input listener.
  const wg = page.locator("#fig-weigh");
  await wg.locator('[data-range="water"] input').evaluate((el: HTMLInputElement) => {
    el.value = "61";
    el.dispatchEvent(new Event("input", { bubbles: true }));
  });
  const ids = await page.locator("[data-fig]").evaluateAll((all) => all.map((e) => e.id));
  assert.equal(ids.length, 16);
  for (const id of ids) {
    await page.evaluate((x) => document.getElementById(x)!.scrollIntoView({ block: "center", behavior: "instant" }), id);
    await page.locator(`#${id}[data-ready]`).waitFor({ timeout: 20_000 }).catch(() => {
      throw Error(`${id} did not mount`);
    });
  }

  /* Molecules: four spellings of TDI share one ID, the mirror image of L-alanine does not, and five bonds on a carbon are refused. */
  const mol = page.locator("#fig-molecules");
  await mol.locator(".mol-view[data-live]").waitFor({ timeout: 20_000 });
  assert.equal(await mol.locator(".spell-list li.same").count(), 3);
  await mol.locator("[data-mol=lala]").click();
  await mol.locator(".spell-list li.diff", { hasText: "C[C@H](C(=O)O)N" }).waitFor({ timeout: 5_000 });
  assert.equal(await mol.locator(".spell-list li.same").count(), 2);
  const structure = mol.locator("#mol-input");
  await structure.fill("");
  assert.equal(await mol.locator(".mol-id, .spell-list li, [data-mol][aria-pressed=true]").count(), 0);
  assert.equal(await mol.locator("[data-empty]").isVisible(), true);
  await structure.press("Enter");
  assert.equal(await mol.locator(".refusal-card .rc").textContent(), "FCHEM-IO-SMILES-SYNTAX");
  for (const invalid of [" CCO", "CCO\u00a0"]) {
    await structure.fill(invalid);
    await structure.press("Enter");
    assert.equal(await mol.locator(".refusal-card .rc").textContent(), "FCHEM-IO-SMILES-SYNTAX");
    assert.equal(await mol.locator(".mol-id").count(), 0);
  }
  await structure.fill("*C*");
  await structure.press("Enter");
  assert.equal(await mol.locator(".mol-formula").textContent(), "Formula unavailable");
  await structure.fill("[2H]O[2H]");
  await structure.press("Enter");
  assert.equal(await mol.locator(".mol-formula").textContent(), "[2]H2O");
  assert.match(await mol.locator(".mol-facts").textContent() ?? "", /2 hydrogen/);
  await mol.locator("[data-mol=ala]").click();
  await mol.locator(".mol-facts .warn", { hasText: "unstated" }).waitFor({ timeout: 5_000 });
  await mol.locator("[data-mol=valence]").click();
  await mol.locator(".refusal-card .rc", { hasText: "FCHEM-IO-SMILES-VALENCE" }).waitFor({ timeout: 5_000 });
  await mol.locator("#mol-input").fill("OCC(O)CO");
  await mol.locator("#mol-input").press("Enter");
  await mol.locator(".mol-formula", { hasText: "C3H8O3" }).waitFor({ timeout: 5_000 });

  /* The balancer: permanganate balances with its charges, and an ambiguous pair is refused. */
  const bal = page.locator("#fig-balance");
  await bal.locator("[data-reaction]", { hasText: "Permanganate" }).click();
  await bal.locator(".ledger li.charge", { hasText: /17\s*=\s*17/ }).waitFor({ timeout: 5_000 });
  assert.deepEqual(await bal.locator(".bal-eq .coef").allInnerTexts(), ["", "5", "8", "", "5", "4"]);
  const leftSide = bal.locator("[name=lhs]");
  await leftSide.fill("");
  assert.equal(await bal.locator(".bal-cert, .ledger, [data-reaction][aria-pressed=true]").count(), 0);
  assert.equal(await bal.locator("[data-raw]").textContent(), "");
  await leftSide.press("Enter");
  assert.equal(await bal.locator(".refusal-card .rc").textContent(), "FCHEM-ID-FORMULA-SYNTAX");
  await leftSide.fill("H2,,O2");
  await bal.locator("[name=rhs]").fill("H2O");
  await leftSide.press("Enter");
  assert.equal(await bal.locator(".refusal-card .rc").textContent(), "FCHEM-ID-FORMULA-SYNTAX");
  await leftSide.fill("H9007199254740993");
  await bal.locator("[name=rhs]").fill("H");
  await leftSide.press("Enter");
  assert.deepEqual(await bal.locator(".ledger b").allTextContents(), ["9007199254740993", "9007199254740993"]);
  await leftSide.fill("1/2 H2, 1/4 O2");
  assert.equal(await bal.locator("[data-action]").innerText(), "Check");
  await bal.locator("[name=rhs]").fill("1/2 H2O");
  await leftSide.press("Enter");
  assert.deepEqual(await bal.locator(".ledger b").allTextContents(), ["1", "1", "1/2", "1/2"]);
  assert.match(await bal.locator("[data-raw]").textContent() ?? "", /fchem\.conservation\.v1/);
  await leftSide.fill("2H2 + 2O2");
  await leftSide.press("Enter");
  assert.equal(await bal.locator(".refusal-card .rc").textContent(), "FCHEM-ID-COMPOSITION-UNCLOSED");
  assert.equal(await bal.locator(".bal-cert").count(), 0);
  await leftSide.fill("H2 + 1/0 O2");
  await leftSide.press("Enter");
  assert.match(await bal.locator("[data-out]").innerText(), /positive whole number or fraction/);
  assert.equal(await bal.locator("[data-raw]").textContent(), "");
  await bal.locator("[data-reaction]", { hasText: "Two reactions" }).click();
  assert.equal(await bal.locator("[data-action]").innerText(), "Balance");
  await bal.locator(".refusal-card .rc", { hasText: "FCHEM-ID-COMPOSITION-UNCLOSED" }).waitFor({ timeout: 5_000 });
  await bal.locator("[name=lhs]").fill("C6H12O6 + O2");
  await bal.locator("[name=rhs]").fill("CO2 + H2O");
  await bal.locator("[name=rhs]").press("Enter");
  assert.deepEqual(await bal.locator(".bal-eq .coef").allInnerTexts(), ["", "6", "6", "6"]);

  /* GPC: exact moments on the number basis, a different Mn on the weight basis, and a missing calibration refused. */
  const gpc = page.locator("#fig-gpc");
  await look(gpc);
  const mn = () => gpc.locator('.gpc-read[data-m="mn"] b').innerText();
  const number = await mn();
  assert.match(number, /^\d{1,3}(,\d{3})*/);
  await gpc.locator("[data-seg=basis] button", { hasText: "Weight" }).click();
  assert.notEqual(await mn(), number);
  await gpc.locator("[data-seg=calibration] button", { hasText: "Not stated" }).click();
  await gpc.locator(".refusal-card .rc", { hasText: "FCHEM-IO-MWD-INVALID" }).waitFor({ timeout: 5_000 });
  await gpc.locator("[data-seg=calibration] button", { hasText: "Polystyrene" }).click();
  await gpc.locator("[data-seg=basis] button", { hasText: "Number" }).click();
  assert.equal(await mn(), number);

  /* Exposure histories: the default order and its reverse are two identities; a palindrome is one. */
  const hx = page.locator("#fig-history");
  await look(hx);
  await hx.locator(".hx-row.a .hx-id").waitFor({ timeout: 10_000 });
  assert.notEqual(await hx.locator(".hx-row.a .hx-id").innerText(), await hx.locator(".hx-row.b .hx-id").innerText());
  await hx.locator("[data-clear]").click();
  await hx.locator('[data-add="uv"]').click();
  assert.equal(await hx.locator(".hx-row.a .hx-id").innerText(), await hx.locator(".hx-row.b .hx-id").innerText());
  await hx.locator('[data-add="rest"]').click();
  await hx.locator('[data-add="uv"]').click();
  assert.equal(await hx.locator(".hx-row.a .hx-id").innerText(), await hx.locator(".hx-row.b .hx-id").innerText(), "UV, rest, UV reads the same both ways");
  await hx.locator('[data-add="sebum"]').click();
  assert.notEqual(await hx.locator(".hx-row.a .hx-id").innerText(), await hx.locator(".hx-row.b .hx-id").innerText());

  /* The admission gate: its own interval is Verified with a receipt; wider, narrower, shifted or model-made is denied. */
  const ag = page.locator("#fig-admit");
  assert.equal(await ag.locator('[data-passes="2"]').count(), 1);
  await ag.locator('[data-submit="wide"]').click();
  await ag.locator(".refusal-card .rc", { hasText: "FCHEM-CLM-VERIFIER-DENY" }).waitFor({ timeout: 10_000 });
  assert.equal(await ag.getAttribute("data-denied"), "");
  assert.equal(await ag.locator(".mass-checks").count(), 0);
  for (const forged of ["narrow", "shift", "model"]) {
    await ag.locator(`[data-submit="${forged}"]`).click();
    assert.equal(await ag.locator(".refusal-card .rc").innerText(), "FCHEM-CLM-VERIFIER-DENY", forged);
  }
  await ag.locator('[data-submit="honest"]').click();
  assert.match(await ag.locator(".ag-out .mol-id").first().innerText(), /^fchem:admission-receipt:/);
  await ag.locator('[data-formula="H2O"]').click();
  assert.match(await ag.locator(".ag-value").innerText(), /^18\.01\d+–18\.01\d+/);
  const formulaInput = ag.locator("#ag-formula");
  await formulaInput.fill("[2]H2O");
  assert.equal(await ag.locator(".mass-checks").count(), 0);
  await formulaInput.press("Enter");
  await ag.locator('[data-passes="1"] summary').click();
  assert.match(await ag.locator(".mass-checks").innerText(), /xcheck\/isotope-label/);
  await formulaInput.fill("C02");
  await formulaInput.press("Enter");
  assert.equal(await ag.locator(".refusal-card .rc").innerText(), "FCHEM-ID-FORMULA-SYNTAX");
  assert.equal(await ag.locator(".ag-out .mol-id").count(), 0);
  await formulaInput.fill("CO2");
  await formulaInput.press("Enter");
  assert.match(await ag.locator(".ag-out .mol-id").first().innerText(), /^fchem:admission-receipt:/);
  await formulaInput.fill("");
  assert.equal(await ag.locator(".ag-out .mol-id").count(), 0);
  await formulaInput.press("Enter");
  assert.equal(await ag.locator(".refusal-card .rc").innerText(), "FCHEM-ID-FORMULA-SYNTAX");
  await formulaInput.fill("H2O");
  await formulaInput.press("Enter");
  assert.match(await ag.locator(".ag-value").innerText(), /^18\.01\d+–18\.01\d+/);
  await ag.locator('[data-formula="Xx2O"]').click();
  assert.equal(await ag.locator(".refusal-card .rc").innerText(), "FCHEM-ID-UNKNOWN-ELEMENT");
  const admissionHelp = page.locator("#admit .rg-claims");
  await admissionHelp.locator(":scope > summary").click();
  assert.match(await admissionHelp.innerText(), /match that calculation bit for bit/);
  await admissionHelp.locator("details summary").click();
  assert.match(await admissionHelp.locator('[data-dependency="mass"]').innerText(), /same molar mass code/);
  await admissionHelp.locator(":scope > summary").click();

  /* Batch weighing: the record as written is consistent; one milligram more water passes alone but not together. */
  await look(wg);
  assert.equal(await wg.getAttribute("data-outcome"), "joint", "initial verdict must use the restored 61 mg reading");
  assert.equal(await wg.locator("[data-water-line]").innerText(), "0.061");
  const water = (mg: string) =>
    wg.locator('[data-range="water"] input').evaluate((el: HTMLInputElement, v) => {
      el.value = v;
      el.dispatchEvent(new Event("input", { bubbles: true }));
    }, mg);
  await water("60");
  assert.equal(await wg.locator(".wg-out .cs.verified").count(), 1);
  await water("61");
  assert.equal(await wg.getAttribute("data-outcome"), "joint");
  assert.equal(await wg.locator("[data-water-line]").innerText(), "0.061");
  assert.equal(await wg.locator(".wg-slots li.out").count(), 0);
  assert.deepEqual(await wg.locator(".wg-slots [data-cited] .wg-name").allTextContents(), ["Catalyst", "Water"]);
  const reason = wg.locator(".wg-why");
  assert.match(await reason.innerText(), /scale ≥ 99\/100/);
  assert.match(await reason.innerText(), /scale ≤ 10\/11/);
  const weighingHelp = page.locator("#weigh .rg-claims");
  await weighingHelp.locator(":scope > summary").click();
  assert.match((await weighingHelp.innerText()).replaceAll("\u00a0", " "), /0\.061 g.*no common calibration/);
  assert.equal(await wg.getAttribute("data-outcome"), "joint");
  await weighingHelp.locator(":scope > summary").click();
  await water("78");
  assert.equal(await wg.getAttribute("data-outcome"), "alone");
  assert.equal(await wg.locator(".wg-slots li.out .wg-name").innerText(), "Water");
  assert.equal(await wg.locator(".wg-slots [data-cited] .wg-name").innerText(), "Water");
  assert.match(await reason.innerText(), /scale ≤ 35\/39/);
  await water("60");
  assert.equal(await reason.count(), 0);
  assert.equal(await wg.locator(".wg-slots [data-cited]").count(), 0);
  assert.equal(await wg.getAttribute("data-outcome"), "ok");
  assert.match(await wg.locator(".wg-out").innerText(), /scale 1, offset 0 g/);

  /* The molecule card carries an interval molar mass. */
  await look(mol);
  assert.match(await page.locator("#fig-molecules .mol-mm").innerText(), /^\d+\.\d{4}–\d+\.\d{4} g\/mol/);

  /* The compiler: the recipe is coloured, deleting the water line is refused and marked, and changing the index changes the formulation ID. */
  const cmp = page.locator("#fig-compiler");
  await look(cmp);
  assert.ok((await cmp.locator(".toml .tk-key").count()) > 10, "the recipe has no key colours");
  const id0 = await cmp.locator('[data-id="formulation"]').innerText();
  await cmp.locator("[data-toggle=index]").click();
  assert.notEqual(await cmp.locator('[data-id="formulation"]').innerText(), id0);
  await cmp.locator("[data-toggle=nowater]").click();
  await cmp.locator("[data-chip]", { hasText: "FCHEM-CLM-UNSTATED-UNCERTAINTY" }).waitFor({ timeout: 5_000 });
  assert.ok((await cmp.locator(".toml del.ln").count()) > 0, "the deleted water line is not marked");
  assert.ok((await cmp.locator(".toml del.ln .tk-key").count()) > 0, "a marked line lost its colours");

  /* The passport: asking for Validated is denied. */
  const pp = page.locator("#fig-passport");
  await pp.locator("[data-ask]").click();
  await pp.locator('[data-card="ask"]', { hasText: "FCHEM-CLM-VERIFIER-DENY" }).waitFor({ timeout: 5_000 });

  /* The pooled error is descriptive. Each pine test must beat both foils. */
  const nulls = page.locator("#fig-nulls");
  await nulls.locator("[data-reveal]").click();
  await page.waitForFunction(() => document.querySelector("#fig-nulls")!.hasAttribute("data-open"));
  for (const [key, mae, limit] of [["all", "0.150", ""], ["M", "0.140", "0.500"], ["W", "0.094", "0.221"], ["CW", "0.213", "0.500"]]) {
    const selector = nulls.locator(`button[data-v="${key}"]`);
    await selector.click();
    assert.equal(await selector.getAttribute("aria-pressed"), "true");
    const panel = nulls.locator("[data-condition]:visible");
    assert.equal(await panel.getAttribute("data-condition"), key);
    assert.equal(await panel.locator(".hb").count(), 6);
    assert.equal(await panel.locator('[data-method="primary"] b').innerText(), mae + " K");
    for (const [method, score] of Object.entries(robot.scores[key as keyof typeof robot.scores])) {
      if (method !== "passes") {
        assert(score && typeof score !== "boolean");
        assert.equal(await panel.locator(`[data-method="${method}"] b`).innerText(), score.mae.toFixed(3) + " K");
      }
    }
    assert.equal(await panel.locator(".tk s").count(), limit ? 6 : 0);
    if (limit) assert((await panel.innerText()).includes(limit + " K limit"));
  }
  await nulls.locator("[data-reveal]").click();
  assert.equal(await nulls.locator("#contact-scores").getAttribute("aria-hidden"), "true");
  await nulls.locator('button[data-v="all"]').click();
  assert.equal(await nulls.locator("#contact-scores").getAttribute("aria-hidden"), "false");

  /* The agent session prints a refusal line. */
  await page.locator("#fig-agent .t-out.refused").first().waitFor({ timeout: 30_000 });

  // Only the chrome is fixed to the window.
  const fixed = await page.evaluate(() =>
    [...document.querySelectorAll("main *")].filter((e) => getComputedStyle(e).position === "fixed").map((e) => e.className),
  );
  assert.deepEqual(fixed, []);
  const unnamed = await page.evaluate(() =>
    [...document.querySelectorAll("input")].filter((e) => !e.getAttribute("aria-label") && !e.labels?.length).length,
  );
  assert.equal(unnamed, 0, "Unnamed controls");

  // Every figure on the landing page has answered in this tab by now.
  const live = agrees(await page.content(), "live /", 12);
  assert(live.verdicts >= 6, `live /: only ${live.verdicts} verdicts`);

  /* The palette, from the keyboard. */
  await page.keyboard.press("/");
  const palette = page.locator("dialog.palette[open]");
  await palette.waitFor();
  await page.keyboard.type("supercooling");
  await palette.locator('[role="option"]').first().waitFor({ timeout: 20_000 });
  await page.keyboard.press("Escape");
  await palette.waitFor({ state: "hidden" });

  await page.locator('[data-proof="nulls"]').click();
  await page.waitForURL("**/evidence/#nulls");
  assert((await page.locator("#nulls").innerText()).includes("Pooled error cannot decide"));
  await page.locator("#nulls summary").click();
  assert.match(await page.locator("#nulls details").innerText(), /contact\/robot\.json\s+[a-f0-9]{64}/);
  for (const [id, count] of [["molar-mass-enclosure", 9], ["weighing-command-match", 5]] as const) {
    const proof = page.locator("#proof-" + id);
    assert.equal(await proof.locator("li a").count(), count);
    assert.match(await proof.innerText(), /rational model/);
  }
  await page.locator("#nulls a.proof-link").click();
  await page.waitForURL("**/#nulls");
  await checkNotebook(page);

  /* The library and the search page. */
  await page.goto("/plan/");
  assert((await page.locator('a[href^="/plan/"]').count()) >= 70);
  // The plan's Rust is coloured at build time.
  await page.goto("/plan/8/");
  assert((await page.locator('.code[data-lang="rust"] .tk-k').count()) > 0, "the plan's Rust has no keyword colours");
  await page.goto("/search/?q=supercooling");
  const hit = page.locator("#results a").first();
  await hit.waitFor({ timeout: 20_000 });
  assert((await page.locator("#results mark").count()) > 0);
  await page.goto('/search/?q="jzqxvfjzqxvf"');
  await page.getByRole("status").filter({ hasText: /no (matching|sections)/i }).waitFor({ timeout: 20_000 });
  const missing = await page.goto("/no-such-page/");
  assert.equal(missing!.status(), 404);

  /* Headings step down one level at a time. */
  for (const path of ["/", "/notebook/", "/notebook/surface/", "/notebook/thermal-memory/", "/plan/31/", "/plan/appendix-k/"]) {
    await page.goto(path);
    const skip = await page.evaluate(() => {
      let last = 0;
      for (const h of document.querySelectorAll("main h1, main h2, main h3, main h4, main h5, main h6")) {
        if ((h as HTMLElement).closest("[hidden]")) continue;
        const n = Number(h.tagName[1]);
        if (last && n > last + 1) return `h${last} to h${n}: ${h.textContent}`;
        last = n;
      }
      return "";
    });
    assert.equal(skip, "", `${path} skips a heading level, ${skip}`);
  }

  /* Share cards. */
  for (const path of ["/", "/notebook/", "/notebook/surface/", "/plan/", "/search/", "/plan/31/", "/plan/appendix-k/"]) {
    await page.goto(path);
    const meta = await page.evaluate(() =>
      Object.fromEntries(
        [...document.querySelectorAll<HTMLMetaElement>('meta[property^="og:"],meta[name^="twitter:"]')].map((m) => [
          m.getAttribute("property") ?? m.name,
          m.content,
        ]),
      ),
    );
    for (const key of ["og:title", "og:description", "og:image:alt", "twitter:title", "twitter:image:alt"])
      assert(meta[key], `${path} has no ${key}`);
    for (const [key, height] of [
      ["og:image", 630],
      ["twitter:image", 600],
    ] as const) {
      const at = new URL(meta[key]!);
      assert(at.searchParams.get("v"), `${path} ${key} has no content hash`);
      const image = await page.evaluate(async (src) => {
        const r = await fetch(src);
        const blob = await r.blob();
        const bitmap = await createImageBitmap(blob);
        return { type: r.headers.get("content-type"), bytes: blob.size, w: bitmap.width, h: bitmap.height };
      }, at.pathname + at.search);
      assert.equal(image.type, "image/jpeg");
      assert(image.bytes > 20_000, `${path} ${key} is ${image.bytes} bytes`);
      assert.deepEqual([image.w, image.h], [1200, height], `${path} ${key}`);
    }
  }

  /* Phones: no sideways scrolling anywhere, and the menu opens. */
  const phone = watch(await browser.newPage({ baseURL: base, viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true }));
  for (const path of ["/", "/evidence/", "/notebook/", "/notebook/contact/", "/notebook/coating-mechanics/", "/plan/", "/plan/31/", "/search/"]) {
    await phone.goto(path);
    if (path === "/evidence/") await phone.locator("#materials summary").click();
    if (path === "/notebook/contact/") {
      const data = phone.locator(".nb-chart.grouped .ch-data").first();
      await data.locator("summary").click();
      assert.equal(await data.locator("tbody td").count(), 21);
      const last = await data.locator(".datawrap").evaluate(el => {
        el.scrollLeft = el.scrollWidth;
        return el.querySelector("tbody tr:last-child td:last-child")!.getBoundingClientRect().right;
      });
      assert(last <= 390, "Last contact control must be reachable on a phone");
    }
    await phone.evaluate(() => document.fonts.ready);
    const end = await phone.evaluate(() => document.documentElement.scrollHeight);
    for (let y = 0; y < Math.min(end, 40_000); y += 2500) {
      await phone.evaluate((to) => scrollTo({ top: to, behavior: "instant" }), y);
      await phone.waitForTimeout(60);
    }
    assert((await overflow(phone)) <= 0, `${path} scrolls sideways by ${await overflow(phone)} px`);
    // A phone widens its layout viewport to fit content that will not shrink, which hides the overflow from scrollWidth.
    const vw = await phone.evaluate(() => innerWidth);
    assert(vw === 390, `${path} lays out ${vw} px wide on a 390 px phone`);
    if (path === "/") {
      const contacts = phone.locator("#fig-nulls");
      await contacts.scrollIntoViewIfNeeded();
      await phone.locator("#fig-nulls[data-armed]").waitFor();
      await contacts.locator('button[data-v="CW"]').click();
      assert.equal(await contacts.locator('[data-condition="CW"] .hb:visible').count(), 6);
      assert((await overflow(phone)) <= 0, "The cold pine comparisons scroll sideways");
      const figure = phone.locator("#fig-weigh");
      await figure.scrollIntoViewIfNeeded();
      await phone.locator("#fig-weigh[data-ready]").waitFor();
      await figure.locator(".cs.verified").waitFor();
      for (const mg of ["61", "78", "50"]) {
        await figure.locator('[data-range="water"] input').evaluate((el: HTMLInputElement, v) => {
          el.value = v;
          el.dispatchEvent(new Event("input", { bubbles: true }));
        }, mg);
        await figure.locator(".wg-why").waitFor();
        assert.equal(await phone.evaluate(() => innerWidth), 390);
        assert((await overflow(phone)) <= 0, `weighing at ${mg} mg scrolls sideways`);
      }
    }
    await phone.evaluate(() => scrollTo({ top: 0, behavior: "instant" }));
    await phone.locator(".menu summary").click();
    assert(await phone.locator(".menu nav").isVisible());
  }

  /* Without JavaScript the text is all there. */
  const plain = await browser.newContext({ javaScriptEnabled: false, baseURL: base });
  const text = await plain.newPage();
  await text.goto("/");
  assert((await text.locator("main").innerText()).length > 8000);
  assert.match(await text.locator("#fig-hero [data-n=iso]").innerText(), /^\d+\.\d–\u2060?\d+\.\d$/);
  assert.equal(await text.locator("#fig-nulls .hb:visible").count(), 24);
  await text.locator('[data-proof="materials"]').click();
  assert((await text.locator("#materials").innerText()).includes("60 kJ/kg of composite"));
  await text.goto("/notebook/");
  assert((await text.locator(".nb-card:visible").count()) >= 20);
  await text.goto("/plan/31/");
  assert((await text.locator("main").innerText()).length > 10_000);
  await plain.close();

  /* The engine console: a SMILES, a formula and a reaction typed into one box, each answered by the Rust in this tab. */
  const answered =
    /^Answered (?:in \d+(?:\.\d+)? ms by the Rust engine in this tab|by the Rust engine in this tab within one tick of this browser’s timer)(?: \(2 calls\))?\.$/;
  const consoleRun = async (cx: Page, text: string, say: string) => {
    await cx.locator("#cx-input").fill(text);
    await cx.locator("#cx-input").press("Enter");
    await cx.waitForFunction((s) => document.querySelector("#try [data-say]")?.textContent?.includes(s), say, { timeout: 5_000 });
  };
  const cx = watch(await browser.newPage({ baseURL: base, viewport: { width: 1280, height: 900 } }));
  await cx.goto("/");
  const tryBox = cx.locator("#try");
  await tryBox.scrollIntoViewIfNeeded();
  await cx.locator("#try[data-ready]").waitFor({ timeout: 20_000 });
  // Near the window, the opening example is answered again in the tab, replacing the build's line with a measured one.
  assert.match(await tryBox.locator("[data-time]").innerText(), answered);
  await consoleRun(cx, "CC(C)Cc1ccc(cc1)C(C)C(=O)O", "C13H18O2");
  assert.match(await tryBox.locator("[data-kind]").innerText(), /Reads as SMILES · sent to fc_smiles/);
  assert.equal(await tryBox.locator(".mol-formula").innerText(), "C13H18O2");
  assert.match(await tryBox.locator(".cx-id").innerText(), /^fchem:molecule:7667b937[0-9a-f]{56}$/);
  assert.equal(await tryBox.locator(".mol-facts .warn").innerText(), "1 stereocentre left unstated, flagged and not guessed");
  assert.match(await tryBox.locator("[data-time]").innerText(), answered);
  await consoleRun(cx, "CCO\u00a0", "FCHEM-IO-SMILES-SYNTAX");
  assert.equal(await tryBox.locator(".cx-id").count(), 0);
  assert.match(await tryBox.locator(".cx-at").innerText(), /byte 3/);
  await consoleRun(cx, "[HH1]", "FCHEM-IO-SMILES-SYNTAX");
  assert.equal(await tryBox.locator(".cx-id").count(), 0);
  await consoleRun(cx, "[H][H]", "H2");
  assert.match(await tryBox.locator(".cx-id").innerText(), /^fchem:molecule:[0-9a-f]{64}$/);
  for (const text of ["F/C=C=C=C/F", "F/C=C=C=C\\F"]) {
    await consoleRun(cx, text, "FCHEM-IO-SMILES-STEREO-AMBIG");
    assert.equal(await tryBox.locator(".cx-id").count(), 0);
    assert.equal(await tryBox.locator(".refusal-card .rc").innerText(), "FCHEM-IO-SMILES-STEREO-AMBIG");
    await consoleRun(cx, "FC=C=C=CF", "C4H2F2");
    assert.match(await tryBox.locator(".cx-id").innerText(), /^fchem:molecule:[0-9a-f]{64}$/);
  }
  await consoleRun(cx, "CuSO4·5H2O", "249.6716–249.7041 g/mol");
  assert.match(await tryBox.locator("[data-kind]").innerText(), /Reads as a formula · sent to fc_formula \+ fc_admit/);
  assert.match(await tryBox.locator(".cx-frac").first().innerText(), /^49934333975032833\/200000000000000 to 124852015324615239\/500000000000000$/);
  assert.match(await tryBox.locator("[data-time]").innerText(), /\(2 calls\)\.$/);
  assert.equal(await tryBox.locator(".mol-facts .cs.verified").innerText(), "Verified");
  await tryBox.locator('[data-passes="2"] summary').click();
  assert.match(await tryBox.locator(".mass-checks").innerText(), /fchem-xcheck · passed/);
  assert.equal(await tryBox.locator(".mass-checks dd code").count(), 7);
  assert(agrees(await tryBox.evaluate((el) => el.outerHTML), "live console formula").intervals >= 1);
  await consoleRun(cx, "C8H18 + O2 -> CO2 + H2O", "Balanced: 2 C8H18 + 25 O2 → 16 CO2 + 18 H2O.");
  assert.equal(await tryBox.locator(".mass-checks").count(), 0);
  assert.match(await tryBox.locator("[data-kind]").innerText(), /Reads as a reaction · sent to fc_formula --balance/);
  assert.deepEqual(await tryBox.locator(".bal-eq .coef").allInnerTexts(), ["2", "25", "16", "18"]);
  assert.match(await tryBox.locator(".bal-cert code").innerText(), /^7421ce3d896b3c6d55f3de20…$/);
  await tryBox.locator("details summary").click();
  assert.match(await tryBox.locator("[data-raw] pre").innerText(), /"schema":"fchem\.balance\.v1"/);
  await tryBox.locator("button[data-input]", { hasText: "fractional balance" }).click();
  await tryBox.locator('[data-raw] pre', { hasText: "fchem.conservation.v1" }).waitFor({ timeout: 5_000 });
  assert.match(await tryBox.locator("[data-kind]").innerText(), /fc_formula --reaction/);
  assert.deepEqual(await tryBox.locator(".bal-eq .coef").allInnerTexts(), ["", "1/2", ""]);
  const cert = await tryBox.locator(".bal-cert code").getAttribute("title");
  assert.match(cert!, /^0e061861507f[0-9a-f]{52}$/);
  assert.equal(agrees(await tryBox.evaluate(el => el.outerHTML), "checked conservation").verdicts, 1);
  // No edited equation may inherit the previous hash during the debounce.
  const stale = await tryBox.evaluate(el => {
    const box = el.querySelector<HTMLInputElement>("#cx-input")!;
    box.value = "1H2 + O2 -> H2O";
    box.dispatchEvent(new Event("input", { bubbles: true }));
    return !!el.querySelector(".bal-cert") || !!el.querySelector("[data-raw]")!.textContent;
  });
  assert.equal(stale, false);
  await tryBox.locator(".refusal-card .rc", { hasText: "FCHEM-ID-COMPOSITION-UNCLOSED" }).waitFor({ timeout: 5_000 });
  assert.equal(await tryBox.locator(".bal-cert").count(), 0);
  await consoleRun(cx, "1/2 H2 + 1/4 O2 -> 1/2 H2O", "conserve atoms");
  assert.equal(await tryBox.locator(".bal-cert code").getAttribute("title"), cert);
  assert.deepEqual(await tryBox.locator(".ledger b").allInnerTexts(), ["1", "1", "1/2", "1/2"]);
  await consoleRun(cx, "2H2 + O2 -> 2H02O", "FCHEM-ID-FORMULA-SYNTAX");
  assert.equal(await tryBox.locator(".bal-cert").count(), 0);
  // A refusal names its code and points at the byte; an unfinished reaction is not sent at all.
  await tryBox.locator("button[data-input]", { hasText: "stray" }).click();
  await cx.waitForFunction(() => document.querySelector("#try [data-say]")?.textContent === "Refused with FCHEM-IO-SMILES-SYNTAX.");
  assert.equal(await tryBox.locator(".refusal-card .rc").innerText(), "FCHEM-IO-SMILES-SYNTAX");
  assert.equal(agrees(await tryBox.evaluate((el) => el.outerHTML), "live console refusal").refusals, 1);
  assert.equal(await tryBox.locator(".cx-at mark").innerText(), "!");
  assert.equal(await tryBox.locator("button[data-input][aria-pressed=true]").textContent(), "Aspirin with a stray !");
  await consoleRun(cx, "C8H18 + O2 ->", "Add the products after the arrow.");
  assert.equal(await tryBox.locator("[data-time]").innerText(), "");
  await cx.close();
  // On a phone the widest answers stay inside the window.
  const cxPhone = watch(await browser.newPage({ baseURL: base, viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true }));
  // Hold the real module in flight. The static example is still readable,
  // but choosing a new equation must not leave the example's answer behind.
  let resume!: () => void;
  const waiting = new Promise<void>(resolve => { resume = resolve; });
  await cxPhone.route("**/*.wasm", async route => { await waiting; await route.continue(); });
  const requested = cxPhone.waitForRequest("**/*.wasm", { timeout: 15_000 });
  await cxPhone.goto("/", { waitUntil: "domcontentloaded" });
  await requested;
  try {
    const pending = cxPhone.locator("#fig-balance");
    await pending.scrollIntoViewIfNeeded();
    assert.equal(await pending.locator(".bal-cert").count(), 1);
    assert.equal(await pending.locator("input:enabled, button:enabled").count(), 0);
    const gate = cxPhone.locator("#fig-admit");
    await gate.scrollIntoViewIfNeeded();
    assert.equal(await gate.locator('[data-passes="2"]').count(), 1);
    assert.equal(await gate.locator("input:enabled, button:enabled").count(), 0);
    assert.equal(await gate.locator("#ag-formula").getAttribute("name"), null);
    const box = cxPhone.locator("#try");
    await box.locator("button[data-input]", { hasText: "fractional balance" }).click();
    assert.equal(await box.locator("[data-card]").textContent(), "");
    assert.equal(await box.locator("[data-raw]").textContent(), "");
    await box.locator("#cx-input").fill("1H2 + O2 -> H2O");
    await box.locator("#cx-input").press("Enter");
  } finally {
    resume();
  }
  await cxPhone.locator("#try").scrollIntoViewIfNeeded();
  await cxPhone.locator("#try[data-ready]").waitFor({ timeout: 20_000 });
  assert.equal(await cxPhone.locator("#try .refusal-card .rc").textContent(), "FCHEM-ID-COMPOSITION-UNCLOSED");
  assert.equal(await cxPhone.locator("#try .bal-cert").count(), 0);
  for (const [text, say] of [["CuSO4·5H2O", "249.6716"], ["MnO4- + Fe+2 + H+ -> Mn+2 + Fe+3 + H2O", "Balanced: MnO4- + 5 Fe+2"],
    ["H2 + 1/2 O2 -> H2O", "conserve atoms"], ["CC(=O)Oc1ccccc1C(=O)O!", "Refused"]]) {
    await consoleRun(cxPhone, text!, say!);
    assert.equal(await cxPhone.evaluate(() => innerWidth), 390);
    assert((await overflow(cxPhone)) <= 0, `the console answer to ${text} scrolls sideways`);
  }
  const gate = cxPhone.locator("#fig-admit");
  await gate.locator('[data-formula="H2O"]').click();
  assert.match(await gate.locator(".ag-value").innerText(), /^18\.01/);
  await gate.locator('[data-passes="2"] summary').click();
  assert.equal(await gate.locator(".mass-checks dd code").count(), 7);
  assert((await overflow(cxPhone)) <= 0, "expanded receipt scrolls sideways");
  await cxPhone.close();
  // Without scripts, the build's answer for the opening example is on the page.
  const cxPlain = await browser.newContext({ javaScriptEnabled: false, baseURL: base });
  const cxText = await cxPlain.newPage();
  await cxText.goto("/");
  assert.equal(await cxText.locator("#try .mol-formula").innerText(), "C9H8O4");
  assert.equal(await cxText.locator("#try [data-time]").innerText(), "Computed by this same engine when the page was built.");
  assert.match(await cxText.locator("#try .cx-frac").innerText(), /^9007261995496369\/50000000000000 to 22521045058554717\/125000000000000$/);
  await cxPlain.close();

  assert.deepEqual(errors, []);
  console.log(`Verified ${ids.length} figures, the notebook, the palette, search, share cards, headings and phone layout at ${base}`);
} finally {
  await browser.close();
}
