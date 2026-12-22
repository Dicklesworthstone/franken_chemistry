/** The home page's rigor section: the rules the code enforces today, the FW-56 to FW-62 bead programs that extend them,
 * and round two (FW-63 to FW-70), which tries to break them. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { escape } from "./html";
import { massChecks } from "./figures/receipt";
import { audit, comparison, proofs, reviewNotes, theoremSource } from "./formal";
import { blob, repo } from "./layout";
import { icon, title } from "./parts";

type Ref = (id: string) => string;
/** A step that runs today names the statement and evidence class that back it; a planned step names its bead. */
type Step = [bead: string, name: string, line: string, needs?: [statement: string, rung: Rung | "lean"]];
type Rung = "consistency" | "certified" | "independent";

type Statement = {
  title: string; docs: string; domain: string; proposition: string; convention: string;
  excludes: string; refused: string; family?: string; lean?: string[];
};
const { statement, pack } = Bun.TOML.parse(
  readFileSync(join(import.meta.dir, "../../registries/claim_statements.toml"), "utf8"),
) as { statement: Record<string, Statement>; pack: { ciaaw: { edition: string; blake3: string } } };
const { component, uses } = Bun.TOML.parse(
  readFileSync(join(import.meta.dir, "../../registries/trust_model.toml"), "utf8"),
) as { component: Record<string, { shared: string; residual: string }>; uses: Record<string, string[]> };

/** Evidence classes computed from the tree by check_statements.py (FW-70.01); the site build re-derives them. */
const classes = JSON.parse(readFileSync(join(import.meta.dir, "../../docs/rigor/classes.json"), "utf8")) as {
  statements: Record<string, { rung: Rung; evidence: Partial<Record<Rung | "lean", string[]>> }>;
};
export const CLAIM_STATEMENTS = JSON.parse(
  readFileSync(join(import.meta.dir, "claim-statements.json"), "utf8"),
) as Record<string, readonly string[]>;
export const RUNGS: readonly Rung[] = ["consistency", "certified", "independent"];
// "lean" is evidence beside the rungs: proofs over the rationals of a transcription of the Rust, never a rung.
export const RUNG_NAME: Record<Rung | "lean", string> = {
  consistency: "tested", certified: "certified", independent: "independently checked", lean: "proved in Lean",
};
const RUNG_LINE: Record<Rung, string> = {
  consistency: "The engine’s own tests refuse the weaker reading. The same code computes and checks.",
  certified: "Exact rational endpoints, reported with a binary64 enclosure rounded outward. The outward rounding has its own tests.",
  independent: "A second implementation that shares no code with the engine is run against it.",
};
function classOf(id: string) {
  const c = classes.statements[id];
  if (!c) throw Error(`No computed evidence class for ${id}; rerun check_statements.py --write-classes`);
  return c;
}

export type CompositeEvidence = { rung: Rung; weakest: string[]; statements: string[] };

/** FW-70.02: compute a public claim's evidence class as the weakest link over the statements it uses. */
export function compositeClass(
  statementIds: readonly string[],
  statementClasses: Record<string, { rung: Rung }> = classes.statements,
): CompositeEvidence {
  if (!statementIds.length) throw Error("Composite claim requires at least one statement ID");
  const unique = [...new Set(statementIds)].sort();
  if (unique.length !== statementIds.length) throw Error("Duplicate statement ID in composite claim");
  let minIdx = RUNGS.length;
  for (const id of unique) {
    const entry = statementClasses[id];
    if (!entry) throw Error(`Unknown statement ID in composite claim: ${id}`);
    const idx = RUNGS.indexOf(entry.rung);
    if (idx < 0) throw Error(`Invalid rung ${entry.rung} for ${id}`);
    if (idx < minIdx) minIdx = idx;
  }
  const rung = RUNGS[minIdx]!;
  const weakest = unique.filter(id => statementClasses[id]!.rung === rung);
  return { rung, weakest, statements: unique };
}

