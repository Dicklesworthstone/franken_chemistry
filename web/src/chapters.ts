/** The home page's chapters: what goes wrong with chemistry numbers, and what FrankenChemistry does about each. */
import { escape } from "./html";
import { blob } from "./layout";
import { cards, featuredCards, GROUPS, notebookCard, tallyOf, VERDICTS } from "./notebook";
import { chapterClose, chapterOpen, figure, icon, read, section, seg, toggle, type Chapter, type Refs } from "./parts";
import { codes, crates, description, jb02, recipePath, recipeToml, rustAtBuild, safe, tests } from "./facts";
import { BENCH, benchArgs, frac } from "./figures/shared";

export const chapters: Chapter[] = [
  {
    id: "problem",
    number: "01",
    label: "01 · The problem",
    short: "Problem",
    icon: "crash",
    colour: "#fbbf24",
    title: "A number forgets *where it came from*.",
    thesis:
      "Each hard step in virtual chemistry has a good tool. The trouble is between them: a value leaves one tool as a bare number and enters the next without its method, its state, its uncertainty or the range it was valid for. Nothing errors. The answer is just wrong.",
    sections: [["losses", "Four quiet failures"]],
  },
  {
    id: "recipe",
    number: "02",
    label: "02 · Exact chemistry",
    short: "Recipes",
    icon: "scale",
    colour: "#5cc8ff",
    title: "Recipes in the units *formulators use*.",
    thesis:
      "Grams, pphp, OH numbers, NCO content and index go in. Exact fractions come out, each with a receipt naming the formula and convention that produced it. Formulas, reactions and molecules are checked the same way. The figures below run that Rust in your browser.",
    sections: [
      ["bench", "Formulas, reactions, molecules"],
      ["compiler", "The recipe compiler"],
    ],
  },
  {
    id: "claims",
    number: "03",
    label: "03 · Labelled numbers",
    short: "Claims",
    icon: "claim",
    colour: "#6ee7b7",
    title: "Every number says *what it is*.",
    thesis:
      "A result carries three separate labels: where it came from (computed, calibrated or measured), what form it takes (a prior, a ranking, a difference from an anchor, an absolute value) and what it may be used for. Ranking two candidates needs less evidence than setting a pass threshold, and the labels say which use is allowed.",
    sections: [["passport", "The claim passport"]],
  },
  {
    id: "refusals",
    number: "04",
    label: "04 · Refusals",
    short: "Refusals",
    icon: "cross",
    colour: "#ff8f70",
    title: "When it can’t answer, it says *what to measure*.",
    thesis:
      "A refusal is a result: a typed code, the reason, and the measurements that would settle the question, cheapest first. Ask whether a coating will stay non-sticky for years and you get a refusal, because no model maps chamber hours to years of hand use, plus six experiments that would narrow the question.",
    sections: [
      ["replay", "A refusal, replayed"],
      ["codes", "Shortcuts with a name"],
    ],
  },
  {
    id: "gym",
    number: "05",
    label: "05 · The gym",
    short: "Gym",
    icon: "test",
    colour: "#c4a7ff",
    title: "Forecasts are sealed *before the lab*.",
    thesis:
      "Virtual tests run as protocol runs, with the lab’s own parameters. A forecast is hashed before the measurement exists and scored against it afterwards, beside null arms: what you would have predicted with no model at all. Planted foils check that a verdict cannot be passed by a candidate built to game it.",
    sections: [
      ["nulls", "Beat the null"],
      ["foils", "Planted foils"],
    ],
  },
  {
    id: "notebook",
    number: "06",
    label: "06 · Lab notebook",
    short: "Notebook",
    icon: "book",
    colour: "#2dd4bf",
    title: "The method, run on *real data*.",
    thesis: `${cards.length} studies from December 2026 put the method to work on published measurements: cooling materials, reversible coatings and liquid mixtures. None passed every test it set itself. The misses are kept beside the passes, and several changed which experiment is worth running.`,
    sections: [["studies", "Start with three"]],
  },
  {
    id: "build",
    number: "07",
    label: "07 · For builders",
    short: "Build",
    icon: "agent",
    colour: "#f0abfc",
    title: "Built for agents *and* auditors.",
    thesis: `Pure Rust in ${crates.length} crates${safe === crates.length ? ", every one of which forbids unsafe code" : ""}. Each command answers with one JSON line, refusals included, so an agent can act on next_actions without parsing prose. Every run has to fit one machine: 16 GiB of memory, 8 cores and an hour.`,
    sections: [
      ["agent", "The CLI, in your browser"],
      ["stack", "What is in the box"],
    ],
  },
];

/* ---------- Helpers ---------- */
const json = (v: unknown) => escape(JSON.stringify(v, null, 1).replace(/\n\s*/g, " "));
const g = (v: number, d = 1) => v.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });
const code = (c: string) => {
  if (!codes.has(c) && c !== "FCHEM-DUR-SERVICE-LIFE") throw Error(`${c} is not a refusal code in the Rust`);
  return `<code class="rc">${c}</code>`;
};

