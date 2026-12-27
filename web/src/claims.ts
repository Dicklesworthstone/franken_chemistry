/** Public claims are the actual sentences in the reviewed sections, never a second paraphrase.
 * Each section shares a link and evidence. A digest covers the complete ordered copy (including
 * numbers in tables), the proof description, and every cited input. Three source counts are
 * checked against a fresh scan and pinned by their position and meaning. No build writes approval. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { checkCalculators, checkJourneys, network, seal, touch } from "./claim-checks";
import { readPinnedManifest, readReviewRecord } from "./check-wasm";
import { engineProblem } from "./engine-pin";
import { jb02, recipePath, root, wasmBytes, weighingPath } from "./facts";
import { audit, comparison, proofLine, reviewNotes } from "./formal";
import { claimEvidenceSummary, proofGuide, proofSteps } from "./rigor";
import { escape, keep } from "./html";
import { home } from "./home";
import { usesPage } from "./uses";
import { blob } from "./layout";
import { entries, ref, words } from "./plan";
import { bindSourceCounts, recountRust } from "./source-claims";

const plan = "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md";
const wasm = "web/wasm/pkg/engine.wasm";
const rust = [wasm, "web/src/figures/engine.ts", "web/src/figures/shared.ts"];
const mass = "crates/fchem-elements/data/ciaaw-2024.tsv";
const receipt = ["web/src/figures/receipt.ts", "web/src/figures/receipt.test.ts",
  "crates/fchem-admit/src/admit/checks.rs", "crates/fchem-xcheck/data/ciaaw-2024-second.tsv",
  "crates/fchem-xcheck/data/codata-2022-mu.tsv"];
const policy = ["registries/claim_statements.toml", "registries/trust_model.toml"];
const batch = [weighingPath, recipePath, ...rust, "web/src/figures/weigh-evidence.ts"];
const coating = ["transcript.jsonl", "protocols.toml", "foils.toml", "nulls.toml"].map(f => jb02.path + "/" + f);
const journeys = [touch + "/transcript.jsonl", touch + "/recipes/known-answer.toml",
  touch + "/cards/synthetic-gf-02a-pcm.toml", network + "/transcript.jsonl", ...coating];
const contact = ["docs/lab-notebook/contact/precontact.md", "docs/lab-notebook/contact/fit.json",
  "docs/lab-notebook/contact/robot.json", "docs/lab-notebook/contact/original/frozen.sha256",
  "docs/delivery/BD-554/contact_replay.py", "docs/delivery/BD-554/sensor.py",
  "web/src/notebook/cards/contact.json", "web/src/contact.ts"];
const source = "web/src/facts.ts";
const counterInputs = [source, "web/src/source-claims.ts", "web/src/source-claims.test.ts"];
const trials = ["docs/lab-notebook/TRIALS.toml", "web/src/notebook.ts"];
const cooling = "docs/lab-notebook/cooling-rate/published.json";
const origin = ["crossing.json", "bridge-score.json", "rounding.json"].map(f => "docs/delivery/BD-554/origin/diagnostics/" + f);
const bonds = ["rest.json", "redistribute.json", "warm.json"].map(f => "docs/lab-notebook/coating-mechanics/" + f);
const card = (...slugs: string[]) => slugs.map(s => "web/src/notebook/cards/" + s + ".json");
type Test = [file: string, name: string];
const lab: Test = ["claims", "the shipping module reproduces the chemistry and refusal examples"];
const recorded: Test = ["claims", "the recorded journeys retain the failed and absent stages"];
const study: Test = ["notebook", "a published comparison keeps its denominator, selection rule, controls and endpoint"];
const transfer: Test = ["contact", "the contact study displays every forecast on the correct set of trials"];
const tally: Test = ["findings", "every forecast sits on the side of the scoreboard that its own numbers put it on"];
type Evidence = { title: string; detail: string; inputs: string[]; test?: Test; section?: string };
function proof(title: string, detail: string, inputs: string[], test?: Test, section?: string): Evidence {
  return { title, detail, inputs: [...new Set([...inputs, ...(section ? [plan] : [])])], test, section };
}

export const topics: Record<string, Evidence> = {
  "fig-hero": proof("The water term", "With water left blank the module refuses the dose. At 3.5 parts per hundred it includes 1400/3603 equivalents from water. The animation illustrates the recipe and cannot predict foam rise.", rust, lab),
  stats: proof("What the counters count", "We scan crate sources for standalone test attributes and match-arm codes. A second scan checks the displayed line and test counts. Those counts say nothing about how many tests passed. The module size is a local gzip measurement.", [...counterInputs, wasm, ...trials], lab),
  idea: proof("What works and what does not", "The calculators run in the browser module. The review of 22 December sets out what they can be used for, and says that nobody can yet choose a cooling foam or qualify a coating with this project. The build stops if that sentence leaves the review.", [...rust], lab),
  findings: proof("Where the eight results come from", "Each tile repeats a number from a study's reviewed card or a table in the archive, and the build stops if the source no longer says it. The tag is the verdict on the whole study. All the forecasts are estimates.", [...card("cooling-rate", "coating-mechanics", "thermal-memory", "acoustic", "surface", "contact", "heat-flow"), ...bonds], ["findings", "every tile opens its own study and carries that study's verdict"]),
  "foam-stage": proof("Touching the same foam again", "The page solves the study's heat equations for both foams. With 5 minute rests and 10 minute freezing it matches the archived heat of all three touches to 0.0001 J/m². The melting and freezing times are assumptions, and no repeated touch has been measured. The colours follow the solution. The sparks and the size of the foam are drawn.", [cooling, "web/src/scenes/contact-model.ts", ...card("cooling-rate")], ["scenes/contact-model", "the page's contact model reproduces the archived three-contact run"]),
  "gas-stage": proof("Two sizes of nitrogen box", "The archived grand canonical simulations give the odds of every molecule count at one activity, and reweighting carries those odds to the others. The scene draws its counts from them. The positions of the molecules and the pace of the changes are drawn. The structure-only errors compare the forecast with reference values for nitrogen.", [...origin, "web/src/scenes/boxes.ts", "web/src/phase-comparison.ts"], ["scenes/boxes", "each box is liquid as often as the archived curves say"]),
  "coating-stage": proof("Which bonds never broke", "The shares are archived model output for the weakest depth layer of the coating's body. The run shown kept the most of the 13 in 20 that met the original recovery test after two hours. The thresholds of a tenth and a half were set after that comparison. Nobody has measured these films. The strands are drawn.", [...bonds, ...card("coating-mechanics"), "web/src/scenes/coat-view.ts"], ["findings", "the coating scene plays the archived run that kept the most and joined up again"]),
  progress: proof("How the forecasts are counted", "Each row repeats a score and its limit from a study's reviewed card or from the structure-only report. The test recomputes the rows that print both. The dates are the days the work was committed. The trial scopes were rebuilt after scoring, so the archive cannot show that a forecast came first.", [...card("thermal-memory", "thermal-memory-extension", "surface", "contact", "coating-kinetics", "heat-flow"), trials[0]!], tally),
  try: proof("The engine console", "The console calls fc_smiles for structures and fc_formula plus fc_admit for formulas and molar mass. A formula such as Fe2+ shows the literal count and the alternative ion spelling. A reaction with that notation asks which charge you mean. Pasted subscripts or state labels can trigger a spelling suggestion. For CO(g) the console offers CO1, preserving one carbon and one oxygen. It makes no offer for the ambiguous CCO(l). Reactions without coefficients go to the balancer. Supplied coefficients go to the conservation checker. The test exercises every example in the packaged module. The timer covers the calls that answer the input and excludes the display ledger.", [...rust, ...receipt, "web/src/figures/console-kind.ts", "web/src/figures/console-view.ts", "web/src/figures/console-section.ts", "web/src/figures/console.ts", "web/src/figures/charge-choice.ts"], ["figures/console", "every console example reaches its operation and returns what the page shows"]),
  glance: proof("What runs locally", "The module exports eight operations besides buffer handling. The figures also include examples and recorded results. The calculators and the engine console recompute a result from your inputs.", [...batch, mass, ...coating], lab),
  for: proof("Who can use the examples", "The recipe and coating examples demonstrate the calculations and their limits. The plan describes the larger workflows.", [...batch, ...coating], recorded, "31"),
  problem: proof("What a number leaves out", "These examples illustrate how the basis, method and range of a measurement affect its interpretation.", [], undefined, "1"),
  losses: proof("Four illustrations", "The curves illustrate assumptions in the design. They are unsuitable for predicting a product lifetime.", ["web/src/figures/losses.ts"], undefined, "1"),
  chemistry: proof("From structure to batch", "The checks exercise alternative spellings, ambiguous balances, a complete recipe and conflicting readings.", batch, lab),
  molecules: proof("Molecular identity", "The two traversals CO and OC must return the same molecular ID. The mass interval uses the declared atomic weights. The parser covers a subset of SMILES.", [...rust, mass, ...policy], lab),
  balance: proof("Conservation", "Six presets return primitive integer coefficients and a BLAKE3 certificate. Two get refusals. The solver uses the nullspace of the element and charge equations. Supplied coefficients go to the conservation checker and the ledger recounts the terms at the submitted scale. Neither operation establishes yield or feasibility.", [...rust, ...policy, "web/src/figures/balance.ts", "web/src/figures/console-kind.ts", "web/src/figures/charge-choice.ts", "web/src/figures/console.test.ts"], lab),
  compiler: proof("Recipe completeness", "The original file must compile. Deleting its water slot or disabling water accounting must produce a typed refusal.", [recipePath, ...rust, ...policy], lab),
  weigh: proof("One calibration for the whole batch", "At 60 mg one calibration works. At 61 mg the readings conflict jointly. At 78 mg a single reading fails. The test also checks every selectable reading against a separate calculation.", [...batch, "web/src/weigh-oracle.ts"], ["figures/weigh-evidence", "the real engine reproduces the entire strip including the two individual-fit boundaries"]),
  materials: proof("Cooling pad and coating", "J-A-01 uses a synthetic 30% capsule fraction. A full transition at 200 kJ/kg of capsules gives 60 kJ/kg of composite, with a stated 5% half-width on the input. The estimate grants no use. Touch and sustained cooling are absent. The anchor run refused identity (FCHEM-DATA-RIGHTS-PURPOSE) before the calculation. J-B-01 evaluated stoichiometry but left the network and the verdict absent.", journeys, recorded),
  gpc: proof("A change of basis", "Equal amounts at 100 and 300 g/mol give Mn of 200 on a number basis and 150 on a weight basis. The editable examples have the same Mn and Mw, 250 and 280 g/mol. A has the larger mass share below 200 g/mol, B below 300 and A below 400. Direct counts check every cutoff interval for all 6,400 ordered pairs of 80 synthetic distributions.",
    [...rust, ...policy, "web/src/gpc-input.ts", "web/src/batch-input.ts", "web/src/batch-math.ts", "web/src/figures/gpc.ts"],
    ["gpc-input", "each strict interval matches direct counts for every pair of 80 small distributions"]),
  history: proof("Exposure order", "Swapping the damp and bake steps preserves 612,000 seconds but changes the exposure ID. That difference alone predicts no damage.", [...rust, ...policy], lab),
  claims: proof("Scope of a claim", "The plan separates origin, mathematical form and permission to use a result. A grant for one operation confers no other grant.", policy, undefined, "6"),
  passport: proof("Reading a passport", "The examples illustrate the admission rules. A model estimate cannot earn a model-free enclosure label.", [...policy, "web/src/figures/passport.ts"], undefined, "7"),
  admit: proof("Recomputing a molar mass", "K-VER decides admission. The second checker compares both exact endpoints using separate arithmetic and tables. Neither establishes the composition of an actual sample.", [...rust, mass, ...receipt, ...policy], ["rigor", "the admission presets enclose both exact mass endpoints and refuse altered claims"]),
  refusals: proof("A service-life question", "The archived J-B-02 response refused a service-life prediction and recorded a measurement plan.", coating, recorded),
  replay: proof("Reading the coating transcript", "Seven stages include a refusal and an absent durability screen. The six proposed steps have illustrative costs. This replay cannot establish how long the coating will last.", coating, recorded),
  codes: proof("Refusal codes", "The count uses distinct strings matched in crate source. The examples show why a request may be refused.", [source, ...coating], recorded, "29"),
  gym: proof("What the robot study tested", "One session supplied 30 calibration contacts and 240 test contacts. The score files do not establish who saw the outcomes before scoring.", contact, transfer),
  nulls: proof("Three contact tests", "Each condition needs mean absolute error at most 0.5 K. For each pine condition the model must also reduce error by at least 25% against each control. The smaller limit wins. Pooled error cannot decide the result.", contact, transfer),
  foils: proof("Coating controls", "Three documented foils describe shortcuts that an experiment should rule out. Their inclusion does not establish that a coating works.", coating, recorded),
  notebook: proof("Reading the research archive", "Study cards summarize recorded trials. Evidence of a recorded forecast cannot, by itself, establish blindness.", trials, study),
  studies: proof("Scores and controls", "The notebook checks the population, endpoint and alternatives behind each displayed comparison. An open trial has no scored result.", trials, study),
  build: proof("Run limits", "The project specifies a budget per run. Only the host receipt can establish which resource limits were enforced.", [source], undefined, "46"),
  agent: proof("Local calls", "The examples send arguments to the browser module. They show the response schema and typed errors without launching a native process.", [...rust, "web/src/figures/agent.ts"], lab),
  stack: proof("Workspace inventory", "The source scan reads crate manifests and checks each library root for the unsafe-code prohibition. A second scan checks the standalone test count. This does not audit dependencies.", [...counterInputs, "Cargo.toml"], recorded),
  rigor: proof("What the proofs cover", "K-VER checks the submitted enclosure against the pinned table. Lean treats finite binary64 values as exact rationals and proves the final rounding bounds. Each log digest below covers the linked line without its line ending.", [...policy, mass, ...receipt, ...rust, "docs/rigor/classes.json", reviewNotes, audit, comparison, "web/src/formal.ts"], lab, "7"),
  next: proof("Planned experiments", "The roadmap describes intended capabilities. See the cooling and coating transcripts for what actually ran.", journeys, recorded, "54"),
  library: proof("Counting the plan", "The reader counts the sections it renders, excluding the introduction, and rounds the whitespace-delimited word count to the nearest thousand.", ["web/src/plan.ts"], undefined, "1"),
  readme: proof("Current scope", "The seal records four literature packs. The browser checks illustrative data and the transcripts record where the three journeys stop. None of those results grants product validation.", [source, seal, ...batch, ...journeys, ...policy], recorded, "6"),
};

/** The /uses/ page's sections. Their copy carries the engine's answers, so a changed answer changes the digest. */
const uses = ["web/src/uses.ts", "web/src/depict.ts"];
const shown: Test = ["uses", "every number on the uses page is the shipping engine's answer"];
export const usesTopics: Record<string, Evidence> = {
  uses: proof("What the page counts", "Each count is the length of a list on this page, and the shipping module computes every entry in those lists when the page is built. The import count is read from the module itself.", [...rust, ...uses], shown),
  chain: proof("One illustrative coating", "Each ID is a hash of canonical content, so equal IDs mean equal content. An ID says nothing about how a coating performs. The recipe and the batch record are illustrative and describe no product.", [...rust, ...uses, recipePath, weighingPath, mass], ["uses", "the identity chain recomputes and its IDs follow their content"]),
  reactions: proof("What a balance shows", "Each balance is the smallest whole-number solution of the element, isotope-label and charge equations, and the ledger recounts the atoms with the same formula reader. Conservation says nothing about yield, rate, equilibrium or whether a reaction runs. The calcium silicate hydrate is an idealised formula.", [...rust, ...uses], shown),
  wall: proof("What an ID covers", "The reader covers a subset of SMILES and declares its hydrogen and aromaticity conventions. The mass ranges use the CIAAW 2024 intervals, which apply to normal terrestrial material. The page lays out the drawings, and they carry no geometry.", [...rust, ...uses, mass, ...policy], ["uses", "a drawing keeps its bonds near one length and no two atoms on top of each other"]),
  catches: proof("The engine's responses", "Each card shows the module's response to the input shown: a refusal's reason or next action word for word, or the fields of an answer it accepted. A refusal means the input is incomplete or inconsistent by the engine's rules. An accepted input can still describe the wrong chemistry.", [...rust, ...uses, recipePath, weighingPath], ["uses", "every mistake card shows the engine's response"]),
  roles: proof("Runs, recorded or planned", "Steps marked as running today recompute on the home page from your input. Recorded steps replay archived transcripts or notebook studies. Worked examples show the format on illustrative values. Planned steps are scenarios from the plan, and their milestones are targets.", [...uses, ...journeys, ...trials], undefined, "5"),
  company: proof("The engine's boundary", "A WebAssembly module without imports cannot perform input or output by itself. The site's scripts fetch the module and static site files, and send no calculator input. The crate count and the unsafe-code check come from the source scan.", [wasm, source, ...uses, "web/src/figures/engine.ts", "web/static/site.js"], ["uses", "the engine module imports nothing and the site scripts send no input"]),
  start: proof("Where to try it", "The console runs the same module on your input. Its section on the home page describes what it checks.", [...rust, ...uses]),
};

