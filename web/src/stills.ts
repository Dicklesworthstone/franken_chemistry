/**
 * Draws the share cards: one 1200×630 JPEG per page and a 1200×600 one for X, rendered in Chrome from the site's own
 * stylesheets and fonts. The home card photographs the hero's foam from a local build.
 *
 *   bun run build && bun run stills          # whatever is missing or whose text has changed
 *   bun run stills --all                     # everything
 */
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium, type Page } from "playwright-core";
import { escape, mark } from "./layout";
import { cards, glance, GROUPS, VERDICTS } from "./notebook";
import { entries } from "./plan";

const root = resolve(import.meta.dir, "..");
const out = join(root, "out");
const dir = join(root, "media", "share");
mkdirSync(dir, { recursive: true });
const all = process.argv.includes("--all");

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

/* ---------- The foam, photographed from the hero ---------- */
async function foam() {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.goto(`${base}/`, { waitUntil: "networkidle" });
  await page.addStyleTag({
    content: `header.top,.hero-copy,.console-wrap,.skip{visibility:hidden!important}body::after{display:none!important}.hero{background:#05050b!important}`,
  });
  await page.waitForTimeout(3500);
  const box = (await page.locator(".beaker").boundingBox())!;
  // The beaker sits in the right part of the hero's canvas.
  const png = await page.screenshot({ type: "png", clip: { x: box.x + box.width * 0.53, y: 110, width: 620, height: 690 } });
  await page.close();
  return `data:image/png;base64,${png.toString("base64")}`;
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
  /** Drawn along the bottom left. */
  foot?: string;
  tone?: string;
}
const title = (t: string) => escape(t).replace(/\*(.+?)\*/g, '<em class="g">$1</em>');
const html = (c: Card, h: number) => `<!doctype html><html><head><meta charset="utf-8">
<link rel="stylesheet" href="${base}/site.css"><link rel="stylesheet" href="${base}/notebook.css"><link rel="stylesheet" href="${base}/home.css">
<style>
html,body{margin:0;width:1200px;height:${h}px;overflow:hidden;background:#05050b}
body::after{display:none}
.sc{--tone:${c.tone ?? "#5cc8ff"};position:relative;width:1200px;height:${h}px;box-sizing:border-box;padding:56px 64px 52px;display:grid;grid-template-columns:${c.art ? "minmax(0,1fr) 420px" : "1fr"};gap:48px;
  background:radial-gradient(700px 420px at 92% 18%,color-mix(in srgb,var(--tone) 16%,transparent),transparent 70%),radial-gradient(600px 420px at 0% 100%,rgb(120 80 200/.12),transparent 70%),#05050b}
.sc::before{content:"";position:absolute;inset:0;opacity:.09;mix-blend-mode:screen;background-image:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='240' height='240'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='.9' numOctaves='2' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E")}
.sc-left{position:relative;display:flex;flex-direction:column;min-width:0}
.sc-brand{display:flex;align-items:center;gap:14px;font:700 26px/1 var(--sans);letter-spacing:-.02em;color:#fff}
.sc-brand .mark{width:44px;height:36px}
.sc-kick{margin-top:auto;font:500 17px/1.3 var(--mono);letter-spacing:.14em;text-transform:uppercase;color:color-mix(in srgb,var(--tone) 70%,#fff)}
h1{margin:16px 0 0;font:800 ${c.title.length > 60 ? 54 : c.title.length > 36 ? 64 : 76}px/1.02 var(--sans);letter-spacing:-.045em;color:#fff;text-wrap:balance}
h1 em.g{font-style:normal;color:var(--tone)}
.sc-sub{margin:20px 0 0;font:400 23px/1.4 var(--sans);color:#c9cde0;max-width:640px;display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden}
.sc-foot{margin-top:28px;display:flex;align-items:center;gap:16px;font:500 18px/1.2 var(--mono);color:#8d93ad}
.sc-right{position:relative;display:flex;align-items:center;justify-content:center;min-width:0}
.sc-right img{max-height:${h - 60}px;max-width:100%;border-radius:18px}
.sc-panel{width:100%;padding:26px 28px;border:1px solid rgb(206 214 255/.16);border-radius:22px;background:rgb(10 10 18/.8)}
.sc-panel .gl{height:150px}
.sc-big{font:700 44px/1.1 var(--mono);letter-spacing:-.03em;color:color-mix(in srgb,var(--tone) 55%,#fff);overflow-wrap:anywhere}
.sc-lab{margin-top:10px;font:400 18px/1.4 var(--sans);color:#a9aec6;display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden}
.sc-panel .vd{font-size:15px}
.sc-panel .gl{margin-top:22px}
.sc-bars{display:flex;gap:6px;height:16px;margin-top:22px;border-radius:99px;overflow:hidden}
.sc-bars i{min-width:0}
.sc-tally{display:grid;gap:12px;margin-top:22px;font:500 18px/1.2 var(--mono);color:#c9cde0}
.sc-tally b{display:inline-block;min-width:44px;font-size:26px;color:#fff}
.sc-sec{font:800 150px/1 var(--sans);letter-spacing:-.06em;color:transparent;-webkit-text-stroke:2px color-mix(in srgb,var(--tone) 60%,transparent)}
</style></head><body><div class="sc"><div class="sc-left"><div class="sc-brand">${mark}FrankenChemistry</div><p class="sc-kick">${escape(c.kick)}</p><h1>${title(c.title)}</h1>${c.sub ? `<p class="sc-sub">${escape(c.sub)}</p>` : ""}${c.foot ? `<p class="sc-foot">${c.foot}</p>` : ""}</div>${c.art ? `<div class="sc-right">${c.art}</div>` : ""}</div></body></html>`;