/* ---------- 01 · The problem ---------- */
// Illustrative two-channel aging: a fast high-energy channel dominates the oven, a slow low-energy one the shelf.
const R = 8.314;
const EA = [160e3, 40e3];
const TESTS = [70, 80, 90];
const TMEAN = TESTS.reduce((a, t) => a + t + 273.15, 0) / TESTS.length;
const A1 = 1 / Math.exp(-EA[0]! / (R * TMEAN));
const A2 = 0.05 / Math.exp(-EA[1]! / (R * TMEAN));
const rate = (c: number) => A1 * Math.exp(-EA[0]! / (R * (c + 273.15))) + A2 * Math.exp(-EA[1]! / (R * (c + 273.15)));
const fit = (() => {
  const xs = TESTS.map((t) => 1 / (t + 273.15));
  const ys = TESTS.map((t) => Math.log(rate(t)));
  const mx = xs.reduce((a, b) => a + b) / xs.length;
  const my = ys.reduce((a, b) => a + b) / ys.length;
  const b = xs.reduce((s, x, i) => s + (x - mx) * (ys[i]! - my), 0) / xs.reduce((s, x) => s + (x - mx) ** 2, 0);
  return { a: my - b * mx, b };
})();
const fitted = (c: number) => Math.exp(fit.a + fit.b / (c + 273.15));
export const overstated = rate(25) / fitted(25);

function arrhenius() {
  const temps = Array.from({ length: 41 }, (_, i) => 20 + i * 2);
  const lo = Math.log10(Math.min(rate(20), fitted(20)));
  const hi = Math.log10(rate(100));
  const x = (c: number) => (((c - 20) / 80) * 100).toFixed(2);
  const y = (k: number) => (100 - ((Math.log10(k) - lo) / (hi - lo)) * 100).toFixed(2);
  const curve = temps.map((c) => `${x(c)},${y(rate(c))}`).join(" ");
  const line = temps.map((c) => `${x(c)},${y(fitted(c))}`).join(" ");
  return `<div class="xy arr"><p class="xy-y">Aging rate, log scale</p><div class="xy-plot"><svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"><rect x="${x(68)}" y="0" width="${Number(x(92)) - Number(x(68))}" height="100" class="band"/><polyline points="${line}" class="fit"/><polyline points="${curve}" class="true"/><line x1="${x(25)}" x2="${x(25)}" y1="${y(rate(25))}" y2="${y(fitted(25))}" class="gap"/></svg>${TESTS.map(
    (t) => `<i style="left:${x(t)}%;top:${y(rate(t))}%"></i>`,
  ).join("")}<span class="note n-oven" style="left:${x(80)}%">Oven tests</span><span class="note n-gap" style="left:${x(25)}%;top:${((Number(y(rate(25))) + Number(y(fitted(25)))) / 2).toFixed(1)}%"><b>${Math.round(overstated)}×</b> slower than it really is</span>${[25, 40, 60, 80, 100]
    .map((c) => `<span class="gx" style="left:${x(c)}%"><em>${c} °C</em></span>`)
    .join("")}</div><ul class="ch-key"><li style="--k:#fbbf24">Two channels, as they run</li><li style="--k:#9ba1be" class="dash">One straight-line fit to the oven points</li></ul></div>`;
}

function uncertaintyGrid() {
  // 500 rows of FrankenSim's seed corpus as squares; 2.8% state an uncertainty.
  const stated = Math.round(500 * 0.028);
  const cells = Array.from({ length: stated }, (_, i) => {
    const n = 499 - i;
    return `<rect x="${(n % 50) * 10 + 1}" y="${Math.floor(n / 50) * 10 + 1}" width="8" height="8" rx="1.5" class="on"/>`;
  }).join("");
  return `<svg class="ugrid" viewBox="0 0 500 100" role="img" aria-label="Out of every 500 uncertainty rows, 486 are unstated and 14 state a value."><defs><pattern id="ucell" width="10" height="10" patternUnits="userSpaceOnUse"><rect x="1" y="1" width="8" height="8" rx="1.5" class="off"/></pattern></defs><rect width="500" height="100" fill="url(#ucell)"/>${cells}</svg>`;
}