export function proofLinks(body: string, registry: Record<string, Evidence> = topics) {
  const writer = new HTMLRewriter();
  for (const [id, item] of Object.entries(registry)) {
    if (id === "readme") continue;
    writer.on(id === "stats" ? "#stats .stats" : `#${id} .lede, #${id} .kicker`, {
      element(el) {
        el.after(`<a class="proof-link" data-proof="${id}" href="/evidence/#${id}" aria-label="How we know · ${escape(item.title)}">How we know</a>`, { html: true });
      },
    });
  }
  return writer.transform(body);
}

export function landingPage() {
  const count = (Math.round(words / 1000) * 1000).toLocaleString("en-US");
  return proofLinks(keep(home({ ref, sections: entries.length - 1, words: count })));
}

export function usesLanding() {
  return proofLinks(keep(usesPage()), usesTopics);
}

const normalize = (text: string) => text.replaceAll("\u2060", "").replace(/\s+/g, " ").trim();
const digest = (bytes: string | Uint8Array) => createHash("sha256").update(bytes).digest("hex");
export const read = (path: string) => path === audit || path === comparison ? proofLine(path) : readFileSync(join(root, path));
const ids = Object.keys(topics).filter(id => id !== "readme");

/** Record all the text, including captions, controls, numbers and collapsed details.
 * Scoping it here also catches a section moved or added outside the registry. */
