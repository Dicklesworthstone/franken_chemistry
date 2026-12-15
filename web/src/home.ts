import { chapters, renderChapters } from "./chapters";
import { audiences, glance, roadmap } from "./foryou";
import { rigor } from "./rigor";
import { codes, crates, engineKB, lines, rustAtBuild, safe, tests } from "./facts";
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
  .concat(`<a href="#rigor" data-spy="rigor" style="--chapter:#6ee7b7"><span class="joint" aria-hidden="true"></span>Rigor</a>`)
  .join("");

const g = (v: number, d = 1) => v.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });

/** A readout pinned to the beaker: what it is, the calculator's value, and what kind of number that is. */
const pin = (id: string, side: "l" | "r", label: string, value: string, tag: "input" | "computed") =>
  `<p class="pin ${side}" data-pin="${id}"><i></i><span>${escape(label)}</span><b>${escape(value)}</b><em class="tag ${tag}">${tag === "input" ? "Input" : "Computed"}</em></p>`;

function hero() {
  const e = rustAtBuild();
  const v = foamView(e.pu(foamArgs(FOAM.water, FOAM.index, "tdi")).json, FOAM.index);
  const receipts = v.receipts
    .map(
      (r, i) =>
        `<li data-r="${i}"><span class="rc-n">Receipt ${i + 1}</span><code>${paintOp(r.op)}</code><b><span data-v>${receiptValue(r, i)}</span> <small>${escape(r.unit)}</small></b>${r.note ? `<span class="rc-note">${escape(r.note)}</span>` : ""}</li>`,
    )
    .join("");
  const pins = [
    pin("iso", "r", "TDI 80/20 to weigh", `${span(v.iso)} g`, "computed"),
    pin("co2", "r", "CO₂ blowing gas", `${span(v.co2, 3)} mol`, "computed"),
    pin("urea", "r", "Urea links", `${span(v.urea, 3)} mol`, "computed"),
    pin("urethane", "l", "Urethane links", `${span(v.oh, 3)} eq`, "computed"),
    pin("water", "l", "Water", `${g(FOAM.water)} g`, "input"),
    pin("polyol", "l", "Polyol triol, OH 54–58", "100 g", "input"),
  ].join("");
  return `
<section class="hero" aria-labelledby="hero-title" id="fig-hero" data-fig="hero">
<div class="hero-stage" role="img" aria-label="A beaker of polyurethane foam. The polyol and isocyanate mix sits at the bottom; the foam above it rises with the carbon dioxide the water makes. Readouts around the beaker give the amounts FrankenChemistry's calculator computes for the recipe set by the controls below."><canvas></canvas><div class="pins">${pins}</div></div>
<div class="wrap hero-grid">
<div class="hero-copy"><p class="pill"><span class="joint on" aria-hidden="true"></span>Virtual chemistry lab<i></i>Pure Rust<i></i>Runs in your browser</p>
<h1 class="d1" id="hero-title"><span>Every number</span> <span>in the lab, with</span> <span>its <em class="g">receipts</em>.</span></h1>
<p class="lede">FrankenChemistry is a virtual chemistry lab written in pure Rust. It computes recipes, molecules and polymers exactly, labels every result with what it can be used for, and when a question needs data, names the measurement that would answer it.</p>
<div class="cta"><a class="btn go" href="#chemistry">Try the live lab${icon("down")}</a><a class="btn" href="/notebook/">Open the lab notebook${icon("right")}</a><a class="btn" href="${repo}">${icon("star")}Star on GitHub</a></div></div>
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
<p class="console-note">Drag a slider and the foam follows. FrankenChemistry’s polyurethane calculator, compiled from the repository’s Rust to WebAssembly, computes every number on this beaker in your browser. Amounts are exact intervals because the polyol’s OH number is a range.</p>
<div class="receipts-head"><p class="micro">The receipts behind the dose</p><span class="cs computed">Computed · exact interval</span></div><ol class="receipts" aria-label="Receipts from the calculator">${receipts}</ol></div></section>`;
}

/** Counts taken from the repository when the site is built, each opening the part of the page that shows it. */
const stats = (): [n: string, label: string, note: string, to: string][] => [
  [`${Math.round(lines / 1000)}k`, "lines of Rust", `In ${crates.length} crates${safe === crates.length ? ", every one with unsafe code forbidden" : ""}.`, "#stack"],
  [tests.toLocaleString("en-US"), "tests", "Exact arithmetic, refusals and identities, checked on every change.", "#stack"],
  [String(codes.size), "refusal codes", "Each names what was missing and the measurement that settles it.", "#codes"],
  [String(cards.length), "lab notebook studies", "Forecasts sealed first, then scored against published data.", "/notebook/"],
  ["8", "Rust engines in this page", "Molecules, reactions, recipes, batches, polymers, histories and the admission gate.", "#glance"],
  [`${engineKB} KB`, "the whole engine, gzipped", "Compiled to WebAssembly. No server, no account, no upload.", "#agent"],
];

const roles: [name: string, pages: [string, string][], text: string][] = [
  ["You formulate", [["Recipes", "31"], ["J-A foam", "38"], ["J-B coating", "39"], ["Durability", "9"]], "Recipe units, the two flagship journeys and what may be said about aging."],
  ["You model materials", [["The ladder", "12"], ["Identity", "13"], ["MD", "17"], ["Process route", "20a"]], "The rungs, their parameter slots and their limits."],
  ["You check results", [["Claims", "6"], ["Admission", "7"], ["Forecasts", "10"], ["Gates", "50"]], "Labels, admission, scoring and the acceptance gates."],
  ["You build agents", [["Agent surface", "29"], ["Identities", "30"], ["Resources", "46"], ["Security", "47"]], "Commands, schemas, refusals and the machine budget."],
];

const close = (ref: Refs, sections: number, words: string) => `
<section class="libcta" aria-labelledby="lib-title"><div class="lattice" aria-hidden="true"></div><div class="wrap"><div class="reveal"><p class="kick"><span class="joint on" aria-hidden="true"></span>Open source, built in the open</p><h2 class="d2" id="lib-title">${title("Bring your *hardest number*.")}</h2><p class="lede">Start with the live lab, read the notebook, or go deep on the design: ${sections} sections and appendices, about ${words} words, with every bet, gate and acceptance criterion, all of it searchable.</p><div class="cta"><a class="btn go" href="${repo}">${icon("star")}Star on GitHub</a><a class="btn" href="/plan/">Read the plan${icon("right")}</a><a class="btn" href="/search/" data-palette>${icon("search")}Search it</a></div></div>
<div class="paths">${roles
  .map(
    ([name, pages, text]) =>
      `<div class="path reveal"><h3>${name}</h3><p>${text}</p><p class="steps">${pages.map(([l, s]) => `<a class="tag" href="${ref(s)}">${escape(l)}</a>`).join("")}</p></div>`,
  )
  .join("")}</div></div></section>`;

export function home(o: { ref: Refs; sections: number; words: string }) {
  return `${hero()}<div class="wrap"><ul class="stats">${stats()
    .map(([n, label, note, to]) => `<li><a href="${to}"><b>${n}</b><strong>${label}</strong><span>${note}</span></a></li>`)
    .join("")}</ul></div>${glance()}${audiences()}${renderChapters(o.ref)}${rigor(o.ref)}${roadmap(o.ref)}${close(o.ref, o.sections, o.words)}`;
}
