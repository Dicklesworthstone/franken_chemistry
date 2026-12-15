/** The home page's overview: the capabilities at a glance, and what each kind of user gets from them. */
import { codes } from "./facts";
import { escape } from "./html";
import { icon, title } from "./parts";

type Icon = Parameters<typeof icon>[0];

/** Capability tiles: group, icon, name, one line, the part of the page that shows it, and whether it runs live there. */
const TILES: [group: string, glyph: Icon, name: string, line: string, to: string, live: boolean][] = [
  ["Identity", "layers", "Molecule IDs", "SMILES in, a canonical form and a content-addressed MoleculeId out. Stereo you left unstated is flagged, never guessed.", "#molecules", true],
  ["Identity", "scale", "Exact balancing", "Hydrates, charges and isotopes, balanced in whole numbers with a BLAKE3 certificate anyone can recheck.", "#balance", true],
  ["Identity", "check", "Interval molar mass", "CIAAW atomic-weight intervals times the CODATA 2022 molar mass constant, giving an exact enclosure with a receipt.", "#molecules", true],
  ["Identity", "list", "Polymer averages", "Mn, Mw and Đ as exact fractions, with the trace’s basis and calibration carried alongside.", "#gpc", true],
  ["Recipes", "plant", "Formulator units", "OH number, NCO %, index, pphp and grams, with every datasheet range carried to the final dose.", "#fig-hero", true],
  ["Recipes", "engine", "Recipe compiler", "A TOML recipe becomes an exact dose, the achieved index range and content IDs for every ingredient and step.", "#compiler", true],
  ["Recipes", "drill", "Batch weighing check", "Does one balance calibration explain every reading in a batch record? A yes or no, exactly.", "#weigh", true],
  ["Recipes", "redo", "Exposure histories", "Conditioning steps hashed in order, so damp-then-hot and hot-then-damp are different specimens.", "#history", true],
  ["Evidence", "claim", "Claim passports", "Origin, form and permission on every number: whether it may rank candidates, compare them or clear a threshold.", "#passport", false],
  ["Evidence", "evidence", "The admission gate", "Verified is minted only by recomputing the value. A model output cannot be passed off as one.", "#admit", true],
  ["Evidence", "cross", "Typed refusals", `${codes.size} codes, each naming what was missing and the cheapest measurement that settles it.`, "#codes", false],
  ["Evidence", "decide", "Measurement plans", "A question the data cannot answer comes back with a measurement plan, cheapest step first.", "#replay", false],
  ["Testing", "test", "Sealed forecasts", "Predictions hashed before the data exists, then scored beside the null arms they have to beat.", "#nulls", false],
  ["Testing", "crash", "Planted foils", "Candidates built to fool a careless verdict run first, so a score cannot be gamed.", "#foils", false],
  ["Testing", "book", "Lab notebook", "Two dozen studies on published data: phase-change cooling, reversible coatings and liquid mixtures.", "#studies", false],
  ["Automation", "agent", "Agent-ready CLI", "One JSON line per command, refusals included, the same on a workstation and in a browser tab.", "#agent", true],
];
const TONE: Record<string, string> = { Identity: "#5cc8ff", Recipes: "#fbbf24", Evidence: "#6ee7b7", Testing: "#c4a7ff", Automation: "#f0abfc" };

export function glance() {
  return `<section class="glance" id="glance" aria-labelledby="glance-title"><div class="wrap"><div class="sec-head wide reveal"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>What’s in the lab</p><h2 class="d2" id="glance-title">${title("Everything a number needs, *built in*.")}</h2><p class="lede">Sixteen capabilities across identity, recipes, evidence, testing and automation, all in one Rust codebase. The ten marked Live run on this page; pick one to jump to it.</p></div></div>
<ul class="gl-grid">${TILES.map(
    ([group, glyph, name, line, to, live]) =>
      `<li class="gl-tile reveal" style="--t:${TONE[group]}"><a href="${to}"><span class="gl-top"><span class="gl-ico" aria-hidden="true">${icon(glyph)}</span><span class="gl-group">${group}</span>${live ? '<span class="gl-live">Live</span>' : ""}</span><b>${escape(name)}</b><span class="gl-line">${escape(line)}</span></a></li>`,
  ).join("")}</ul></div></section>`;
}

/** Audiences: who, a before and after, and four things they get, each pointing at the part of the page that shows it. */
const AUDIENCES: [who: string, glyph: Icon, tone: string, blurb: string, before: string, after: string, gets: [string, string][]][] = [
  [
    "Formulation chemists",
    "plant",
    "#fbbf24",
    "Recipes in the units you already use, computed exactly.",
    "A spreadsheet dose that quietly left out the water.",
    "An exact isocyanate range with water counted, and the receipt that produced it.",
    [
      ["Type OH number, NCO %, index and grams; get the dose as an exact range", "#fig-hero"],
      ["Compile a whole recipe file to IDs, index range and route", "#compiler"],
      ["Check a weighed batch against its recipe, reading by reading", "#weigh"],
      ["Balance blowing and curing reactions in whole numbers", "#balance"],
    ],
  ],
  [
    "Researchers and materials scientists",
    "test",
    "#5cc8ff",
    "Identity and provenance that survive every hand-off.",
    "A molar mass, an Mn and a modulus, none saying how it was obtained.",
    "Every value tied to its structure, basis, calibration and history, with exact arithmetic underneath.",
    [
      ["One MoleculeId however the SMILES is written", "#molecules"],
      ["Mn, Mw and Đ that state their basis and calibration", "#gpc"],
      ["Exposure histories where the order of conditioning counts", "#history"],
      ["Forecasts sealed before the data, scored against null arms", "#nulls"],
    ],
  ],
  [
    "Chemical companies and R&D leaders",
    "claim",
    "#6ee7b7",
    "Numbers you can put in front of a customer or an auditor.",
    "A model’s estimate pasted into a spec sheet as if someone had measured it.",
    "Labels that say which decisions a number supports, and one gate that admits only what it can recompute.",
    [
      ["Passports that separate ranking from pass–fail use", "#passport"],
      ["An admission gate that cannot be talked past", "#admit"],
      ["Refusals that come with a costed measurement plan", "#replay"],
      ["Content IDs and receipts that replay bit for bit", "#compiler"],
    ],
  ],
  [
    "AI design agents",
    "agent",
    "#c4a7ff",
    "An interface built to be driven by software.",
    "Free-text errors, and numbers with no rule about what they may be used for.",
    "One JSON line per call, typed codes with next actions, and receipts an agent can replay.",
    [
      ["The same CLI in a terminal and in this page", "#agent"],
      [`${codes.size} refusal codes an agent can branch on`, "#codes"],
      ["Null arms and foils, so an optimiser cannot game the score", "#foils"],
      ["Budgets that fit one machine: 16 GiB, 8 cores, an hour", "#stack"],
    ],
  ],
];

