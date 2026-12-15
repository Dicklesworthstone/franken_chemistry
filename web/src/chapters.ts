/** The home page's chapters: what goes wrong with chemistry numbers, and what FrankenChemistry does about each. */
import { highlight } from "./highlight";
import { escape } from "./html";
import { blob } from "./layout";
import { cards, featuredCards, GROUPS, notebookCard, tallyOf, VERDICTS } from "./notebook";
import { chapterClose, chapterOpen, figure, icon, range, read, section, seg, toggle, type Chapter, type Refs } from "./parts";
import { codes, crates, description, jb02, recipePath, recipeToml, rustAtBuild, safe, tests, weighingPath, weighingToml } from "./facts";
import {
  WEIGH,
  WEIGH_SLOTS,
  waterText,
  weighHtml,
  weighOutcome,
  weighText,
  ADMIT_SUBMIT,
  admitHtml,
  admitText,
  SEGMENTS,
  historyHtml,
  historyText,
  balanceHtml,
  frac,
  GPC,
  gpcAnswers,
  gpcHtml,
  gpcTrace,
  colourKey,
  MOLECULES,
  moleculeCard,
  REACTIONS,
  spellHtml,
} from "./figures/shared";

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
      "Each step in virtual chemistry has a good tool. Between tools a value travels as a bare number, without its method, state, uncertainty or valid range. FrankenChemistry keeps all four attached, from the first gram to the final verdict.",
    sections: [["losses", "Four quiet failures"]],
  },
  {
    id: "chemistry",
    number: "02",
    label: "02 · Exact chemistry",
    short: "Chemistry",
    icon: "scale",
    colour: "#5cc8ff",
    title: "Molecules, reactions and recipes, *exactly*.",
    thesis:
      "Every structure gets a content-addressed identity, every reaction balances in whole numbers with a certificate, and every recipe compiles in the units formulators use. Each figure below runs FrankenChemistry’s Rust in your browser.",
    sections: [
      ["molecules", "Molecule identity"],
      ["balance", "Reaction balancer"],
      ["compiler", "The recipe compiler"],
      ["weigh", "Batch weighing check"],
    ],
  },
  {
    id: "materials",
    number: "03",
    label: "03 · Polymers and materials",
    short: "Materials",
    icon: "layers",
    colour: "#bef264",
    title: "Materials that remember *how they were made*.",
    thesis:
      "A polymer’s averages depend on how its trace is read, and a specimen’s properties on everything it has been through. FrankenChemistry carries the basis, the calibration and the ordered exposure history with every value, so two different things never share a number.",
    sections: [
      ["gpc", "Moments from a trace"],
      ["history", "Exposure histories"],
    ],
  },
  {
    id: "claims",
    number: "04",
    label: "04 · Labelled numbers",
    short: "Claims",
    icon: "claim",
    colour: "#6ee7b7",
    title: "Every number says *what it is*.",
    thesis:
      "A result carries three labels: where it came from, what form it takes and what it may be used for. Ranking two candidates needs less evidence than setting a pass threshold, and the labels say which use is allowed.",
    sections: [
      ["passport", "The claim passport"],
      ["admit", "The admission gate"],
    ],
  },
  {
    id: "refusals",
    number: "05",
    label: "05 · Refusals",
    short: "Refusals",
    icon: "cross",
    colour: "#ff8f70",
    title: "When it can’t answer, it says *what to measure*.",
    thesis:
      "A refusal is a result an agent can act on: a typed code, the reason, and the measurements that would settle the question, cheapest first.",
    sections: [
      ["replay", "A refusal, replayed"],
      ["codes", "Shortcuts with a name"],
    ],
  },
  {
    id: "gym",
    number: "06",
    label: "06 · The gym",
    short: "Gym",
    icon: "test",
    colour: "#c4a7ff",
    title: "Forecasts are sealed *before the lab*.",
    thesis:
      "A forecast is hashed before the measurement exists, then scored beside null arms, the predictions you would make with no model at all. Planted foils check that a verdict cannot be gamed.",
    sections: [
      ["nulls", "Beat the null"],
      ["foils", "Planted foils"],
    ],
  },
  {
    id: "notebook",
    number: "07",
    label: "07 · Lab notebook",
    short: "Notebook",
    icon: "book",
    colour: "#2dd4bf",
    title: "The method, run on *real data*.",
    thesis: `${cards.length} studies put the method to work on published measurements of cooling materials, reversible coatings and liquid mixtures. Each forecast is frozen before scoring, then checked against the data and against simple controls.`,
    sections: [["studies", "Start with three"]],
  },
  {
    id: "build",
    number: "08",
    label: "08 · For builders",
    short: "Build",
    icon: "agent",
    colour: "#f0abfc",
    title: "Built for agents *and* auditors.",
    thesis: `Pure Rust in ${crates.length} crates${safe === crates.length ? ", each of which forbids unsafe code" : ""}. Each command answers with one JSON line, refusals included, and every run has to fit one machine: 16 GiB, 8 cores and an hour.`,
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
        (_, i) => `<i class="${i < 7 ? "full" : i === 7 ? "part" : "maybe"}" style="--d:${i * 90}"><span>×10</span></i>`,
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
      `The curvature test meant to catch this has power 0.053–0.068, so it almost never fires. In the schematic pair drawn here the straight line overstates life about ${Math.round(overstated)}×.`,
      `Below the lowest tested temperature the answer is ${code("FCHEM-DUR-BELOW-TESTED-T")}. A service-life question gets ${code("FCHEM-DUR-SERVICE-LIFE")}.`,
      "C141, C142",
    ],
  ];
  return figure({
    name: "losses",
    todo: "Four ways a correct-looking number goes wrong",
    body: `<div class="losses">${panels
      .map(
        ([id, tab, stat, label, visual, text, ours, cite]) =>
          `<article class="loss" data-loss="${id}" aria-label="${escape(tab)}"><header class="loss-head"><p class="micro">${escape(tab)}</p><p class="cite">Source: ${cite}</p></header><div class="loss-stat"><b>${stat}</b><p>${label}</p></div><div class="loss-vis">${visual}</div><p class="loss-text">${text}</p><p class="ours"><span class="micro">What FrankenChemistry does</span>${ours}</p></article>`,
      )
      .join("")}</div>`,
    note: "Figures and sources are from the README and the plan’s evidence register. The aging curves are schematic; the water numbers are computed by the Rust.",
  });
}

