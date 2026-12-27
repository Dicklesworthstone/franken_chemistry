import { readFileSync, statSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import assert from "node:assert/strict";
import { host, origin } from "./layout";
import { readPinnedManifest } from "./check-wasm";
import { sourceLag } from "./wasm-source";
import { checkLanguage } from "./claim-language";
import { researchShare } from "./site-assets";
import { wasmBytes } from "./facts";
import { rustAtBuild } from "./facts";
import { FOAM, foamArgs } from "./figures/shared";
import { checkPage, heroProblems } from "./page-check";
import { appendFileSync } from "node:fs";

const root = resolve(import.meta.dir, "..");
const out = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : join(root, "out");
// Fail on a different engine or an unreviewed landing page before scanning the entire archive.
const landing = readFileSync(join(out, "index.html"), "utf8");
const engine = landing.match(/<meta name="fchem-engine" content="(\/assets\/engine-[a-f0-9]+\.wasm)">/)?.[1];
assert(engine && wasmBytes.equals(readFileSync(join(out, engine))), "The downloadable module differs from the checked module");

// Loading the page renderers also reads the notebook and its archived checks.
// A different engine download can be rejected before any of that work.
const { checkClaims, checkEvidence, checkUses, evidencePage } = await import("./claims");
const { checkReadme } = await import("./readme-status");
checkReadme();
checkEvidence();
checkClaims(landing);
checkUses(readFileSync(join(out, "uses/index.html"), "utf8"));
checkLanguage(out);
// Priority claims have their own reviewed inventory, including the archived studies.
// Only the standalone test:claims command appends a notebook result.
{
  const wording = Bun.spawnSync(
    ["python3", "-IB", "planning/tools/check_novelty.py", "--site", out, "--no-log"],
    { cwd: resolve(root, "..") },
  );
  const report = wording.stdout.toString();
  assert.equal(wording.exitCode, 0, "Priority wording review failed (FW-61.06)\n" + wording.stderr.toString());
  assert.match(report, /\band [1-9]\d* rendered pages\./, "Priority review skipped the rendered site");
  console.log(report.trim());
}
// Only hash the whole Rust source tree after the module and wording checks have passed.
{
  const repoRoot = resolve(root, "..");
  const lag = sourceLag(repoRoot, readPinnedManifest(repoRoot));
  if (lag) console.warn("WARNING: " + lag.message);
}
const { batchPage, batchTools } = await import("./batch");
const { CATALOG_PATH, catalog, reviewedCatalog } = await import("./catalog");
const { calorimeter } = await import("./calorimeter");
const { SCAN_PATH, heatingInputs } = await import("./scan-model");
const { checkContactChart } = await import("./contact");
const { FOAM_PATH, foamDecision } = await import("./foam-decision");
const { cards: studies, checkForecastScopes, checkPublishedChoices } = await import("./notebook");

assert(readFileSync(join(out, "evidence/index.html"), "utf8").includes(`<main id="main">${evidencePage(engine)}</main>`),
  "The published evidence differs from the checked examples");
const source = readFileSync(join(root, "../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"));
assert(
  source.equals(readFileSync(join(out, "plan.md"))),
  "The Markdown download differs from the source.",
);

const pages = new Map<string, { links: Set<string>; ids: Set<string> }>();
const calculatorLinks: { href: string; download: string | null }[] = [];
for (const path of ["lab-notebook/NOVELTY_LOG.md", "lab-notebook/TRIALS.toml", "rigor/STATEMENTS.md", "rigor/TRUST_MODEL.md", "rigor/MUTATION_AUDIT.md", "rigor/HUNTS.md"]) {
  const download = path.replace(/^lab-notebook\//, "notebook/");
  assert(readFileSync(join(root, "../docs", path)).equals(readFileSync(join(out, download))),
    `Different archive bytes in ${download}`);
}
let chapters = 0;
/** FW-69.02: every built page against the engine answers written into it, summed over the site. */
const pageCheck = { started: performance.now(), pages: 0, intervals: 0, verdicts: 0, refusals: 0, problems: [] as string[] };
for (const path of new Bun.Glob("**/*.html").scanSync({ cwd: out })) {
  // The archive's own interactive reports are copied as they are, apart from their links.
  if (path.startsWith("notebook/files/")) continue;
  const url = "/" + path.replace(/index\.html$/, "");
  const links = new Set<string>();
  const ids = new Set<string>();
  const cards = new Map<string, string>();
  let titles = 0;
  const page = new HTMLRewriter()
    .on("[id]", {
      element(el) {
        const id = el.getAttribute("id")!;
        assert(!ids.has(id), url + " repeats #" + id);
        ids.add(id);
      },
    })
    .on("[href], [src]", {
      element(el) {
        links.add((el.getAttribute("href") ?? el.getAttribute("src"))!);
      },
    })
    .on("#calculators a[href]", {
      element(el) {
        if (url === "/research/measurements/") {
          calculatorLinks.push({ href: el.getAttribute("href")!, download: el.getAttribute("download") });
        }
      },
    })
    .on("meta[property], meta[name]", {
      element(el) {
        cards.set((el.getAttribute("property") ?? el.getAttribute("name"))!, el.getAttribute("content") ?? "");
      },
    })
    .on("h1", {
      element() {
        titles++;
      },
    })
    .on("[data-pagefind-body]", {
      element() {
        chapters++;
      },
    })
    .transform(new Response(Bun.file(join(out, path))));
  const html = await page.text();
  {
    const r = checkPage(html, url);
    pageCheck.pages++;
    pageCheck.intervals += r.intervals;
    pageCheck.verdicts += r.verdicts;
    pageCheck.refusals += r.refusals;
    pageCheck.problems.push(...r.problems);
  }
  const study = /^\/notebook\/([^/]+)\/$/.exec(url);
  if (study) checkForecastScopes(study[1]!, html);
  if (url === "/notebook/contact/") checkContactChart(html);
  if (study || url === "/notebook/") checkPublishedChoices(html, study?.[1]);
  assert.equal(titles, 1, url + " needs one document title.");
  for (const key of ["og:image", "twitter:image"]) {
    const card = cards.get(key) ?? "";
    assert(card.startsWith(host + "/media/share/") && /\?v=\w+$/.test(card), url + " has no " + key);
    const bytes = readFileSync(join(out, new URL(card).pathname));
    assert(bytes.length > 20_000 && bytes[0] === 0xff && bytes[1] === 0xd8, card + " is not a JPEG");
    assert(cards.get(key + ":alt"), url + " does not describe " + key);
  }
  pages.set(url, { links, ids });
}

assert(pages.get("/research/measurements/")?.links.has("#calculators"), "Missing link to the batch calculators");
const sitemap = readFileSync(join(out, "sitemap.xml"), "utf8");
for (const tool of batchTools) {
  const links = calculatorLinks.filter(link => link.href === tool.path);
  assert(links.some(link => link.download === null), "Missing calculator link to " + tool.path);
  assert(links.some(link => link.download === tool.filename), "Missing download for " + tool.filename);
  assert(sitemap.includes(`<loc>${origin}${tool.path}</loc>`), "Missing sitemap entry for " + tool.path);
  const expected = await batchPage(tool.index, researchShare());
  assert(readFileSync(join(out, tool.path, "index.html")).equals(Buffer.from(expected)),
    "Published calculator differs from the reviewed module, inputs or page at " + tool.path);
}
assert(pages.get("/research/measurements/")?.links.has(CATALOG_PATH), "Missing link to published material data");
const publishedMaterials = readFileSync(join(out, CATALOG_PATH, "data.json"), "utf8");
const reviewedTables = catalog(publishedMaterials);
assert(readFileSync(join(out, CATALOG_PATH, "index.html"), "utf8").includes(`<main id="main">${reviewedTables}</main>`),
  "The published material tables differ from the reviewed sources");
for (const path of ["/research/measurements/", CATALOG_PATH])
  assert(pages.get(path)?.links.has(SCAN_PATH), "Missing link to the melting comparison on " + path);
const melting = calorimeter(heatingInputs(reviewedCatalog(publishedMaterials)), CATALOG_PATH);
assert(readFileSync(join(out, SCAN_PATH, "index.html"), "utf8").includes(`<main id="main">${melting}</main>`),
  "The melting comparison differs from the reviewed inputs");
assert(pages.get("/research/measurements/")?.links.has(FOAM_PATH), "Missing link to the cooling comparison");
assert(readFileSync(join(out, FOAM_PATH, "index.html"), "utf8") === foamDecision(researchShare()),
  "The published cooling comparison differs from the reviewed chart");
for (const study of studies) assert(pages.has(`/notebook/${study.slug}/`), `Missing notebook study ${study.slug}`);
let checked = 0;
for (const [sourcePath, { links }] of pages) {
  for (const link of links) {
    const dest = new URL(link, origin + sourcePath);
    if (dest.origin !== origin) continue;
    const found = pages.get(dest.pathname);
    // The canonical on 404.html names the error route, which returns this same page.
    if (sourcePath === "/404.html" && dest.pathname === "/404/") continue;
    if (found && dest.hash) {
      assert(
        found.ids.has(decodeURIComponent(dest.hash.slice(1))),
        sourcePath + " links to missing " + dest.href,
      );
    } else if (!found) {
      assert(
        statSync(join(out, decodeURIComponent(dest.pathname)), { throwIfNoEntry: false })?.isFile(),
        sourcePath + " links to missing " + dest.href,
      );
    }
    checked++;
  }
}
// The hero, recomputed here: its status and every number it prints are the engine's answer for the recipe it shows.
pageCheck.problems.push(...heroProblems(landing, rustAtBuild().pu(foamArgs(FOAM.water, FOAM.index, "tdi"))));
assert.deepEqual(pageCheck.problems, [], "A page disagrees with the engine answers written into it (FW-69.02)");
// Predeclared floors, so a figure that stops tagging its numbers fails instead of passing with nothing checked.
assert(pageCheck.intervals >= 12, `Only ${pageCheck.intervals} tagged intervals across the site`);
assert(pageCheck.verdicts >= 6, `Only ${pageCheck.verdicts} tagged verdicts across the site`);

// Every DOI a built page shows is in the resolved citation cache, and an unresolved or mismatched one has a dated
// erratum (FW-67.04). The check and its planted self-test live in check_citations.py, which the inventory shares.
{
  const repo = resolve(root, "..");
  const dois = Bun.spawnSync(["python3", "-IB", "planning/tools/check_citations.py", "pages", out], { cwd: repo });
  const said = dois.stdout.toString() + dois.stderr.toString();
  assert.equal(dois.exitCode, 0, "A page shows a DOI that is not resolved, or a bad one with no erratum (FW-67.04):\n" + said);
  console.log(said.trim());
}

// Every number the data packs ship is in the table of the paper it cites (FW-67.03). The papers are not in git, so a
// checkout without them compares the packs with the recorded table cells.
{
  const numbers = Bun.spawnSync(["python3", "-IB", "planning/tools/check_cited_numbers.py"], { cwd: resolve(root, "..") });
  const said = numbers.stdout.toString() + numbers.stderr.toString();
  assert.equal(numbers.exitCode, 0, "A shipped number is not in its cited source (FW-67.03):\n" + said);
  console.log("PASS cited numbers (FW-67.03): " + said.trim().split("\n").at(-1));
}

// The evidence classes the rigor page shows are re-derived from the tree, so a removed second checker or
// containment test fails the build instead of leaving a stale class on the page (FW-70.01).
{
  const classes = Bun.spawnSync(["python3", "-IB", "planning/tools/check_statements.py", "--no-log"], { cwd: resolve(root, "..") });
  const said = classes.stdout.toString() + classes.stderr.toString();
  assert.equal(classes.exitCode, 0, "The statements, their guide or their computed evidence classes are stale (FW-70.01):\n" + said);
  console.log("PASS evidence classes (FW-70.01): " + said.trim());
}
console.log(
  `Checked ${pageCheck.intervals} displayed intervals and ${pageCheck.verdicts} verdicts (${pageCheck.refusals} refusals) on ${pageCheck.pages} pages against the engine answers they carry.`,
);

/** One §56.0 row for this check (FW-69.02), appended to `log` only when asked, as the other FW checks do with --log. */
function logPageCheck(log: string) {
  const repo = resolve(root, "..");
  const run = (cmd: string[]) => {
    const r = Bun.spawnSync(cmd, { cwd: repo });
    if (r.exitCode !== 0) throw Error(`${cmd.join(" ")}: ${r.stderr.toString()}`);
    return r.stdout.toString();
  };
  // The landing page this run checked, wherever OUT_DIR put it.
  const files = ["web/src/check.ts", "web/src/page-check.ts", "web/src/figures/shared.ts", relative(repo, join(out, "index.html"))];
  const sums = run(["b3sum", "--num-threads", "1", "--no-names", ...files]).trim().split("\n");
  const rev = process.env.FCHEM_GIT_REV ?? run(["git", "rev-parse", "HEAD"]).trim();
  const ts = new Date().toISOString().replace(/\.\d+Z$/, "Z");
  const row = {
    bead: "BD-001",
    budget: { cores: 1, rss_mib: 2048, wall_s: 600 },
    colour: null,
    crate: null,
    detail: {
      command: "FW69_LOG=docs/delivery/FW-69/log.jsonl bun run build",
      exit_code: 0,
      fw_bead: "FW-69.02",
      intervals: pageCheck.intervals,
      pages: pageCheck.pages,
      problems: pageCheck.problems.length,
      refusals: pageCheck.refusals,
      verdicts: pageCheck.verdicts,
    },
    elapsed_ms: Math.round(performance.now() - pageCheck.started),
    git_rev: rev,
    grants: [],
    inputs: Object.fromEntries(files.map((f, i) => [f, `b3:${sums[i]}`])),
    journey: null,
    outcome: "PASS",
    policy: null,
    refusal: null,
    run: `page-check-${ts}`,
    stage: "FW-69.02/page-check",
    ts,
  };
  appendFileSync(resolve(repo, log), JSON.stringify(row) + "\n");
}

const search = JSON.parse(readFileSync(join(out, "pagefind/pagefind-entry.json"), "utf8"));
assert.equal(search.languages.en.page_count, chapters, "Search missed reader entries or studies.");
assert(chapters >= 50, "Review chapter coverage for this plan edition.");
if (process.env.FW69_LOG) logPageCheck(process.env.FW69_LOG);
console.log(
  "Checked " +
    chapters +
    " indexed plan entries and studies, " +
    checked +
    " internal references and the exact Markdown download.",
);