const tone: Record<string, string> = { held: "#5fd38d", mixed: "#fbbf24", missed: "#fb7185", reversed: "#c4a7ff", open: "#7cc4ff" };
const list: Card[] = [];

/* ---------- The pages ---------- */
const ORDER = ["held", "mixed", "reversed", "missed", "open"] as const;
const count = (v: string) => cards.filter((c) => c.verdict === v).length;
list.push({
  name: "notebook",
  kick: "Lab notebook",
  title: "Forecasts written down *before the answers.*",
  sub: `${cards.length} studies on cooling materials, reversible coatings and liquid mixtures, each scored against published measurements.`,
  art: `<div class="sc-panel"><div class="sc-bars">${ORDER.filter(count)
    .map((v) => `<i style="flex:${count(v)};background:${tone[v]}"></i>`)
    .join("")}</div><div class="sc-tally">${ORDER.filter(count)
    .map((v) => `<span><b>${count(v)}</b> <span style="color:${tone[v]}">${VERDICTS[v][0]}</span></span>`)
    .join("")}</div></div>`,
  foot: "frankenchemistry.com/notebook",
  tone: "#2dd4bf",
});
for (const c of cards)
  list.push({
    name: `notebook-${c.slug}`,
    kick: `Lab notebook · ${GROUPS.find((g) => g[0] === c.group)![1]}`,
    title: c.title,
    sub: c.question,
    art: `<div class="sc-panel"><span class="vd ${c.verdict}">${VERDICTS[c.verdict][0]}</span><p class="sc-big" style="margin-top:18px">${escape(c.headline.value)}</p><p class="sc-lab">${escape(c.headline.label)}</p>${c.charts[0] ? glance(c.charts[0]) : ""}</div>`,
    foot: `frankenchemistry.com/notebook/${c.slug}`,
    tone: tone[c.verdict],
  });
list.push({
  name: "library",
  kick: "The plan",
  title: `Every section of *the plan.*`,
  sub: `${entries.length - 1} sections and appendices: the bets, the gates and the criteria that would stop the work.`,
  foot: "frankenchemistry.com/plan",
});
list.push({
  name: "search",
  kick: "Search",
  title: "Search the plan and *the notebook.*",
  sub: "Every section of the design and every study, searched in your browser.",
  foot: "frankenchemistry.com/search",
});
for (const e of entries)
  list.push({
    name: e.id,
    kick: `The plan · ${e.group}`,
    title: e.title,
    art: `<span class="sc-sec">${escape(e.label.replace(/^§/, "").replace(/^Appendix /, ""))}</span>`,
    foot: `frankenchemistry.com/plan/${e.id}`,
    tone: "#a8e1ff",
  });

/* ---------- Render ---------- */
/** A card is redrawn only when its text changes, unless --all. */
const sums = join(dir, ".text.json");
const seen: Record<string, string> = existsSync(sums) ? JSON.parse(readFileSync(sums, "utf8")) : {};
const page: Page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
let drawn = 0;
const homePath = join(dir, "home.jpg");
if (all || !existsSync(homePath)) {
  const img = await foam();
  list.unshift({
    name: "home",
    kick: "Virtual chemistry lab · Pure Rust",
    title: "Know which numbers you can *build on.*",
    sub: "Recipe-unit chemistry where every result says whether it is exact, estimated or measured, and refusals name the measurement that would answer.",
    art: `<img src="${img}" alt="">`,
    foot: "frankenchemistry.com",
  });
}
for (const c of list) {
  const key = JSON.stringify({ ...c, art: c.name === "home" ? "foam" : c.art });
  for (const [suffix, h] of [
    ["", 630],
    ["-wide", 600],
  ] as const) {
    const path = join(dir, `${c.name}${suffix}.jpg`);
    if (!all && existsSync(path) && seen[c.name + suffix] === key) continue;
    await page.setViewportSize({ width: 1200, height: h });
    await page.setContent(html(c, h), { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    writeFileSync(path, await page.screenshot({ type: "jpeg", quality: 88 }));
    seen[c.name + suffix] = key;
    drawn++;
  }
}
writeFileSync(sums, JSON.stringify(seen, null, 1) + "\n");
console.log(`Drew ${drawn} share cards; ${list.length} pages have one.`);
await browser.close();
server.stop();