/* ---------- 02 · Exact chemistry ---------- */
function molecules() {
  const e = rustAtBuild();
  // Every spelling is read at build time too: the page cannot claim two strings match unless the Rust says so.
  for (const m of MOLECULES) {
    const base = e.smiles(m.smiles).json as Record<string, any>;
    if (Boolean(base.ok) === Boolean(m.refuses)) throw Error(`${m.label}: expected ${m.refuses ? "a refusal" : "a molecule"}`);
    for (const sp of m.spellings) {
      const id = (e.smiles(sp.text).json as Record<string, any>).molecule_id;
      if ((id === base.molecule_id) === Boolean(sp.differs)) throw Error(`${m.label}: ${sp.text} should ${sp.differs ? "differ" : "match"}`);
    }
  }
  const first = MOLECULES[0]!;
  const j = e.smiles(first.smiles).json as Record<string, any>;
  const rows = [{ text: first.smiles, note: "as typed", j }, ...first.spellings.map((sp) => ({ text: sp.text, note: sp.note, j: e.smiles(sp.text).json as Record<string, any> }))];
  return figure({
    name: "molecules",
    todo: "Pick a molecule, or paste a SMILES string",
    kind: "engine",
    body: `<div class="mol"><div class="mol-main"><form class="bench-in" data-mol-form><label class="sr" for="mol-input">A SMILES string</label><input id="mol-input" name="q" value="${escape(first.smiles)}" autocomplete="off" autocapitalize="off" spellcheck="false" maxlength="400"><button type="submit" class="btn go sm">Read${icon("right")}</button></form>
<div class="presets">${MOLECULES.map(
      (m, i) => `<button type="button" class="tag${m.refuses ? " refuses" : ""}" data-mol="${m.id}" aria-pressed="${i === 0}">${escape(m.label)}</button>`,
    ).join("")}</div>
<div class="mol-view"><canvas role="img" aria-label="The molecule drawn from the graph FrankenChemistry read. Drag to turn it."></canvas><p class="mol-empty" data-empty hidden>${icon("cross")}No structure to draw</p><p class="mol-hint" aria-hidden="true">Drag to turn</p>${colourKey()}</div></div>
<div class="mol-side"><div class="mol-card" data-card aria-live="polite">${moleculeCard(j)}</div><div class="spell"><p class="micro">Same molecule, written differently</p><ol class="spell-list" data-spell>${spellHtml(rows)}</ol></div></div></div>`,
    note: "The structure, bond orders, rings, stereo and ID all come from the Rust. Only the 3D layout is drawn by the page, and it is a picture, not a computed conformer. An amber ring marks a stereocentre the input left unstated; a green one, a stated centre.",
  });
}