/** FW-70.02: render the computed weakest-link class line for one How-we-know section. */
export function claimEvidenceSummary(
  claimId: string,
  statementClasses: Record<string, { rung: Rung }> = classes.statements,
  claimMap: Record<string, readonly string[]> = CLAIM_STATEMENTS,
): string {
  const used = claimMap[claimId];
  if (!used?.length) return "";
  const comp = compositeClass(used, statementClasses);
  const label = (id: string) => `${statement[id]?.title ?? id} (${id})`;
  const weakestList = comp.weakest.map(id => `<code>${escape(id)}</code>`).join(", ");
  const usedList = comp.statements.map(id => `${escape(label(id))}: ${escape(RUNG_NAME[statementClasses[id]!.rung])}`).join("; ");
  return `<p class="rg-composite" data-claim="${escape(claimId)}" data-rung="${comp.rung}" data-weakest="${escape(comp.weakest.join(","))}"><b>Computed evidence class: ${escape(RUNG_NAME[comp.rung])}</b> · weakest link: ${weakestList} <span class="rg-used">(${usedList})</span>.</p>`;
}

/** A previously built module can still run after the data behind the figures have changed. */
export function checkAdmissionSource(result: Record<string, unknown>) {
  if (result.ok !== true || result.colour !== "Verified" || result.semantics !== "CertifiedEnclosure" ||
      result.table !== `${pack.ciaaw.edition}@${pack.ciaaw.blake3}`)
    throw Error("The K-VER receipt does not identify a verified enclosure from the pinned CIAAW table");
  if (massChecks(result)?.count !== 2)
    throw Error("The admission preset needs two independent endpoint checks");
}

/** Keep the assumptions available beside the corresponding live result, including without JavaScript. */
export function claimDetails(label: string, ...ids: string[]) {
  const rows = ids.map((id) => {
    const s = statement[id];
    if (!s) throw Error(`Missing claim statement ${id}`);
    const rung = classOf(id).rung;
    return `<article data-statement="${escape(id)}"><h4>${s.family ? "K-VER · " : ""}${escape(s.title)}</h4>
<p>${escape(s.docs)}</p><p>${escape(s.domain)}</p><p>${escape(s.proposition)}</p><p>${escape(s.convention)}</p>
<p>${escape(s.excludes)}</p><p class="rg-counter"><b>Incorrect inference</b> “${escape(s.refused)}”</p>
<p class="rg-class" data-rung="${rung}"><b>Evidence class: ${RUNG_NAME[rung]}</b> ${escape(RUNG_LINE[rung])}</p></article>`;
  });
  const sources = new Set(ids.flatMap((id) => {
    if (!uses[id]?.length) throw Error(`Missing trust record for ${id}`);
    return uses[id];
  }));
  const notes = [...sources].map((key) => {
    const item = component[key];
    if (!item) throw Error(`Missing trust component ${key}`);
    return `<p data-dependency="${escape(key)}">${escape(item.shared)} ${escape(item.residual)}</p>`;
  });
  return `<details class="rg-claims"><summary>${escape(label)}</summary>
${rows.join("")}<a class="more" download href="/rigor/STATEMENTS.md">Definitions and refusal tests (Markdown)${icon("out")}</a>
<details><summary>Which checks share code or data?</summary>${notes.join("")}
<a class="more" download href="/rigor/TRUST_MODEL.md">Dependencies and assumptions (Markdown)${icon("out")}</a></details></details>`;
}

