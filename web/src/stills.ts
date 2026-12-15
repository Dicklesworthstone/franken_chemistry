/**
 * Draws the share cards: one 1200×630 JPEG per page and a 1200×600 one for X, rendered in Chrome from the site's own
 * stylesheets and fonts. The home card photographs the hero's reaction from a local build.
 *
 *   bun run build && bun run stills          # whatever is missing or whose text has changed
 *   bun run stills --all                     # everything
 *   bun run stills --only=home,notebook      # just these
 */
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium, type Page } from "playwright-core";
import { escape, mark } from "./layout";
import { codes, crates, tests } from "./facts";
import { cards, featuredCards, glance, GROUPS, VERDICTS } from "./notebook";
import { icon } from "./parts";
import { entries } from "./plan";

const root = resolve(import.meta.dir, "..");
const out = process.env.OUT_DIR ? resolve(process.env.OUT_DIR) : join(root, "out");
const dir = join(process.env.MEDIA_DIR ? resolve(process.env.MEDIA_DIR) : join(root, "media"), "share");
mkdirSync(dir, { recursive: true });
const all = process.argv.includes("--all");
/** --only=home,notebook redraws just those cards. */
const only = process.argv.find((x) => x.startsWith("--only="))?.slice(7).split(",");

const server = Bun.serve({
  port: 0,
  hostname: "127.0.0.1",
  fetch(req) {
    let path = join(out, decodeURIComponent(new URL(req.url).pathname));
    if (statSync(path, { throwIfNoEntry: false })?.isDirectory()) path = join(path, "index.html");
    if (!statSync(path, { throwIfNoEntry: false })?.isFile()) return new Response("Not found", { status: 404 });
    return new Response(Bun.file(path), path.endsWith(".wasm") ? { headers: { "content-type": "application/wasm" } } : undefined);
  },
});
const base = `http://127.0.0.1:${server.port}`;
const browser = await chromium.launch({ channel: "chrome" });

/* ---------- The reaction, photographed from the hero's 3D scene ---------- */
async function reactor() {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 });
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.goto(`${base}/`, { waitUntil: "networkidle" });
  await page.addStyleTag({
    content: `header.top,.skip,.hero-stage .pins{visibility:hidden!important}body::after{display:none!important}.hero{background:#05050b!important}`,
  });
  await page.waitForSelector("#fig-hero[data-ready]");
  await page.waitForTimeout(3500);
  await page.waitForSelector(".hero-stage[data-live]");
  // A square around the beaker, which sits at the middle of the stage, a little below centre.
  const box = (await page.locator(".hero-stage").boundingBox())!;
  const w = Math.min(620, box.width);
  const h = Math.min(500, box.height);
  const png = await page.screenshot({
    type: "png",
    clip: { x: box.x + box.width * 0.502 - w / 2, y: box.y + box.height * 0.53 - h / 2, width: w, height: h },
  });
  const dose = ((await page.textContent('[data-n="iso"]')) ?? "").trim();
  await page.close();
  return { img: `data:image/png;base64,${png.toString("base64")}`, dose };
}

