import { batchPage, batchTools } from "./batch";
import { blurbs } from "./blurbs";
import { CATALOG_PATH, catalog, readCatalog, reviewedCatalog } from "./catalog";
import { calorimeter } from "./calorimeter";
import { SCAN_PATH, heatingInputs } from "./scan-model";
import { checkClaims, checkEvidence, checkUses, evidencePage, landingPage, usesLanding } from "./claims";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { homeNav } from "./home";
import { wasmBytes } from "./facts";
import { fieldNotes, researchData } from "./field-notes";
import { phaseData } from "./phase-comparison";
import { hydrogenData } from "./hydrogen";
import { experimentData, experiments } from "./experiments";
import { FOAM_PATH, foamDecision } from "./foam-decision";
import { hash, media, researchShare, share, staticCopyFilter } from "./site-assets";
import { keep } from "./html";
import { host, origin, shell, type Shell } from "./layout";
import { cards, gallery, readNotebookRecord, reports, study, untracked, VERDICTS } from "./notebook";
import { bytes, definitions, entries, render, version } from "./plan";
import { library, missing, reader, readerDock, search } from "./reader";

const root = resolve(import.meta.dir, "..");
const out = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : join(root, "out");
// Pagefind needs a fresh directory. Only the conventional web/out is disposable.
if (process.env.OUT_DIR !== undefined) {
  if (!process.env.OUT_DIR || (existsSync(out) && readdirSync(out).length))
    throw Error("OUT_DIR must name a new or empty preview directory");
}

// Verify the full set before rendering a page. A skipped check must fail
// even if a different page would hit an expensive computation or an error.
const checks = new Map<object, () => void>();
function checked<T extends unknown[]>(gate: (...args: T) => void, prepare: () => [...T]) {
  checks.set(gate, () => gate(...prepare()));
}
let landing = "", uses = "";
checked(checkEvidence, () => []);
checked(checkClaims, () => {
  landing = landingPage();
  return [`<main>${landing}</main>`];
});
checked(checkUses, () => {
  uses = usesLanding();
  return [`<main>${uses}</main>`];
});
const required = [checkEvidence, checkClaims, checkUses].map(gate => {
  const run = checks.get(gate);
  if (!run) throw Error("Skipped build check: " + gate.name);
  return run;
});
for (const run of required) run();
// Verify the solver environment and paired archive before writing any output.
const measurements = experimentData(readNotebookRecord);
const measurementPage = keep(experiments(measurements));
const foamPage = foamDecision(researchShare());
const calculators = [];
for (const tool of batchTools) {
  calculators.push({ path: tool.path, html: await batchPage(tool.index, researchShare()) });
}
const articles = readCatalog();
const articlePage = catalog(articles);
const scanPage = calorimeter(heatingInputs(reviewedCatalog(articles)), CATALOG_PATH);
if (process.env.OUT_DIR === undefined && existsSync(out)) rmSync(out, { recursive: true, force: true });

function emit(path: string, data: string | Uint8Array) {
  const dest = join(out, path);
  mkdirSync(dirname(dest), { recursive: true });
  writeFileSync(dest, data);
}
/** Files the build writes in place of their copy in static/. */
const built = new Map<string, string | Uint8Array>();
// The home page's stylesheet, followed by each figure's own (static/fig/*.css), as one file.
const staticDir = join(root, "static");
const figDir = join(staticDir, "fig");
built.set(
  "/home.css",
  [
    readFileSync(join(staticDir, "home.css"), "utf8"),
    ...(existsSync(figDir) ? readdirSync(figDir).filter((f) => f.endsWith(".css")).sort() : []).map((f) =>
      readFileSync(join(figDir, f), "utf8"),
    ),
  ].join("\n"),
);
const versions = new Map<string, string>();
/** A static file's address, with its content hash so that a deploy never mixes two versions. */
function asset(file: string) {
  if (!versions.has(file)) {
    const data = built.get(file) ?? readFileSync(join(staticDir, file));
    const dot = file.lastIndexOf(".");
    const path = `/assets${file.slice(0, dot)}-${hash(data)}${file.slice(dot)}`;
    emit(path, data);
    versions.set(file, path);
  }
  return versions.get(file)!;
}

