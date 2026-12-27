/** The lab notebook: one gallery and one page per study, drawn from the study cards and the archive in docs/lab-notebook. */
import MarkdownIt from "markdown-it";
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, normalize, resolve } from "node:path";
import { highlight, language } from "./highlight";
import { escape } from "./html";
import { blob, repo } from "./layout";
import { researchLink } from "./field-notes";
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
  | { kind: "tally"; title: string; caption: string; source: string; items: { label: string; hit: number; total: number; bar?: number }[] }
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
  headline: { value: string; label: string; variants?: string[] };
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
function checkTallyBars(c: Card) {
  if (!c.method.masked && c.charts.some((ch) => ch.kind === "tally" && ch.items.some((it) => it.bar !== undefined)))
    throw Error(`${c.slug}: unmasked tally chart cannot carry a pass bar`);
}
for (const c of cards) {
  if (!GROUPS.some((g) => g[0] === c.group)) throw Error(`${c.slug}: unknown group ${c.group}`);
  checkTallyBars(c);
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
      if (!Number.isSafeInteger(it.hit) || !Number.isSafeInteger(it.total) || it.total < 0 || it.hit < 0 || it.hit > it.total)
        throw Error(`Invalid tally count ${it.hit}/${it.total} for ${it.label}`);
      const threshold = it.bar;
      if (threshold !== undefined && (typeof threshold !== "number" || !Number.isFinite(threshold) || threshold <= 0 || threshold > 1))
        throw Error(`Invalid tally bar ${String(threshold)} for ${it.label}`);
      const share = it.total ? it.hit / it.total : 0;
      const tone = threshold === undefined || it.total === 0 ? "neutral" : share >= threshold ? "pass" : share === 0 ? "fail" : "part";
      const barMark = threshold === undefined ? "" : `<s style="left:${(threshold * 100).toFixed(3)}%" aria-hidden="true"></s>`;
      const marks =
        it.total <= 120
          ? `<span class="dots" aria-hidden="true">${"<i class=on></i>".repeat(it.hit)}${"<i></i>".repeat(it.total - it.hit)}</span>`
          : `<span class="tk" aria-hidden="true"><i style="left:0;width:${(share * 100).toFixed(3)}%"></i>${barMark}</span>`;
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
function table(c: Chart, index: number) {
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
  return `<details class="ch-data"><summary>The numbers</summary><div class="datawrap" role="region" aria-labelledby="chart-${index}" tabindex="0"><table class="data"><thead><tr>${head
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
  return `<figure class="nb-chart ${c.kind}" aria-labelledby="chart-${n}"><h3 id="chart-${n}">${escape(c.title)}</h3><div class="ch-body">${body}</div><figcaption><p>${escape(c.caption)}</p><p class="ch-src">Source: ${sources(c.source)}</p></figcaption>${table(c, n)}</figure>`;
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
  const tokens = md.parse(readNotebookRecord(path.slice(NOTEBOOK.length + 1)).toString(), {});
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
  for (const name of sums.keys()) {
    if (!name.endsWith(".html")) continue;
    const base = dirname(`${NOTEBOOK}/${name}`);
    const html = readNotebookRecord(name).toString().replace(/href="([^"#:][^":]*?)(#[^"]*)?"/g, (whole, file: string, anchor = "") => {
      if (file.startsWith("/")) return whole;
      const target = normalize(join(base, file));
      return `href="${target.endsWith(".html") ? file : href(target, anchor)}${target.endsWith(".html") ? anchor : ""}"`;
    });
    // Links open outside the frame the report is shown in.
    out.set(`notebook/files/${name}`, html.replace(/<head>/i, '<head><base target="_blank">'));
  }
  return out;
}

/* ---------- Pages ---------- */
const chip = (v: Verdict) => `<span class="vd ${v}"><i aria-hidden="true"></i>${VERDICTS[v][0]}</span>`;
const count = (v: Verdict) => cards.filter((c) => c.verdict === v).length;
const plural = (n: number, one: string, many = `${one}s`) => `${n.toLocaleString("en-US")} ${n === 1 ? one : many}`;

function card(c: Card, big = false) {
  return `<li class="nb-card${big ? " big" : ""}" data-verdict="${c.verdict}"><a href="/notebook/${c.slug}/"><span class="row">${chip(c.verdict)}<span class="grp">${escape(GROUPS.find((g) => g[0] === c.group)![1].split(" ")[0]!)}</span></span><strong>${escape(c.title)}</strong><span class="ask">${escape(c.question)}</span>${headline(c, "hl")}${c.charts[0] ? glance(c.charts[0]) : ""}<span class="go">Open the study${icon("right")}</span></a></li>`;
}

export type Trial = {
  id: string;
  page: string;
  scope: { population: string; conditions: string; source: string };
  freeze: "asserted" | "git";
  prediction: { path: string; sha256: string; lock?: string; symbol?: string };
  score: { path: string; sha256: string };
  score_kind: "summary" | "report" | "outcomes";
};

// Only read records in the public archive. A local copy of a withheld file is not a publication.
const sums = new Map<string, string>();
export function readNotebookRecord(name: string, declared?: string) {
  const digest = sums.get(name);
  if (!digest) throw Error(`No public notebook checksum for ${name}`);
  const data = readFileSync(join(root, NOTEBOOK, name));
  if (createHash("sha256").update(data).digest("hex") !== digest || (declared !== undefined && declared !== digest))
    throw Error(`Notebook SHA-256 mismatch for ${name}`);
  return data;
}
function indexChecksums(bytes: Buffer, directory = "") {
  for (const line of bytes.toString().trimEnd().split("\n")) {
    const match = /^([a-f0-9]{64})  (.+)$/.exec(line);
    if (!match) throw Error(`Malformed checksum in ${directory}SHA256SUMS`);
    const name = directory + match[2]!;
    if (sums.has(name) || name.startsWith("/") || normalize(name) !== name || name === ".." || name.startsWith("../"))
      throw Error(`Invalid or duplicate notebook path ${name}`);
    sums.set(name, match[1]!);
    if (name.endsWith("/SHA256SUMS")) indexChecksums(readNotebookRecord(name), dirname(name) + "/");
  }
}
indexChecksums(readFileSync(join(root, NOTEBOOK, "SHA256SUMS")));
// Show the same prior-work comparisons in the report and on the study page.
const comparisons = new Map<string, string>();
const review = readNotebookRecord("NOVELTY_LOG.md").toString();
for (const [, slug, paragraph] of review.matchAll(/^### ([a-z-]+)\n\n([^\n]+)/gm)) {
  if (!slug || !paragraph || !cards.some((c) => c.slug === slug) || comparisons.has(slug))
    throw Error(`Unexpected prior-work comparison for ${slug}`);
  comparisons.set(slug, md.renderInline(paragraph));
}
for (const slug of ["surface", "acoustic", "thermal-memory"])
  if (!comparisons.has(slug)) throw Error(`Missing prior-work comparison for ${slug}`);

/** Dated corrections to citations in the notebook's frozen records (FW-67.04), shown on the study whose records they
 * correct. Every erratum must land on a study page, or the build stops. */
type Erratum = { doi: string; date: string; sites: string[]; finding: string; correction: string };
const errata = ((Bun.TOML.parse(readFileSync(join(root, "docs/rigor/citations/errata.toml"), "utf8")) as { erratum?: Erratum[] }).erratum ?? []);
const studyDir = (c: Card) => c.read_first.slice(0, c.read_first.lastIndexOf("/") + 1);
for (const e of errata)
  if (!cards.some((c) => e.sites.some((s) => s.startsWith(studyDir(c)))))
    throw Error(`Erratum for ${e.doi} corrects no study's records: ${e.sites.join(", ")}`);
function citationErrata(c: Card) {
  const mine = errata.filter((e) => e.sites.some((s) => s.startsWith(studyDir(c))));
  if (!mine.length) return "";
  const site = (s: string) => escape(s.slice(studyDir(c).length));
  return `<aside class="st-prior st-errata" aria-label="Citation errata"><h2 class="micro">Citation ${mine.length === 1 ? "erratum" : "errata"}</h2>${mine
    .map((e) => `<p><b>${escape(e.date)}</b>, ${e.sites.map(site).join(", ")}: <code>${escape(e.doi)}</code>. ${escape(e.finding)} ${escape(e.correction)}</p>`)
    .join("")}</aside>`;
}

function priorWork(slug: string) {
  const paragraph = comparisons.get(slug);
  return paragraph ? `<aside class="st-prior" aria-label="Prior work"><h2 class="micro">What was already known</h2>
<p>${paragraph}</p><a class="more" download href="/notebook/NOVELTY_LOG.md">Searches and limits (Markdown)${icon("out")}</a></aside>` : "";
}
const manifest = `${NOTEBOOK}/FREEZES.toml`;
const { trial: trials } = Bun.TOML.parse(readNotebookRecord("FREEZES.toml").toString()) as { trial: Trial[] };
const byStudy = new Map<Card, Trial[]>();
const seen = new Set<string>();
for (const trial of trials) {
  if (!/^[\w/-]+$/.test(trial.id) || !/^[a-f0-9]{64}$/.test(trial.prediction.sha256) || !/^[a-f0-9]{64}$/.test(trial.score.sha256))
    throw Error(`${trial.id}: invalid trial identifier or SHA-256`);
  // Match the exact study directory. An extension has its own card and several reports.
  const owners = cards.filter((c) => dirname(c.read_first) === `${NOTEBOOK}/${dirname(trial.page)}`);
  if (owners.length !== 1 || !owners[0]!.method.masked || seen.has(trial.id))
    throw Error(`${trial.id}: expected one unique trial on a masked study`);
  seen.add(trial.id);
  const owner = owners[0]!;
  if (!byStudy.has(owner)) byStudy.set(owner, []);
  byStudy.get(owner)!.push(trial);
  if (!["asserted", "git"].includes(trial.freeze) || !["report", "summary", "outcomes"].includes(trial.score_kind)
      || (trial.freeze === "git" && (trial.score_kind !== "outcomes" || trial.prediction.lock)))
    throw Error(`${trial.id}: unsupported forecast order or score kind`);
  // check_freezes.py additionally verifies which entry in a shared lock belongs to this trial.
  if (trial.prediction.lock) readNotebookRecord(trial.prediction.lock);
  else readNotebookRecord(trial.prediction.path, trial.prediction.sha256);
  readNotebookRecord(trial.score.path, trial.score.sha256);
  if (!trial.scope?.population.trim() || !trial.scope.conditions.trim() ||
      dirname(trial.scope.source) !== dirname(trial.page) || dirname(trial.id) !== dirname(trial.page))
    throw Error(`${trial.id}: missing or mismatched forecast scope`);
  readNotebookRecord(trial.scope.source);
  readNotebookRecord(trial.page);
}
for (const c of cards) {
  if (c.method.masked && !byStudy.has(c)) throw Error(`${c.slug}: missing forecast records`);
  for (const file of [c.read_first, c.interactive]) {
    if (file && (!file.startsWith(NOTEBOOK + "/") || !sums.has(file.slice(NOTEBOOK.length + 1))))
      throw Error(`${c.slug}: unpublished report ${file}`);
  }
}

function scopeLink(source: string) {
  return source.endsWith(".html") ? `/notebook/files/${source}` : blob(`${NOTEBOOK}/${source}`);
}

export type Choice = {
  value: string;
  label: string;
  sources: string[];
  metric: string;
  n: number;
  rule: string;
  scores: Record<string, string>;
  later?: string[];
};

export function checkChoice(c: Card, choice?: Choice) {
  const { value, label, variants } = c.headline;
  if (!c.method.masked) {
    if (choice || variants) throw Error(`${c.slug}: unmasked headline with masked comparisons`);
    return;
  }
  if (!choice || choice.value !== value || choice.label !== label)
    throw Error(`${c.slug}: missing or changed headline comparison`);
  const { n, rule, scores, later = [], sources } = choice;
  if (!choice.metric?.trim() || !n || !scores || typeof scores !== "object" || Array.isArray(scores) ||
      Object.keys(scores).length !== n || Object.entries(scores).some(([k, v]) => !k.trim() || typeof v !== "string" || !v.trim()))
    throw Error(`${c.slug}: incomplete comparison scores`);
  if (!rule?.trim()) throw Error(`${c.slug}: missing selection rule`);
  if (!Array.isArray(variants) || !variants.length || new Set(variants).size !== variants.length ||
      !Array.isArray(later) || [...variants, ...later].some((v) => typeof v !== "string" || !Object.hasOwn(scores, v)))
    throw Error(`${c.slug}: unlisted or repeated variant`);
  if (variants.some((v) => later.includes(v)))
    throw Error(`${c.slug}: post hoc variant needs fresh confirmation`);
  if (!Array.isArray(sources) || !sources.length) throw Error(`${c.slug}: missing score source`);
  for (const path of sources) {
    if (`${NOTEBOOK}/${dirname(path)}` !== dirname(c.read_first)) throw Error(`${c.slug}: foreign score source`);
    readNotebookRecord(path);
  }
}

const choices = new Map(Object.entries(Bun.TOML.parse(readNotebookRecord("TRIALS.toml").toString()) as Record<string, Choice>));
for (const c of cards) checkChoice(c, choices.get(c.slug));
if (choices.size !== cards.filter((c) => c.method.masked).length) throw Error("Unknown headline comparison");

function headline(c: Card, style: "hl" | "st-headline") {
  const { value, label } = c.headline;
  const choice = choices.get(c.slug);
  const basis = choice ? plural(choice.n, "recorded comparison") :
    c.slug === "coating-mechanics" ? "Retrospective simulation" : "Calculation only";
  return `<span class="${style}" data-study="${c.slug}"><b>${escape(value)}</b><span>${escape(label)}</span><small>${basis}</small></span>`;
}

function comparisonDetails(c: Card) {
  const choice = choices.get(c.slug);
  if (!choice) return "";
  const { metric, n, rule, scores, sources, later = [] } = choice;
  return `<div class="st-choices"><p><strong>How we chose what to report</strong> · ${plural(n, "comparison")}</p>
<p>${escape(rule)}</p>
<details><summary>${escape(metric)}</summary><ul>${Object.entries(scores).map(([name, score]) => {
    const note = later.includes(name) ? " · post hoc" : c.headline.variants!.includes(name) ? " · headline" : "";
    return `<li><span>${escape(name)}${note}</span><b>${escape(score)}</b></li>`;
  }).join("")}</ul>
<p>Reconstructed from the recorded comparisons for this endpoint. Unrecorded trials cannot be counted.</p>
${sources.map((path) => `<a href="${escape(scopeLink(path))}">${escape(path)}</a>`).join(" · ")} · <a href="/notebook/TRIALS.toml">All comparisons</a></details></div>`;
}

// Check the built gallery, including repeat appearances under “Start here”, and the study itself.
export function checkPublishedChoices(html: string, slug?: string) {
  if (slug && !cards.some(c => c.slug === slug)) throw Error("Unknown notebook study " + slug);
  const printed = html.replaceAll("\u00a0", " ").replaceAll("\u2060", "");
  for (const c of cards) {
    if (slug && c.slug !== slug) continue;
    const expected = headline(c, slug ? "st-headline" : "hl");
    const copies = !slug && FEATURED.includes(c.slug) ? 2 : 1;
    if (printed.split(expected).length !== copies + 1) throw Error(`${c.slug}: missing or changed published headline`);
    if (slug && !printed.includes(comparisonDetails(c))) throw Error(`${slug}: changed selection rule or scores`);
  }
}

function forecastRecords(card: Card) {
  const rows = byStudy.get(card);
  if (!rows) return "";
  return `<details class="st-forecasts"><summary>Inspect ${plural(rows.length, "forecast record", "forecast records")}</summary>
<p>The analyst reports masking the outcomes. A hash identifies a file. It cannot establish when someone first saw the measurements. A later score can still be a summary of data available earlier.</p>
<p>For trials with order reported by the analyst, we reconstructed the scope from archived protocols and reports after scoring. This cannot show what was specified in advance.</p>
<ul>${rows.map(({ id, scope, prediction, score, score_kind, freeze }) => {
    const file = prediction.lock ?? prediction.path;
    const label = prediction.lock ? "Digest only" : "Forecast";
    const order = freeze === "asserted" ? "Order reported by analyst" : "Git order claimed";
    return `<li data-trial="${escape(id)}">
<strong>${escape(id)}</strong><span>${order}</span>
<p class="st-scope">${escape(scope.population)} ${escape(scope.conditions)}</p>
<a href="${escape(scopeLink(scope.source))}">Scope source</a>
<a href="${href(`${NOTEBOOK}/${file}`)}">${label}${prediction.symbol ? " · " + escape(prediction.symbol) : ""}</a>
<a data-score href="${href(`${NOTEBOOK}/${score.path}`)}">Score ${escape(score_kind)}</a>
<code>python3 -IB planning/tools/check_freezes.py --trial ${escape(id)}</code></li>`;
  }).join("")}</ul><a href="${href(manifest)}">All trials and SHA-256 digests</a></details>`;
}

/** Compare the published text and score links against the archive, after HTML generation.
 * A separately labelled subset may be discussed without inheriting a full-trial score. */
export function checkForecastScopes(slug: string, html: string) {
  const card = cards.find((c) => c.slug === slug);
  if (!card) throw Error("Unknown notebook study " + slug);
  const expected = new Map((byStudy.get(card) ?? []).map((t) => [t.id, t]));
  let current: { trial: Trial; text: string; links: string[]; scores: string[]; paragraphs: number } | undefined;
  new HTMLRewriter()
    .on("li[data-trial]", {
      element(el) {
        const id = el.getAttribute("data-trial")!;
        const trial = expected.get(id);
        if (!trial || current) throw Error(`${slug}: unexpected or duplicate trial ${id}`);
        const row = current = { trial, text: "", links: [] as string[], scores: [] as string[], paragraphs: 0 };
        el.onEndTag(() => {
          const { scope, score } = trial;
          // The page formatter keeps numbers with their units and protects ranges from line breaks.
          const printed = row.text.replaceAll("\u00a0", " ").replaceAll("\u2060", "");
          const full = printed === escape(scope.population + " " + scope.conditions);
          const scoreLink = href(`${NOTEBOOK}/${score.path}`);
          if (row.paragraphs !== 1 || !row.links.includes(scopeLink(scope.source)))
            throw Error(`${id}: missing scope or source`);
          if (full) {
            if (row.scores.length !== 1 || row.scores[0] !== scoreLink)
              throw Error(`${id}: missing or foreign score`);
          } else if (!/^Post hoc · \S/.test(row.text) || row.scores.length ||
                     row.links.some((link) => link.split(/[?#]/)[0] === scoreLink)) {
            throw Error(`${id}: changed scope must be labelled post hoc and cannot reuse the trial score`);
          }
          expected.delete(id);
          current = undefined;
        });
      },
    })
    .on("li[data-trial] .st-scope", {
      element() { current!.paragraphs++; },
      text(chunk) { current!.text += chunk.text; },
    })
    .on("li[data-trial] a", {
      element(el) {
        const link = el.getAttribute("href") ?? "";
        current!.links.push(link);
        if (el.hasAttribute("data-score")) current!.scores.push(link);
      },
    }).transform(html);
  if (expected.size) throw Error(`${slug}: missing forecast scope for ${[...expected.keys()].join(", ")}`);
}

/** The intended procedure for the masked runs. */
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
<h1 class="d2">${heading("How well did the *forecasts hold up*?")}</h1>
<p class="lede">${plural(total, "study", "studies")} on cooling materials, reversible coatings and liquid mixtures. In ${masked} studies the analyst reports masking outcomes for at least one trial. Explore the forecasts, the controls and the misses. Each study explains what the evidence supports.</p>
${researchLink()}
<div class="nb-tally"><div class="nb-bar" aria-hidden="true">${verdictBar}</div><p class="micro nb-filter-hint" id="filter-hint">Pick a verdict to show only those studies</p><ul role="group" aria-labelledby="filter-hint">${ORDER.map(
    (v) =>
      `<li><button type="button" class="vd-filter ${v}" data-verdict-filter="${v}" aria-pressed="false"${count(v) ? "" : " disabled"}><b>${count(v)}</b>${chip(v)}</button><span>${VERDICTS[v][1]}</span></li>`,
  ).join("")}</ul></div>
</div></section>
<div class="wrap nb-body">
<section class="nb-steps" aria-labelledby="steps-title"><h2 class="sr" id="steps-title">Intended procedure for masked trials</h2><ol>${STEPS.map(
    ([h, p], i) => `<li><span class="n">${i + 1}</span><b>${h}</b><span>${p}</span></li>`,
  ).join("")}</ol></section>
<section class="nb-start" aria-labelledby="start-title"><div class="nb-sec-head"><p class="kick small"><span class="joint on" aria-hidden="true"></span>Start here</p><h2 class="d3" id="start-title">${heading("Three results that change *what to test next*.")}</h2></div><ul class="nb-grid three">${featured.map((c) => card(c, true)).join("")}</ul></section>
${GROUPS.map(([id, name, text]) => {
  const list = cards.filter((c) => c.group === id);
  return `<section class="nb-group" id="${id}" aria-labelledby="${id}-title"><div class="nb-sec-head"><h2 class="d3" id="${id}-title">${escape(name)}</h2><p>${escape(text)} ${plural(list.length, "study", "studies")}, in the order they were run: later ones revise earlier ones.</p></div><ul class="nb-grid">${list.map((c) => card(c)).join("")}</ul></section>`;
}).join("")}
<p class="nb-empty" hidden>No study has this verdict yet.</p>
<section class="nb-honest" aria-labelledby="honest-title"><div><p class="kick small"><span class="joint on" aria-hidden="true"></span>How the runs were made</p><h2 class="d3" id="honest-title">${heading("Provenance on *every run*.")}</h2></div><div class="nb-honest-body">
<p>The analyst had access to the source papers. The <a href="${href(manifest)}">trial index</a> identifies ${trials.length} forecasts, including ${trials.filter((t) => t.prediction.lock).length} preserved only as digests. File history cannot independently establish when the analyst first saw the outcomes.</p>
<p>A study that compares against outcomes seen earlier, or against fitted parameters, says so on its own page. Designs proposed after a reveal are marked post hoc, ready to become the next experiment.</p>
<p>The studies run on published data, with Python reference calculations kept beside the Rust build. Several also run FrankenChemistry’s Rust recipe compiler directly.</p>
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

const followUps = new Map<string, [string, string]>([
  ["cooling-probes", ["foam", "Compare probe schedules"]],
  ["cooling-rate", ["foam", "Compare probe schedules"]],
  ["coating-mechanics", ["coating", "Explore the two coating screens"]],
  ["reversible-coating", ["coating", "Explore the two coating screens"]],
  ["coexistence", ["solvents", "Test the solvent assumptions"]],
  ["liquid-response", ["pressure", "See what density rounding hides"]],
]);

export function study(c: Card) {
  checkTallyBars(c);
  const followUp = followUps.get(c.slug);
  const list = cards.filter((x) => x.group === c.group);
  const i = list.indexOf(c);
  const before = list[i - 1];
  const after = list[i + 1];
  const group = GROUPS.find((g) => g[0] === c.group)!;
  const method: [string, string][] = [
    ["Outcome masking", c.method.masked ? "Reported by the analyst for at least one trial. Timing was not independently verified." : "No masked trial reported."],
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
<div class="st-top"><div class="st-verdict">${chip(c.verdict)}<p>${escape(c.verdict_line)}</p></div>${headline(c, "st-headline")}</div>
<ul class="tags" aria-label="Labels">${c.tags.map((t) => `<li class="tag${t === "Estimated" ? " est" : ""}">${escape(t)}</li>`).join("")}</ul>
</div></header>
<div class="wrap st-body">
<section class="st-method" aria-label="Method"><dl>${method.map(([k, v]) => `<div><dt>${k}</dt><dd>${escape(v)}</dd></div>`).join("")}</dl>${forecastRecords(c)}${comparisonDetails(c)}</section>
<section class="st-summary"><h2 class="sr">Summary</h2><p>${escape(c.summary)}</p></section>
${followUp ? `<div class="cta" data-pagefind-ignore><a class="btn sm" href="/research/measurements/#${followUp[0]}">${followUp[1]}${icon("right")}</a></div>` : ""}
${priorWork(c.slug)}${citationErrata(c)}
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
    .map((e) => {
      const link = href(e.path.replace(/[#:].*$/, ""), e.path.match(/#.*$/)?.[0]);
      return `<li><a href="${escape(link)}"><b>${escape(e.label)}</b><span>${escape(e.path.replace(`${NOTEBOOK}/`, ""))}</span>${icon("right")}</a></li>`;
    })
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