/* ---------- One card ---------- */
interface Card {
  name: string;
  kick: string;
  title: string;
  /** Written under the title. */
  sub?: string;
  /** Drawn on the right: HTML using the site's classes. */
  art?: string;
  /** Short facts along the bottom left. */
  chips?: string[];
  tone?: string;
  /** Width of the art column. */
  wide?: number;
}
const title = (t: string) => escape(t).replace(/\*(.+?)\*/g, '<em class="g">$1</em>');
const size = (t: string, wide: boolean) => {
  const n = t.replace(/\*/g, "").length;
  const s = n > 64 ? 48 : n > 44 ? 56 : n > 28 ? 66 : 76;
  return wide ? Math.round(s * 0.9) : s;
};
const html = (c: Card, h: number) => `<!doctype html><html><head><meta charset="utf-8">
<link rel="stylesheet" href="${base}/site.css"><link rel="stylesheet" href="${base}/notebook.css"><link rel="stylesheet" href="${base}/home.css">
<style>
html,body{margin:0;width:1200px;height:${h}px;overflow:hidden;background:#05050b}
body::after{display:none}
.sc{--tone:${c.tone ?? "#5cc8ff"};position:relative;width:1200px;height:${h}px;box-sizing:border-box;padding:46px 60px 54px;display:grid;grid-template-columns:${c.art ? `minmax(0,1fr) ${c.wide ?? 430}px` : "1fr"};grid-template-rows:auto 1fr;gap:0 52px;overflow:hidden;
  background:
    radial-gradient(640px 460px at 94% 8%,color-mix(in srgb,var(--tone) 26%,transparent),transparent 70%),
    radial-gradient(560px 420px at 4% 104%,rgb(124 92 255/.2),transparent 70%),
    radial-gradient(420px 300px at 58% 120%,color-mix(in srgb,var(--tone) 12%,transparent),transparent 70%),
    #05050b}
.sc::before{content:"";position:absolute;inset:0;background-image:radial-gradient(rgb(206 214 255/.11) 1px,transparent 1.3px);background-size:24px 24px;-webkit-mask-image:radial-gradient(900px 520px at 70% 40%,#000 20%,transparent 80%)}
.sc::after{content:"";position:absolute;left:0;right:0;bottom:0;height:7px;background:linear-gradient(90deg,#5cc8ff,#6ee7b7 34%,#fbbf24 68%,#ff8f70)}
.sc-top{position:relative;grid-column:1/-1;display:flex;align-items:center;justify-content:space-between;margin-bottom:30px}
.sc-brand{display:flex;align-items:center;gap:14px;font:700 27px/1 var(--sans);letter-spacing:-.02em;color:#fff}
.sc-brand .mark{width:46px;height:38px}
.sc-url{padding:9px 16px;border:1px solid rgb(206 214 255/.18);border-radius:99px;background:rgb(10 11 22/.7);font:500 16px/1 var(--mono);color:#aab0cc}
.sc-left{position:relative;display:flex;flex-direction:column;justify-content:center;min-width:0}
.sc-kick{align-self:flex-start;display:flex;align-items:center;gap:10px;padding:9px 16px 9px 13px;border:1px solid color-mix(in srgb,var(--tone) 45%,transparent);border-radius:99px;background:color-mix(in srgb,var(--tone) 10%,#05050b);font:600 15px/1.1 var(--mono);letter-spacing:.12em;text-transform:uppercase;color:color-mix(in srgb,var(--tone) 60%,#fff)}
.sc-kick i{width:9px;height:9px;border-radius:50%;background:var(--tone);box-shadow:0 0 12px var(--tone)}
h1{margin:22px 0 0;font:800 ${size(c.title, Boolean(c.art))}px/1.02 var(--sans);letter-spacing:-.045em;color:#fff;text-wrap:balance}
h1 em.g{font-style:normal;background:linear-gradient(92deg,#5cc8ff,#6ee7b7 40%,#fbbf24 75%,#ff8f70);-webkit-background-clip:text;background-clip:text;color:transparent}
.sc-sub{margin:20px 0 0;font:400 23px/1.42 var(--sans);color:#c3c8dc;max-width:660px;display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden}
.sc-chips{display:flex;flex-wrap:wrap;gap:10px;margin-top:28px}
.sc-chips span{padding:8px 14px;border:1px solid rgb(206 214 255/.16);border-radius:10px;background:rgb(255 255 255/.03);font:500 16px/1 var(--mono);color:#c9cde0}
.sc-right{position:relative;display:flex;flex-direction:column;justify-content:center;min-width:0}
.sc-photo{position:relative;border-radius:22px;overflow:hidden;border:1px solid rgb(206 214 255/.12);background:#05050b;box-shadow:0 30px 80px -30px #000,0 0 80px -20px color-mix(in srgb,var(--tone) 50%,transparent)}
.sc-photo img{display:block;width:100%}
.sc-dose{display:flex;margin-top:14px;align-self:flex-start;align-items:baseline;gap:10px;padding:12px 16px;border:1px solid rgb(206 214 255/.18);border-radius:14px;background:rgb(8 9 18/.86);font:500 15px/1 var(--mono);color:#aab0cc}
.sc-dose b{white-space:nowrap;font:700 28px/1 var(--mono);letter-spacing:-.03em;color:#fbbf24}
.sc-photo .sc-dose{position:absolute;left:16px;bottom:16px;margin:0;backdrop-filter:blur(8px)}
.sc-panel{position:relative;padding:26px 28px 28px;border:1px solid rgb(206 214 255/.16);border-radius:24px;background:linear-gradient(180deg,rgb(255 255 255/.04),transparent 40%),rgb(9 10 20/.86);box-shadow:0 30px 80px -30px #000,0 0 90px -30px color-mix(in srgb,var(--tone) 60%,transparent)}
.sc-panel::before{content:"";position:absolute;left:24px;right:24px;top:-1px;height:2px;background:linear-gradient(90deg,transparent,var(--tone),transparent)}
.sc-panel .vd{font-size:15px}
.sc-big{font:700 46px/1.05 var(--mono);letter-spacing:-.035em;background:linear-gradient(180deg,#fff 20%,color-mix(in srgb,var(--tone) 70%,#fff));-webkit-background-clip:text;background-clip:text;color:transparent;overflow-wrap:anywhere}
.sc-lab{margin-top:10px;font:400 17px/1.4 var(--sans);color:#a9aec6;display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden}
.sc-panel .gl{height:130px;margin-top:20px}
.sc-panel .gl.cols{gap:6px}
.sc-panel .gl.cols i{max-width:none}
.sc-panel .gl.cols i::after{border-radius:4px 4px 1px 1px}
.sc-bars{display:flex;gap:5px;height:18px;border-radius:99px;overflow:hidden}
.sc-bars i{min-width:0}
.sc-tally{display:flex;flex-wrap:wrap;gap:8px 18px;margin-top:16px;font:500 16px/1.2 var(--mono);color:#c9cde0}
.sc-tally b{font-size:22px;color:#fff;margin-right:6px}
.sc-rows{display:grid;gap:10px;margin-top:22px}
.sc-rows p{display:grid;grid-template-columns:12px minmax(0,1fr);align-items:center;gap:12px;padding:12px 14px;border:1px solid rgb(206 214 255/.1);border-radius:12px;background:rgb(0 0 0/.25);font:600 16px/1.25 var(--sans);color:#fff}
.sc-nums p{grid-template-columns:auto minmax(0,1fr);font-weight:400;color:#aab0cc}
.sc-nums p b{font:700 20px/1 var(--mono);color:#fff}
.sc-rows p i{width:10px;height:10px;border-radius:50%}
.sc-rows p span{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.sc-nums p span{white-space:normal;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical}
.sc-rows p small{font:500 14px/1 var(--mono);color:#aab0cc}
.sc-num{font:800 132px/.86 var(--sans);letter-spacing:-.06em;background:linear-gradient(160deg,#fff 10%,var(--tone) 55%,color-mix(in srgb,var(--tone) 30%,#05050b));-webkit-background-clip:text;background-clip:text;color:transparent;filter:drop-shadow(0 0 40px color-mix(in srgb,var(--tone) 40%,transparent))}
.sc-num.long{font-size:84px}
.sc-subs{display:grid;gap:9px;margin-top:22px;padding-top:20px;border-top:1px solid rgb(206 214 255/.1);font:500 16px/1.3 var(--sans);color:#c9cde0}
.sc-subs p{display:grid;grid-template-columns:auto minmax(0,1fr);gap:12px;align-items:baseline}
.sc-subs p em{font:500 13px/1 var(--mono);font-style:normal;color:var(--tone)}
.sc-subs p span{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.sc-stats{display:grid;gap:14px}
.sc-stats p{display:flex;align-items:baseline;gap:14px;padding:16px 20px;border:1px solid rgb(206 214 255/.12);border-radius:16px;background:rgb(0 0 0/.25);font:400 17px/1.2 var(--sans);color:#aab0cc}
.sc-stats b{font:700 36px/1 var(--mono);letter-spacing:-.03em;color:#fff}
.sc-search{display:flex;align-items:center;gap:14px;padding:18px 20px;border:1px solid color-mix(in srgb,var(--tone) 50%,transparent);border-radius:16px;background:rgb(0 0 0/.35);font:500 20px/1 var(--sans);color:#fff;box-shadow:0 0 0 6px color-mix(in srgb,var(--tone) 12%,transparent)}
.sc-search svg{width:22px;height:22px;color:var(--tone)}
.sc-search kbd{margin-left:auto;padding:5px 9px;border:1px solid rgb(206 214 255/.2);border-radius:7px;font:500 14px/1 var(--mono);color:#aab0cc}
.sc-search .caret{width:2px;height:24px;margin-left:-10px;background:var(--tone)}
</style></head><body><div class="sc"><div class="sc-top"><div class="sc-brand">${mark}FrankenChemistry</div><span class="sc-url">frankenchemistry.com</span></div><div class="sc-left"><p class="sc-kick"><i></i>${escape(c.kick)}</p><h1>${title(c.title)}</h1>${c.sub ? `<p class="sc-sub">${escape(c.sub)}</p>` : ""}${c.chips?.length ? `<p class="sc-chips">${c.chips.map((x) => `<span>${escape(x)}</span>`).join("")}</p>` : ""}</div>${c.art ? `<div class="sc-right">${c.art}</div>` : ""}</div></body></html>`;