/* ---------- The engine ---------- */
// FrankenChemistry's own Rust, compiled to WebAssembly by `bun run wasm`. The figures find it through a meta tag.
const engine = `/assets/engine-${hash(wasmBytes)}.wasm`;

/* ---------- Scripts ---------- */
const bundle = await Bun.build({
  // The engine console (src/figures/console.ts) wires itself, as its own entry, beside the home page's figures.
  entrypoints: [...["home", "notebook", "probe", "phase-comparison", "catalog", "calorimeter"].map((entry) => join(root, `src/client/${entry}.ts`)), join(root, "src/figures/console.ts")],
  target: "browser",
  format: "esm",
  splitting: true,
  // FC_PROFILE=1 keeps names readable in a CPU profile.
  minify: !process.env.FC_PROFILE,
  naming: { entry: "[name]-[hash].[ext]", chunk: "[name]-[hash].[ext]" },
});
if (!bundle.success) throw new AggregateError(bundle.logs, "The figures did not bundle");
let client = "";
let notebookClient = "";
let probeClient = "";
let catalogClient = "";
let scanClient = "";
let phaseClient = "";
let consoleClient = "";
for (const file of bundle.outputs) {
  const path = `/assets/${file.path.replace(/^\.?\//, "")}`;
  if (file.kind === "entry-point" && path.startsWith("/assets/home-")) client = path;
  if (file.kind === "entry-point" && path.startsWith("/assets/notebook-")) notebookClient = path;
  if (file.kind === "entry-point" && path.startsWith("/assets/probe-")) probeClient = path;
  if (file.kind === "entry-point" && path.startsWith("/assets/catalog-")) catalogClient = path;
  if (file.kind === "entry-point" && path.startsWith("/assets/calorimeter-")) scanClient = path;
  if (file.kind === "entry-point" && path.startsWith("/assets/phase-comparison-")) phaseClient = path;
  if (file.kind === "entry-point" && path.startsWith("/assets/console-")) consoleClient = path;
  emit(path, new Uint8Array(await file.arrayBuffer()));
}
if (!client || !notebookClient || !probeClient || !consoleClient) throw Error("Missing the home, notebook, probe or console bundle");
if (!phaseClient) throw Error("Missing the phase comparison bundle");
if (!catalogClient) throw Error("Missing the catalogue bundle");
if (!scanClient) throw Error("Missing the calorimeter bundle");

/* ---------- Pages ---------- */
const page = (o: Omit<Shell, "version">) => emit(`${o.path}index.html`, shell({ ...o, version: asset }));
// The class is set before the first paint, so that content waits for its entrance only where scripts run.
const js = `<script>document.documentElement.classList.add("js")</script>`;
page({
  path: "/",
  share: share("home", ""),
  title: "FrankenChemistry · Every number in the lab, with its receipts",
  body: landing,
  nav: homeNav,
  head: `${js}<meta name="fchem-engine" content="${engine}"><link rel="stylesheet" href="${asset("/home.css")}"><link rel="stylesheet" href="${asset("/notebook.css")}"><link rel="modulepreload" href="${client}"><script type="module" src="${client}" onerror="document.documentElement.classList.remove('js')"></script><script type="module" src="${consoleClient}"></script>`,
});

page({ path: "/evidence/", share: share("home", ""), title: "How we know", body: evidencePage(engine), solid: true });
page({
  path: "/uses/",
  share: share("uses", "The headline What it does for your lab, with the page's counts, a drawing of TDI and three balanced equations: foam blowing, ammonia synthesis and the dichromate titration."),
  title: "What it does for your lab",
  description: "FrankenChemistry at work on industrial and lab chemistry: balanced reactions with certificates, molecules with content IDs and molar-mass intervals, the mistakes it brings to light, and what it does for chemists, researchers and chemical companies.",
  body: uses,
  head: `${js}<link rel="stylesheet" href="${asset("/home.css")}"><link rel="stylesheet" href="${asset("/uses.css")}">`,
});