function losses() {
  const e = rustAtBuild();
  const args = (water: boolean) => ["--polyol", "triol", "100", "54", "58", ...(water ? ["--water", "3.5"] : ["--water", "0"]), "--nco", "48.0", "48.6", "--index", "105"];
  const wet = e.pu(args(true)).json as { quantities: Record<string, { lo: string; hi: string }> };
  const dry = e.pu(args(false)).json as typeof wet;
  const q = wet.quantities;
  const share = frac(q.water_equivalents!.lo) / (frac(q.water_equivalents!.lo) + (frac(q.hydroxyl_equivalents!.lo) + frac(q.hydroxyl_equivalents!.hi)) / 2);
  const iso = (j: typeof wet) => [frac(j.quantities.required_isocyanate_mass!.lo), frac(j.quantities.required_isocyanate_mass!.hi)] as const;
  const [wl, wh] = iso(wet);
  const [dl, dh] = iso(dry);
  const panels: [id: string, tab: string, stat: string, statLabel: string, visual: string, text: string, ours: string, cite: string][] = [
    [
      "uncertainty",
      "Blank uncertainty",
      "97.2%",
      "of the uncertainty fields in FrankenSim’s seed corpus are marked unstated",
      `${uncertaintyGrid()}<ul class="ch-key"><li style="--k:#3b3f57">Unstated</li><li style="--k:#fbbf24">States a value</li></ul>`,
      "No polymer, foam, elastomer or coating pack in that corpus has a stated uncertainty row. A downstream calculation treats each of those values as exact.",
      `A claim without stated uncertainty is refused with ${code("FCHEM-CLM-UNSTATED-UNCERTAINTY")}, and the next action says which bound to supply.`,
      "E013, C025",
    ],
    [
      "water",
      "Forgotten water",
      `${Math.round(share * 100)}%`,
      "of the reactive hydrogen in this flexible-foam recipe comes from 3.5 g of water",
      `<div class="wbars"><div class="wb ok"><p><span>Water counted</span><b>${g(wl)}–${g(wh)} g</b></p><span class="tk"><i style="left:0;width:${((wh / wh) * 100).toFixed(1)}%"></i></span></div><div class="wb bad"><p><span>Water left out</span><b>${g(dl)}–${g(dh)} g</b></p><span class="tk"><i style="left:0;width:${((dh / wh) * 100).toFixed(1)}%"></i></span></div><p class="micro asis">Isocyanate to add at index 105, per 100 g polyol. Computed by the Rust when this page was built.</p></div>`,
      `Water reacts with isocyanate too, so a calculation that counts only the polyol doses about ${Math.round(wl / dl)} times too little. The foam never cures properly, and the arithmetic gave no warning.`,
      `The pu calculator will not run without a water amount: ${code("FCHEM-ID-MISSING-AXIS")}. Zero is accepted only as an explicit dry assumption.`,
      "README, IW-05",
    ],
    [
      "timescale",
      "Timescale gap",
      "7.5–8.2",
      "decades between one molecular dynamics run (1–5 ns) and the stiffness a lab measures at 1 Hz and 32 °C",
      `<div class="decades" role="img" aria-label="About eight factors of ten separate the simulated and measured timescales.">${Array.from(
        { length: 9 },
        (_, i) => `<i class="${i < 7 ? "full" : i === 7 ? "part" : "maybe"}"><span>×10</span></i>`,
      ).join("")}</div><p class="micro asis decades-key"><span>1–5 ns simulated</span><span>1 Hz measured</span></p>`,
      "Each box is ten times longer than the last. A simulation can be right about nanoseconds and still say nothing about how a coating feels under a finger.",
      `The plan’s scale ladder tags each number with the rung that produced it. An input outside a rung’s validity domain gets ${code("FCHEM-RUNG-OUT-OF-DOMAIN")} instead of an answer.`,
      "C107",
    ],
    [
      "aging",
      "Two-channel aging",
      "50–332×",
      "how far a single Arrhenius fit overstates life at 25 °C when two degradation channels compete",
      arrhenius(),
      `The curvature test meant to catch this has power 0.053–0.068, so it almost never fires. In the illustrative pair drawn here the straight line overstates life about ${Math.round(overstated)}×.`,
      `Below the lowest tested temperature the answer is ${code("FCHEM-DUR-BELOW-TESTED-T")}. A service-life question gets ${code("FCHEM-DUR-SERVICE-LIFE")}.`,
      "C141, C142",
    ],
  ];
  return figure({
    name: "losses",
    todo: "Pick a failure",
    kind: "live",
    body: `${seg(
      "loss",
      "Failure",
      panels.map(([id, tab]) => [id, tab]),
      "water",
    )}<div class="losses">${panels
      .map(
        ([id, , stat, label, visual, text, ours, cite]) =>
          `<section class="loss" data-loss="${id}"${id === "water" ? "" : ' data-off'} aria-label="${escape(label)}"><div class="loss-stat"><b>${stat}</b><p>${label}</p></div><div class="loss-vis">${visual}</div><div class="loss-text"><p>${text}</p><p class="ours"><span class="micro">What FrankenChemistry does</span>${ours}</p><p class="cite">Source: plan evidence ${cite}</p></div></section>`,
      )
      .join("")}</div>`,
    note: "Figures and sources are from the README and the plan’s evidence register. The aging curves are illustrative; the water numbers are computed.",
  });
}