function balance() {
  const e = rustAtBuild();
  const first = REACTIONS[0]!;
  const r = balanceHtml(e, first.reactants, first.products);
  return figure({
    name: "balance",
    todo: "Pick a reaction, or type your own",
    kind: "engine",
    body: `<div class="bal"><form class="bal-in" data-bal-form><label><span class="micro">Reactants</span><input name="lhs" value="${escape(first.reactants.join(" + "))}" autocomplete="off" autocapitalize="off" spellcheck="false" maxlength="300"></label><span class="bal-to" aria-hidden="true">→</span><label><span class="micro">Products</span><input name="rhs" value="${escape(first.products.join(" + "))}" autocomplete="off" autocapitalize="off" spellcheck="false" maxlength="300"></label><button type="submit" class="btn go sm">Balance${icon("right")}</button></form>
<div class="presets">${REACTIONS.map(
      (p, i) => `<button type="button" class="tag${p.refuses ? " refuses" : ""}" data-reaction="${i}" aria-pressed="${i === 0}">${escape(p.label)}</button>`,
    ).join("")}</div>
<div class="bal-out" data-out aria-live="polite">${r.html}</div><details class="raw"><summary>The JSON line the CLI prints</summary><pre data-raw>${highlight(r.line, "json")}</pre></details></div>`,
    note: "Coefficients come from an exact nullspace over the element and charge equations, and the ledger recounts every element with the same formula parser. Separate terms with “ + ”; write charges after the formula, as in Fe+2 or MnO4-1.",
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
    body: `<div class="compiler"><div class="cmp-src"><p class="micro">Edit the recipe</p><div class="toggles">${toggle("dry", "Declare it dry (water 0 g)")}${toggle("nowater", "Delete the water line")}${toggle("index", "Index 95 instead of 105")}${toggle("wide", "Wider triol OH range")}</div><div class="editor"><div class="editor-bar"><span class="dots" aria-hidden="true"><i></i><i></i><i></i></span><span class="tab">${escape(recipePath.split("/").pop()!)}</span><span class="lang">TOML · all values illustrative</span></div><pre class="toml" data-toml tabindex="0">${lines
      .join("\n")
      .trim()
      .split("\n")
      .map((l) => `<span class="ln" data-src="${escape(l)}">${highlight(l, "toml") || " "}</span>`)
      .join("")}</pre></div></div>
<div class="cmp-out" data-cmp aria-live="polite"><div class="bench-verdict"><span class="cs computed" data-chip>Compiled · conditional arithmetic</span><span class="bench-time" data-time>computed when this page was built</span></div><div class="reads">${read("iso", "Isocyanate (part B)", `${g(frac(iso), 2)} g`, `exactly ${iso} g`)}${read(
      "index",
      "Achieved index",
      String(r.target_index.value),
      span ? `${g(frac(span.lo))}–${g(frac(span.hi))} across the datasheet ranges` : "at the labelled nominal values",
    )}${read("water", "Water’s share of active hydrogen", `${g(share * 100)}%`, "0.06 g of residual moisture")}</div><div class="cmp-ids"><p><span>Formulation ID</span><code data-id="formulation">${escape(String(r.formulation_id).slice(0, 34))}…</code></p><p><span>Route ID</span><code data-id="route">${escape(String(r.route.id).slice(0, 30))}…</code></p></div><p class="cmp-note" data-note>The IDs are hashes of the recipe’s content. Change an amount and they change; reorder the file and they do not.</p></div></div>`,
    note: `The compiler reads [${recipePath.split("/").slice(-1)[0]}](${blob(recipePath)}), a two-component polyurethane coating with every value marked illustrative. The isocyanate amount is solved from the target index, counting water.`,
  });
}