/* The lab notebook */
const researchHead = `${js}<link rel="stylesheet" href="${asset("/notebook.css")}"><link rel="stylesheet" href="${asset("/field-notes.css")}">`;
page({
  path: "/research/",
  title: "Research notes · From isotope labels to melting crystals",
  description: "Move a carbon-13 label, inspect six gas studies and compare melting forecasts for a heat indicator. See which measurements would decide each proposal.",
  share: researchShare(),
  body: keep(fieldNotes()),
  head: `${researchHead}<script type="module" src="${phaseClient}"></script>`,
  solid: true,
});
emit("research/estimates.json", JSON.stringify(researchData, null, 2) + "\n");
emit("research/nitrogen.json", JSON.stringify(phaseData, null, 2) + "\n");
emit("research/hydrogen.json", JSON.stringify(hydrogenData, null, 2) + "\n");
page({
  path: "/research/measurements/",
  title: "What should we measure next? · Research notes",
  description: "Choose when to read a foam thermometer, inspect a coating’s surviving bonds and see how measurement precision changes solvent and pressure tests.",
  share: researchShare(),
  body: measurementPage,
  head: `${researchHead}<script type="module" src="${probeClient}"></script>`,
  solid: true,
});
emit("research/measurements/results.json", JSON.stringify(measurements) + "\n");
emit(`${FOAM_PATH}index.html`, foamPage);
for (const tool of calculators) emit(`${tool.path}index.html`, tool.html);
page({
  path: CATALOG_PATH,
  title: "Material data from four papers",
  description: "Look up published values for polymer foams and networks. Check the sample, test method, reported spread and original paper behind each value.",
  share: researchShare(),
  body: articlePage,
  head: `${researchHead}<link rel="stylesheet" href="${asset("/catalog.css")}"><script type="module" src="${catalogClient}"></script>`,
  solid: true,
});
emit(`${CATALOG_PATH}data.json`, articles);
page({
  path: SCAN_PATH,
  title: "How much heat by 25 °C? · Research notes",
  description: "Compare two illustrative melting curves for each of six published samples. Change the temperature and see how the latent heat per unit area changes.",
  share: researchShare(),
  body: scanPage,
  head: `${researchHead}<link rel="stylesheet" href="${asset("/calorimeter.css")}"><script type="module" src="${scanClient}"></script>`,
  solid: true,
});
const notebookHead = `${js}<link rel="stylesheet" href="${asset("/notebook.css")}"><script type="module" src="${notebookClient}"></script>`;
page({
  path: "/notebook/",
  share: share("notebook", "The lab notebook shows the mix of verdicts and three featured studies."),
  title: "Lab notebook",
  description: `Explore ${cards.length} studies of cooling materials, reversible coatings and liquid mixtures. Inspect the forecasts, scores, controls and limits of each comparison.`,
  body: keep(gallery()),
  head: notebookHead,
  solid: true,
});
for (const c of cards)
  page({
    path: `/notebook/${c.slug}/`,
    share: share(`notebook-${c.slug}`, `${c.title}. ${VERDICTS[c.verdict][0]}: ${c.headline.value}.`),
    title: `${c.title} · Lab notebook`,
    description: `${VERDICTS[c.verdict][0]}. ${c.verdict_line}`.slice(0, 300),
    body: keep(study(c)),
    head: notebookHead,
    solid: true,
  });
for (const [path, html] of reports()) emit(path, html);

/* The plan */
for (const entry of entries) {
  const { html, used } = render(entry);
  const cards: Record<string, [string, string]> = {};
  for (const id of used) {
    const d = definitions.get(id)!;
    cards[id] = [d.entry.label, d.text];
  }
  emit(`${entry.url}definitions.json`, JSON.stringify(cards));
  page({
    path: entry.url,
    share: share(entry.id, `${entry.label}, ${entry.title}. The section number beside an excerpt from the section.`),
    title: `${entry.label} · ${entry.title}`,
    description: blurbs[entry.id] ?? (entry.summary || undefined),
    body: reader(entry, html),
    dock: readerDock(entry),
    head: js,
    solid: true,
  });
}
page({ path: "/plan/", share: share("library", "Every section of the FrankenChemistry plan."), title: "Plan library", body: library(), head: js, solid: true });
page({ path: "/search/", share: share("search", "Search the plan and the lab notebook."), title: "Search", body: search, head: js, solid: true });
emit("404.html", shell({ path: "/404/", share: share("home", ""), title: "Page not found", body: missing, head: js, solid: true, version: asset }));