/* ---------- 02 · Exact chemistry ---------- */
function bench() {
  const e = rustAtBuild();
  const first = BENCH.formula.presets[0]!;
  const out = e.formula(benchArgs("formula", first.input));
  return figure({
    name: "bench",
    todo: "Type something, or pick an example",
    kind: "engine",
    body: `<div class="bench">${seg(
      "mode",
      "What to check",
      [
        ["formula", "Formula"],
        ["balance", "Balance a reaction"],
        ["smiles", "Molecule (SMILES)"],
      ],
      "formula",
    )}<form class="bench-in" data-bench-form><label class="sr" for="bench-input">${escape(BENCH.formula.hint)}</label><input id="bench-input" name="q" value="${escape(first.input)}" autocomplete="off" autocapitalize="off" spellcheck="false" maxlength="400"><button type="submit" class="btn go sm">Check${icon("right")}</button></form>
<div class="presets" data-presets>${BENCH.formula.presets
      .map((p, i) => `<button type="button" class="tag${p.refuses ? " refuses" : ""}" data-input="${escape(p.input)}" aria-pressed="${i === 0}">${escape(p.label)}</button>`)
      .join("")}</div>
<div class="bench-out" data-out aria-live="polite"><div class="bench-verdict"><span class="cs verified" data-chip>Exact · ${escape((out.json.canonical as string) ?? "")}</span><span class="bench-time" data-time>computed when this page was built</span></div><dl class="bench-facts" data-facts><div><dt>Canonical</dt><dd>H10O9SCu</dd></div><div><dt>Charge</dt><dd>0</dd></div><div><dt>Scope</dt><dd>composition identity only</dd></div></dl><details class="raw"><summary>The JSON line the CLI prints</summary><pre data-raw>${escape(out.line)}</pre></details></div></div>`,
    note: "Every answer here is exact arithmetic on element counts and charge. A balanced equation says nothing about whether the reaction happens; the JSON says so in its own limitations field.",
  });
}

