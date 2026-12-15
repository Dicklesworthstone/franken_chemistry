import { chapters, renderChapters } from "./chapters";
import { codes, crates, rustAtBuild } from "./facts";
import { FOAM, foamArgs, foamView, paintOp, receiptValue, span } from "./figures/shared";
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
  const v = foamView(e.pu(foamArgs(FOAM.water, FOAM.index, "tdi")).json, FOAM.index);
  const receipts = v.receipts
    .map(
      (r, i) =>
        `<li data-r="${i}"><span class="rc-n">Receipt ${i + 1}</span><code>${paintOp(r.op)}</code><b><span data-v>${receiptValue(r, i)}</span> <small>${escape(r.unit)}</small></b>${r.note ? `<span class="rc-note">${escape(r.note)}</span>` : ""}</li>`,
    )
    .join("");
  return `
<section class="hero" aria-labelledby="hero-title" id="fig-hero" data-fig="hero">
<div class="wrap hero-grid">
<div class="hero-copy"><p class="pill"><span class="joint on" aria-hidden="true"></span>Virtual chemistry lab<i></i>Pure Rust<i></i>Built in the open</p>
<h1 class="d1" id="hero-title"><span>Know which</span> <span>numbers you can</span> <span><em class="g">build on</em>.</span></h1>
<p class="lede">A virtual lab for formulators and materials scientists, in pure Rust. Every result says whether it is exact, estimated or measured. When it can’t answer, it refuses with a code that names the measurement that would.</p>
<div class="cta"><a class="btn go" href="/notebook/">Open the lab notebook${icon("right")}</a><a class="btn" href="#problem">See how it works${icon("down")}</a></div></div>
<div class="hero-art"><div class="reactor" role="img" aria-label="Reactants on the left flow into products on the right: polyol and water react with isocyanate to make urethane links, urea links and carbon dioxide. The amounts are computed live by the polyurethane calculator."><canvas></canvas></div>
<div class="receipts-head"><p class="micro">The receipts behind the dose</p><span class="cs computed">Computed · exact interval</span></div><ol class="receipts" aria-label="Receipts from the calculator">${receipts}</ol></div>
</div>
<div class="wrap console-wrap"><div class="console"><div class="console-place"><p class="micro">Pick an isocyanate</p>${seg(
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
  )}</div><div class="console-out" data-out><p class="tally" data-ok><b data-n="iso">${span(v.iso)}</b> g isocyanate to weigh</p><div class="tallybar" aria-hidden="true"><i data-bar="water" style="flex-grow:${v.share.toFixed(4)}"></i><i data-bar="polyol" style="flex-grow:${(1 - v.share).toFixed(4)}"></i></div><p class="tallykeys"><span class="water"><b data-n="water">${Math.round(v.share * 100)}%</b> of reactive H from water</span><span class="polyol"><b data-n="polyol">${Math.round((1 - v.share) * 100)}%</b> from polyol</span></p><p class="refusal" data-refusal hidden><span class="cs refused">Refused</span><code data-code>FCHEM-ID-MISSING-AXIS</code><span data-why>Supply the water, or declare zero as a dry assumption.</span></p></div></div>
<p class="console-note">Drag a slider. The amounts come from FrankenChemistry’s polyurethane calculator, compiled from the repository’s Rust and running in this page. They are intervals because the polyol’s OH number is a range (54–58).</p></div></section>`;
}

/** Counts taken from the repository when the site is built, each opening the part of the page that shows it. */
const stats = (): [n: string, label: string, note: string, to: string][] => [
  [String(cards.length), "lab notebook studies", "Forecasts frozen first, then scored against published data and simple controls.", "/notebook/"],
  [String(codes.size), "typed refusal codes", "Each names what failed and what would settle it.", "#codes"],
  [String(crates.length), "Rust crates", "No unsafe code. This page runs the same arithmetic.", "#stack"],
  ["0", "claims admitted as Validated", "That gate denies every request until lab evidence exists.", "#passport"],
];

/** Milestones from §54 of the plan: months, theme, and the strongest claim allowed at the exit. */
const MILESTONES: [m: string, months: string, theme: string, claim: string][] = [
  ["M0", "0–2", "Identity, authority, firewall", "Exact arithmetic marked Verified, typed refusals, model outputs only as Estimated priors."],
  ["M1", "2–6", "Worker, first gym, first public journeys", "Rankings, marked Estimated, printed beside a no-model null."],
  ["M2", "6–12", "The physics that decides both flagships", "Estimates scored against benchmarks, where licensed data sets exist."],
  ["M3", "12–18", "Molecular admission and mechanism discrimination", "Mechanisms told apart from measured markers."],
  ["M4", "18–24", "Blind rankings and the first tries at Validated", "Claims put through fchem-admit on a cohort fixed before its data, or a recorded reason why none were."],
  ["M5", "24–30", "Checkpoint forecasts", "Durability forecasts sealed, then scored."],
  ["M6", "30–36", "The horizon", "Durability over a fully observed horizon. Never a service life."],
];
const BUILT = ["Exact identity", "Water-aware recipes", "Recipe compiler", "Claim labels", "Admission gate", "Sealed data packs", "Three journeys"];

const roles: [name: string, pages: [string, string][], text: string][] = [
  ["You formulate", [["Recipes", "31"], ["J-A foam", "38"], ["J-B coating", "39"], ["Durability", "9"]], "Recipe units, the two flagship journeys and what may be said about aging."],
  ["You model materials", [["The ladder", "12"], ["Identity", "13"], ["MD", "17"], ["Process route", "20a"]], "The rungs, their parameter slots and their limits."],
  ["You check results", [["Claims", "6"], ["Admission", "7"], ["Forecasts", "10"], ["Gates", "50"]], "Labels, admission, scoring and the kill criteria."],
  ["You build agents", [["Agent surface", "29"], ["Identities", "30"], ["Resources", "46"], ["Security", "47"]], "Commands, schemas, refusals and the machine budget."],
];

const close = (ref: Refs, sections: number, words: string) => `
<section class="libcta" aria-labelledby="lib-title"><div class="lattice" aria-hidden="true"></div><div class="wrap"><div class="reveal"><p class="kick"><span class="joint on" aria-hidden="true"></span>Designed in the open</p><h2 class="d2" id="lib-title">${title("Follow *the build*.")}</h2><p class="lede">FrankenChemistry is at its first milestone. The foundation runs today and the physics is designed. The whole plan is here to read and search: ${sections} sections and appendices, about ${words} words, with every bet, gate and kill criterion.</p><div class="cta"><a class="btn go" href="${repo}">${icon("star")}Star on GitHub</a><a class="btn" href="/plan/">Read the plan${icon("right")}</a><a class="btn" href="/search/" data-palette>${icon("search")}Search it</a></div></div>
<ol class="track reveal" aria-label="Milestones M0 to M6">${MILESTONES.map(
  ([m, months, theme, claim], i) =>
    `<li${i === 0 ? ' class="now"' : ""}><p class="m">${m}<small>months ${months}</small>${i === 0 ? "<em>Running now</em>" : ""}</p><h3>${theme}</h3><p><b>Strongest claim at exit</b>${claim}</p>${
      i === 0 ? `<p class="built">${BUILT.map((b) => `<span>${b}</span>`).join("")}</p>` : ""
    }</li>`,
).join("")}</ol><p class="track-more"><a class="more" href="${ref("54")}">Milestones in the plan, with every exit gate${icon("right")}</a></p>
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