/* ---------- 03 · Polymers ---------- */
function gpc() {
  const e = rustAtBuild();
  const trace = gpcTrace(GPC);
  const a = gpcAnswers(e, trace, GPC.calibrations[0]![0]);
  return figure({
    name: "gpc",
    todo: "Shape the trace, then switch the basis",
    kind: "engine",
    body: `<div class="gpc"><div class="gpc-controls">${range("peak", "Main peak", 3.4, 5.2, 0.01, GPC.peak, `${Math.round(10 ** GPC.peak).toLocaleString("en-US")} g/mol`)}${range(
      "breadth",
      "Breadth",
      0.1,
      0.45,
      0.01,
      GPC.breadth,
      `${GPC.breadth.toFixed(2)} decades`,
    )}${range("shoulder", "High-mass shoulder", 0, 0.8, 0.01, GPC.shoulder, `${Math.round(GPC.shoulder * 100)}%`)}<div class="gpc-segs"><p class="micro">The trace’s amounts are</p>${seg(
      "basis",
      "Basis",
      [
        ["number", "Number fractions"],
        ["weight", "Weight fractions"],
      ],
      "number",
    )}<p class="micro">Calibrated against</p>${seg("calibration", "Calibration", GPC.calibrations, GPC.calibrations[0]![0])}</div></div>
<div class="gpc-plot"><canvas role="img" aria-label="The trace on a log molar-mass axis, with Mn and Mw marked on both bases."></canvas><ul class="ch-key"><li style="--k:#ffffff">Mn (dashed) and Mw, this basis</li><li style="--k:#9ba1be">The same marks on the other basis</li></ul></div>
<div class="gpc-out" data-out aria-live="polite">${gpcHtml(a.number, a.weight, "number")}</div></div>`,
    note: "The trace is synthetic: 36 slices whose masses are round numbers, with integer amounts. Mn, Mw and Đ are exact fractions from fchem-polymer, shown rounded with the exact value beneath. Choose “Not stated” to see a trace without its calibration refused.",
  });
}

function historyFig() {
  const e = rustAtBuild();
  const start = ["damp", "bake"];
  const a = e.history(historyText(start)).json as Record<string, any>;
  const b = e.history(historyText([...start].reverse())).json as Record<string, any>;
  if (a.id === b.id) throw Error("The exposure-history figure expects the two orders to differ");
  return figure({
    name: "history",
    todo: "Add conditioning steps, then compare the two orders",
    kind: "engine",
    body: `<div class="hx" data-start="${start.join(",")}"><div class="hx-palette"><p class="micro">Add a step</p><div class="hx-adds">${SEGMENTS.map(
      ([id, label, , tone]) => `<button type="button" class="hx-add" data-add="${id}" style="--k:${tone}"><i aria-hidden="true"></i>${escape(label)}</button>`,
    ).join("")}</div><div class="hx-tools"><button type="button" class="btn sm" data-undo>${icon("redo")}Undo last</button><button type="button" class="btn sm" data-clear>Clear</button></div></div>
<div class="hx-out" data-out aria-live="polite">${historyHtml(start, a, b)}</div></div>`,
    note: "Each step is a commanded segment, with its duration, temperature, ambient humidity, contact medium, strain and irradiance written as exact numbers. The IDs are fchem-specimen’s ExposureHistoryId, shown by their last 16 hex digits.",
  });
}

