import { chapters, renderChapters } from "./chapters";
import { codes, crates, rustAtBuild } from "./facts";
import { FOAM, foamArgs, frac } from "./figures/shared";
import { escape } from "./html";
import { repo } from "./layout";
import { cards } from "./notebook";
import { icon, range, seg, title, toggle, type Refs } from "./parts";

export { chapters };

export const homeNav = chapters
  .map(
    (c) =>
      `<a href="#${c.id}" data-spy="${c.id}" style="--chapter:${c.colour}"><span class="joint" aria-hidden="true"></span>${c.short}</a>`,
  )
  .join("");

const g = (v: number, d = 1) => v.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });

function hero() {
  const e = rustAtBuild();
  const q = (e.pu(foamArgs(FOAM.water, FOAM.index, "tdi")).json as { quantities: Record<string, { lo: string; hi: string }> }).quantities;
  const lo = frac(q.required_isocyanate_mass!.lo);
  const hi = frac(q.required_isocyanate_mass!.hi);
  const water = frac(q.water_equivalents!.lo);
  const oh = (frac(q.hydroxyl_equivalents!.lo) + frac(q.hydroxyl_equivalents!.hi)) / 2;
  const share = water / (water + oh);
  return `
<section class="hero" aria-labelledby="hero-title" id="fig-hero" data-fig="hero">
<div class="beaker" aria-hidden="true"><canvas></canvas></div>
<div class="wrap hero-copy"><p class="pill"><span class="joint on" aria-hidden="true"></span>Virtual chemistry lab<i></i>Pure Rust<i></i>Built in the open</p>
<h1 class="d1" id="hero-title"><span>Know which</span> <span>numbers you can</span> <span><em class="g">build on</em>.</span></h1>
<p class="lede">FrankenChemistry is a virtual lab for formulators and materials scientists. It works in recipe units, runs the lab’s standard tests on a computer and labels every result as exact, estimated or measured. When it can’t answer, it refuses with a code that names the measurement that would.</p>
<div class="cta"><a class="btn go" href="/notebook/">Open the lab notebook${icon("right")}</a><a class="btn" href="#problem">See how it works${icon("down")}</a></div></div>
<div class="wrap console-wrap"><div class="console"><div class="console-place"><p class="micro">Isocyanate</p>${seg(
    "iso",
    "Isocyanate",
    [
      ["tdi", "TDI 80/20"],
      ["mdi", "Polymeric MDI"],
    ],
    "tdi",
  )}${toggle("dry", "Leave the water out")}</div><div class="console-dials">${range("water", "Water per 100 g polyol", 0, 5, 0.1, FOAM.water, `${g(FOAM.water)} g`)}${range(
    "index",
    "Isocyanate index",
    80,
    120,
    1,
    FOAM.index,
    String(FOAM.index),
  )}</div><div class="console-out" data-out><p class="tally" data-ok><b data-n="iso">${g(lo)}–${g(hi)}</b> g isocyanate to weigh</p><div class="tallybar" aria-hidden="true"><i data-bar="water" style="flex-grow:${share.toFixed(4)}"></i><i data-bar="polyol" style="flex-grow:${(1 - share).toFixed(4)}"></i></div><p class="tallykeys"><span class="water"><b data-n="water">${Math.round(share * 100)}%</b> of reactive H from water</span><span class="polyol"><b data-n="polyol">${Math.round((1 - share) * 100)}%</b> from polyol</span></p><p class="refusal" data-refusal hidden><span class="cs refused">Refused</span><code data-code>FCHEM-ID-MISSING-AXIS</code><span data-why>Supply the water, or declare zero as a dry assumption.</span></p></div></div>
<p class="console-note"><span class="cs computed">Computed · exact interval</span><span data-note>FrankenChemistry’s polyurethane calculator, compiled from the repository’s Rust and running in this page. The answer is an interval because the polyol’s OH number is a range (54–58). The foam is a drawing.</span></p></div></section>`;
}

/** Counts taken from the repository when the site is built, each opening the part of the page that shows it. */
const stats = (): [n: string, label: string, note: string, to: string][] => [
  [String(cards.length), "lab notebook studies", "Forecasts frozen first, then scored against published data and simple controls.", "/notebook/"],
  [String(codes.size), "typed refusal codes", "Each names what failed and what would settle it.", "#codes"],
  [String(crates.length), "Rust crates", "No unsafe code. This page runs the same arithmetic.", "#stack"],
  ["0", "claims admitted as Validated", "That gate denies every request until lab evidence exists.", "#passport"],
];

