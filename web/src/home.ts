import { chapters, renderChapters } from "./chapters";
import { audiences, glance, roadmap } from "./foryou";
import { rigor } from "./rigor";
import { codes, crates, engineKB, lines, rustAtBuild, safe, tests } from "./facts";
import { FOAM, foamArgs, foamView, ivData, ivHtml, paintOp, receiptDigits, receiptValue, span } from "./figures/shared";
import { consoleSection } from "./figures/console-section";
import { idea, research } from "./findings";
import { escape } from "./html";
import { repo } from "./layout";
import { cards } from "./notebook";
import { icon, range, seg, title, toggle, type Refs } from "./parts";

export { chapters };

export const homeNav = [{ id: "findings", short: "Findings", colour: "#ffb45c" }, ...chapters]
  .map(
    (c) =>
      `<a href="#${c.id}" data-spy="${c.id}" style="--chapter:${c.colour}"><span class="joint" aria-hidden="true"></span>${c.short}</a>`,
  )
  .concat(`<a href="#rigor" data-spy="rigor" style="--chapter:#6ee7b7"><span class="joint" aria-hidden="true"></span>Rigor</a>`)
  .join("");

const g = (v: number, d = 1) => v.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });

/** A readout pinned to the beaker: what it is, the calculator's value (HTML: a computed value carries its exact
 * endpoints, FW-69.02), and what kind of number that is. */
const pin = (id: string, side: "l" | "r", label: string, valueHtml: string, tag: "input" | "computed") =>
  `<p class="pin ${side}" data-pin="${id}"><i></i><span>${escape(label)}</span><b>${valueHtml}</b><em class="tag ${tag}">${tag === "input" ? "Input" : "Computed"}</em></p>`;

function hero() {
  const e = rustAtBuild();
  const answer = e.pu(foamArgs(FOAM.water, FOAM.index, "tdi"));
  const v = foamView(answer.json, FOAM.index);
  const receipts = v.receipts
    .map(
      (r, i) =>
        `<li data-r="${i}"><span class="rc-n">Receipt ${i + 1}</span><code>${paintOp(r.op)}</code><b><span data-v data-iv="${escape(ivData(r.x))}" data-iv-d="${receiptDigits(i)}">${receiptValue(r, i)}</span> <small>${escape(r.unit)}</small></b>${r.note ? `<span class="rc-note">${escape(r.note)}</span>` : ""}</li>`,
    )
    .join("");
  const pins = [
    pin("iso", "r", "TDI 80/20 to weigh", `${ivHtml(v.exact.iso)} g`, "computed"),
    pin("co2", "r", "CO₂ blowing gas", `${ivHtml(v.exact.half, 3)} mol`, "computed"),
    pin("urea", "r", "Urea links", `${ivHtml(v.exact.half, 3)} mol`, "computed"),
    pin("urethane", "l", "Urethane links", `${ivHtml(v.exact.oh, 3)} eq`, "computed"),
    pin("water", "l", "Water", `${escape(g(FOAM.water))} g`, "input"),
    pin("polyol", "l", "Polyol triol, OH 54–58", "100 g", "input"),
  ].join("");
  return `
<section class="hero" aria-labelledby="hero-title" id="fig-hero" data-fig="hero" data-status="${answer.status}">
<div class="hero-stage" role="img" aria-label="A beaker of polyurethane foam. The polyol and isocyanate mix sits at the bottom; the foam above it rises with the carbon dioxide the water makes. Readouts around the beaker give the amounts FrankenChemistry's calculator computes for the recipe set by the controls below."><canvas></canvas><div class="pins">${pins}</div></div>
<div class="wrap hero-grid">
<div class="hero-copy"><p class="pill"><span class="joint on" aria-hidden="true"></span>Virtual chemistry lab<i></i>Pure Rust<i></i>Runs in your browser</p>
<h1 class="d1" id="hero-title"><span>Every number</span> <span>in the lab, with</span> <span>its <em class="g">receipts</em>.</span></h1>
<p class="lede">Try the Rust calculators in your browser. Balance reactions, check a batch against its recipe and see which assumptions change a result. The notebook compares predictions with published measurements.</p>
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
  )}</div><div class="console-out" data-out><p class="tally" data-ok><b data-n="iso" data-iv="${escape(ivData(v.exact.iso))}" data-iv-d="1">${span(v.exact.iso)}</b> g isocyanate to weigh</p><div class="tallybar" aria-hidden="true"><i data-bar="water" style="flex-grow:${v.share.toFixed(4)}"></i><i data-bar="polyol" style="flex-grow:${(1 - v.share).toFixed(4)}"></i></div><p class="tallykeys"><span class="water"><b data-n="water">${Math.round(v.share * 100)}%</b> of reactive H from water</span><span class="polyol"><b data-n="polyol">${Math.round((1 - v.share) * 100)}%</b> from polyol</span></p><p class="refusal" data-refusal hidden><span class="cs refused">Refused</span><code data-code>FCHEM-ID-MISSING-AXIS</code><span data-why>Supply the water, or declare zero as a dry assumption.</span></p></div></div>
<p class="console-note">The Rust calculator carries the stated OH and NCO ranges all the way to a bounded dose. The beaker animates that recipe with rounded values, and draws the CO₂ molecules far larger than life.</p>
<div class="receipts-head"><p class="micro">The receipts behind the dose</p><span class="cs computed">Computed · exact interval</span></div><ol class="receipts" aria-label="Receipts from the calculator">${receipts}</ol></div></section>`;
}