function weighFig() {
  const e = rustAtBuild();
  const first = e.weighed(weighText(recipeToml, weighingToml, WEIGH.record));
  if (weighOutcome(first.json) !== "ok") throw Error(`The repository's weighing record no longer passes: ${first.line.slice(0, 300)}`);
  // The outcome at every reading the slider offers, computed here so the strip under it shows where the batch passes.
  const map: string[] = [];
  for (let mg = WEIGH.min; mg <= WEIGH.max; mg++) map.push(weighOutcome(e.weighed(weighText(recipeToml, weighingToml, mg)).json));
  if (map.filter((m) => m === "ok").length !== 1) throw Error("The weighing figure expects exactly one consistent water reading");
  if (!map.includes("joint") || !map.includes("alone")) throw Error("The weighing figure expects all three outcomes on the slider");
  // The record's calibration and readings, as the figure shows them; the water line updates as the slider moves.
  const all = weighingToml.split("\n");
  const start = all.indexOf("[indicated_g]");
  const end = all.findIndex((l, i) => i > start && (l.trim() === "" || l.startsWith("[")));
  if (start < 0 || end < 0) throw Error("The weighing record no longer has the [indicated_g] table the figure shows");
  const shown = [...all.filter((l) => /^(scale|offset_g) = /.test(l)), ...all.slice(start, end)];
  const lines = shown
    .map((l) =>
      l.startsWith("water =")
        ? `<span class="ln live">${highlight("water = ", "toml")}<span class="tk-s">"<span data-water-line>${waterText(WEIGH.record)}</span>"</span></span>`
        : `<span class="ln">${highlight(l, "toml") || " "}</span>`,
    )
    .join("");
  const src = JSON.stringify({ recipe: recipeToml, record: weighingToml }).replace(/</g, "\\u003c");
  return figure({
    name: "weigh",
    todo: "Move the water reading and watch the shared calibration",
    kind: "engine",
    body: `<div class="wg"><div class="wg-in"><div class="editor"><div class="editor-bar"><span class="dots" aria-hidden="true"><i></i><i></i><i></i></span><span class="tab">${escape(weighingPath.split("/").pop()!)}</span><span class="lang">weighing record · synthetic</span></div><pre class="toml" tabindex="0">${lines}</pre></div>
${range("water", "Water reading", WEIGH.min, WEIGH.max, 1, WEIGH.record, `${waterText(WEIGH.record)} g`)}<div class="wg-map" aria-hidden="true"><div class="wg-cells">${map.map((m) => `<i class="c-${m}"></i>`).join("")}</div><b style="left:${(((WEIGH.record - WEIGH.min) / (WEIGH.max - WEIGH.min)) * 100).toFixed(2)}%"></b></div><p class="wg-key"><span class="c-ok">Consistent</span><span class="c-joint">Each passes, flagged together</span><span class="c-alone">A reading fails alone</span></p></div>
<div class="wg-res"><div class="wg-plot"><canvas aria-label="Each reading as a band of balance calibrations that would explain it, with the balance's spec box; the batch passes where every band meets inside the box"></canvas><p class="wg-axes"><span>offset ↕</span><span>scale ↔</span></p></div><div class="wg-out" data-out aria-live="polite">${weighHtml(first.json, WEIGH.record)}</div></div>
<script type="application/json" data-src>${src}</script></div>`,
    note: "The record and recipe are the repository’s illustrative two-component coating. Each coloured band is the set of balance calibrations that would turn that reading into its programmed mass; the green dot is the calibration the Rust found. Catalyst and water were read as single values, so they draw lines.",
  });
}

/* ---------- 04 · Claims ---------- */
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
    why: "No claim maps chamber hours or model time to field time (MR47). The refusal comes with the six-step measurement plan shown in the next chapter.",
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
    blockers: ["Admitted only through K-OBS, with a sealed forecast"],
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
  model-free values only.</pre><p>Validated is minted in one place, the admission crate, and only against measured evidence for a stated regime. A model output cannot talk its way past the gate, however good it looks.</p></article></div></div>`,
    note: "The values and blockers are worked examples from the README’s target-state walkthrough. The labels themselves are implemented in the claim and admission crates. Verified means exact and model-free, Estimated is every model output, Measured is cited lab data, and Refused means no honest number exists.",
  });
}

const ADMIT_FORMULAS: [label: string, formula: string][] = [
  ["TDI", "C9H6N2O2"],
  ["Water", "H2O"],
  ["Glucose", "C6H12O6"],
  ["Ethylene glycol", "C2H6O2"],
  ["Blue vitriol", "CuSO4·5H2O"],
  ["A made-up element", "Xx2O"],
];
function admitFig() {
  const e = rustAtBuild();
  const first = ADMIT_FORMULAS[0]![1];
  const a = e.admit(admitText(first, "honest"));
  if (a.status !== 0) throw Error(`K-VER did not admit ${first}: ${a.line}`);
  for (const [id] of ADMIT_SUBMIT.slice(1))
    if (e.admit(admitText(first, id)).status === 0) throw Error(`K-VER admitted the ${id} submission`);
  return figure({
    name: "admit",
    todo: "Pick what to submit, and watch the gate decide",
    kind: "engine",
    body: `<div class="ag"><div class="ag-in"><form class="bench-in" data-ag-form><label class="sr" for="ag-formula">A formula</label><input id="ag-formula" name="q" value="${escape(first)}" autocomplete="off" autocapitalize="off" spellcheck="false" maxlength="120"><button type="submit" class="btn go sm">Recompute${icon("right")}</button></form>
