/** The lab notebook: one gallery and one page per study, drawn from the study cards and the archive in docs/lab-notebook. */
import MarkdownIt from "markdown-it";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, normalize, resolve } from "node:path";
import { highlight, language } from "./highlight";
import { escape } from "./html";
import { blob, repo } from "./layout";
import { icon, title as heading } from "./parts";

const root = resolve(import.meta.dir, "../..");
const NOTEBOOK = "docs/lab-notebook";

type Tone = "pass" | "fail" | "control" | "neutral";
interface Threshold {
  value: number;
  label: string;
}
type Chart =
  | { kind: "bars"; title: string; caption: string; source: string; unit: string; items: { label: string; value: number; tone?: Tone }[]; threshold?: Threshold }
  | { kind: "grouped"; title: string; caption: string; source: string; unit: string; categories: string[]; series: { label: string; values: (number | null)[] }[]; threshold?: Threshold }
  | { kind: "tally"; title: string; caption: string; source: string; items: { label: string; hit: number; total: number }[] }
  | { kind: "lines"; title: string; caption: string; source: string; unit: string; x_label: string; y_label: string; series: { label: string; points: [number, number][] }[]; threshold?: Threshold };
export type Verdict = "held" | "missed" | "mixed" | "reversed" | "open";
export interface Card {
  slug: string;
  group: "cooling" | "coatings" | "liquids";
  order: number;
  title: string;
  question: string;
  verdict: Verdict;
  verdict_line: string;
  headline: { value: string; label: string };
  summary: string;
  story: string[];
  method: { masked: boolean; sources: string; scored: string | null; controls: string };
  numbers: { value: string; label: string; source: string }[];
  charts: Chart[];
  lessons: string[];
  next: string;
  read_first: string;
  interactive: string | null;
  evidence: { label: string; path: string }[];
  tags: string[];
}

const cardDir = join(import.meta.dir, "notebook/cards");
export const GROUPS: [id: Card["group"], name: string, text: string][] = [
  ["cooling", "Cooling and phase change", "Materials that soak up heat on contact by melting, then have to recharge before the next use."],
  ["coatings", "Reversible coatings", "Polymer networks that come apart when heated and are meant to knit back together."],
  ["liquids", "Liquid mixtures and transfer tests", "Whether rules fitted on one set of liquids still predict mixtures they never saw."],
];
export const cards: Card[] = readdirSync(cardDir)
  .filter((f) => f.endsWith(".json"))
  .map((f) => JSON.parse(readFileSync(join(cardDir, f), "utf8")) as Card)
  .sort((a, b) => GROUPS.findIndex((g) => g[0] === a.group) - GROUPS.findIndex((g) => g[0] === b.group) || a.order - b.order);
