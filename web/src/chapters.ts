/** The home page's chapters: what goes wrong with chemistry numbers, and what FrankenChemistry does about each. */
import { highlight } from "./highlight";
import { researchLink } from "./field-notes";
import { nulls } from "./contact";
import { escape } from "./html";
import { blob } from "./layout";
import { checkAdmissionSource, claimDetails } from "./rigor";
import { cards, featuredCards, GROUPS, notebookCard, tallyOf, VERDICTS } from "./notebook";
import { chapterClose, chapterOpen, figure, icon, range, read, section, seg, toggle, type Chapter, type Refs } from "./parts";
import { codes, crates, description, jb02, recipePath, recipeToml, rustAtBuild, safe, tests, weighingPath, weighingToml } from "./facts";
import {
  WEIGH,
  WEIGH_SLOTS,
  waterText,
  weighHtml,
  weighingStrip,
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
  ivHtml,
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
      "A number can lose its method, state, uncertainty or valid range when it moves between tools. FrankenChemistry refuses to let any of them go missing. Try four examples where it matters.",
    sections: [["losses", "Four quiet failures"]],
  },
  {
    id: "chemistry",
    number: "02",
    label: "02 · Exact chemistry",
    short: "Chemistry",
    icon: "scale",
    colour: "#5cc8ff",
    title: "From a structure to a *weighed batch*.",
    thesis:
      "Use the Rust calculators to compare molecular IDs, balance a reaction in whole numbers and compile an illustrative recipe. Try an ambiguous reaction to see why it gets refused.",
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
      "Changing the basis of a polymer trace can change its averages. Reordering the same conditioning steps can change an exposure ID. Try both examples.",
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
      "A result carries three labels: where it came from, what form it takes and what it may be used for. Ranking and deciding a pass threshold need separate evidence, and the labels say which use is allowed.",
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
      "A refusal can give a reason and a next action. The coating example pairs a service-life refusal with a measurement plan.",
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
    title: "How well did the *forecast* do?",
    thesis:
      "Published data can test a prediction against a simple control. In this study the analyst reports working with the outcomes masked.",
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
    thesis: `${cards.length} studies explore cooling materials, reversible coatings and liquid mixtures. See how forecasts compare with published measurements and simple controls, and which trials the analyst reports masking.`,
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
    thesis: `Pure Rust in ${crates.length} crates${safe === crates.length ? ", each of which forbids unsafe code" : ""}. The project budget per run is 16 GiB, 8 cores and one hour. Enforcement depends on the host.`,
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
  /** The engine's exact dose endpoints, which the bars print from (FW-69.02). */
  const isoX = (j: typeof wet) => [j.quantities.required_isocyanate_mass!.lo, j.quantities.required_isocyanate_mass!.hi] as [string, string];
  const [wl, wh] = iso(wet);
  const [dl, dh] = iso(dry);
  const panels: [id: string, tab: string, stat: string, statLabel: string, visual: string, text: string, ours: string, cite: string][] = [
    [
      "uncertainty",
      "Blank uncertainty",
      "97.2%",
      "of the uncertainty fields in FrankenSim’s seed corpus are marked unstated",
      `${uncertaintyGrid()}<ul class="ch-key"><li style="--k:#3b3f57">Unstated</li><li style="--k:#fbbf24">States a value</li></ul>`,
      "Across the polymer, foam, elastomer and coating packs, the uncertainty field is blank. Read as zero, that blank would overstate precision.",
      `A claim without stated uncertainty is refused with ${code("FCHEM-CLM-UNSTATED-UNCERTAINTY")}, and the next action says which bound to supply.`,
      "E013, C025",
    ],
    [
      "water",
      "Forgotten water",
      `${Math.round(share * 100)}%`,
      "of the reactive hydrogen in this flexible-foam recipe comes from 3.5 g of water",
      `<div class="wbars"><div class="wb ok"><p><span>Water counted</span><b>${ivHtml(isoX(wet))} g</b></p><span class="tk"><i style="left:0;width:${((wh / wh) * 100).toFixed(1)}%"></i></span></div><div class="wb bad"><p><span>Water left out</span><b>${ivHtml(isoX(dry))} g</b></p><span class="tk"><i style="left:0;width:${((dh / wh) * 100).toFixed(1)}%"></i></span></div><p class="micro asis">Isocyanate to add at index 105, per 100 g polyol. Computed by the Rust when this page was built.</p></div>`,
      `With water included, the lower dose bound is about ${(wl / dl).toFixed(1)} times the dry bound.`,
      `The pu calculator insists on a water amount (${code("FCHEM-ID-MISSING-AXIS")}); a dry recipe says so with an explicit zero.`,
      "README, IW-05",
    ],
    [
      "timescale",
      "Timescale gap",
      `${Math.log10(1 / (2 * Math.PI * 5e-9)).toFixed(1)}–${Math.log10(1 / (2 * Math.PI * 1e-9)).toFixed(1)}`,
      "decades from a 1–5 ns simulation to the time for one radian at 1 Hz (about 0.16 s)",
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
      "overestimate at 25 °C in the plan’s two-channel aging examples",
      arrhenius(),
      `The reported power of the curvature test in these examples was 0.053–0.068. In the schematic pair drawn here the straight line overstates life about ${Math.round(overstated)}×.`,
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
    note: "The structure, bond orders, rings, stereo and ID all come from the Rust; the page adds a 3D layout so you can turn the molecule. An amber ring marks a stereocentre the input left unstated; a green one, a stated centre.",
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
    body: `<div class="bal"><form class="bal-in" data-bal-form><label><span class="micro">Reactants</span><input disabled name="lhs" value="${escape(first.reactants.join(" + "))}" autocomplete="off" autocapitalize="off" spellcheck="false" maxlength="300"></label><span class="bal-to" aria-hidden="true">→</span><label><span class="micro">Products</span><input disabled name="rhs" value="${escape(first.products.join(" + "))}" autocomplete="off" autocapitalize="off" spellcheck="false" maxlength="300"></label><button type="submit" disabled class="btn go sm"><span data-action>Balance</span>${icon("right")}</button></form>
<div class="presets">${REACTIONS.map(
      (p, i) => `<button type="button" class="tag${p.refuses ? " refuses" : ""}" disabled data-reaction="${i}" aria-pressed="${i === 0}">${escape(p.label)}</button>`,
    ).join("")}</div>
<div class="bal-out" data-out aria-live="polite">${r.html}</div><details class="raw"><summary>The JSON line the CLI prints</summary><pre data-raw>${highlight(r.line, "json")}</pre></details></div>`,
    note: "Leave out coefficients to solve for the smallest whole numbers. Enter any coefficient to check the amounts you supply. Fractions such as 1/2 are allowed and omitted coefficients count as one. Separate terms with “ + ” and write charges as in Fe+2 or MnO4-1.",
  });
}

