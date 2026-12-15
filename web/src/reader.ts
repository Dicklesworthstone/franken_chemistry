import { blurbs } from "./blurbs";
import { escape } from "./layout";
import { icon, title as heading } from "./parts";
import { entries, groups, groupSlug, ref, render, version, words, type Entry } from "./plan";

type Token = Entry["body"][number];

const n = (v: number) => v.toLocaleString("en-US");
const short = (g: string) => g.split(" · ")[0]!;

/** Subsections for the contents lists. Long chapters list their top level only. */
function outline(entry: Entry) {
  const top = entry.sub.filter((s) => s.level === 2);
  const two = entry.sub.filter((s) => s.level <= 3);
  return two.length <= 60 ? two : top;
}
const contents = (entry: Entry) =>
  outline(entry)
    .map((s) => `<a href="#${s.id}"${s.level === 3 ? ' class="h3"' : ""}>${escape(s.title)}</a>`)
    .join("");

/** The prose cut into runs of whole top-level blocks: a run starts at each top-level heading (or at the rule just
 *  before one) and at the next block once a run holds about RUN characters of text. The browser laid out a long
 *  chapter whole at load and watched every one of its links on every scroll frame; site.css skips each run until
 *  it comes near the window (content-visibility: auto), holding the height `size` guesses until it has been drawn.
 *  No run ends in a rule, the one block with a bottom margin, so the runs keep the spacing of one flat column. */
const RUN = 6000;
function runs(body: Token[]) {
  const out: Token[][] = [];
  let run: Token[] = [];
  let text = 0;
  const heading = (k: number) => body[k]?.type === "heading_open" && body[k]!.level === 0;
  for (const [i, t] of body.entries()) {
    const afterRule = run.at(-1)?.type === "hr";
    const top = t.level === 0 && t.nesting >= 0 && run.length > 0;
    if (top && (((heading(i) || text >= RUN) && !afterRule) || (t.type === "hr" && heading(i + 1)))) {
      out.push(run);
      run = [];
      text = 0;
    }
    run.push(t);
    if (t.type === "inline" || t.type === "fence" || t.type === "code_block") text += t.content.length;
  }
  if (run.length) out.push(run);
  return out;
}
/** A first guess at a run's height in pixels on a desktop (--d) and a phone (--p), fitted to the heights Chrome
 *  draws at 1440 and 390 px wide; the browser keeps the real height once it has drawn the run. */
type Fit = [base: number, prose: number, table: number, block: number, row: number, line: number, heading: number];
const FIT: { d: Fit; p: Fit } = {
  d: [-117, 0.317, 0.221, 26, 49, 25, 194],
  p: [5, 0.672, 0.225, 38, 52, 24, 7],
};
/** Counted from a run's HTML: characters of text outside and inside tables (which keep their width and scroll on a
 *  phone), blocks, table rows, code lines and headings. */