function sections(html: string, ids: string[]) {
  const copy = new Map<string, string>();
  const links = new Set<string>();
  let active = "";
  let outside = "";
  const writer = new HTMLRewriter().on("main", {
    text(chunk) {
      if (active) copy.set(active, copy.get(active)! + chunk.text);
      else outside += chunk.text;
    },
  }).on("main p, main li, main h1, main h2, main h3, main h4, main summary, main button, main [data-proof]", {
    element(el) {
      if (!active) return;
      const id = active;
      const boundary = () => { copy.set(id, copy.get(id)! + "\n"); };
      boundary();
      el.onEndTag(boundary);
    },
  }).on("main [data-proof]", {
    element(el) {
      const id = el.getAttribute("data-proof")!;
      assert(active === id && !links.has(id) && el.getAttribute("href") === "/evidence/#" + id, "Bad evidence link " + id);
      links.add(id);
    },
  });
  for (const id of ids) writer.on("main #" + id, {
    element(el) {
      assert(!active && !copy.has(id), "Overlapping or duplicate claim " + id);
      copy.set(id, "");
      active = id;
      el.onEndTag(() => { active = ""; });
    },
  });
  writer.transform(html);
  // Any new content outside these groups requires an explicit evidence link.
  assert(!normalize(outside), "Unregistered public text: " + normalize(outside).slice(0, 110));
  return { copy, links };
}

