/** The home page's rigor section: the rules the code enforces today, and the FW-56 to FW-62 bead programs that extend them. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { escape } from "./html";
import { icon, title } from "./parts";

type Ref = (id: string) => string;
type Step = [bead: string, name: string, line: string];

type Statement = {
  title: string; docs: string; domain: string; proposition: string; convention: string;
  excludes: string; refused: string; family?: string;
};
const { statement, pack } = Bun.TOML.parse(
  readFileSync(join(import.meta.dir, "../../registries/claim_statements.toml"), "utf8"),
) as { statement: Record<string, Statement>; pack: { ciaaw: { edition: string; blake3: string } } };
const { component, uses } = Bun.TOML.parse(
  readFileSync(join(import.meta.dir, "../../registries/trust_model.toml"), "utf8"),
) as { component: Record<string, { shared: string; residual: string }>; uses: Record<string, string[]> };

/** A previously built module can still run after the data behind the figures have changed. */
export function checkAdmissionSource(result: Record<string, unknown>) {
  if (result.ok !== true || result.colour !== "Verified" || result.semantics !== "CertifiedEnclosure" ||
      result.table !== `${pack.ciaaw.edition}@${pack.ciaaw.blake3}`)
    throw Error("The K-VER receipt does not identify a verified enclosure from the pinned CIAAW table");
}

/** Keep the assumptions available beside the corresponding live result, including without JavaScript. */
export function claimDetails(label: string, ...ids: string[]) {
  const rows = ids.map((id) => {
    const s = statement[id];
    if (!s) throw Error(`Missing claim statement ${id}`);
    return `<article data-statement="${escape(id)}"><h4>${s.family ? "K-VER · " : ""}${escape(s.title)}</h4>
<p>${escape(s.docs)}</p><p>${escape(s.domain)}</p><p>${escape(s.proposition)}</p><p>${escape(s.convention)}</p>
<p>${escape(s.excludes)}</p><p class="rg-counter"><b>Incorrect inference</b> “${escape(s.refused)}”</p></article>`;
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
      ["", "Exact arithmetic", "The rational calculation uses CIAAW 2024 intervals and CODATA 2022 Mᵤ. A second calculation rounds outward at each floating-point step."],
      ["", "Recomputed at admission", "K-VER recomputes the interval and admits only an exact match."],
      ["FW-58", "A second checker", "Written separately, from its own transcription of the tables. The two must agree exactly."],
      ["FW-59", "A Lean proof", "The interval rules behind the enclosure, proved for every input instead of sampled."],
    ],
  ],
  [
    "A batch verdict",
    "The weighing check on the repository’s coating record",
    "#fbbf24",
    [
      ["", "Exact elimination", "The shared calibration is solved in rational arithmetic, with no tolerance to tune."],
      ["", "A witness for “consistent”", "A consistent batch comes back with the scale, offset and readings that explain it."],
      ["FW-57", "A certificate for “flagged”", "A flagged batch names the readings that conflict, confirmed by a checker that shares no code with the search."],
      ["FW-59", "A proof of completeness", "Lean shows the elimination misses no calibration, then runs its algorithm against the Rust code on 10,000 records."],
    ],
  ],
];