/** Two claims followed up the evidence ladder. A step whose bead is "" runs today; the rest are planned beads. */
const LADDERS: [name: string, sub: string, tone: string, steps: Step[]][] = [
  [
    "A molar mass",
    "The interval on the molecule card and in the admission gate",
    "#6ee7b7",
    [
      ["", "Exact arithmetic", "The rational calculation uses CIAAW 2024 intervals and CODATA 2022 Mᵤ. A second calculation rounds outward at each floating-point step.", ["molar-mass-enclosure", "certified"]],
      ["", "Recomputed at admission", "K-VER recomputes the interval and admits only an exact match.", ["kver-molar-mass", "certified"]],
      ["", "A second checker", "Written clean-room, with its own arithmetic and its own transcription of the CIAAW tables, which matches the reference digit for digit.", ["molar-mass-enclosure", "independent"]],
      ["", "A Lean proof", "Rounding the lower endpoint down and the upper endpoint up gives the tightest binary64 interval that contains the exact result.", ["molar-mass-enclosure", "lean"]],
    ],
  ],
  [
    "A batch verdict",
    "The weighing check on the repository’s coating record",
    "#fbbf24",
    [
      ["", "Exact elimination", "The shared calibration is solved in rational arithmetic, with no tolerance to tune.", ["weighing-command-match", "consistency"]],
      ["", "A witness for “consistent”", "A consistent batch comes back with the scale, offset and readings that explain it.", ["weighing-command-match", "consistency"]],
      ["", "A certificate for “flagged”", "A flagged batch names the readings that conflict, with a certificate a separate check confirms before the page shows it.", ["weighing-command-match", "consistency"]],
      ["", "A proof of completeness", `Lean shows the elimination misses no calibration, and its algorithm gives the Rust code’s verdict on all ${proofs.records.toLocaleString("en-US")} records compared.`, ["weighing-command-match", "lean"]],
    ],
  ],
];

// A step shown as running must be backed by the computed class it names, so a lost second checker or containment
// test turns the step's claim into a build failure instead of a stale page.
for (const [, , , steps] of LADDERS) {
  for (const [bead, name, , needs] of steps) {
    if (bead) continue;
    if (!needs) throw Error(`Ladder step "${name}" runs today but names no statement and evidence class`);
    if (!classOf(needs[0]).evidence[needs[1]]?.length)
      throw Error(`Ladder step "${name}" needs ${needs[0]} to be ${needs[1]}, which the computed classes do not support`);
  }
}

// The proof steps and the calculation's evidence class answer different questions.
export const proofSteps = LADDERS.flatMap(([, , , steps]) =>
  steps.flatMap(([bead, , , needs]) => !bead && needs?.[1] === "lean" ? [needs[0]] : []));

export function proofGuide() {
  const groups = Object.entries(statement).flatMap(([id, claim]) => {
    const references = classOf(id).evidence.lean ?? [];
    assert.deepEqual(references, [...(claim.lean ?? [])].sort(), "Stale proof references for " + id);
    if (!references.length) return [];
    const links = references.map(ref => {
      const { name, path } = theoremSource(ref);
      return `<li><a href="${repo}/blob/${proofs.revision}/${path}"><code>${escape(name)}</code></a></li>`;
    });
    return [`<section id="proof-${escape(id)}"><h2>${escape(claim.title)}</h2>
<p>These theorems cover the rational model. ${id === "molar-mass-enclosure"
  ? "Lean represents finite binary64 values exactly. Any pair that passes the endpoint check contains the tightest outward rounding. The water example shows why moving either tight bound one step inward fails. The Rust conversions and intermediate interval operations still need separate checks."
  : "Floating-point rounding and the Rust implementation need separate checks."}</p>
<ul>${links.join("")}</ul>
${id === "weighing-command-match" ? `<p><a href="${blob(comparison)}">Lean and Rust comparison</a> · ${proofs.records.toLocaleString("en-US")} records, zero differing verdicts.</p>` : ""}
<p><a href="${blob(audit)}">Lean audit</a> · <a href="${blob(reviewNotes)}">Scope and limits</a> · <a href="/#rigor">Return to the evidence ladder</a></p></section>`];
  });
  return groups.join("");
}