/** Counts taken from the repository when the site is built, each opening the part of the page that shows it. */
const stats = (): [n: string, label: string, note: string, to: string][] => [
  [`${Math.round(lines / 1000)}k`, "lines of Rust", `In ${crates.length} crates${safe === crates.length ? ", every one with unsafe code forbidden" : ""}.`, "#stack"],
  [tests.toLocaleString("en-US"), "standalone test attributes", "Counted in Rust source. See the test runs for execution results.", "#stack"],
  [String(codes.size), "refusal codes", "Distinct codes in the Rust match arms. Inspect example refusals.", "#codes"],
  [String(cards.length), "lab notebook studies", "Explore the forecasts, scores and controls for each study.", "/notebook/"],
  ["8", "Rust operations", "One WebAssembly module handles all eight operations on this page.", "#glance"],
  [`${engineKB} KiB`, "compressed module", "Gzip size at build time. Calculator inputs stay in the browser.", "#agent"],
];

const roles: [name: string, pages: [string, string][], text: string][] = [
  ["You formulate", [["Recipes", "31"], ["J-A foam", "38"], ["J-B coating", "39"], ["Durability", "9"]], "Recipe units, the two flagship journeys and what may be said about aging."],
  ["You model materials", [["The ladder", "12"], ["Identity", "13"], ["MD", "17"], ["Process route", "20a"]], "The rungs, their parameter slots and their limits."],
  ["You check results", [["Claims", "6"], ["Admission", "7"], ["Forecasts", "10"], ["Gates", "50"]], "Labels, admission, scoring and the acceptance gates."],
  ["You build agents", [["Agent surface", "29"], ["Identities", "30"], ["Resources", "46"], ["Security", "47"]], "Commands, schemas, refusals and the machine budget."],
];

const close = (ref: Refs, sections: number, words: string) => `
<section id="library" class="libcta" aria-labelledby="lib-title"><div class="lattice" aria-hidden="true"></div><div class="wrap"><div class="reveal"><p class="kick"><span class="joint on" aria-hidden="true"></span>Open source, built in the open</p><h2 class="d2" id="lib-title">${title("Bring your *hardest number*.")}</h2><p class="lede">Start with the live lab, read the notebook, or go deep on the design: ${sections} sections and appendices, about ${words} words, with every bet, gate and acceptance criterion, all of it searchable.</p><div class="cta"><a class="btn go" href="${repo}">${icon("star")}Star on GitHub</a><a class="btn" href="/plan/">Read the plan${icon("right")}</a><a class="btn" href="/search/" data-palette>${icon("search")}Search it</a></div></div>
<div class="paths">${roles
  .map(
    ([name, pages, text]) =>
      `<div class="path reveal"><h3>${name}</h3><p>${text}</p><p class="steps">${pages.map(([l, s]) => `<a class="tag" href="${ref(s)}">${escape(l)}</a>`).join("")}</p></div>`,
  )
  .join("")}</div></div></section>`;

export function home(o: { ref: Refs; sections: number; words: string }) {
  return `${hero()}<div id="stats" class="wrap"><ul class="stats">${stats()
    .map(([n, label, note, to]) => `<li><a href="${to}"><b>${n}</b><strong>${label}</strong><span>${note}</span></a></li>`)
    .join("")}</ul></div>${idea()}${research()}${consoleSection()}${glance()}${audiences()}${renderChapters(o.ref)}${rigor(o.ref)}${roadmap(o.ref)}${close(o.ref, o.sections, o.words)}`;
}
