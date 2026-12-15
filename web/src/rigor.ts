/** The home page's rigor section: the rules the code enforces today, and the FW-56 to FW-62 bead programs that extend them. */
import { escape } from "./html";
import { icon, title } from "./parts";

type Ref = (id: string) => string;
type Step = [bead: string, name: string, line: string];

/** Two claims followed up the evidence ladder. A step whose bead is "" runs today; the rest are planned beads. */
const LADDERS: [name: string, sub: string, tone: string, steps: Step[]][] = [
  [
    "A molar mass",
    "The interval on the molecule card and in the admission gate",
    "#6ee7b7",
    [
      ["", "Exact arithmetic", "Rational endpoints from the CIAAW 2024 intervals and CODATA 2022 M_u, then rounded outward to floating point."],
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
    "An exact written statement for every Verified family, a map of what each one trusts, and a lint for any status field a caller could set directly.",
    "#6ee7b7",
  ],
  [
    "FW-57",
    "Every “no” carries its reason",
    "answer",
    "Refusals are typed and name the evidence that would settle the question. A consistent batch carries its witness.",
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
    "Every gate is seen failing",
    "test",
    "Each registered gate arm has a liveness pair: a planted defect it must catch and a clean case it must pass.",
    ["The gates", "50"],
    "Measured detection floors, false-alarm counts on thousands of clean variants, and a mutation audit of the crates behind this page.",
    "#ff8f70",
  ],
  [
    "FW-61",
    "Predictions are frozen first",
    "evidence",
    "Notebook studies score masked forecasts and held-out structures against controls, and keep the misses.",
    ["Lab notebook", "/notebook/"],
    "Freeze order proven from git history, every scored variant counted, dead ends kept with the evidence that would reopen them, and two results replicated from the protocol alone.",
    "#bef264",
  ],
  [
    "FW-62",
    "Public sentences are checked too",
    "book",
    "This page refuses to build if a live demo stops matching its description.",
    ["How it is built", "#glance"],
    "Every strong word here tied to the check behind it, and a failed build when the artifact a sentence describes changes.",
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
  const tasks = 38;
  return `<section class="rigor" id="rigor" data-chapter="rigor" aria-labelledby="rigor-title"><div class="wrap"><div class="sec-head wide reveal"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>Rigor</p><h2 class="d2" id="rigor-title">${title("Labels point at *evidence*.")}</h2><p class="lede">A status word on a FrankenChemistry result points to a check that ran. Each card pairs a rule with what the code already does and the work program, FW-56 to FW-62, that takes it further: certificates for every “no”, a second independently written checker, Lean proofs for the arithmetic, and gates measured for what they can and cannot see.</p></div><a class="more" href="${ref("6")}">How claims work${icon("right")}</a></div>
<div class="rg-ladders">${ladders}</div>
<ul class="rg-rules">${rules}<li class="rg-sum reveal"><b>${tasks}</b><strong>tasks in seven programs</strong><span>Each is a bead in the repository’s tracker, with its tests, its run log and the evidence that closes it. Steps marked “Runs today” run in the code now; “On the bench” marks planned work.</span></li></ul></div></section>`;
}