const tone: Record<string, string> = { held: "#5fd38d", mixed: "#fbbf24", missed: "#fb7185", reversed: "#c4a7ff", open: "#7cc4ff" };
const list: Card[] = [];
const n = (v: number) => v.toLocaleString("en-US");
const tablesOf = (k: number) => `${n(k)} ${k === 1 ? "table" : "tables"}`;
/** The plan opens and sometimes closes a paragraph with its kind (FACT., DESIGN. and so on); a card does not need it. */
const MARKER = "(?:FACT|DESIGN|HYPOTHESIS|TARGET|DERIVATION)";
// The plan starts sentences with lowercase units and names (pphp, fchem-admit) on purpose, so the case is kept.
const summary = (t: string) => t.replace(new RegExp(`^${MARKER}[.,]\\s+`), "").replace(new RegExp(`\\s+${MARKER}\\.$`), "");

/* ---------- The pages ---------- */
const ORDER = ["held", "mixed", "reversed", "missed", "open"] as const;
const count = (v: string) => cards.filter((c) => c.verdict === v).length;
list.push({
  name: "notebook",
  kick: "Lab notebook",
  title: "How well did the *forecasts hold up?*",
  sub: `${cards.length} studies on cooling materials, reversible coatings and liquid mixtures, with the evidence behind each verdict.`,
  art: `<div class="sc-panel"><div class="sc-bars">${ORDER.filter(count)
    .map((v) => `<i style="flex:${count(v)};background:${tone[v]}"></i>`)
    .join("")}</div><div class="sc-tally">${ORDER.filter(count)
    .map((v) => `<span><b>${count(v)}</b><span style="color:${tone[v]}">${VERDICTS[v][0]}</span></span>`)
    .join("")}</div><div class="sc-rows">${featuredCards()
    .slice(0, 3)
    .map((c) => `<p><i style="background:${tone[c.verdict]};box-shadow:0 0 10px ${tone[c.verdict]}"></i><span>${escape(c.title)}</span></p>`)
    .join("")}</div></div>`,
  chips: ["Forecast records", "Controls", "Misses kept"],
  tone: "#2dd4bf",
});
const chartOf = (c: (typeof cards)[number]) => c.charts.find((x) => x.kind !== "tally");
for (const c of cards)
  list.push({
    name: `notebook-${c.slug}`,
    kick: `Lab notebook · ${GROUPS.find((g) => g[0] === c.group)![1]}`,
    title: c.title,
    sub: c.question,
    art: `<div class="sc-panel"><span class="vd ${c.verdict}">${VERDICTS[c.verdict][0]}</span><p class="sc-big" style="margin-top:18px">${escape(c.headline.value)}</p><p class="sc-lab">${escape(c.headline.label)}</p>${
      // A tally reads as one flat bar at this size, so a card prefers a real chart and falls back to its numbers.
      (chartOf(c) && glance(chartOf(c)!)) ||
      `<div class="sc-rows sc-nums">${c.numbers
        .slice(0, 2)
        .map((x) => `<p><b>${escape(x.value)}</b><span>${escape(x.label)}</span></p>`)
        .join("")}</div>`
    }</div>`,
    chips: c.tags.slice(0, 3),
    tone: tone[c.verdict],
  });