/** One card per program: the rule, what enforces it today, and what the bead program adds. */
const RULES: [bead: string, rule: string, glyph: Parameters<typeof icon>[0], today: string, link: [string, string], next: string, tone: string][] = [
  [
    "FW-56",
    "Labels come from computations",
    "claim",
    "Verified is reserved for model-free enclosures. A claim one floating-point step wider or narrower than the recomputed interval is denied.",
    ["Try the admission gate", "#admit"],
    "A lint that catches any status field a caller could set directly, so every label comes from a computation.",
    "#6ee7b7",
  ],
  [
    "FW-57",
    "Look for evidence behind a refusal",
    "answer",
    "Every flagged batch arrives with a conflict certificate from the Rust engine, re-checked before the page shows it. An audit sorts every refusal code by the evidence behind it.",
    ["Weigh a batch", "#weigh"],
    "Fix the six refusals that can still report an unknown result as an absence.",
    "#fbbf24",
  ],
  [
    "FW-58",
    "Which calculations agree?",
    "layers",
    "Open a receipt to compare the two calculations. They use separate formula readers, arithmetic and transcriptions of the same published tables. Reusing a calculation counts once.",
    ["Inspect a receipt", "#admit"],
    "K-VER decides admission. Requiring both calculations to agree would need a separate policy decision.",
    "#5cc8ff",
  ],
  [
    "FW-59",
    "Proofs cover what tests sample",
    "check",
    "Lean 4 proves the rational interval rules, the weighing and ordering rules, and the final rounding bounds for molar mass. The engine can return a wider interval because it rounds after intermediate operations.",
    ["Read the molar mass proof", "/evidence/#proof-molar-mass-enclosure"],
    "Have a second reviewer check the rounding statements. Verify the intermediate floating-point operations.",
    "#c4a7ff",
  ],
  [
    "FW-60",
    "Check whether a gate can fail",
    "test",
    "The weighing tests exercise both feasible batches and readings that conflict. A mutation audit built 359 variants of the molar-mass code, each with one small change. The tests now flag all but 12, and the audit argues that those 12 change nothing. The convergence-order gate fires once a planted error reaches 1.1 times its bound, and a copy built with a looser bound fails that check.",
    ["Read the mutation audit", "/rigor/MUTATION_AUDIT.md"],
    "False-alarm counts on thousands of clean variants, and the same mutation audit for the other crates behind this page.",
    "#ff8f70",
  ],
  [
    "FW-61",
    "Forecasts and scores can be traced",
    "evidence",
    "The notebook shows recorded alternatives, selection rules and misses. Masking is reported by the analyst. Two headline results were recomputed clean-room from their frozen protocols, and every compared value agrees.",
    ["Lab notebook", "/notebook/"],
    "Replicate the other scored studies from their protocols the same way, and have an outside lab run the decisive experiments.",
    "#bef264",
  ],
  [
    "FW-62",
    "Public sentences are checked too",
    "book",
    "How we know links every example to its checks, data and scope, and changed evidence is reviewed before it publishes.",
    ["Inspect the checks", "/evidence/"],
    "Extend the checks to more user interfaces as they ship.",
    "#f0abfc",
  ],
];

/** Round two, FW-63 to FW-70: programs that try to break the claims above. A row moves to "Runs today" only with a
 * result and a link to it. */
type Hunt = [bead: string, title: string, glyph: Parameters<typeof icon>[0], line: string, tone: string, today?: [string, string]];
const HUNTS: Hunt[] = [
  ["FW-63", "Push every input to its edge", "drill", "Inside each stated domain an answer, one step outside a refusal code, in Rust, the CLI and the browser alike. Counts run out to a billion.", "#6ee7b7", ["Read the results", "/rigor/HUNTS.md"]],
  ["FW-64", "Every case, not a sample", "list", "Every alkane skeleton up to twelve carbons counted against OEIS, and all 14,284,032 one- and two-element formulas run through both mass checkers.", "#5cc8ff", ["Read the results", "/rigor/HUNTS.md"]],
  ["FW-65", "Hunt for counterexamples", "search", "Thousands of re-spelled molecules from a corpus sealed before the hunt, with any failure shrunk to the smallest molecule that still breaks.", "#c4a7ff", ["Read the results", "/rigor/HUNTS.md"]],
  ["FW-66", "Standards on their own terms", "book", "OpenSMILES run against the specification’s own examples, and Hill-order formulas checked against a second implementation.", "#fbbf24", ["Read the results", "/rigor/HUNTS.md"]],
  ["FW-67", "Citations that resolve", "evidence", "Every DOI behind the plan and the notebook resolved and matched to its authors, year and title, with each cited number found in its source.", "#ff8f70"],
  ["FW-68", "Gates that bind", "test", "Each gate catches a planted fault on every run, and every shipped engine path has something that calls it and checks the answer.", "#bef264"],
  ["FW-69", "Displays never round inward", "check", "Every interval on every page, card and CLI line rounds outward, and the build checks each against the engine’s own endpoints.", "#f0abfc"],
  ["FW-70", "Strength from the weakest link", "layers", "Each claim’s evidence class computed from the checks that exist, and a claim built on others inherits the weakest.", "#7dd3fc"],
];