/** One card per program: the rule, what enforces it today, and what the bead program adds. */
const RULES: [bead: string, rule: string, glyph: Parameters<typeof icon>[0], today: string, link: [string, string], next: string, tone: string][] = [
  [
    "FW-56",
    "Labels come from computations",
    "claim",
    "Verified is reserved for model-free enclosures. A claim one floating-point step wider or narrower than the recomputed interval is denied.",
    ["Try the admission gate", "#admit"],
    "The notes beneath the figures show the limits of each claim and where checks share code or data. A planned lint will flag status fields a caller could set directly.",
    "#6ee7b7",
  ],
  [
    "FW-57",
    "Look for evidence behind a refusal",
    "answer",
    "The batch example shows a feasible calibration or explains a conflict. The preview distinguishes a graphical deduction from a certificate returned by Rust.",
    ["Weigh a batch", "#weigh"],
    "A checkable certificate for every negative verdict, and an audit of every refusal code for the evidence behind it.",
    "#fbbf24",
  ],
  [
    "FW-58",
    "Two checks on one code path count once",
    "layers",
    "Exact rational endpoints are computed beside the floating-point interval, which is built to contain them. The admission gate recomputes both.",
    ["Open the molecule card", "#molecules"],
    "A second, separately written checker with its own copy of the reference tables, and receipts that count independent passes.",
    "#5cc8ff",
  ],
  [
    "FW-59",
    "Proofs cover what tests sample",
    "check",
    "Property and metamorphic tests run over generated inputs: permuted atoms, rescaled masses, reordered histories.",
    ["Reorder a history", "#history"],
    "Lean 4 proofs of the interval rules, the weighing elimination and the ordering rule behind rank grants, each tied to its statement.",
    "#c4a7ff",
  ],
  [
    "FW-60",
    "Check whether a gate can fail",
    "test",
    "The weighing tests exercise both feasible batches and readings that conflict. The full audit remains open.",
    ["The gates", "50"],
    "Measured detection floors, false-alarm counts on thousands of clean variants, and a mutation audit of the crates behind this page.",
    "#ff8f70",
  ],
  [
    "FW-61",
    "Forecasts and scores can be traced",
    "evidence",
    "The notebook shows recorded alternatives, selection rules and misses. Masking is reported by the analyst.",
    ["Lab notebook", "/notebook/"],
    "Compare forecast and outcome file histories, and replicate two results using only the protocols and inputs.",
    "#bef264",
  ],
  [
    "FW-62",
    "Public sentences are checked too",
    "book",
    "How we know links the examples to checks, data and limitations. Changed evidence needs review before publication.",
    ["Inspect the checks", "/evidence/"],
    "Extend the checks to more user interfaces as they ship.",
    "#f0abfc",
  ],
];

const href = (to: string, ref: Ref) => (to.startsWith("#") || to.startsWith("/") ? to : ref(to));

export function rigor(ref: Ref) {
  const ladders = LADDERS.map(
    ([name, sub, tone, steps]) =>
      `<figure class="rg-ladder reveal" style="--t:${tone}"><figcaption><span class="micro">Follow one claim</span><h3>${escape(name)}</h3><span>${escape(sub)}</span></figcaption><ol>${steps
        .map(
          ([bead, step, line]) =>
            `<li class="${bead ? "bench" : "today"}"><span class="rg-dot" aria-hidden="true">${bead ? "" : icon("check")}</span><div><p class="rg-state">${bead ? `On the bench · <b>${bead}</b>` : "Runs today"}</p><h4>${escape(step)}</h4><p>${escape(line)}</p></div></li>`,
        )
        .join("")}</ol></figure>`,
  ).join("");
  const rules = RULES.map(
    ([bead, rule, glyph, today, [label, to], next, tone]) =>
      `<li class="rg-rule reveal" style="--t:${tone}"><div class="rg-top"><span class="rg-icon" aria-hidden="true">${icon(glyph)}</span><span class="rg-bead">${bead}</span></div><h3>${escape(rule)}</h3><div class="road-ba"><p><span class="micro">Today</span>${escape(today)} <a href="${href(to, ref)}">${escape(label)}${icon("right")}</a></p><p class="to"><span class="micro">On the bench</span>${escape(next)}</p></div></li>`,
  ).join("");
  const programs = RULES.length;
  return `<section class="rigor" id="rigor" data-chapter="rigor" aria-labelledby="rigor-title"><div class="wrap"><div class="sec-head wide reveal"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>Rigor</p><h2 class="d2" id="rigor-title">${title("Labels point at *evidence*.")}</h2><p class="lede">Each card separates current behavior from planned work. The examples below show where calculations share assumptions and what still needs a separate check.</p></div><a class="more" href="${ref("6")}">How claims work${icon("right")}</a></div>
<div class="rg-ladders">${ladders}</div>
<ul class="rg-rules">${rules}<li class="rg-sum reveal"><b>${programs}</b><strong>areas of work</strong><span> “Runs today” marks implemented steps. “On the bench” describes goals.</span></li></ul></div></section>`;
}