const words = entries.reduce((a, e) => a + e.words, 0);
const tables = entries.reduce((a, e) => a + e.tables, 0);
list.push({
  name: "library",
  kick: "The plan",
  title: `Every section of *the plan.*`,
  sub: "The bets, the gates and the acceptance criteria, readable and searchable section by section.",
  art: `<div class="sc-panel sc-stats"><p><b>${entries.length - 1}</b>sections and appendices</p><p><b>${n(Math.round(words / 1000))}k</b>words</p><p><b>${n(tables)}</b>tables</p></div>`,
  chips: ["Every gate", "Every kill criterion", "Markdown download"],
  tone: "#a8e1ff",
});
list.push({
  name: "search",
  kick: "Search",
  title: "Search the plan and *the notebook.*",
  sub: "Every section of the design and every study, searched in your browser.",
  art: `<div class="sc-panel"><p class="sc-search">${icon("search")}supercooling<span class="caret"></span><kbd>/</kbd></p><div class="sc-stats" style="margin-top:22px"><p><b>${entries.length}</b>plan entries</p><p><b>${cards.length}</b>studies</p></div></div>`,
  chips: ["Runs in your browser", "Press / on any page"],
  tone: "#7cc4ff",
});
for (const e of entries) {
  const num = e.label.replace(/^§/, "").replace(/^Appendix /, "").replace(/^Version /, "v");
  const top = Math.min(...e.sub.map((x) => x.level));
  const subs = e.sub.filter((x) => x.level === top).slice(0, 5);
  list.push({
    name: e.id,
    kick: `The plan · ${e.group}`,
    title: e.title,
    sub: summary(e.summary),
    art: `<div class="sc-panel"><p class="sc-num${num.length > 3 ? " long" : ""}">${escape(num)}</p>${
      subs.length
        ? `<div class="sc-subs">${subs.map((x) => `<p><em>${escape(x.title.match(/^[\dA-Z]+(?:\.\d+)+/)?.[0] ?? "§")}</em><span>${escape(x.title.replace(/^[\dA-Z]+(?:\.\d+)+\s*/, ""))}</span></p>`).join("")}</div>`
        : `<div class="sc-stats" style="margin-top:22px"><p><b>${n(e.words)}</b>words</p>${e.tables ? `<p><b>${n(e.tables)}</b>${e.tables === 1 ? "table" : "tables"}</p>` : ""}</div>`
    }</div>`,
    chips: subs.length ? [`${n(e.words)} words`, ...(e.tables ? [tablesOf(e.tables)] : [])] : [],
    tone: "#a8e1ff",
    wide: 400,
  });
}