const href = (to: string, ref: Ref) => (to.startsWith("#") || to.startsWith("/") ? to : ref(to));

export function rigor(ref: Ref) {
  const ladders = LADDERS.map(
    ([name, sub, tone, steps]) =>
      `<figure class="rg-ladder reveal" style="--t:${tone}"><figcaption><span class="micro">Follow one claim</span><h3>${escape(name)}</h3><span>${escape(sub)}</span></figcaption><ol>${steps
        .map(
          ([bead, step, line, needs]) =>
            `<li class="${bead ? "bench" : "today"}"><span class="rg-dot" aria-hidden="true">${bead ? "" : icon("check")}</span><div><p class="rg-state">${bead ? `On the bench · <b>${bead}</b>` : `Runs today · <span data-rung="${needs?.[1]}">${RUNG_NAME[needs![1]]}</span>`}</p><h4>${escape(step)}</h4><p>${escape(line)}${!bead && needs?.[1] === "lean" ? ` <a class="proof-link" href="/evidence/#proof-${needs[0]}">Read the theorems</a>` : ""}</p></div></li>`,
        )
        .join("")}</ol></figure>`,
  ).join("");
  const rules = RULES.map(
    ([bead, rule, glyph, today, [label, to], next, tone]) =>
      `<li class="rg-rule reveal" style="--t:${tone}"><div class="rg-top"><span class="rg-icon" aria-hidden="true">${icon(glyph)}</span><span class="rg-bead">${bead}</span></div><h3>${escape(rule)}</h3><div class="road-ba"><p><span class="micro">Today</span>${escape(today)} <a href="${href(to, ref)}">${escape(label)}${icon("right")}</a></p><p class="to"><span class="micro">On the bench</span>${escape(next)}</p></div></li>`,
  ).join("");
  const programs = RULES.length;
  const hunts = HUNTS.map(
    ([bead, name, glyph, line, tone, today]) =>
      `<li style="--t:${tone}" class="${today ? "today" : "bench"}"><span class="rg-icon" aria-hidden="true">${icon(glyph)}</span><div><p class="rg-state">${today ? "Runs today" : "On the bench"} · <b class="rg-hunt-bead">${bead}</b></p><h4>${escape(name)}</h4><p>${escape(line)}${today ? ` <a href="${href(today[1], ref)}">${escape(today[0])}${icon("right")}</a>` : ""}</p></div></li>`,
  ).join("");
  return `<section class="rigor" id="rigor" data-chapter="rigor" aria-labelledby="rigor-title"><div class="wrap"><div class="sec-head wide reveal"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>Rigor</p><h2 class="d2" id="rigor-title">${title("Labels point at *evidence*.")}</h2><p class="lede">Follow two claims up the evidence ladder, then the programs that tie every label to its evidence: what runs today, and what is on the bench.</p></div><a class="more" href="${ref("6")}">How claims work${icon("right")}</a></div>
<div class="rg-ladders">${ladders}</div>
<ul class="rg-rules">${rules}<li class="rg-sum reveal"><b>${programs}</b><strong>areas of work</strong><span> “Runs today” marks implemented steps. “On the bench” describes goals.</span></li></ul>
<div class="rg-hunt reveal"><div class="rg-hunt-head"><p class="micro">Round two · FW-63 to FW-70</p><h3>Trying to break our own claims</h3><p>Eight programs, each aimed at a known way rigor fails quietly. Each one names a planted fault it must catch before it counts.</p></div><ol class="rg-hunt-list">${hunts}</ol></div></div></section>`;
}