function compiler() {
  const e = rustAtBuild();
  const r = e.recipe(recipeToml).json as Record<string, any>;
  const iso = r.slots.find((s: any) => s.role === "isocyanate").commanded_amount.value as string;
  const q = r.balance_nominal.quantities;
  const share = frac(q.water_equivalents.lo) / frac(q.total_active_h_equivalents.lo);
  const span = r.achieved_index_range?.quantity;
  const lines = recipeToml.split("\n").filter((l) => !/^#/.test(l));
  return figure({
    name: "compiler",
    todo: "Change the recipe and compile it again",
    kind: "engine",
    body: `<div class="compiler"><div class="cmp-src"><p class="micro">${escape(recipePath.split("/").pop()!)} · all values illustrative</p><div class="toggles">${toggle("dry", "Declare it dry (water 0 g)")}${toggle("nowater", "Delete the water line")}${toggle("index", "Index 95 instead of 105")}${toggle("wide", "Wider triol OH range")}</div><pre class="toml" data-toml>${lines.join("\n").trim().split("\n").map((l) => `<span class="ln">${escape(l) || " "}</span>`).join("")}</pre></div>
<div class="cmp-out" data-cmp aria-live="polite"><div class="bench-verdict"><span class="cs computed" data-chip>Compiled · conditional arithmetic</span><span class="bench-time" data-time>computed when this page was built</span></div><div class="reads">${read("iso", "Isocyanate (part B)", `${g(frac(iso), 2)} g`, `exactly ${iso} g`)}${read(
      "index",
      "Achieved index",
      String(r.target_index.value),
      span ? `${g(frac(span.lo))}–${g(frac(span.hi))} across the datasheet ranges` : "at the labelled nominal values",
    )}${read("water", "Water’s share of active hydrogen", `${g(share * 100)}%`, "0.06 g of residual moisture")}</div><div class="cmp-ids"><p><span>Formulation ID</span><code data-id="formulation">${escape(String(r.formulation_id).slice(0, 34))}…</code></p><p><span>Route ID</span><code data-id="route">${escape(String(r.route.id).slice(0, 30))}…</code></p></div><p class="cmp-note" data-note>The IDs are hashes of the recipe’s content. Change an amount and they change; reorder the file and they do not.</p></div></div>`,
    note: `The compiler reads [${recipePath.split("/").slice(-1)[0]}](${blob(recipePath)}), a two-component polyurethane coating with every value marked illustrative. The isocyanate amount is solved from the target index, counting water.`,
  });
}

/* ---------- 03 · Claims ---------- */
interface Passport {
  id: string;
  name: string;
  value: string;
  state: "verified" | "estimated" | "refused" | "measured";
  origin: string;
  form: string;
  permission: string;
  why: string;
  blockers: string[];
  promote: string;
}
const PASSPORTS: Passport[] = [
  {
    id: "wpcm",
    name: "Capsule mass fraction in J-A-01",
    value: "3/10",
    state: "verified",
    origin: "Computed, model-free",
    form: "Absolute",
    permission: "Absolute threshold",
    why: "Exact arithmetic on the recipe’s own amounts. Nothing physical is assumed, so it can be recomputed and admitted.",
    blockers: [],
    promote: "Already as strong as a number gets.",
  },
  {
    id: "surface",
    name: "Surface temperature after contact",
    value: "31.2 °C",
    state: "estimated",
    origin: "Computed by a model",
    form: "Absolute",
    permission: "Rank",
    why: "A continuum model with no calibration record for the composite’s conductivity. Good enough to rank two pads, not to clear a threshold.",
    blockers: ["ThresholdUnset{t-max}", "NoCalibrationRecord{SR2-composite-k}"],
    promote: "The owner sets t-max (no lab cost), then PROT-TOUCH-01 (3 lab tests).",
  },
  {
    id: "modulus",
    name: "Storage modulus G′ at 1 Hz, 32 °C",
    value: "0.41 MPa",
    state: "estimated",
    origin: "Computed by a model",
    form: "Ordinal",
    permission: "Rank",
    why: "Used only as a screen against the 0.1 MPa tack line, and labelled “Rank screen, unvalidated” wherever it appears.",
    blockers: ["No adhesion law exists in the program"],
    promote: "PROT-DMA-01 near 1 Hz at 32–37 °C, then probe tack PROT-TACK-01.",
  },
  {
    id: "life",
    name: "Years before the coating turns sticky",
    value: "No value",
    state: "refused",
    origin: "None",
    form: "No useful bound",
    permission: "None",
    why: "No claim maps chamber hours or model time to field time (MR47). The refusal comes with the six-step measurement plan in chapter 04.",
    blockers: ["FCHEM-DUR-SERVICE-LIFE"],
    promote: "Run the measurement plan, cheapest step first.",
  },
  {
    id: "anchor",
    name: "A literature melting point",
    value: "from a sealed pack",
    state: "measured",
    origin: "Measured, cited",
    form: "Absolute",
    permission: "Held back until admitted",
    why: "One of 121 observations in four CC-BY-4.0 packs, kept with its specimen, method and licence. Computed values never enter this corpus.",
    blockers: ["Admission of measured claims (K-OBS) denies every request today"],
    promote: "Lab evidence through the round-trip kit, with the forecast sealed first.",
  },
];
const STATE: Record<Passport["state"], string> = { verified: "Verified", estimated: "Estimated", refused: "Refused", measured: "Measured" };

function passport() {
  return figure({
    name: "passport",
    todo: "Pick a number to read its passport",
    kind: "live",
    body: `<div class="pp"><ul class="pp-list" role="list">${PASSPORTS.map(
      (p, i) =>
        `<li><button type="button" data-pp="${p.id}" aria-pressed="${i === 1}" class="${p.state}"><span class="cs ${p.state}">${STATE[p.state]}</span><b>${escape(p.value)}</b><span>${escape(p.name)}</span></button></li>`,
    ).join("")}<li><button type="button" data-ask class="validated"><span class="cs validated">${icon("cross")}Validated</span><b>Ask for it</b><span>Try to promote a model output</span></button></li></ul>
<div class="pp-cards">${PASSPORTS.map(
      (p, i) =>
        `<article class="pp-card ${p.state}" data-card="${p.id}"${i === 1 ? "" : " hidden"}><header><span class="cs ${p.state}">${STATE[p.state]}</span><h4>${escape(p.name)}</h4><p class="pp-value">${escape(p.value)}</p></header><dl class="pp-axes"><div><dt>Origin</dt><dd>${escape(p.origin)}</dd></div><div><dt>Form</dt><dd>${escape(p.form)}</dd></div><div><dt>May be used to</dt><dd>${escape(p.permission)}</dd></div></dl><p>${escape(p.why)}</p>${
          p.blockers.length ? `<p class="pp-block"><span class="micro">Blocked by</span>${p.blockers.map((b) => `<code>${escape(b)}</code>`).join(" ")}</p>` : ""
        }<p class="pp-up"><span class="micro">To strengthen it</span>${escape(p.promote)}</p></article>`,
    ).join("")}<article class="pp-card validated" data-card="ask" hidden><header><span class="cs validated">Validated · locked</span><h4>Promote the surface temperature to Validated</h4></header><pre class="pp-deny">→ promote  surface temperature 31.2 °C  to Validated
← Refused  ${code("FCHEM-CLM-VERIFIER-DENY")}
  K-OBS (measured evidence) and K-PROMO (promotion)
  deny every request. K-VER admits exact,
  model-free values only.</pre><p>Validated is minted in one place, the admission crate, and only against measured evidence for a stated regime. None exists yet, so the answer is the same for every model output. Nothing on this site is Validated.</p></article></div></div>`,
    note: "The values and blockers are worked examples from the README’s target-state walkthrough. The labels themselves are implemented in the claim and admission crates. Verified means exact and model-free, Estimated is every model output, Measured is cited lab data, and Refused means no honest number exists.",
  });
}

/* ---------- 04 · Refusals ---------- */
const STAGE_TEXT: Record<string, [string, string]> = {
  "spec-hash": ["Hash the journey", "The journey’s inputs are hashed, so the run can be replayed bit for bit."],
  requirement_parse: ["Read the request", "The owner’s words become a structured requirement with a field-time horizon. Thresholds, duty and polyol class are unset."],
  mr47_refusal: ["Refuse the question", "No claim maps chamber or model time to years of hand use."],
  dur0_screen: ["Durability screen", "Not built yet at M0. The stage reports itself absent; it never fakes a result."],
  measurement_plan: ["Write the measurement plan", "Six steps, cheapest first, with what to do depending on what each step shows."],
  passport: ["Issue a passport", "Absent: there is no number to label."],
  receipt: ["Seal the receipt", "The whole run is hashed into a receipt that replays identically."],
};

function replay() {
  const steps = jb02.protocols.step;
  const max = Math.max(...steps.map((s) => frac(s.cost_hi)));
  const stages = jb02.stages.map((s) => {
    const [name, text] = STAGE_TEXT[s.stage] ?? [s.stage, ""];
    const kind = s.outcome === "Refused" ? "refused" : s.outcome === "Absent" ? "absent" : "ok";
    return `<li class="stg ${kind}" data-stage><span class="stg-dot" aria-hidden="true"></span><div><p class="stg-head"><b>${escape(name)}</b><code>${escape(s.outcome)}${s.refusal ? ` · ${escape(s.refusal)}` : ""}</code><span class="stg-ms">${s.elapsed_ms} ms</span></p><p>${escape(text)}</p><p class="stg-crate">${escape(s.crate)}</p></div></li>`;
  });
  return figure({
    name: "replay",
    todo: "Replay the run",
    kind: "live",
    body: `<div class="rp"><div class="rp-q"><p class="micro">The owner asked</p><blockquote>“${escape(jb02.question)}”</blockquote><button type="button" class="btn sm" data-replay>${icon("redo")}Replay</button></div>
<ol class="rp-stages">${stages.join("")}</ol>
<div class="rp-plan"><p class="micro">The measurement plan, cheapest first · ${escape(jb02.protocols.cost_unit)}, illustrative</p><ol>${steps
      .map((s, i) => {
        const lo = frac(s.cost_lo);
        const hi = frac(s.cost_hi);
        const ex = frac(s.cost_expected);
        return `<li data-step><span class="n">${i + 1}</span><div><p>${escape(s.label.replace(/ \(light arm.*\)$/, ""))}</p><p class="rp-prot">${s.protocols.map((p) => `<code>${p}</code>`).join("")}</p></div><span class="rp-cost" title="Expected ${ex}, range ${lo}–${hi}"><i style="left:${((lo / max) * 100).toFixed(1)}%;width:${(((hi - lo) / max) * 100).toFixed(1)}%"></i><b style="left:${((ex / max) * 100).toFixed(1)}%"></b></span></li>`;
      })
      .join("")}</ol><details class="rp-if"><summary>What to do next, depending on what you see (${jb02.protocols.contingency.length} branches)</summary><ul>${jb02.protocols.contingency
      .map((c) => `<li><span>If ${escape(c.if_observed)}</span>${escape(c.then)}.</li>`)
      .join("")}</ul></details></div></div>`,
    note: `Stages, timings and the plan are read from journey J-B-02’s [recorded transcript](${blob(`${jb02.path}/transcript.jsonl`)}) and [protocol file](${blob(`${jb02.path}/protocols.toml`)}). Costs are illustrative relative units, as the file declares.`,
  });
}

const SHORTCUTS: [attempt: string, code: string, why: string][] = [
  ["Run the foam calculation without saying how much water is in it", "FCHEM-ID-MISSING-AXIS", "Leaving water out under-doses isocyanate several times over. Zero has to be declared as a dry assumption."],
  ["Average a Tg from DSC with one from DMA under one property", "FCHEM-ID-POOLED-METHOD", "Methods disagree by design. Pooling them needs a registered transfer between the two."],
  ["Use a modulus without saying which state the material was in", "FCHEM-ID-STATE-REQUIRED", "Cure, aging and moisture change the answer, so a state-sensitive value needs its state checkpoint."],
  ["Hand in a value with no uncertainty", "FCHEM-CLM-UNSTATED-UNCERTAINTY", "A missing bound is not a zero bound."],
  ["Seal a forecast after the lab data arrived", "FCHEM-CLM-SEAL-AFTER-ACQUISITION", "A prediction only counts if it was sealed before the measurement existed."],
  ["Check a model against an anchor it produced itself", "FCHEM-CLM-RUN-DERIVED-ANCHOR", "An anchor has to come from outside the run it is meant to check."],
  ["Cite a passing gate as evidence that a formulation works", "FCHEM-CLM-GATE-AS-EVIDENCE", "A software gate says the code behaved. It says nothing about the chemistry."],
  ["Claim a formulation result from proxy tests alone", "FCHEM-CLM-PROXY-TRANSFER", "A formulation claim needs a measured pair at the formulation level, not only stand-ins."],
  ["Extrapolate aging below the coolest temperature tested", "FCHEM-DUR-BELOW-TESTED-T", "A second, slower channel can take over where nobody looked."],
  ["Balance a reaction that has more than one answer", "FCHEM-ID-COMPOSITION-UNCLOSED", "When the balance is ambiguous, no arbitrary combination is picked."],
];
function shortcuts() {
  return `<ul class="cuts">${SHORTCUTS.map(
    ([attempt, c, why]) =>
      `<li><details><summary><span class="cut-try">${escape(attempt)}</span><span class="cut-tap" aria-hidden="true">${icon("cross")}</span></summary><div class="cut-out">${code(c)}<p>${escape(why)}</p></div></details></li>`,
  ).join("")}</ul><p class="cuts-note">${codes.size} distinct refusal codes are spelled out in the Rust today. Each is a value an agent can match on, not a sentence it has to parse.</p>`;
}

/* ---------- 05 · The gym ---------- */
function nulls() {
  const contact = cards.find((c) => c.slug === "contact")!;
  const rows: [string, number, string][] = [
    ["Calibrated sensor model", 0.15, "pass"],
    ["Assume the sensor reading stays unchanged", 1.035, "control"],
    ["Published properties, nominal sensor", 1.824, "fail"],
    ["Rough property guesses", 1.859, "fail"],
  ];
  const max = 2;
  return figure({
    name: "nulls",
    todo: "Seal the forecasts, then open the measurements",
    kind: "live",
    body: `<div class="nl"><div class="nl-steps"><p class="nl-step on" data-nl="seal"><span class="n">1</span><span><b>Sealed</b> 240 forecasts hashed before scoring</span></p><p class="nl-step" data-nl="reveal"><span class="n">2</span><span><b>Revealed</b> 1,000 sensor readings per contact</span></p><button type="button" class="btn sm go" data-reveal>Open the measurements${icon("right")}</button></div>
<div class="nl-bars">${rows
      .map(
        ([label, v, tone]) =>
          `<div class="hb ${tone}"><p><span>${escape(label)}</span><b data-v="${v}">${v.toFixed(3)} K</b></p><span class="tk"><i style="left:0;width:${((v / max) * 100).toFixed(1)}%"></i><s style="left:${((0.5 / max) * 100).toFixed(1)}%" aria-hidden="true"></s></span></div>`,
      )
      .join("")}<p class="ch-th"><s aria-hidden="true"></s>Dashed line: the 0.5 K limit set before scoring</p></div>
<p class="nl-take">The model passed. Two forecasts built from published material properties did <em>worse</em> than assuming nothing changes. Without that null arm they would have looked reasonable.</p></div>`,
    note: `Mean absolute error over 240 held-out robot contacts, from the [repeated-contact study](/notebook/${contact.slug}/). Published data, masked by the analyst; no independent custodian.`,
  });
}

function foils() {
  return `<div class="foils">${jb02.foils
    .map(
      (f) =>
        `<article class="foil"><p class="micro">Planted candidate</p><h4><code>${escape(f.id)}</code></h4><p>${escape(f.defeats)}.</p></article>`,
    )
    .join("")}<article class="foil null"><p class="micro">Null arms in the same journey</p>${jb02.nulls
    .map((n) => `<p><code>${escape(n.id)}</code> ${escape(n.description)}.</p>`)
    .join("")}</article></div>`;
}

/* ---------- 06 · Lab notebook ---------- */
function studies() {
  const order = ["mixed", "reversed", "missed", "open", "held"] as const;
  return `<div class="nb-teaser"><div class="nb-tally small"><div class="nb-bar" aria-hidden="true">${order
    .filter((v) => tallyOf(v))
    .map((v) => `<i class="${v}" style="flex-grow:${tallyOf(v)}"></i>`)
    .join("")}</div><ul>${order
    .filter((v) => tallyOf(v))
    .map((v) => `<li><b>${tallyOf(v)}</b> <span class="vd ${v}"><i aria-hidden="true"></i>${VERDICTS[v][0]}</span></li>`)
    .join("")}</ul></div><ul class="nb-grid three">${featuredCards()
    .map((c) => notebookCard(c, true))
    .join("")}</ul><div class="cta"><a class="btn go" href="/notebook/">All ${cards.length} studies${icon("right")}</a>${GROUPS.map(
    ([id, name]) => `<a class="btn" href="/notebook/#${id}">${escape(name.split(" ")[0]!)}</a>`,
  ).join("")}</div></div>`;
}

/* ---------- 07 · For builders ---------- */
function agent() {
  return figure({
    name: "agent",
    todo: "Watch an agent use the CLI",
    kind: "engine",
    body: `<div class="term"><div class="term-bar"><span></span><span></span><span></span><p>agent session · fchem examples compiled to WebAssembly</p><button type="button" class="btn sm" data-run>${icon("play")}Run again</button></div><div class="term-body" data-term tabindex="0" role="log" aria-label="Agent session output"><p class="t-dim"># The session starts when it scrolls into view. Each command goes to FrankenChemistry’s Rust in this page and prints its one JSON line.</p></div></div>`,
    note: "The commands are the repository’s own CLI examples, compiled unchanged. An agent reads ok, code and next_actions and decides what to do next.",
  });
}

function stack() {
  const roles: Record<string, string> = {
    "fchem-elements": "Elements and atomic weights",
    "fchem-formula": "Formulas and balancing",
    "fchem-molgraph": "Molecules",
    "fchem-polymer": "Polymers and networks",
    "fchem-formulation": "Recipes and routes",
    "fchem-registry": "Content-addressed records",
    "fchem-specimen": "Specimens and histories",
    "fchem-claim": "The claim algebra",
    "fchem-admit": "The only admission gate",
    "fchem-packs": "Licensed data packs",
    "fchem-vv": "Verification harness",
    "fchem-runtime": "Budgets and cancellation",
  };
  return `<ul class="crates">${crates
    .map(
      (c) =>
        `<li><a href="${blob(`crates/${c}`).replace("/blob/", "/tree/")}"><b>${escape(c)}</b><strong>${escape(roles[c] ?? "")}</strong><span>${escape(description(c).replace(/\s*\((?:plan |BD-)[^)]*\)\s*$/, ""))}</span></a></li>`,
    )
    .join("")}</ul><p class="crates-note">${safe} of ${crates.length} crates forbid unsafe code at the root. ${tests.toLocaleString("en-US")} test functions across them.</p>`;
}