for (const c of cards) {
  if (!GROUPS.some((g) => g[0] === c.group)) throw Error(`${c.slug}: unknown group ${c.group}`);
  for (const path of [c.read_first, ...(c.interactive ? [c.interactive] : []), ...c.evidence.map((e) => e.path)])
    if (!existsSync(join(root, path.replace(/[#:].*$/, "")))) throw Error(`${c.slug}: ${path} is not in the repository`);
}
if (new Set(cards.map((c) => c.slug)).size !== cards.length) throw Error("Two study cards share a slug");

export const VERDICTS: Record<Verdict, [name: string, meaning: string]> = {
  held: ["Held", "Every pre-stated test passed."],
  mixed: ["Mixed", "Some pre-stated tests passed and some failed."],
  missed: ["Missed", "The main pre-stated test failed."],
  reversed: ["Reversed", "A later run overturned the first result."],
  open: ["Open", "No scored outcome yet. The study says what to measure."],
};
const ORDER: Verdict[] = ["held", "mixed", "reversed", "missed", "open"];
/** Studies the notebook's index tells a reader to open first, in its order. */
const FEATURED = ["surface", "coating-mechanics", "cooling-rate"];

/* ---------- Numbers ---------- */
/** A value as the card's own text would set it: grouped, a true minus sign, small values in scientific form. */
export function num(v: number) {
  const a = Math.abs(v);
  let s: string;
  if (a !== 0 && (a < 1e-3 || a >= 1e7)) s = v.toExponential(2).replace(/e([+-])(\d+)/, (_, sign, d) => `×10${sup(`${sign === "-" ? "-" : ""}${d}`)}`);
  else {
    const digits = a === 0 ? 0 : Math.max(0, Math.min(4, 3 - Math.floor(Math.log10(a))));
    s = v.toLocaleString("en-US", { maximumFractionDigits: Math.max(digits, decimals(v)) });
  }
  return s.replace(/^-/, "−");
}
const decimals = (v: number) => Math.min(4, (String(v).split(".")[1] ?? "").length);
const SUP: Record<string, string> = { "-": "⁻", "0": "⁰", "1": "¹", "2": "²", "3": "³", "4": "⁴", "5": "⁵", "6": "⁶", "7": "⁷", "8": "⁸", "9": "⁹" };
const sup = (s: string) => [...s].map((c) => SUP[c] ?? c).join("");
const unit = (u: string) => (u && !/^(fraction|scenarios of \d+)$/.test(u) ? ` ${u}` : "");

/* ---------- Charts ---------- */
const SERIES = ["#5cc8ff", "#fbbf24", "#c4a7ff", "#6ee7b7", "#fb7185", "#f0abfc"];
const pct = (v: number, lo: number, hi: number) => (((v - lo) / (hi - lo || 1)) * 100).toFixed(3);
/** The span a bar chart needs: zero, every value and the threshold, with a little room. */
function span(values: number[], threshold?: Threshold) {
  const all = [0, ...values, ...(threshold ? [threshold.value] : [])];
  let lo = Math.min(...all);
  let hi = Math.max(...all);
  if (lo < 0) lo -= (hi - lo) * 0.02;
  hi += (hi - lo) * 0.02;
  return [lo, hi] as const;
}
/** A bar from zero to v on a track that runs from lo to hi. */
function bar(v: number | null, lo: number, hi: number, style = "") {
  if (v === null) return `<i class="none"></i>`;
  const a = Math.min(0, v);
  const b = Math.max(0, v);
  return `<i style="left:${pct(a, lo, hi)}%;width:${(((b - a) / (hi - lo || 1)) * 100).toFixed(3)}%${style}"></i>`;
}
const track = (inner: string, lo: number, hi: number, threshold?: Threshold) =>
  `<span class="tk"${lo < 0 ? ` style="--zero:${pct(0, lo, hi)}%"` : ""}>${inner}${
    threshold ? `<s style="left:${pct(threshold.value, lo, hi)}%" aria-hidden="true"></s>` : ""
  }</span>`;
const thresholdKey = (t?: Threshold) =>
  t ? `<p class="ch-th"><s aria-hidden="true"></s>Dashed line at ${escape(num(t.value))}: ${escape(t.label)}</p>` : "";
const legend = (labels: string[]) =>
  `<ul class="ch-key">${labels.map((l, i) => `<li style="--k:${SERIES[i % SERIES.length]}">${escape(l)}</li>`).join("")}</ul>`;

function bars(c: Extract<Chart, { kind: "bars" }>) {
  const [lo, hi] = span(c.items.map((i) => i.value), c.threshold);
  return `${thresholdKey(c.threshold)}<div class="hbars">${c.items
    .map(
      (it) =>
        `<div class="hb ${it.tone ?? "neutral"}"><p><span>${escape(it.label)}</span><b>${escape(num(it.value))}${escape(unit(c.unit))}</b></p>${track(bar(it.value, lo, hi), lo, hi, c.threshold)}</div>`,
    )
    .join("")}</div>`;
}
function grouped(c: Extract<Chart, { kind: "grouped" }>) {
  const [lo, hi] = span(c.series.flatMap((s) => s.values.filter((v): v is number => v !== null)), c.threshold);
  return `${legend(c.series.map((s) => s.label))}${thresholdKey(c.threshold)}<div class="hgroups">${c.categories
    .map(
      (cat, k) =>
        `<div class="hg"><p class="hg-name">${escape(cat)}</p>${c.series
          .map((s, i) => {
            const v = s.values[k] ?? null;
            return `<div class="hgb" style="--k:${SERIES[i % SERIES.length]}"><span class="sr">${escape(s.label)}: </span>${track(bar(v, lo, hi), lo, hi, c.threshold)}<b>${v === null ? "n/a" : escape(num(v))}</b></div>`;
          })
          .join("")}</div>`,
    )
    .join("")}</div><p class="ch-unit">Values in ${escape(c.unit)}</p>`;
}
function tally(c: Extract<Chart, { kind: "tally" }>) {
  return `<div class="tallies">${c.items
    .map((it) => {
      const share = it.total ? it.hit / it.total : 0;
      const tone = share === 0 ? "fail" : share >= 0.75 ? "pass" : "part";
      const marks =
        it.total <= 120
          ? `<span class="dots" aria-hidden="true">${"<i class=on></i>".repeat(it.hit)}${"<i></i>".repeat(it.total - it.hit)}</span>`
          : `<span class="tk" aria-hidden="true"><i style="left:0;width:${(share * 100).toFixed(3)}%"></i></span>`;
      return `<div class="ty ${tone}"><p><span>${escape(it.label)}</span><b>${it.hit.toLocaleString("en-US")}<small> of ${it.total.toLocaleString("en-US")}</small></b></p>${marks}</div>`;
    })
    .join("")}</div>`;
}
/** Round numbers for an axis that covers lo to hi. */
function ticks(lo: number, hi: number, n = 5) {
  const raw = (hi - lo) / n;
  const mag = 10 ** Math.floor(Math.log10(raw || 1));
  const step = [1, 2, 2.5, 5, 10].map((m) => m * mag).find((s) => s >= raw) ?? raw;
  const out: number[] = [];
  for (let v = Math.ceil(lo / step) * step; v <= hi + step * 1e-9; v += step) out.push(Math.abs(v) < step * 1e-9 ? 0 : v);
  return { out, lo: Math.min(lo, out[0]!), hi: Math.max(hi, out.at(-1)!) };
}
function lines(c: Extract<Chart, { kind: "lines" }>) {
  const xs = c.series.flatMap((s) => s.points.map((p) => p[0]));
  const ys = [...c.series.flatMap((s) => s.points.map((p) => p[1])), ...(c.threshold ? [c.threshold.value] : [])];
  const X = ticks(Math.min(...xs), Math.max(...xs), 5);
  const Y = ticks(Math.min(...ys), Math.max(...ys), 4);
  const px = (v: number) => Number(pct(v, X.lo, X.hi));
  const py = (v: number) => 100 - Number(pct(v, Y.lo, Y.hi));
  const paths = c.series
    .map(
      (s, i) =>
        `<polyline points="${s.points.map(([x, y]) => `${px(x).toFixed(2)},${py(y).toFixed(2)}`).join(" ")}" stroke="${SERIES[i % SERIES.length]}"/>`,
    )
    .join("");
  const dots = c.series
    .flatMap((s, i) =>
      s.points.map(
        ([x, y]) =>
          `<i style="left:${px(x).toFixed(2)}%;top:${py(y).toFixed(2)}%;--k:${SERIES[i % SERIES.length]}" title="${escape(`${s.label}: ${num(x)}, ${num(y)}`)}"></i>`,
      ),
    )
    .join("");
  const th = c.threshold
    ? `<line x1="0" x2="100" y1="${py(c.threshold.value).toFixed(2)}" y2="${py(c.threshold.value).toFixed(2)}" class="th"/>`
    : "";
  return `${c.series.length > 1 ? legend(c.series.map((s) => s.label)) : ""}${thresholdKey(c.threshold)}<div class="xy"><p class="xy-y">${escape(c.y_label)}</p><div class="xy-plot">${Y.out
    .map((v) => `<span class="gy" style="top:${py(v).toFixed(2)}%"><em>${escape(num(v))}</em></span>`)
    .join("")}<svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">${th}${paths}</svg>${dots}${X.out
    .map((v) => `<span class="gx" style="left:${px(v).toFixed(2)}%"><em>${escape(num(v))}</em></span>`)
    .join("")}</div><p class="xy-x">${escape(c.x_label)}</p></div>`;
}
/** A table of the same numbers, for screen readers and for anyone who wants to copy them. */
function table(c: Chart) {
  const rows: string[][] =
    c.kind === "bars"
      ? c.items.map((i) => [i.label, `${num(i.value)}${unit(c.unit)}`])
      : c.kind === "tally"
        ? c.items.map((i) => [i.label, `${i.hit} of ${i.total}`])
        : c.kind === "grouped"
          ? c.categories.map((cat, k) => [cat, ...c.series.map((s) => (s.values[k] === null ? "n/a" : num(s.values[k]!)))])
          : c.series.flatMap((s) => s.points.map(([x, y]) => [s.label, num(x), num(y)]));
  const head =
    c.kind === "grouped" ? ["", ...c.series.map((s) => s.label)] : c.kind === "lines" ? ["Series", c.x_label, c.y_label] : ["", "Value"];
  return `<details class="ch-data"><summary>The numbers</summary><div class="datawrap"><table class="data"><thead><tr>${head
    .map((h) => `<th scope="col">${escape(h)}</th>`)
    .join("")}</tr></thead><tbody>${rows.map((r) => `<tr>${r.map((v) => `<td>${escape(v)}</td>`).join("")}</tr>`).join("")}</tbody></table></div></details>`;
}
/** Where a number comes from: one or more repository paths, each opening on GitHub. */
function sources(s: string) {
  return s
    .split(/[;,]\s*(?=docs\/)|;\s*/)
    .map((part) => {
      const m = part.match(/^(docs\/[^\s#:]+)(.*)$/);
      if (!m) return escape(part);
      return `<a class="src" href="${href(m[1]!)}">${escape(m[1]!.replace(`${NOTEBOOK}/`, ""))}</a>${escape(m[2]!)}`;
    })
    .join("; ");
}
export function chart(c: Chart, n: number) {
  const body = c.kind === "bars" ? bars(c) : c.kind === "grouped" ? grouped(c) : c.kind === "tally" ? tally(c) : lines(c);
  return `<figure class="nb-chart ${c.kind}" aria-labelledby="chart-${n}"><h3 id="chart-${n}">${escape(c.title)}</h3><div class="ch-body">${body}</div><figcaption><p>${escape(c.caption)}</p><p class="ch-src">Source: ${sources(c.source)}</p></figcaption>${table(c)}</figure>`;
}
/** A study's first chart in miniature, for the gallery: the shape of the result, without its words. */
function glance(c: Chart) {
  if (c.kind === "tally") {
    const it = c.items.reduce((a, b) => (b.total > a.total ? b : a));
    const share = it.total ? it.hit / it.total : 0;
    return `<span class="gl tally" aria-hidden="true"><span style="--s:${share.toFixed(4)}"></span></span>`;
  }
  if (c.kind === "lines") {
    const xs = c.series.flatMap((s) => s.points.map((p) => p[0]));
    const ys = c.series.flatMap((s) => s.points.map((p) => p[1]));
    const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
    return `<span class="gl lines" aria-hidden="true"><svg viewBox="0 0 100 40" preserveAspectRatio="none">${c.series
      .map(
        (s, i) =>
          `<polyline points="${s.points.map(([x, y]) => `${(((x - x0) / (x1 - x0 || 1)) * 100).toFixed(1)},${(38 - ((y - y0) / (y1 - y0 || 1)) * 36).toFixed(1)}`).join(" ")}" stroke="${SERIES[i % SERIES.length]}"/>`,
      )
      .join("")}</svg></span>`;
  }
  const values = c.kind === "bars" ? c.items.map((i) => i.value) : c.series.flatMap((s) => s.values.filter((v): v is number => v !== null));
  const tones = c.kind === "bars" ? c.items.map((i) => i.tone ?? "neutral") : c.series.flatMap((s, i) => s.values.map(() => `s${i % SERIES.length}`));
  const [lo, hi] = span(values);
  const cols = values.slice(0, 18);
  return `<span class="gl cols" aria-hidden="true">${cols
    .map((v, i) => `<i class="${tones[i]}" style="--b:${pct(Math.min(0, v), lo, hi)}%;--h:${((Math.abs(v) / (hi - lo || 1)) * 100).toFixed(2)}%"></i>`)
    .join("")}</span>`;
}

/* ---------- Links ---------- */
const tracked = new Set<string>();
try {
  const list = Bun.spawnSync(["git", "ls-files", NOTEBOOK, "docs/delivery"], { cwd: root }).stdout.toString();
  for (const f of list.split("\n")) if (f) tracked.add(f);
} catch {}
/** Repository files that are not committed yet: their GitHub links work once they are pushed. */
export const untracked = new Set<string>();
/** Where a repository path opens: a study's own page, a copy of an interactive report on this site, or GitHub. */
function href(path: string, anchor = "") {
  const clean = normalize(path).replace(/\/$/, "");
  const study = cards.find((c) => c.read_first === clean);
  if (study) return `/notebook/${study.slug}/${anchor}`;
  if (clean.startsWith(`${NOTEBOOK}/`) && clean.endsWith(".html")) return `/notebook/files/${clean.slice(NOTEBOOK.length + 1)}`;
  const disk = join(root, clean);
  if (existsSync(disk) && statSync(disk).isDirectory()) return `${repo}/tree/main/${clean}`;
  if (tracked.size && !tracked.has(clean)) untracked.add(clean);
  return `${blob(clean)}${anchor}`;
}

const md = new MarkdownIt({ html: false, linkify: true, typographer: false });
md.renderer.rules.fence = md.renderer.rules.code_block = (ts, i) => {
  const t = ts[i]!;
  const lang = language((t.info ?? "").trim().split(/\s+/)[0] ?? "");
  return `<div class="code"${lang ? ` data-lang="${lang}"` : ""}><pre tabindex="0"><code>${highlight(t.content, lang)}</code></pre></div>\n`;
};
md.linkify.set({ fuzzyLink: false, fuzzyEmail: false });
/** Renders one of the archive's Markdown reports with its links pointing where they work. */
function report(path: string) {
  const base = dirname(path);
  const tokens = md.parse(readFileSync(join(root, path), "utf8"), {});
  let first = true;
  // GitHub's heading anchors, so links into this report, from itself or from another study, land on the heading.
  const slugs = new Map<string, number>();
  const ids = new Set<string>();
  tokens.forEach((t, i) => {
    if (t.type !== "heading_open") return;
    const text = (tokens[i + 1]?.children ?? []).map((c) => c.content).join("");
    const slug = text
      .toLowerCase()
      .replace(/[^\p{L}\p{N}\s_-]/gu, "")
      .replace(/ /g, "-");
    const n = slugs.get(slug) ?? 0;
    slugs.set(slug, n + 1);
    const id = n ? `${slug}-${n}` : slug;
    t.attrSet("id", id);
    ids.add(id);
  });
  for (const t of tokens) {
    if (t.type === "heading_open") {
      // The page has its own title; the report's headings sit under it.
      const level = Math.min(6, Number(t.tag[1]) + 1);
      t.tag = `h${level}`;
      if (first) t.attrSet("class", "nb-report-title");
      first = false;
    }
    if (t.type === "heading_close") t.tag = `h${Math.min(6, Number(t.tag[1]) + 1)}`;
    for (const c of t.children ?? []) {
      if (c.type !== "link_open") continue;
      const to = String(c.attrGet("href") ?? "");
      if (/^[a-z]+:/i.test(to)) {
        c.attrSet("rel", "noopener");
        continue;
      }
      if (to.startsWith("#")) {
        c.attrSet("href", ids.has(decodeURIComponent(to.slice(1))) ? to : `${blob(path)}${to}`);
        continue;
      }
      const [file, anchor] = to.split("#") as [string, string | undefined];
      c.attrSet("href", href(join(base, decodeURI(file)), anchor ? `#${anchor}` : ""));
    }
  }
  // Wide tables scroll inside their own frame, as in the plan reader.
  return md.renderer
    .render(tokens, md.options, {})
    .replaceAll("<table>", '<div class="tablewrap"><div class="tablescroll" tabindex="0" role="region" aria-label="Table">' + "<table>")
    .replaceAll("</table>", "</table></div></div>");
}

/* ---------- Interactive reports ---------- */
/** The archive's HTML reports, copied to /notebook/files/ with their relative links pointing where they work. */
export function reports() {
  const out = new Map<string, string>();
  const walk = (dir: string): string[] =>
    readdirSync(join(root, dir), { withFileTypes: true }).flatMap((e) =>
      e.isDirectory() ? walk(`${dir}/${e.name}`) : e.name.endsWith(".html") ? [`${dir}/${e.name}`] : [],
    );
  for (const path of walk(NOTEBOOK)) {
    const base = dirname(path);
    const html = readFileSync(join(root, path), "utf8").replace(/href="([^"#:][^":]*?)(#[^"]*)?"/g, (whole, file: string, anchor = "") => {
      if (file.startsWith("/")) return whole;
      const target = normalize(join(base, file));
      return `href="${target.endsWith(".html") ? file : href(target, anchor)}${target.endsWith(".html") ? anchor : ""}"`;
    });
    // Links open outside the frame the report is shown in.
    out.set(`notebook/files/${path.slice(NOTEBOOK.length + 1)}`, html.replace(/<head>/i, '<head><base target="_blank">'));
  }
  return out;
}

/* ---------- Pages ---------- */
const chip = (v: Verdict) => `<span class="vd ${v}"><i aria-hidden="true"></i>${VERDICTS[v][0]}</span>`;
const count = (v: Verdict) => cards.filter((c) => c.verdict === v).length;
const plural = (n: number, one: string, many = `${one}s`) => `${n.toLocaleString("en-US")} ${n === 1 ? one : many}`;

function card(c: Card, big = false) {
  return `<li class="nb-card${big ? " big" : ""}" data-verdict="${c.verdict}"><a href="/notebook/${c.slug}/"><span class="row">${chip(c.verdict)}<span class="grp">${escape(GROUPS.find((g) => g[0] === c.group)![1].split(" ")[0]!)}</span></span><strong>${escape(c.title)}</strong><span class="ask">${escape(c.question)}</span><span class="hl"><b>${escape(c.headline.value)}</b><span>${escape(c.headline.label)}</span></span>${c.charts[0] ? glance(c.charts[0]) : ""}<span class="go">Open the study${icon("right")}</span></a></li>`;
}

/** The steps every study took, in order. */
const STEPS: [string, string][] = [
  ["Ask", "A question a lab could settle, with the measurement named."],
  ["Freeze", "Inputs, criteria and controls written down first."],
  ["Mask and predict", "Forecasts computed with the outcomes hidden, then hashed."],
  ["Reveal and score", "Against the published data and against simple controls."],
  ["Follow up", "Misses kept. Designs found afterwards are labelled post hoc."],
];

export function gallery() {
  const total = cards.length;
  const verdictBar = ORDER.filter(count)
    .map((v) => `<i class="${v}" style="flex-grow:${count(v)}" title="${VERDICTS[v][0]}: ${count(v)}"></i>`)
    .join("");
  const masked = cards.filter((c) => c.method.masked).length;
  const featured = FEATURED.map((s) => cards.find((c) => c.slug === s)!).filter(Boolean);
  return `<section class="nb-head"><div class="lattice" aria-hidden="true"></div><span class="glow" style="width:44rem;height:44rem;left:-14rem;top:-18rem;background:#1d5a8a" aria-hidden="true"></span><div class="wrap">
<p class="kick"><span class="joint on" aria-hidden="true"></span>Lab notebook · December 2026</p>
<h1 class="d2">${heading("Forecasts written down *before the answers*.")}</h1>
<p class="lede">${plural(total, "study", "studies")} on cooling materials, reversible coatings and liquid mixtures. In ${masked} of them the forecasts were frozen and hashed while the published measurements were hidden, then scored against those measurements and against simple controls. The misses stay in. Every model output is Estimated.</p>
<div class="nb-tally"><div class="nb-bar" aria-hidden="true">${verdictBar}</div><p class="micro nb-filter-hint" id="filter-hint">Pick a verdict to show only those studies</p><ul role="group" aria-labelledby="filter-hint">${ORDER.map(
    (v) =>
      `<li><button type="button" class="vd-filter ${v}" data-verdict-filter="${v}" aria-pressed="false"${count(v) ? "" : " disabled"}><b>${count(v)}</b>${chip(v)}</button><span>${VERDICTS[v][1]}</span></li>`,
  ).join("")}</ul></div>
</div></section>
<div class="wrap nb-body">
<section class="nb-steps" aria-labelledby="steps-title"><h2 class="sr" id="steps-title">How each study ran</h2><ol>${STEPS.map(
    ([h, p], i) => `<li><span class="n">${i + 1}</span><b>${h}</b><span>${p}</span></li>`,
  ).join("")}</ol></section>
<section class="nb-start" aria-labelledby="start-title"><div class="nb-sec-head"><p class="kick small"><span class="joint on" aria-hidden="true"></span>Start here</p><h2 class="d3" id="start-title">${heading("Three results that change *what to test next*.")}</h2></div><ul class="nb-grid three">${featured.map((c) => card(c, true)).join("")}</ul></section>
${GROUPS.map(([id, name, text]) => {
  const list = cards.filter((c) => c.group === id);
  return `<section class="nb-group" id="${id}" aria-labelledby="${id}-title"><div class="nb-sec-head"><h2 class="d3" id="${id}-title">${escape(name)}</h2><p>${escape(text)} ${plural(list.length, "study", "studies")}, in the order they were run: later ones revise earlier ones.</p></div><ul class="nb-grid">${list.map((c) => card(c)).join("")}</ul></section>`;
}).join("")}
<p class="nb-empty" hidden>No study has this verdict yet.</p>
<section class="nb-honest" aria-labelledby="honest-title"><div><p class="kick small"><span class="joint on" aria-hidden="true"></span>What these runs can and cannot show</p><h2 class="d3" id="honest-title">${heading("Read the *limits* first.")}</h2></div><div class="nb-honest-body">
<p>In a masked run the analyst chose inputs and recorded predictions before looking at the matching outcomes. Programs could read the complete papers to make the splits, and the analyst had the source files, so local hashes prove which file was used. They do not prove independent custody or that nobody saw the answers before.</p>
<p>Some comparisons use outcomes seen earlier or parameters fitted to data. Rows from one study can be correlated. Designs proposed after a reveal are marked post hoc and need a fresh experiment. Every historical outcome here is now exposed, so a new blind test needs unseen data and a separate custodian.</p>
<p>No new substance was made, no manufacturing route qualified and no validation granted. The studies used published data, illustrative inputs and Python reference calculations kept outside the Rust build. Some also ran FrankenChemistry’s Rust recipe compiler.</p>
<div class="cta"><a class="btn" href="${blob(`${NOTEBOOK}/README.md`)}">The notebook’s own index${icon("out")}</a><a class="btn" href="${blob("docs/delivery/BD-554/README.md")}">Reference calculations${icon("out")}</a></div></div></section>
<section class="nb-check" aria-labelledby="check-title"><h2 class="d3" id="check-title">${heading("Check a *local copy*.")}</h2><p>The archive’s bytes are listed in SHA256SUMS. The interactive studies carry Node checks that drive their controls. Nothing needs a network or private data.</p><div class="code" data-lang="sh"><pre><code>${highlight(
    `git clone ${repo}
cd franken_chemistry/docs/lab-notebook
shasum -a 256 -c SHA256SUMS
(cd surface && node check.cjs)`,
    "sh",
  )}</code></pre></div></section>
</div>`;
}

/**
 * A paragraph's first sentence, to set in bold, and the rest. Only a stop before a space and a capital, digit or
 * bracket ends a sentence, so decimals do not; "et al." and the like do not either. A paragraph that is one long
 * sentence gets no lead: all of it in bold reads as shouting.
 */
function leadSentence(p: string): [string, string] {
  const m = p.match(/^(.{20,}?(?<!\b(?:al|e\.g|i\.e|vs|cf|ca|Fig|Figs|Eq|Ref|No))[.?!])\s+(?=[A-Z0-9“"(])/);
  return m && m[1]!.length <= 240 ? [m[1]!, p.slice(m[0].length)] : ["", p];
}

export function study(c: Card) {
  const list = cards.filter((x) => x.group === c.group);
  const i = list.indexOf(c);
  const before = list[i - 1];
  const after = list[i + 1];
  const group = GROUPS.find((g) => g[0] === c.group)!;
  const method: [string, string][] = [
    ["Masked before scoring", c.method.masked ? "Yes. Forecasts were frozen before the outcomes were opened." : "No. The inputs or outcomes were seen first."],
    ["Data", c.method.sources],
    ["Scored", c.method.scored ?? "Nothing yet. No outcome in this study was scored against measured data."],
    ["Compared with", c.method.controls],
  ];
  const isMarkdown = c.read_first.endsWith(".md");
  return `<article class="study" data-pagefind-body>
<header class="st-head" style="--vd:var(--vd-${c.verdict})"><div class="lattice" aria-hidden="true"></div><div class="wrap">
<nav class="crumbs" aria-label="Breadcrumb" data-pagefind-ignore><a href="/notebook/">Lab notebook</a><span aria-hidden="true">/</span><a href="/notebook/#${group[0]}">${escape(group[1])}</a></nav>
<h1 class="d2" data-pagefind-meta="title">${escape(c.title)}</h1>
<p class="lede st-q">${escape(c.question)}</p>
<div class="st-top"><div class="st-verdict">${chip(c.verdict)}<p>${escape(c.verdict_line)}</p></div><div class="st-headline"><b>${escape(c.headline.value)}</b><span>${escape(c.headline.label)}</span></div></div>
<ul class="tags" aria-label="Labels">${c.tags.map((t) => `<li class="tag${t === "Estimated" ? " est" : ""}">${escape(t)}</li>`).join("")}</ul>
</div></header>
<div class="wrap st-body">
<section class="st-method" aria-label="Method"><dl>${method.map(([k, v]) => `<div><dt>${k}</dt><dd>${escape(v)}</dd></div>`).join("")}</dl></section>
<section class="st-summary"><h2 class="sr">Summary</h2><p>${escape(c.summary)}</p></section>
<section class="st-numbers" aria-labelledby="numbers-title"><h2 class="micro" id="numbers-title">The numbers</h2><ul>${c.numbers
    .map((n) => `<li><b>${escape(n.value)}</b><span>${escape(n.label)}</span><small>${sources(n.source)}</small></li>`)
    .join("")}</ul></section>
<div class="st-charts">${c.charts.map((ch, k) => chart(ch, k)).join("")}</div>
<div class="st-flow" style="--vd:var(--vd-${c.verdict})"><section class="st-story" aria-labelledby="story-title"><h2 class="d3" id="story-title">${heading("What *happened*.")}</h2><ol class="st-steps">${c.story
    .map((p, i) => {
      const [lead, rest] = leadSentence(p);
      return `<li><span class="n" aria-hidden="true">${String(i + 1).padStart(2, "0")}</span><p>${lead ? `<b>${escape(lead)}</b> ` : ""}${escape(rest)}</p></li>`;
    })
    .join("")}</ol></section>
<aside class="st-side"><section class="st-lessons" aria-labelledby="lessons-title"><h2 class="d3" id="lessons-title">${heading("What it *changes*.")}</h2><ol>${c.lessons.map((l) => `<li>${escape(l)}</li>`).join("")}</ol></section><section class="st-next" aria-labelledby="next-title"><h2 class="micro" id="next-title">The next experiment</h2><p>${escape(c.next)}</p></section></aside></div>
${
  c.interactive
    ? `<section class="st-live" aria-labelledby="live-title" data-pagefind-ignore><div class="st-live-head"><h2 class="d3" id="live-title">${heading("The *interactive report*.")}</h2><a class="btn sm" href="${href(c.interactive)}" target="_blank" rel="noopener">Open full page${icon("out")}</a></div><p>The study’s own report from the archive, unchanged apart from its links. It runs in your browser and loads nothing from other sites.</p><div class="st-frame"><iframe src="${href(c.interactive)}" title="${escape(`${c.title}: interactive report`)}" loading="lazy" sandbox="allow-scripts allow-popups allow-popups-to-escape-sandbox"></iframe></div></section>`
    : ""
}
${
  isMarkdown
    ? `<section class="st-report" aria-labelledby="report-title"><details><summary><span><b id="report-title">The report as written</b><small>${escape(c.read_first.replace(`${NOTEBOOK}/`, ""))} · the analyst’s own account, with every caveat</small></span>${icon("down")}</summary><div class="prose nb-prose">${report(c.read_first)}</div></details></section>`
    : ""
}
<section class="st-evidence" aria-labelledby="evidence-title" data-pagefind-ignore><h2 class="micro" id="evidence-title">Evidence in the repository</h2><ul>${[
    { label: "Read first", path: c.read_first },
    ...c.evidence,
  ]
    .map((e) => `<li><a href="${href(e.path.replace(/[#:].*$/, ""))}"><b>${escape(e.label)}</b><span>${escape(e.path.replace(`${NOTEBOOK}/`, ""))}</span>${icon("right")}</a></li>`)
    .join("")}</ul></section>
<nav class="neighbors" aria-label="Previous and next study" data-pagefind-ignore>${
    before ? `<a class="prev" href="/notebook/${before.slug}/" rel="prev"><small>Previous · ${VERDICTS[before.verdict][0]}</small>${escape(before.title)}</a>` : `<a class="prev" href="/notebook/"><small>Back</small>All studies</a>`
  }${after ? `<a class="next" href="/notebook/${after.slug}/" rel="next"><small>Next · ${VERDICTS[after.verdict][0]}</small>${escape(after.title)}</a>` : `<a class="next" href="/notebook/#${group[0]}"><small>End of ${escape(group[1].toLowerCase())}</small>All studies</a>`}</nav>
</div></article>`;
}

/** The notebook in numbers, for the home page. */
export const tallyOf = (v: Verdict) => count(v);
export const featuredCards = () => FEATURED.map((s) => cards.find((c) => c.slug === s)!).filter(Boolean);
export { card as notebookCard, glance };