export function claims(html: string, readme = read("README.md").toString()) {
  const { copy, links } = sections(html, ids);
  copy.set("readme", readme);
  return Object.entries(topics).map(([id, evidence]) => {
    const text = copy.get(id) ?? "";
    const sentences = text.split(id === "readme" ? /\n\s*\n/ : /\n/).map(normalize).filter(Boolean)
      .flatMap(block => block.split(/(?<=[.!?])\s+/));
    assert(sentences.length && (id === "readme" ? text.includes("[How we know](web/src/claims.ts)") : links.has(id)), "Missing claim or evidence link " + id);
    return { id, page: id === "readme" ? "README.md" : "/#" + id, sentences, evidence };
  });
}

/** The same record for /uses/. */
export function usesClaims(html: string) {
  const { copy, links } = sections(html, Object.keys(usesTopics));
  return Object.entries(usesTopics).map(([id, evidence]) => {
    const sentences = (copy.get(id) ?? "").split(/\n/).map(normalize).filter(Boolean)
      .flatMap(block => block.split(/(?<=[.!?])\s+/));
    assert(sentences.length && links.has(id), "Missing claim or evidence link " + id);
    return { id, page: "/uses/#" + id, sentences, evidence };
  });
}

function reviewed(): Record<string, string> {
  const record = readReviewRecord(join(root, "web/src/claim-review.json"));
  for (const [name, hash] of Object.entries(record)) {
    if (typeof hash !== "string" || !/^[a-f0-9]{64}$/.test(hash)) throw Error("Invalid claim digest for " + name);
  }
  return record as Record<string, string>;
}