const running: [string, string][] = [
  ["Exact identity", "Elements with pinned atomic weights, formulas, reaction balancing with a certificate, molecular graphs and SMILES, polymers."],
  ["Formulator recipes", "Water-aware polyurethane balance, a recipe compiler with content-addressed ingredients and routes, and exact receipts."],
  ["Claims and admission", "Origin, form and permission labels. Verified only for recomputed, model-free values; every other admission denied."],
  ["Data packs", "Four sealed CC-BY-4.0 literature packs, licence tiers and quarantine. Computed values cannot enter."],
  ["Journeys", "J-A-01, J-B-01 and J-B-02 run end to end and write replayable receipts, with missing stages marked absent."],
];
const designed: [string, string][] = [
  ["The scale ladder", "Group contribution, network statistics, mesoscale and molecular dynamics, each a rung with its own domain."],
  ["The gym", "Virtual protocol runs with null arms, foil audits and sealed forecasts scored against returned lab data."],
  ["The agent surface", "One CLI, a daemon and MCP, with capability checks and estimates before every run."],
  ["The lab round trip", "Lab sheets out, measured results in, each scored against the forecast sealed before it."],
];

const roles: [name: string, pages: [string, string][], text: string][] = [
  ["You formulate", [["Recipes", "31"], ["J-A foam", "38"], ["J-B coating", "39"], ["Durability", "9"]], "Recipe units, the two flagship journeys and what may be said about aging."],
  ["You model materials", [["The ladder", "12"], ["Identity", "13"], ["MD", "17"], ["Process route", "20a"]], "The rungs, their parameter slots and their limits."],
  ["You check results", [["Claims", "6"], ["Admission", "7"], ["Forecasts", "10"], ["Gates", "50"]], "Labels, admission, scoring and the kill criteria."],
  ["You build agents", [["Agent surface", "29"], ["Identities", "30"], ["Resources", "46"], ["Security", "47"]], "Commands, schemas, refusals and the machine budget."],
];

const close = (ref: Refs, sections: number, words: string) => `
<section class="libcta" aria-labelledby="lib-title"><div class="lattice" aria-hidden="true"></div><div class="wrap"><div class="reveal"><p class="kick"><span class="joint on" aria-hidden="true"></span>Designed in the open</p><h2 class="d2" id="lib-title">${title("Follow *the build*.")}</h2><p class="lede">FrankenChemistry is at its first milestone. The foundation runs today and the physics is designed. The whole plan is here to read and search: ${sections} sections and appendices, about ${words} words, with every bet, gate and kill criterion.</p><div class="cta"><a class="btn go" href="${repo}">${icon("star")}Star on GitHub</a><a class="btn" href="/plan/">Read the plan${icon("right")}</a><a class="btn" href="/search/" data-palette>${icon("search")}Search it</a></div></div>
<div class="status reveal"><div><p class="micro"><span class="dot run" aria-hidden="true"></span>Running today</p><ul>${running.map(([h, p]) => `<li><b>${h}</b><span>${p}</span></li>`).join("")}</ul></div><div><p class="micro"><span class="dot design" aria-hidden="true"></span>Designed, not built</p><ul>${designed.map(([h, p]) => `<li><b>${h}</b><span>${p}</span></li>`).join("")}</ul><a class="btn sm" href="${ref("54")}">Milestones M0–M6${icon("right")}</a></div></div>
<div class="paths">${roles
  .map(
    ([name, pages, text]) =>
      `<div class="path reveal"><h3>${name}</h3><p>${text}</p><p class="steps">${pages.map(([l, s]) => `<a class="tag" href="${ref(s)}">${escape(l)}</a>`).join("")}</p></div>`,
  )
  .join("")}</div></div></section>`;

export function home(o: { ref: Refs; sections: number; words: string }) {
  return `${hero()}<div class="wrap"><ul class="stats">${stats()
    .map(([n, label, note, to]) => `<li><a href="${to}"><b>${n}</b><strong>${label}</strong><span>${note}</span></a></li>`)
    .join("")}</ul></div>${renderChapters(o.ref)}${close(o.ref, o.sections, o.words)}`;
}