/* ---------- Render ---------- */
/** A card is redrawn only when its text changes, unless --all. */
const sums = join(dir, ".text.json");
const seen: Record<string, string> = existsSync(sums) ? JSON.parse(readFileSync(sums, "utf8")) : {};
const page: Page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
let drawn = 0;
const homePath = join(dir, "home.jpg");
if (all || only?.includes("home") || (!only && !existsSync(homePath))) {
  const shot = await reactor();
  list.unshift({
    name: "home",
    kick: "Virtual chemistry lab · Pure Rust",
    title: "Every number in the lab, with its *receipts.*",
    sub: "Molecules, reactions, recipes and polymers, computed exactly and labelled with what each result may be used for.",
    art: `<div class="sc-photo"><img src="${shot.img}" alt=""><p class="sc-dose"><b>${escape(shot.dose)} g</b>TDI per 100 g polyol, computed</p></div>`,
    chips: [`${tests.toLocaleString("en-US")} tests`, `${codes.size} refusal codes`, `${crates.length} crates`],
    wide: 560,
  });
}
for (const c of list) {
  if (only && !only.includes(c.name)) continue;
  // The key holds the text, not the template: bump v when the card design changes.
  const key = JSON.stringify({ v: 3, ...c, art: c.name === "home" ? "reactor" : c.art });
  for (const [suffix, h] of [
    ["", 630],
    ["-wide", 600],
  ] as const) {
    const path = join(dir, `${c.name}${suffix}.jpg`);
    if (!all && !only && existsSync(path) && seen[c.name + suffix] === key) continue;
    await page.setViewportSize({ width: 1200, height: h });
    await page.setContent(html(c, h), { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    writeFileSync(path, await page.screenshot({ type: "jpeg", quality: 88 }));
    seen[c.name + suffix] = key;
    drawn++;
  }
}
writeFileSync(sums, JSON.stringify(seen, null, 1) + "\n");
console.log(`Drew ${drawn} share cards; ${list.length + (list[0]?.name === "home" ? 0 : 1)} pages have one.`);
await browser.close();
server.stop();