export function audiences() {
  return `<section class="aud" id="for" aria-labelledby="for-title"><div class="wrap"><div class="sec-head wide reveal"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>Who it’s for</p><h2 class="d2" id="for-title">${title("Built for the people who *make materials*.")}</h2><p class="lede">The same exact core serves the bench, the modelling desk, the quality office and the agents working for all three.</p></div></div>
<div class="aud-grid">${AUDIENCES.map(
    ([who, glyph, tone, blurb, before, after, gets]) =>
      `<article class="aud-card reveal" style="--t:${tone}"><header><span class="aud-ico" aria-hidden="true">${icon(glyph)}</span><div><h3>${escape(who)}</h3><p>${escape(blurb)}</p></div></header><div class="ba"><p class="was"><span class="micro">Before</span>${escape(before)}</p><p class="now"><span class="micro">With FrankenChemistry</span>${escape(after)}</p></div><ul class="aud-gets">${gets
        .map(([text, to]) => `<li><a href="${to}">${icon("check")}<span>${escape(text)}</span>${icon("right")}</a></li>`)
        .join("")}</ul></article>`,
  ).join("")}</div></div></section>`;
}

/** North-Star scenarios from plan section 5: id, title, who, before, after, milestone, tone. */
const BENCH: [id: string, name: string, who: string, before: string, after: string, when: string, tone: string][] = [
  [
    "NS-01",
    "Design a foam that feels cool",
    "An agent working for a formulator",
    "Trial batches of phase-change loading, and “cooling” means whatever the last test measured.",
    "One task scores heat absorbed on touch, latent capacity, stiffness and density together, searching a real ingredient catalogue in formulator units.",
    "M1 coupon · M2 foam",
    "#5cc8ff",
  ],
  [
    "NS-02",
    "Will this soft-touch coating turn sticky?",
    "A product engineer specifying a 2K-PU coating",
    "One 85 °C, 85 % RH exposure and one Arrhenius line stretched to five years.",
    "A registered forecast for a named exposure and a named tack and DMA readout, with predictive quantiles, scored when the data arrives.",
    "M1 journey · M2 screen",
    "#ff8f70",
  ],
  [
    "NS-03",
    "From DMA sweeps to a master curve",
    "A materials scientist with multi-temperature DMA",
    "Shift factors fitted by eye, and “the modulus” typed into a datasheet.",
    "Exports read by template with the raw file kept by hash, time–temperature superposition tested before shifting, and a calibrated model card at the end.",
    "M1 fitters · M2 WLF",
    "#bef264",
  ],
  [
    "NS-04",
    "Virtual DSC on a PCM coupon",
    "An agent working for a product engineer",
    "Supplier latent heat times loading, with supercooling ignored.",
    "A simulated scan on an exact recipe reports onset, peak and ΔH with a declared baseline, checked against analytic Stefan-slab answers.",
    "M1",
    "#fbbf24",
  ],
  [
    "NS-05",
    "Screen hundreds of polyols",
    "An agent exploring soft segments",
    "A property model over hundreds of SMILES, the top values reported as predictions.",
    "Group-contribution Tg and solubility screens that rank candidates beside a null comparator, each result labelled for what it may decide.",
    "M1",
    "#c4a7ff",
  ],
  [
    "NS-41",
    "“No foam in this family can do that”",
    "A product engineer with a hard target",
    "An optimiser runs out of budget and reports its best miss.",
    "A conditional proof: the premises, the energy bound that fails and by how much, and a change that would make the target reachable.",
    "M3",
    "#6ee7b7",
  ],
];

export function roadmap(ref: (id: string) => string) {
  return `<section class="bench-road" id="next" aria-labelledby="next-title"><div class="wrap"><div class="sec-head wide reveal"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>Next on the bench</p><h2 class="d2" id="next-title">${title("Where the lab is *heading*.")}</h2><p class="lede">The plan sets out its destinations as before-and-after scenarios, each with the milestone that delivers it and the test that will prove it. Six of them:</p></div><a class="more" href="${ref("5")}">All North-Star scenarios${icon("right")}</a></div>
<ol class="road">${BENCH.map(
    ([id, name, who, before, after, when, tone]) =>
      `<li class="road-card reveal" style="--t:${tone}"><div class="road-top"><span class="road-id">${id}</span><span class="road-when">${escape(when)}</span></div><h3>${escape(name)}</h3><p class="road-who">${escape(who)}</p><div class="road-ba"><p><span class="micro">Usual practice</span>${escape(before)}</p><p class="to"><span class="micro">Target</span>${escape(after)}</p></div></li>`,
  ).join("")}</ol></div></section>`;
}