// The weighing figure embeds the certificate requirement in its JSON. Keep the
// entire record under review in both modes. A publication cannot use the preview.
function matchesReview(id: string, hash: string, review: Record<string, string>, publication: boolean) {
  if (id === "weigh") {
    if (hash === review["weigh:publication"]) return true;
    if (publication) return false;
  }
  return hash === review[id];
}

function reviewHash(row: ReturnType<typeof claims>[number], counts: ReturnType<typeof recountRust>) {
  const sentences = bindSourceCounts(row.id, row.sentences, counts);
  return digest(JSON.stringify({ ...row, sentences }));
}

// Print the exact passages a reviewer needs, without modifying the approved digests.
if (import.meta.main) {
  const review = reviewed();
  const counts = recountRust(root);
  for (const row of [...claims(`<main>${landingPage()}</main>`), ...usesClaims(`<main>${usesLanding()}</main>`)]) {
    const hash = reviewHash(row, counts);
    if (!matchesReview(row.id, hash, review, process.env.FCHEM_PUBLICATION === "1") || Bun.argv.slice(2).includes(row.id)) {
      console.log(row.page, hash, row.evidence);
      for (const sentence of row.sentences) console.log(sentence);
    }
  }
  checkEvidence();
}

// Check before rendering too. Otherwise a changed weighing record can break the
// calculator before the failure can identify the public claims it invalidated.
export function checkEvidence(load = read, review = reviewed()) {
  const users = new Map<string, string[]>();
  const errors: string[] = [];
  // The site emits the bytes cached by facts.ts. Check those as well as the current file on disk.
  const problem = engineProblem(wasmBytes, review[wasm] ?? "", readPinnedManifest(root));
  if (problem) errors.push(problem);
  for (const id of Object.keys(usesTopics)) assert(!(id in topics), "A uses section shares an id with the home page: " + id);
  for (const [id, item] of Object.entries({ ...topics, ...usesTopics })) {
    const inputs = [...item.inputs, "web/src/claim-checks.ts"];
    if (item.test) {
      const [suite, name] = item.test;
      const path = "web/src/" + suite + ".test.ts";
      inputs.push(path);
      try {
        if (!load(path).toString().includes(`test("${name}",`)) errors.push(`${id}: missing test ${name}`);
      } catch { errors.push(`${id}: missing test file ${path}`); }
    }
    assert(inputs.length, "Missing evidence for " + id);
    for (const path of inputs) {
      if (!users.has(path)) users.set(path, []);
      users.get(path)!.push(id);
    }
  }
  for (const [path, ids] of users) {
    try {
      if (digest(load(path)) !== review[path]) errors.push(`${ids.join(", ")}: changed evidence ${path}`);
    } catch { errors.push(`${ids.join(", ")}: missing evidence ${path}`); }
  }
  if (errors.length) throw Error(errors.join("\n"));
  assert.match(review["weigh:publication"] ?? "", /^[a-f0-9]{64}$/);
  assert.notEqual(review["weigh:publication"], review.weigh);
  assert.equal(Object.keys(review).length, users.size + Object.keys(topics).length + Object.keys(usesTopics).length + 1, "Stale public claim review");
}