<div class="presets">${ADMIT_FORMULAS.map(
      ([label, f], i) => `<button type="button" class="tag${f === "Xx2O" ? " refuses" : ""}" data-formula="${escape(f)}" aria-pressed="${i === 0}">${escape(label)}</button>`,
    ).join("")}</div><p class="micro ag-ask">Submit a molar-mass claim as</p><div class="ag-opts" role="group" aria-label="What to submit">${ADMIT_SUBMIT.map(
      ([id, label, note], i) =>
        `<button type="button" data-submit="${id}" aria-pressed="${i === 0}" class="${i === 0 ? "honest" : "forged"}"><b>${escape(label)}</b><span>${escape(note)}</span></button>`,
    ).join("")}</div></div>
<div class="ag-out" data-out aria-live="polite">${admitHtml(a.json)}</div></div>`,
    note: "The claim is built the way fchem-admit’s own tests build one, and the decision is the crate’s K-VER verifier. The receipt names the atomic-weight table the enclosure came from and the materials it holds for.",
  });
}

/* ---------- 05 · Refusals ---------- */
const STAGE_TEXT: Record<string, [string, string]> = {
  "spec-hash": ["Hash the journey", "The journey’s inputs are hashed, so the run can be replayed bit for bit."],
  requirement_parse: ["Read the request", "The owner’s words become a structured requirement with a field-time horizon. Thresholds, duty and polyol class are unset."],
  mr47_refusal: ["Refuse the question", "No claim maps chamber or model time to years of hand use."],
  dur0_screen: ["Durability screen", "Reports itself absent rather than inventing a result."],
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
      `<li><p class="cut-try"><span class="cut-x" aria-hidden="true">${icon("cross")}</span>${escape(attempt)}</p>${code(c)}<p class="cut-why">${escape(why)}</p></li>`,
  ).join("")}</ul><p class="cuts-note">${codes.size} distinct refusal codes are spelled out in the Rust today. An agent can act on the code without parsing the message.</p>`;
}