export const runFeatures = (html: string) => {
  const code = (html.match(/<pre[\s\S]*?<\/pre>/g) ?? []).join("");
  const tables = (html.match(/<table[\s\S]*?<\/table>/g) ?? []).join("");
  const text = (s: string) => s.replace(/<[^>]*>/g, "").length;
  return [
    1,
    text(html.replace(/<pre[\s\S]*?<\/pre>|<table[\s\S]*?<\/table>/g, "")),
    text(tables),
    (html.match(/<(?:p|li|h[2-6]|blockquote|div class="(?:code|tablewrap))\b/g) ?? []).length,
    (html.match(/<tr\b/g) ?? []).length,
    (code.match(/\n/g) ?? []).length,
    (html.match(/<h[2-6]\b/g) ?? []).length,
  ];
};
function size(html: string) {
  const f = runFeatures(html);
  const px = (fit: Fit) => Math.max(0, Math.round(fit.reduce((s, k, i) => s + k * f[i]!, 0)));
  return `--d:${px(FIT.d)}px;--p:${px(FIT.p)}px`;
}
/** The prose, as plan.ts renders it, in runs. Rendered one by one, the runs must add up to exactly the same text. */
function prose(entry: Entry, html: string) {
  const all = runs(entry.body);
  // A closing rule stays outside the runs, so its bottom margin still merges with the margins below the prose.
  const last = all.at(-1)!;
  const tail = last.length > 1 && last.at(-1)!.type === "hr" ? [last.pop()!] : [];
  const parts = all.map((run) => render({ ...entry, body: run }).html);
  const end = tail.length ? render({ ...entry, body: tail }).html : "";
  if (parts.join("") + end !== html) throw Error(`${entry.url}: the prose's runs do not add up to its text`);
  return parts.map((h) => `<div class="cv" style="${size(h)}">${h}</div>`).join("") + end;
}

export function reader(entry: Entry, html: string) {
  const i = entries.indexOf(entry);
  const before = entries[i - 1];
  const after = entries[i + 1];
  const part = entries.filter((e) => e.group === entry.group);
  const facts = [
    [entry.words, "words", "word"],
    [entry.sub.length, "subsections", "subsection"],
    [entry.tables, "tables", "table"],
    [entry.figures, "listings", "listing"],
  ] as const;
  const toc = contents(entry);
  const name = `${entry.label} · ${entry.title}`;
  return `<div class="reader"><aside class="rail part" data-pagefind-ignore><p class="micro">${escape(entry.group)}</p><nav aria-label="Sections in this part">${part
    .map(
      (e) =>
        `<a href="${e.url}"${e === entry ? ' aria-current="page"' : ""}><b>${escape(e.label.replace("Appendix ", ""))}</b>${escape(e.title)}</a>`,
    )
    .join("")}</nav></aside>
<article class="reading" data-pagefind-body><header><nav class="crumbs" aria-label="Breadcrumb" data-pagefind-ignore><a href="/plan/">Plan library</a><span aria-hidden="true">/</span><a href="/plan/#${groupSlug(entry.group)}">${escape(short(entry.group))}</a><span aria-hidden="true">/</span><span>${escape(entry.label)}</span></nav><h1 data-pagefind-meta="title">${escape(entry.title)}</h1><p class="facts" data-pagefind-ignore>${facts
    .filter(([v]) => v > 0)
    .map(([v, many, one]) => `<span><b>${n(v)}</b> ${v === 1 ? one : many}</span>`)
    .join("")}<span>Plan version ${version}</span></p></header>${
    toc
      ? `<details class="inline-toc" id="contents" data-pagefind-ignore><summary>On this page<small>${outline(entry).length}</small></summary><div>${toc}</div></details>`
      : `<span id="contents"></span>`
  }<div class="prose">${prose(entry, html)}</div><nav class="neighbors" aria-label="Previous and next" data-pagefind-ignore>${
    before ? `<a class="prev" href="${before.url}" rel="prev"><small>Previous · ${escape(before.label)}</small>${escape(before.title)}</a>` : ""
  }${
    after ? `<a class="next" href="${after.url}" rel="next"><small>Next · ${escape(after.label)}</small>${escape(after.title)}</a>` : ""
  }</nav></article>${
    toc
      ? `<aside class="rail toc" data-pagefind-ignore><p class="micro">On this page</p><nav aria-label="On this page: ${escape(name)}">${toc}</nav></aside>`
      : ""
  }</div>`;
}

export function readerDock(entry: Entry) {
  const i = entries.indexOf(entry);
  const before = entries[i - 1];
  const after = entries[i + 1];
  const step = (e: Entry | undefined, glyph: "left" | "right", label: string) =>
    e
      ? `<li><a href="${e.url}" aria-label="${label}: ${escape(`${e.label} ${e.title}`)}">${icon(glyph)}${label}</a></li>`
      : `<li><a href="/plan/">${icon("book")}Library</a></li>`;
  return `<li><a href="#contents" data-sheet>${icon("list")}Contents</a></li><li><a href="/search/" data-palette>${icon("search")}Search</a></li>${step(before, "left", "Previous")}${step(after, "right", "Next")}`;
}

const paths: [name: string, text: string, steps: [label: string, to: string][]][] = [
  [
    "New here",
    "What virtual chemistry gets wrong, the bets this plan makes, who it serves and the scenarios it aims at.",
    [["Thesis", "1"], ["Bets", "2"], ["Readers", "3"], ["Scenarios", "5"]],
  ],
  [
    "The epistemic core",
    "Labels on every number, admission, property identity, durability and forecasts.",
    [["Claims", "6"], ["Admission", "7"], ["Identity", "8"], ["Durability", "9"], ["Forecasts", "10"]],
  ],
  [
    "The scale ladder",
    "From exact identity to molecular dynamics and process routes, each rung with its domain.",
    [["Ladder", "12"], ["SR0 identity", "13"], ["Group contribution", "14"], ["MD", "17"], ["Process route", "20a"]],
  ],
  [
    "The gym",
    "Protocol runs, tasks with null comparators, sealed forecasts and the foil audit.",
    [["Protocol runs", "22"], ["Protocol cards", "23"], ["Tasks and nulls", "25"], ["Seals", "27"], ["Foil audit", "28"]],
  ],
  [
    "Formulators and journeys",
    "Recipe units, the journey method and the two flagship journeys.",
    [["Recipes", "31"], ["Journeys", "37"], ["J-A foam", "38"], ["J-B coating", "39"]],
  ],
  [
    "Agents and engineering",
    "The agent surface, the machine budget, the gauntlet, gates and kill criteria.",
    [["Agent surface", "29"], ["Resources", "46"], ["Gauntlet", "48"], ["Gates", "50"], ["Kills", "51"]],
  ],
];

/** The subsystems first, and the rules of the document last. */
const shelves = [...groups].sort((a, b) => Number(/^(Overview|Part 0)/.test(a)) - Number(/^(Overview|Part 0)/.test(b)));

export function library() {
  return `<section class="lib-head"><div class="lattice" aria-hidden="true"></div><span class="glow" style="width:40rem;height:40rem;left:-12rem;top:-14rem;background:#1d4f7a" aria-hidden="true"></span><div class="wrap"><p class="kick"><span class="joint on" aria-hidden="true"></span>The plan, version ${version}</p><h1 class="d2">${heading("The *full design*.")}</h1><p class="lede">The design of FrankenChemistry in ${entries.length - 1} sections and appendices. Every load-bearing statement is labelled FACT, DESIGN, HYPOTHESIS, TARGET or OPEN, and outside claims nobody here has checked carry [U].</p><div class="cta"><a class="btn go" href="/search/" data-palette>${icon("search")}Search the text</a><a class="btn" href="/plan.md" download>Download Markdown${icon("down")}</a></div></div></section>
<div class="wrap"><h2 class="sr">Where to start</h2><div class="paths three">${paths
    .map(
      ([name, text, steps]) =>
        `<div class="path"><h3>${name}</h3><p>${text}</p><p class="steps">${steps.map(([l, to]) => `<a class="tag" href="${ref(to)}">${l}</a>`).join("")}</p></div>`,
    )
    .join("")}</div>
<label class="filter" data-filter hidden>${icon("search")}<span class="sr">Filter sections by title</span><input type="search" placeholder="Filter by title or topic" autocomplete="off" spellcheck="false"><output aria-live="polite">${entries.length}</output></label>
<nav class="jump" aria-label="Parts">${shelves.map((g) => `<a class="tag" href="#${groupSlug(g)}">${escape(short(g))}</a>`).join("")}</nav>${shelves
    .map((g) => {
      const list = entries.filter((e) => e.group === g);
      const [part, name] = g.split(" · ");
      return `<section class="shelf" id="${groupSlug(g)}"><header><h2>${escape(name ?? part!)}</h2><span>${name ? `${escape(part!)} · ` : ""}${list.length} ${list.length === 1 ? "entry" : "entries"}</span></header><div class="cards">${list
        .map(
          (e) =>
            `<a class="card" href="${e.url}"><span class="row"><b>${escape(e.label)}</b><span>${n(e.words)} words</span></span><strong>${escape(e.title)}</strong><p>${escape(blurbs[e.id] ?? e.summary)}</p></a>`,
        )
        .join("")}</div></section>`;
    })
    .join("")}</div>`;
}

export const search = `<div class="wrap searchpage"><h1 class="d2">${heading("Search the plan and *the notebook*.")}</h1><form action="/search/" role="search"><div class="q">${icon("search")}<label class="sr" for="query">Search the plan and the lab notebook</label><input type="search" id="query" name="q" placeholder="refusal, water, supercooling, foil audit" maxlength="240" aria-describedby="query-help" autocomplete="off" spellcheck="false" autofocus></div><small id="query-help">Put quotation marks around an exact phrase.</small></form><p id="status" role="status"></p><div id="results"></div><noscript><p class="lede">Full-text search needs JavaScript. <a class="txt" href="/plan/">Browse the library instead.</a></p></noscript></div>`;

export const missing = `<div class="wrap simple"><p class="kick"><span class="joint" aria-hidden="true"></span>404</p><h1 class="d2">${heading("No such *page*.")}</h1><p class="lede">This page may have moved. Search for it, or start from the lab notebook or the plan.</p><div class="cta"><a class="btn go" href="/notebook/">Lab notebook</a><a class="btn" href="/plan/">The plan</a><a class="btn" href="/search/" data-palette>${icon("search")}Search</a></div></div>`;