/** `read` with an HTML note, so the achieved-index range can carry its exact endpoints (FW-69.02). */
const readIv = (name: string, label: string, value: string, noteHtml: string) =>
  `<div class="read" data-read="${name}"><small>${escape(label)}</small><b>${escape(value)}</b><span>${noteHtml}</span></div>`;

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
<div class="cmp-out" data-cmp aria-live="polite"><div class="bench-verdict"><span class="cs computed" data-chip>Compiled · conditional arithmetic</span><span class="bench-time" data-time>computed when this page was built</span></div><div class="reads">${read("iso", "Isocyanate (part B)", `${g(frac(iso), 2)} g`, `exactly ${iso} g`)}${readIv(
      "index",
      "Achieved index",
      String(r.target_index.value),
      span ? `${ivHtml([span.lo, span.hi])} across the datasheet ranges` : "at the labelled nominal values",
    )}${read("water", "Water’s share of active hydrogen", `${g(share * 100)}%`, "0.06 g of residual moisture")}</div><div class="cmp-ids"><p><span>Formulation ID</span><code data-id="formulation">${escape(String(r.formulation_id).slice(0, 34))}…</code></p><p><span>Route ID</span><code data-id="route">${escape(String(r.route.id).slice(0, 30))}…</code></p></div><p class="cmp-note" data-note>The IDs are hashes of the recipe’s content. Change an amount and they change; reorder the file and they do not.</p></div></div>`,
    note: `The compiler reads [${recipePath.split("/").slice(-1)[0]}](${blob(recipePath)}), a two-component polyurethane coating with every value marked illustrative. The isocyanate amount is solved from the target index, counting water.`,
  });
}

/* ---------- 03 · Polymers ---------- */
function gpcEditor() {
  const trace = (side: "A" | "B", initial: string) => `<div class="gpc-side" data-trace="${side}"${side === "B" ? " hidden" : ""}>
    <div class="gpc-choices"><label for="trace-${side}">Trace ${side}</label>
      <button type="button" data-load-trace aria-label="Open file for trace ${side}">Open file</button>
      <input type="file" aria-label="Trace ${side} file" hidden>
      <button type="button" data-use-plot aria-label="Copy the plotted demo into trace ${side}">Use plot</button>
    </div>
    <textarea id="trace-${side}" rows="5" wrap="off" spellcheck="false" autocapitalize="off" autocomplete="off" aria-describedby="trace-format">${escape(initial)}</textarea>
    <div data-trace-output aria-live="polite"></div>
    <div class="gpc-choices" data-trace-save hidden><button type="button" data-save-input aria-label="Save input for trace ${side}">Save input</button><button type="button" data-save-result aria-label="Save result for trace ${side}">Save result</button></div>
  </div>`;
  return `<details class="gpc-edit" hidden>
    <summary>Check your own trace or compare two</summary>
    <p id="trace-format">Paste or open plain text, up to 256 KiB. Start with the basis and slice unit, for example <code>weight kDa</code> or <code>number g/mol</code>. A basis alone means g/mol. You can also use kg/mol. Put the calibration on line 2, then a mass and relative amount on each line in order of increasing mass. Cutoffs always use g/mol. The calculation runs in this tab.</p>
    <div class="gpc-choices"><label for="trace-cutoff">Strictly below</label><input id="trace-cutoff" inputmode="decimal" autocomplete="off" type="text" value="200" aria-label="Cutoff in g/mol"> g/mol
      <label class="gpc-pair"><input type="checkbox" id="trace-pair"> Compare a second trace</label>
      <button type="button" data-trace-reset>Reset examples</button></div>
    <p data-trace-comparison role="status" hidden></p>
    <button type="button" data-jump-sweep hidden>See all cutoffs</button>
    <div class="gpc-inputs">
      ${trace("A", "number\npolystyrene\n100 1\n300 3")}
      ${trace("B", "weight\npolystyrene\n100 0\n200 3\n400 2")}
    </div>
    <div class="gpc-sweep" role="group" aria-label="Across all cutoffs" tabindex="-1" data-sweep hidden>
      <div class="gpc-choices"><strong>Across all cutoffs</strong>
        <button type="button" data-save-pair>Save comparison</button>
        <button type="button" data-edit-cut>Edit cutoff</button></div>
      <p data-cut-note>The buttons show the largest lead for each trace. A +1/4 means the share in A is 25 percentage points higher.</p>
      <div data-ranks></div>
      <table aria-label="Which trace has the larger share below each cutoff">
        <thead><tr><th scope="col">Cutoff T in g/mol</th><th scope="col">Chains</th><th scope="col">Mass</th></tr></thead>
        <tbody></tbody>
      </table>
      <div class="gpc-choices" data-pages hidden><button type="button" data-prev>Previous</button>
        <span aria-live="polite"></span><button type="button" data-next>Next</button></div>
      <p data-row-note>Each row uses its upper limit when selected. Outside these ranges both shares agree. Zero amounts do not change a share.</p>
    </div>
    <p>The examples have the same averages. Compare them at 200, 300 and 400 g/mol. A slice exactly at the cutoff stays out. A low molar mass alone cannot tell you whether a chain will migrate or make a coating sticky.</p>
  </details>`;
}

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
<div class="gpc-out" data-out aria-live="polite">${gpcHtml(a.number, a.weight, "number")}</div>
${gpcEditor()}</div>`,
    note: "The demo trace has 36 slices with round-number masses and integer amounts, so the arithmetic is easy to follow. Mn, Mw and Đ are exact fractions from fchem-polymer, shown rounded with the exact value beneath. Choose “Not stated” to watch the engine refuse a trace with no calibration.",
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
  const requireCertificate = process.env.FCHEM_PUBLICATION === "1";
  const map = weighingStrip(e, recipeToml, weighingToml, requireCertificate);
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
  const src = JSON.stringify({ recipe: recipeToml, record: weighingToml, requireCertificate }).replace(/</g, "\\u003c");
  return figure({
    name: "weigh",
    todo: "Move the water reading and watch the shared calibration",
    kind: "engine",
    body: `<div class="wg"><div class="wg-in"><div class="editor"><div class="editor-bar"><span class="dots" aria-hidden="true"><i></i><i></i><i></i></span><span class="tab">${escape(weighingPath.split("/").pop()!)}</span><span class="lang">weighing record · synthetic</span></div><pre class="toml" tabindex="0">${lines}</pre></div>
${range("water", "Water reading", WEIGH.min, WEIGH.max, 1, WEIGH.record, `${waterText(WEIGH.record)} g`)}<div class="wg-map" aria-hidden="true"><div class="wg-cells">${map.map((m) => `<i class="c-${m}"></i>`).join("")}</div><b style="left:${(((WEIGH.record - WEIGH.min) / (WEIGH.max - WEIGH.min)) * 100).toFixed(2)}%"></b></div><p class="wg-key"><span class="c-ok">Consistent</span><span class="c-joint">Each passes, flagged together</span><span class="c-alone">A reading fails alone</span></p></div>
<div class="wg-res"><div class="wg-plot"><canvas aria-label="Each reading as a band of balance calibrations that would explain it, with the balance's spec box; the batch passes where every band meets inside the box"></canvas><p class="wg-axes"><span>offset ↕</span><span>scale ↔</span></p></div><div class="wg-out" data-out aria-live="polite">${weighHtml(first.json, WEIGH.record)}</div></div>
<script type="application/json" data-src>${src}</script></div>`,
    note: "Each band shows the calibrations that could produce one target mass. The green dot marks a common calibration. Highlighted bands explain a conflict. At 61 mg the water and catalyst readings differ by 11 mg, but their targets differ by 10 mg. Subtracting cancels the offset, so the required scale is 10/11, below the balance minimum of 99/100.",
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
    why: "A continuum-model result, cleared for ranking two pads. A calibration record for the composite’s conductivity moves it toward a threshold decision.",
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
    why: "Chamber hours and model time are never mapped to field time (MR47). Instead, the refusal arrives with the six-step measurement plan in the next chapter.",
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
  deny every request. K-VER checks
  model-free enclosures.</pre><p>Validation is reserved for measured evidence on the stated use and regime, and every validation request gets a typed refusal that says so.</p></article></div></div>`,
    note: "The values and blockers follow the README’s worked example. Verified is reserved for model-free enclosures, models yield Estimated results, Measured is the lab-evidence path, and a refusal names its blockers and the way to clear them.",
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
  for (const [, formula] of ADMIT_FORMULAS) {
    const answer = formula === first ? a : e.admit(admitText(formula, "honest"));
    if (formula === "Xx2O") {
      if (answer.status !== 2 || answer.json.code !== "FCHEM-ID-UNKNOWN-ELEMENT")
        throw Error("The made-up element must be refused");
    } else {
      if (answer.status !== 0) throw Error(`K-VER did not admit ${formula}: ${answer.line}`);
      checkAdmissionSource(answer.json);
    }
  }
  for (const [id] of ADMIT_SUBMIT.slice(1))
    if (e.admit(admitText(first, id)).status === 0) throw Error(`K-VER admitted the ${id} submission`);
  return figure({
    name: "admit",
    todo: "Pick what to submit, and watch the gate decide",
    kind: "engine",
    body: `<div class="ag"><div class="ag-in"><form class="bench-in" data-ag-form><label class="sr" for="ag-formula">A formula</label><input id="ag-formula" disabled value="${escape(first)}" autocomplete="off" autocapitalize="off" spellcheck="false" maxlength="120"><button disabled type="submit" class="btn go sm">Recompute${icon("right")}</button></form>
<div class="presets">${ADMIT_FORMULAS.map(
      ([label, f], i) => `<button disabled type="button" class="tag${f === "Xx2O" ? " refuses" : ""}" data-formula="${escape(f)}" aria-pressed="${i === 0}">${escape(label)}</button>`,
    ).join("")}</div><p class="micro ag-ask">Submit a molar-mass claim as</p><div class="ag-opts" role="group" aria-label="What to submit">${ADMIT_SUBMIT.map(
      ([id, label, note], i) =>
        `<button disabled type="button" data-submit="${id}" aria-pressed="${i === 0}" class="${i === 0 ? "honest" : "forged"}"><b>${escape(label)}</b><span>${escape(note)}</span></button>`,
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
  receipt: ["Seal the receipt", "The transcript records the receipt stage. This view plays back the recorded stages."],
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
    note: `Stages, timings and the plan are read from journey J-B-02’s [recorded transcript](${blob(`${jb02.path}/transcript.jsonl`)}) and [protocol file](${blob(`${jb02.path}/protocols.toml`)}). Costs are in the relative units the file declares.`,
  });
}

const SHORTCUTS: [attempt: string, code: string, why: string][] = [
  ["Run the foam calculation without saying how much water is in it", "FCHEM-ID-MISSING-AXIS", "Leaving water out under-doses isocyanate several times over. Zero has to be declared as a dry assumption."],
  ["Average a Tg from DSC with one from DMA under one property", "FCHEM-ID-POOLED-METHOD", "Methods disagree by design. Pooling them needs a registered transfer between the two."],
  ["Use a modulus without saying which state the material was in", "FCHEM-ID-STATE-REQUIRED", "Cure, aging and moisture change the answer, so a state-sensitive value needs its state checkpoint."],
  ["Hand in a value with no uncertainty", "FCHEM-CLM-UNSTATED-UNCERTAINTY", "A missing bound is not a zero bound."],
  ["Seal a forecast after the lab data arrived", "FCHEM-CLM-SEAL-AFTER-ACQUISITION", "A prediction only counts if it was sealed before the measurement existed."],
  ["Check a model against an anchor it produced itself", "FCHEM-CLM-RUN-DERIVED-ANCHOR", "An anchor has to come from outside the run it is meant to check."],
  ["Cite a passing gate as evidence that a formulation works", "FCHEM-CLM-GATE-AS-EVIDENCE", "A passing gate shows the code behaved. Chemistry claims need chemistry evidence."],
  ["Claim a formulation result from proxy tests alone", "FCHEM-CLM-PROXY-TRANSFER", "A formulation claim needs a measured pair at the formulation level."],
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
    .join("")}</ul></div>${researchLink()}<ul class="nb-grid three">${featuredCards()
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
    note: "The browser runs a scripted sequence. Inspect ok, code and next_actions to see how a caller can handle a refusal.",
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
    .join("")}</ul><p class="crates-note">${safe} of ${crates.length} crates forbid unsafe code at the root. ${tests.toLocaleString("en-US")} standalone #[test] lines in their Rust source files.</p>`;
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
        body: molecules() + claimDetails("Where the molar mass interval comes from",
          "standard-atomic-weight-interval", "molar-mass-enclosure", "kver-unit-conversion"),
        ref,
      }) +
      section({
        id: "balance",
        eyebrow: "Reaction balancer",
        title: "Balanced in *whole numbers*.",
        kicker: "Coefficients come from exact integer arithmetic, with a BLAKE3 certificate anyone can recheck. A reaction with two valid balances, or none, is refused instead of guessed.",
        more: ["Exact numerics", "45"],
        body: balance() + claimDetails("What the balance certificate shows", "kver-balance"),
        ref,
      }) +
      section({
        id: "compiler",
        eyebrow: "The recipe compiler",
        title: "A recipe file, *compiled*.",
        kicker: "The compiler solves the isocyanate from the target index, gives every ingredient and route a content ID, and refuses a recipe that leaves water unstated. Flip the switches to recompile it live.",
        more: ["Formulator-native representation", "31"],
        body: compiler() + claimDetails("How the recipe totals, dose and index are calculated",
          "composition-closure", "pcm-capsule-feed-mass-fraction", "active-hydrogen-equivalents",
          "commanded-isocyanate-index", "kver-exact-ratio"),
        ref,
      }) +
      section({
        id: "weigh",
        eyebrow: "Batch weighing check",
        title: "Every line passes. *Does the batch?*",
        kicker: "fchem-formulation checks a weighed batch against its recipe as a whole: is there one balance calibration, inside the balance’s spec, that explains every reading at once? Move the water reading by a single milligram and the answer changes, though each line still passes on its own.",
        more: ["Formulator-native representation", "31"],
        body: weighFig() + claimDetails("Why six individual checks can miss a conflict", "weighing-command-match"),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("materials")) +
      section({
        id: "gpc",
        eyebrow: "Moments from a trace",
        title: "Same trace, *two answers*.",
        kicker: "Read one GPC trace as number fractions and as weight fractions, and both averages change by more than a factor of two at the initial settings. The Rust module computes both exactly and refuses a blank calibration. The editable calculator also checks for a numeric row in place of the standard.",
        more: ["Polymers in SR0 identity", "13"],
        body: gpc(),
        ref,
      }) +
      section({
        id: "history",
        eyebrow: "Exposure histories",
        title: "Same steps, *different specimen*.",
        kicker: "A week of damp heat and then a bake is not the same specimen as a bake and then damp heat, though the dose is identical. The two sequences have the same duration and different exposure IDs.",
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
        title: "Check a *model-free enclosure*.",
        kicker: "fchem-admit recomputes a molar mass from the pinned atomic-weight table and admits a claim only if it states exactly that enclosure, with nothing but arithmetic behind it. Widen it by one floating-point step, or attach a model, and the gate says no.",
        more: ["Admission", "7"],
        body: admitFig() + claimDetails("Why even a wider interval can be refused", "kver-molar-mass"),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("refusals")) +
      section({
        id: "replay",
        eyebrow: "Journey J-B-02, replayed",
        title: "“Won’t turn sticky *over time*.”",
        kicker: "Read the recorded coating journey. The service-life request was refused. The six proposed steps describe measurements that still need to be made.",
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
        kicker: "A calibrated model predicted sensor temperatures after contact. How much better was it than leaving the reading unchanged or treating every surface as metal?",
        more: ["Tasks and null comparators", "25"],
        body: nulls(),
        ref,
      }) +
      section({
        id: "foils",
        eyebrow: "Planted foils",
        title: "Candidates built to *fail*.",
        kicker: "J-B-02 plants three candidates built to pass a careless test. See which shortcut each candidate targets.",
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
        kicker: "A simulated coating can regain its gel while strength remains uncertain. A foam’s predicted cooling advantage reverses on the third use. Two failed feed predictions suggest another blend to test.",
        body: studies(),
        ref,
      }) +
      chapterClose,
    chapterOpen(by("build")) +
      section({
        id: "agent",
        eyebrow: "The same Rust, in your browser",
        title: "Inspect the *browser response*.",
        kicker: "These browser examples run locally. Inspect the JSON for a result or a refusal.",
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