/* ---------- 06 · The gym ---------- */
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
<p class="nl-take">The calibrated model passed. Two forecasts built from published material properties did <em>worse</em> than assuming nothing changes, and the null arm caught them.</p></div>`,
    note: `Mean absolute error over 240 held-out robot contacts, from the [repeated-contact study](/notebook/${contact.slug}/). Published data, masked by the analyst before scoring.`,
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

/* ---------- 07 · Lab notebook ---------- */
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

/* ---------- 08 · For builders ---------- */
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
        `<li><a href="${blob(`crates/${c}`).replace("/blob/", "/tree/")}"><b>${escape(c)}</b><strong>${escape(roles[c] ?? "")}</strong><span>${escape(description(c).replace(/\s*\((?:plan |BD-)[^)]*\)\s*$/, "").replace(/; K-OBS and K-PROMO deny-all$/, ""))}</span></a></li>`,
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
        kicker: "From the plan’s evidence register. None raises an error, and each changes the answer.",
        more: ["Read the thesis", "1"],
        body: losses(),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("chemistry")) +
      section({
        id: "molecules",
        eyebrow: "Molecule identity",
        title: "One molecule, *one ID*.",
        kicker: "The SMILES reader builds the molecular graph, finds a Kekulé structure, and hashes the canonical form into a MoleculeId. Spell the same structure four ways and the ID does not move; flip one stereocentre and it does.",
        more: ["SR0 identity in the plan", "13"],
        body: molecules(),
        ref,
      }) +
      section({
        id: "balance",
        eyebrow: "Reaction balancer",
        title: "Balanced in *whole numbers*.",
        kicker: "Coefficients come from exact integer arithmetic, with a BLAKE3 certificate anyone can recheck. A reaction with two valid balances, or none, is refused instead of guessed.",
        more: ["Exact numerics", "45"],
        body: balance(),
        ref,
      }) +
      section({
        id: "compiler",
        eyebrow: "The recipe compiler",
        title: "A recipe file, *compiled*.",
        kicker: "The compiler solves the isocyanate from the target index, gives every ingredient and route a content ID, and refuses a recipe that leaves water unstated. Flip the switches to recompile it live.",
        more: ["Formulator-native representation", "31"],
        body: compiler(),
        ref,
      }) +
      section({
        id: "weigh",
        eyebrow: "Batch weighing check",
        title: "Every line passes. *Does the batch?*",
        kicker: "fchem-formulation checks a weighed batch against its recipe as a whole: is there one balance calibration, inside the balance’s spec, that explains every reading at once? Move the water reading by a single milligram and the answer changes, though each line still passes on its own.",
        more: ["Formulator-native representation", "31"],
        body: weighFig(),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("materials")) +
      section({
        id: "gpc",
        eyebrow: "Moments from a trace",
        title: "Same trace, *two answers*.",
        kicker: "Read one GPC trace as number fractions and as weight fractions, and the averages move by a factor of two. The Rust computes both exactly and refuses a trace that does not say how it was calibrated.",
        more: ["Polymers in SR0 identity", "13"],
        body: gpc(),
        ref,
      }) +
      section({
        id: "history",
        eyebrow: "Exposure histories",
        title: "Same steps, *different specimen*.",
        kicker: "A week of damp heat and then a bake is not the same specimen as a bake and then damp heat, though the dose is identical. fchem-specimen hashes the steps in order, so a result measured on one is never reused for the other.",
        more: ["Specimens and state", "24"],
        body: historyFig(),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("claims")) +
      section({
        id: "passport",
        eyebrow: "The claim passport",
        title: "Pick a number. Read its *passport*.",
        kicker: "Five numbers from the project’s own examples, each with the labels it travels with. The last button tries to promote a model output to Validated, and shows the gate that stops it.",
        more: ["The claim model", "6"],
        body: passport(),
        ref,
      }) +
      section({
        id: "admit",
        eyebrow: "The admission gate",
        title: "Verified means *recomputed*.",
        kicker: "fchem-admit recomputes a molar mass from the pinned atomic-weight table and admits a claim only if it states exactly that enclosure, with nothing but arithmetic behind it. Widen it by one floating-point step, or attach a model, and the gate says no.",
        more: ["Admission", "7"],
        body: admitFig(),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("refusals")) +
      section({
        id: "replay",
        eyebrow: "Journey J-B-02, replayed",
        title: "“Won’t turn sticky *over time*.”",
        kicker: "The owner’s own question, run end to end by the journey runner on 5 December 2026. The answer is a refusal with a six-step plan to settle it, sealed into a receipt that replays bit for bit.",
        more: ["J-B in the plan", "39"],
        body: replay(),
        ref,
      }) +
      section({
        id: "codes",
        eyebrow: "Ways to get refused",
        title: "Shortcuts with a *name*.",
        kicker: "Shortcuts that each produce a plausible number, and the refusal code each one gets.",
        more: ["Refusals in the plan", "29"],
        body: shortcuts(),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("gym")) +
      section({
        id: "nulls",
        eyebrow: "Beat the null",
        title: "A model has to beat *doing nothing*.",
        kicker: "Every verdict prints its null arms beside it, so a model gets credit only for what it adds. In one notebook study, forecasts built from textbook properties lost to the simplest guess there is.",
        more: ["Tasks and null comparators", "25"],
        body: nulls(),
        ref,
      }) +
      section({
        id: "foils",
        eyebrow: "Planted foils",
        title: "Candidates built to *fail*.",
        kicker: "J-B-02 plants three candidates built to pass a careless test. A verdict that lets one through is broken, so every journey carries its own traps.",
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
        kicker: "A coating that regains its gel but not its strength, a cooling foam whose edge reverses on the third use, and a sealed forecast whose miss pointed straight to a new formulation.",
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
        kicker: "Identity, exact arithmetic, polymers, recipes, claims, admission, data licensing and verification, each in its own crate. The plan lays out the physics rungs that build on them.",
        more: ["Crate map", "44"],
        body: stack(),
        layout: "split",
        ref,
      }) +
      chapterClose,
  ].join("");
}