export function checkClaims(html: string, readme?: string, publication = process.env.FCHEM_PUBLICATION === "1") {
  const review = reviewed();
  const counts = recountRust(root);
  const changed = claims(html, readme).filter(row => !matchesReview(row.id, reviewHash(row, counts), review, publication));
  if (changed.length) throw Error("Review changed claims: " + changed.map(row => row.page).join(", "));
  const links: (string | null)[] = [];
  new HTMLRewriter().on("#rigor .rg-ladder li.today .proof-link", {
    element(el) { links.push(el.getAttribute("href")); },
  }).transform(html);
  assert.deepEqual(links, proofSteps.map(id => "/evidence/#proof-" + id), "Wrong proof link on the evidence ladder");
  checkCalculators();
  checkJourneys();
}

export function checkUses(html: string) {
  const review = reviewed();
  const changed = usesClaims(html).filter(row => digest(JSON.stringify(row)) !== review[row.id]);
  if (changed.length) throw Error("Review changed claims: " + changed.map(row => row.page).join(", "));
}

export function evidencePage(engine: string) {
  const hashes = reviewed();
  return `<article class="proofs wrap"><h1>How we know</h1>
<p>These checks run on the browser module, source files and archived results. They can catch a changed input or an incorrect calculation. Experiments are still needed to test a material.</p>
<p>Theorem links open the audited revision. Other repository links follow the main branch. Compare the SHA-256 digests below to check whether the source still matches this build.</p>
${Object.entries({ ...topics, ...usesTopics }).map(([id, item]) => {
    const files = item.inputs.map(path => {
      const href = path === wasm ? engine : path === plan ? ref(item.section!) : blob(path);
      const label = path === plan ? "Plan §" + item.section : path;
      return `<p><a href="${href}">${escape(label)}</a><br><code>${hashes[path]}</code></p>`;
    });
    return `<section id="${id}"><h2>${escape(item.title)}</h2><p>${escape(item.detail)}</p>
${claimEvidenceSummary(id)}
${item.test ? `<p>Related test · <a href="${blob("web/src/" + item.test[0] + ".test.ts")}">${escape(item.test[1])}</a></p>` : ""}
<details><summary>Sources and SHA-256</summary>${files.join("")}</details>
<a class="proof-link" href="${id === "readme" ? blob("README.md") : (id in usesTopics ? "/uses/#" : "/#") + id}">Return to ${id === "readme" ? "README" : id in usesTopics ? "the uses page" : "the example"}</a></section>`;
  }).join("")}${proofGuide()}</article>`;
}