/* ---------- Files ---------- */
emit("plan.md", bytes);
emit("notebook/NOVELTY_LOG.md", readNotebookRecord("NOVELTY_LOG.md"));
emit("notebook/TRIALS.toml", readNotebookRecord("TRIALS.toml"));
for (const doc of ["STATEMENTS.md", "TRUST_MODEL.md", "MUTATION_AUDIT.md", "HUNTS.md"])
  emit(`rigor/${doc}`, readFileSync(join(root, "../docs/rigor", doc)));
// What the search palette can jump to without reading the index.
const NUMBERED = /^(\d+[A-Z]?(?:\.\d+)+|[A-K]\.\d+(?:\.\d+)*)\.?\s+(.+)$/;
const jumps = entries.flatMap((e) => [
  [e.label, e.title, e.url],
  ...e.sub.flatMap((s) => {
    const m = s.title.match(NUMBERED);
    return m ? [[/^\d/.test(m[1]!) ? `§${m[1]}` : m[1]!, m[2]!, `${e.url}#${s.id}`]] : [];
  }),
]);
emit("jump.json", JSON.stringify({ sections: jumps, ids: Object.fromEntries([...definitions].map(([id, d]) => [id, d.href])) }));
cpSync(staticDir, out, { recursive: true, filter: staticCopyFilter(staticDir, built.keys()) });
for (const [file, data] of built) emit(file, data);
emit(engine, wasmBytes);
if (existsSync(media)) cpSync(media, join(out, "media"), { recursive: true });
// The share cards are generated (`bun run stills`) and untracked. Without them every page falls back to the home
// card and its alt text, so the reviewed wording inventory (FW-61.06) no longer matches the rendered pages.
else console.warn(`No share media at ${media}: pages use the home card, and the wording review will report ` +
  "missing passages. Run `bun run stills` or set MEDIA_DIR to the release media.");
for (const [font, pkg, file] of [
  ["inter-latin", "inter", "inter-latin-opsz-normal"],
  ["inter-greek", "inter", "inter-greek-opsz-normal"],
  ["mono-latin", "jetbrains-mono", "jetbrains-mono-latin-wght-normal"],
  ["mono-greek", "jetbrains-mono", "jetbrains-mono-greek-wght-normal"],
] as const) {
  const dir = join(root, "node_modules/@fontsource-variable", pkg);
  emit(`fonts/${font}.woff2`, readFileSync(join(dir, "files", `${file}.woff2`)));
  if (!existsSync(join(out, `fonts/${pkg}-license.txt`))) emit(`fonts/${pkg}-license.txt`, readFileSync(join(dir, "LICENSE")));
}
emit(
  "sitemap.xml",
  `<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${[
    "/",
    "/uses/",
    "/notebook/",
    "/research/",
    "/research/measurements/",
    FOAM_PATH,
    ...batchTools.map(tool => tool.path),
    CATALOG_PATH,
    SCAN_PATH,
    ...cards.map((c) => `/notebook/${c.slug}/`),
    "/plan/",
    "/search/",
    ...entries.map((e) => e.url),
  ]
    .map((p) => `<url><loc>${origin}${p}</loc></url>`)
    .join("")}</urlset>`,
);
emit("robots.txt", `User-agent: *\nAllow: /\nSitemap: ${origin}/sitemap.xml\n`);
// Read by hosts that take a headers file; everything under these paths has a hash in its name.
emit(
  "_headers",
  "/assets/*\n  Cache-Control: public, max-age=31536000, immutable\n/assets/*.wasm\n  Content-Type: application/wasm\n/fonts/*\n  Cache-Control: public, max-age=31536000, immutable\n",
);
console.log(
  `Built plan ${version}: ${entries.length} reader entries, ${definitions.size} linked identifiers, ${bytes.length} Markdown bytes; ${cards.length} notebook studies.`,
);
if (untracked.size)
  console.warn(`${untracked.size} linked repository files are not committed yet, so their GitHub links fail until they are pushed:\n  ${[...untracked].slice(0, 12).join("\n  ")}${untracked.size > 12 ? "\n  …" : ""}`);
void host;
if (process.env.FCHEM_PUBLICATION === "1") console.log("FW-68.02 publication build complete");