/* ---------- Assembly ---------- */
export function renderChapters(ref: Refs) {
  const by = (id: string) => chapters.find((c) => c.id === id)!;
  return [
    chapterOpen(by("problem")) +
      section({
        id: "losses",
        eyebrow: "Where numbers go wrong",
        title: "Four *quiet* failures.",
        kicker: "Each comes from the plan’s evidence register, with its source. None of them raises an error. Each one changes the answer.",
        more: ["Read the thesis", "1"],
        body: losses(),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("recipe")) +
      section({
        id: "bench",
        eyebrow: "Formulas, reactions, molecules",
        title: "Type it in. Get it *checked*.",
        kicker: "The formula parser, the reaction balancer and the SMILES reader from the repository, compiled to WebAssembly. Try the examples that fail: they are refused with a code and a next step, never patched up.",
        more: ["SR0 identity in the plan", "13"],
        body: bench(),
        layout: "split",
        ref,
      }) +
      section({
        id: "compiler",
        eyebrow: "The recipe compiler",
        title: "A recipe file, *compiled*.",
        kicker: "A recipe is ingredients, amounts and the route that turns them into a coating. The compiler solves the isocyanate from the target index, gives every ingredient and route a content ID and refuses a recipe that leaves water unstated.",
        more: ["Formulator-native representation", "31"],
        body: compiler(),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("claims")) +
      section({
        id: "passport",
        eyebrow: "The claim passport",
        title: "Pick a number. Read its *passport*.",
        kicker: "Five numbers from the project’s own examples, each with the labels it travels with. The last button asks for the one label nothing can have yet.",
        more: ["The claim model", "6"],
        body: passport(),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("refusals")) +
      section({
        id: "replay",
        eyebrow: "Journey J-B-02, replayed",
        title: "“Won’t turn sticky *over time*.”",
        kicker: "The owner’s own question, run end to end by the bootstrap journey runner on 5 December 2026. Two stages are not built yet, and they report themselves absent.",
        more: ["J-B in the plan", "39"],
        body: replay(),
        ref,
      }) +
      section({
        id: "codes",
        eyebrow: "Ways to get refused",
        title: "Shortcuts with a *name*.",
        kicker: "Each of these is a shortcut that produces a plausible number. Open one to see the code it gets.",
        more: ["Refusals in the plan", "29"],
        body: shortcuts(),
        layout: "split",
        ref,
      }) +
      chapterClose,
    chapterOpen(by("gym")) +
      section({
        id: "nulls",
        eyebrow: "Beat the null",
        title: "A model has to beat *doing nothing*.",
        kicker: "Every verdict prints its null arms beside it. In one notebook study, the forecasts built from textbook properties lost to the simplest guess there is.",
        more: ["Tasks and null comparators", "25"],
        body: nulls(),
        ref,
      }) +
      section({
        id: "foils",
        eyebrow: "Planted foils",
        title: "Candidates built to *fail*.",
        kicker: "J-B-02 declares three candidates engineered to pass a careless test: a coating so hard it is never sticky, a gel that feels soft and sticks to everything, a card with every uncertainty unstated. A verdict that lets one through is broken. The gym harness that runs them is planned for M1.",
        more: ["The foil audit", "28"],
        body: foils(),
        layout: "split",
        ref,
      }) +
      chapterClose,
    chapterOpen(by("notebook")) +
      section({
        id: "studies",
        eyebrow: "Start here",
        title: "Three results that change *the next experiment*.",
        kicker: "A coating that recovers its gel but not its strength, a cooling foam whose advantage reverses on the third use, and a failed prediction that led to a new formulation worth testing.",
        body: studies(),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("build")) +
      section({
        id: "agent",
        eyebrow: "The same Rust, in your browser",
        title: "Run the *CLI* here.",
        kicker: "The commands run in this page, with no server or account. Each prints the same JSON line as the command line, refusals included.",
        more: ["The agent surface", "29"],
        body: agent(),
        ref,
      }) +
      section({
        id: "stack",
        eyebrow: `${crates.length} crates`,
        title: "What is *in the box*.",
        kicker: "The M0 layer: identity, exact arithmetic, claims, admission, data licensing and verification. The physics rungs above it are designed in the plan and not built yet.",
        more: ["Crate map", "44"],
        body: stack(),
        layout: "split",
        ref,
      }) +
      chapterClose,
  ].join("");
}
