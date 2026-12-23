/**
 * Draws the share cards: one 1200×630 JPEG per page and a 1200×600 one for X, rendered in Chrome from the site's own
 * stylesheets and fonts. Each card shows something of its own page:
 *
 *   home      the hero's beaker, photographed from a local build, with receipts the shipped engine returns when the
 *             card is drawn (share-home.ts) and counts read from the repository (facts.ts);
 *   a study   its verdict, its headline number and its first non-tally chart, drawn by the notebook's own renderer;
 *   the plan  the section's first typed listing or first table, drawn by the reader's own renderer (share-plan.ts);
 *   library   every section of the plan as a tile sized by its word count;
 *   uses      a molecule the engine read, three of its balances and the page's counts (uses.ts).
 *
 *   bun run build && bun run stills          # whatever is missing or whose content has changed
 *   bun run stills --all                     # everything
 *   bun run stills --only=home,notebook      # just these
 */
import { appendFileSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { chromium, type Page } from "playwright-core";
import { escape, mark } from "./layout";
import { cards, chart, featuredCards, GROUPS, VERDICTS } from "./notebook";
import { icon } from "./parts";
import { entries } from "./plan";
import { checkCard, homeArt, homeReceipts } from "./share-home";
import { partName, planFigure, planMap, toneOf } from "./share-plan";
import { fhtml, usesData } from "./uses";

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

/* ---------- The beaker, photographed from the hero's 3D scene ---------- */
async function beaker() {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 });
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.goto(`${base}/`, { waitUntil: "networkidle" });
  await page.addStyleTag({
    content: `header.top,.skip,.hero-stage .pins,.hero-grid{visibility:hidden!important}.hero-stage::after{display:none!important}body::after{display:none!important}.hero{background:#05050b!important}`,
  });
  await page.waitForSelector("#fig-hero[data-ready]");
  await page.waitForTimeout(3500);
  await page.waitForSelector(".hero-stage[data-live]");
  // A tall frame around the beaker, which sits to the right of the copy, a little below centre.
  const box = (await page.locator(".hero-stage").boundingBox())!;
  const w = Math.min(440, box.width);
  const h = Math.min(580, box.height);
  const png = await page.screenshot({
    type: "png",
    clip: { x: box.x + box.width * 0.705 - w / 2, y: box.y + box.height * 0.52 - h / 2, width: w, height: h },
  });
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
  /** Short facts along the bottom left. */
  chips?: string[];
  tone?: string;
  /** Width of the art column. */
  wide?: number;
  /** A class for the card's own layout: home, study or plan. */
  kind?: string;
  /** A large label over the title, such as "§38". */
  num?: string;
  /** HTML under the chips. */
  foot?: string;
  /** What the cache compares instead of the art, when the art holds a photograph. */
  key?: string;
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
html{font-size:18px}
html,body{margin:0;width:1200px;height:${h}px;overflow:hidden;background:#05050b}
body::after{display:none}
.sc{--tone:${c.tone ?? "#5cc8ff"};position:relative;width:1200px;height:${h}px;box-sizing:border-box;padding:${h < 630 ? "40px 60px 46px" : "46px 60px 54px"};display:grid;grid-template-columns:${c.art ? `minmax(0,1fr) ${c.wide ?? 430}px` : "1fr"};grid-template-rows:auto minmax(0,1fr);gap:0 52px;overflow:hidden;
  background:
    radial-gradient(640px 460px at 94% 8%,color-mix(in srgb,var(--tone) 26%,transparent),transparent 70%),
    radial-gradient(560px 420px at 4% 104%,rgb(124 92 255/.2),transparent 70%),
    radial-gradient(420px 300px at 58% 120%,color-mix(in srgb,var(--tone) 12%,transparent),transparent 70%),
    #05050b}
.sc::before{content:"";position:absolute;inset:0;background-image:radial-gradient(rgb(206 214 255/.11) 1px,transparent 1.3px);background-size:24px 24px;-webkit-mask-image:radial-gradient(900px 520px at 70% 40%,#000 20%,transparent 80%)}
.sc::after{content:"";position:absolute;left:0;right:0;bottom:0;height:8px;background:linear-gradient(90deg,#5cc8ff,#6ee7b7 34%,#fbbf24 68%,#ff8f70)}
.sc-top{position:relative;z-index:3;grid-column:1/-1;display:flex;align-items:center;justify-content:space-between;margin-bottom:${h < 630 ? 22 : 30}px}
.sc-brand{display:flex;align-items:center;gap:14px;font:700 28px/1 var(--sans);letter-spacing:-.02em;color:#fff}
.sc-brand .mark{width:46px;height:38px}
.sc-url{padding:9px 16px;border:1px solid rgb(206 214 255/.18);border-radius:99px;background:rgb(10 11 22/.7);font:500 17px/1 var(--mono);color:#aab0cc}
.sc-left{position:relative;z-index:2;display:flex;flex-direction:column;justify-content:center;min-width:0}
.sc-kick{align-self:flex-start;display:flex;align-items:center;gap:10px;max-width:100%;box-sizing:border-box;padding:9px 16px 9px 13px;border:1px solid color-mix(in srgb,var(--tone) 45%,transparent);border-radius:99px;background:color-mix(in srgb,var(--tone) 10%,#05050b);font:600 15px/1.1 var(--mono);letter-spacing:.12em;text-transform:uppercase;color:color-mix(in srgb,var(--tone) 60%,#fff);white-space:nowrap}
.sc-kick span{overflow:hidden;text-overflow:ellipsis}
.sc-kick.long{gap:8px;font-size:14px;letter-spacing:.07em}
.sc-kick i{flex:none;width:9px;height:9px;border-radius:50%;background:var(--tone);box-shadow:0 0 12px var(--tone)}
.sc-num{margin:18px 0 -6px;font:800 92px/.9 var(--sans);letter-spacing:-.05em;background:linear-gradient(160deg,#fff 5%,var(--tone) 50%,color-mix(in srgb,var(--tone) 45%,#05050b));-webkit-background-clip:text;background-clip:text;color:transparent;filter:drop-shadow(0 0 34px color-mix(in srgb,var(--tone) 45%,transparent))}
.sc-num.long{font-size:64px}
h1{margin:22px 0 0;font:800 ${size(c.title, Boolean(c.art))}px/1.02 var(--sans);letter-spacing:-.045em;color:#fff;text-wrap:balance;display:-webkit-box;-webkit-line-clamp:4;-webkit-box-orient:vertical;overflow:hidden;padding-bottom:.06em}
h1 em.g{font-style:normal;background:linear-gradient(92deg,#5cc8ff,#6ee7b7 40%,#fbbf24 75%,#ff8f70);-webkit-background-clip:text;background-clip:text;color:transparent}
.sc-sub{margin:18px 0 0;font:400 24px/1.4 var(--sans);color:#c3c8dc;max-width:660px;display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden}
.sc-chips{display:flex;flex-wrap:wrap;gap:10px;margin-top:26px}
.sc-chips span{padding:9px 15px;border:1px solid rgb(206 214 255/.16);border-radius:10px;background:rgb(255 255 255/.03);font:500 18px/1 var(--mono);color:#c9cde0}
.sc-chips span b{color:#fff;font-weight:700}
.sc-right{position:relative;z-index:1;display:flex;flex-direction:column;justify-content:center;min-width:0;min-height:0}
.sc-panel{position:relative;padding:26px 28px 28px;border:1px solid rgb(206 214 255/.16);border-radius:24px;background:linear-gradient(180deg,rgb(255 255 255/.04),transparent 40%),rgb(9 10 20/.86);box-shadow:0 30px 80px -30px #000,0 0 90px -30px color-mix(in srgb,var(--tone) 60%,transparent)}
.sc-panel::before{content:"";position:absolute;left:24px;right:24px;top:-1px;height:2px;background:linear-gradient(90deg,transparent,var(--tone),transparent)}
.sc-big{font:700 46px/1.05 var(--mono);letter-spacing:-.035em;background:linear-gradient(180deg,#fff 20%,color-mix(in srgb,var(--tone) 70%,#fff));-webkit-background-clip:text;background-clip:text;color:transparent;overflow-wrap:anywhere}
.sc-lab{margin-top:10px;font:400 18px/1.4 var(--sans);color:#a9aec6;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}
.sc-bars{display:flex;gap:5px;height:22px;border-radius:99px;overflow:hidden}
.sc-bars i{min-width:0}
.sc-tally{display:flex;flex-wrap:wrap;gap:8px 18px;margin-top:16px;font:500 17px/1.2 var(--mono);color:#c9cde0}
.sc-tally b{font-size:24px;color:#fff;margin-right:6px}
.sc-rows{display:grid;gap:10px;margin-top:22px}
.sc-rows p{display:grid;grid-template-columns:12px minmax(0,1fr);align-items:center;gap:12px;padding:12px 14px;border:1px solid rgb(206 214 255/.1);border-radius:12px;background:rgb(0 0 0/.25);font:600 17px/1.25 var(--sans);color:#fff}
.sc-rows p i{width:10px;height:10px;border-radius:50%}
.sc-rows p span{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.sc-subs{display:grid;gap:10px;font:500 18px/1.3 var(--sans);color:#c9cde0}
.sc-subs p{display:grid;grid-template-columns:auto minmax(0,1fr);gap:12px;align-items:baseline}
.sc-subs p em{font:500 14px/1 var(--mono);font-style:normal;color:var(--tone)}
.sc-subs p span{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.sc-stats{display:grid;gap:14px}
.sc-stats p{display:flex;align-items:baseline;gap:14px;padding:16px 20px;border:1px solid rgb(206 214 255/.12);border-radius:16px;background:rgb(0 0 0/.25);font:400 18px/1.2 var(--sans);color:#aab0cc}
.sc-stats b{font:700 36px/1 var(--mono);letter-spacing:-.03em;color:#fff}
.sc-search{display:flex;align-items:center;gap:14px;padding:18px 20px;border:1px solid color-mix(in srgb,var(--tone) 50%,transparent);border-radius:16px;background:rgb(0 0 0/.35);font:500 21px/1 var(--sans);color:#fff;box-shadow:0 0 0 6px color-mix(in srgb,var(--tone) 12%,transparent)}
.sc-search svg{width:22px;height:22px;color:var(--tone)}
.sc-search kbd{margin-left:auto;padding:5px 9px;border:1px solid rgb(206 214 255/.2);border-radius:7px;font:500 14px/1 var(--mono);color:#aab0cc}
.sc-search .caret{width:2px;height:24px;margin-left:-10px;background:var(--tone)}

/* A study: its verdict, its number and its own chart. */
.sc-study .sc-panel{display:flex;flex-direction:column;max-height:100%;box-sizing:border-box;border-color:color-mix(in srgb,var(--tone) 34%,transparent)}
.st-vd{display:flex;align-items:center;gap:12px;font:700 21px/1 var(--mono);letter-spacing:.14em;text-transform:uppercase;color:color-mix(in srgb,var(--tone) 75%,#fff)}
.st-vd i{width:16px;height:16px;border-radius:4px;background:var(--tone);box-shadow:0 0 18px var(--tone)}
.sc-study .sc-panel>*{flex:none}
.sc-study .sc-big{margin-top:16px}
.sc-study .sc-panel>.st-chart{flex:1 1 auto;min-height:0;margin-top:20px;padding-top:18px;border-top:1px solid rgb(206 214 255/.1);display:flex;flex-direction:column}
.st-fit{position:relative;flex:1 1 auto;min-height:0;overflow:hidden}
.st-fit .nb-chart{display:block;padding:0;border:0;background:none;transform-origin:0 0}
.st-chart .nb-chart h3{margin:0 0 12px;font:600 15px/1.3 var(--mono);letter-spacing:.06em;text-transform:uppercase;color:#9ba1be;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.st-chart figcaption,.st-chart .ch-data,.st-chart .ch-unit{display:none}
.st-chart .ch-key{margin-bottom:10px;font-size:14px}
.st-chart .ch-th{margin-bottom:10px;font-size:14px}
.st-chart .xy-x{margin-top:22px}

/* The plan: the section's number, and a piece of the page in a window. */
.sc-plan .sc-left{justify-content:center}
.sc-plan h1{margin-top:14px}
.win{position:relative;display:flex;flex-direction:column;max-height:100%;box-sizing:border-box;border:1px solid color-mix(in srgb,var(--tone) 30%,rgb(206 214 255/.14));border-radius:22px;background:rgb(8 9 18/.92);box-shadow:0 30px 80px -30px #000,0 0 100px -30px color-mix(in srgb,var(--tone) 65%,transparent);overflow:hidden}
.win::before{content:"";position:absolute;z-index:2;left:24px;right:24px;top:-1px;height:2px;background:linear-gradient(90deg,transparent,var(--tone),transparent)}
.win-bar{flex:none;display:flex;align-items:center;gap:8px;padding:14px 18px;border-bottom:1px solid rgb(206 214 255/.09);background:rgb(255 255 255/.025);font:500 15px/1.2 var(--mono);color:#aab0cc}
.win-bar i{flex:none;width:11px;height:11px;border-radius:50%;background:#3a3f57}
.win-bar i:nth-child(1){background:#ff8f70}.win-bar i:nth-child(2){background:#fbbf24}.win-bar i:nth-child(3){background:#6ee7b7}
.win-bar span{margin-left:8px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.win-bar em{margin-left:auto;padding-left:12px;font-style:normal;text-transform:uppercase;letter-spacing:.12em;font-size:13px;color:var(--tone)}
.win-body{position:relative;flex:1 1 auto;min-height:0;overflow:hidden;-webkit-mask-image:linear-gradient(180deg,#000 78%,transparent),linear-gradient(90deg,#000 90%,transparent);-webkit-mask-composite:source-in}
.win-body .code{margin:0;border:0;border-radius:0;background:none}
.win-body .code::before{display:none}
.win-body .code pre{margin:0;padding:18px 22px!important;font-size:17px;line-height:1.55;overflow:hidden;white-space:pre}
.win-body .tablewrap{border:0;border-radius:0;background:none}
.win-body .tablescroll{overflow:hidden}
.win-body table{min-width:0!important;width:100%;font-size:16px;line-height:1.4}
.win-body th{padding:12px 16px;font:600 13px/1.2 var(--mono);letter-spacing:.1em;text-transform:uppercase;color:#aab0cc;background:rgb(255 255 255/.03)}
.win-body td{padding:11px 16px;color:#d7dbee}
.win-body td{overflow-wrap:break-word;hyphens:none}
.win-body tr>:nth-child(n+4){display:none}
.win-body td:first-child{font-weight:600;color:#fff}
.win-body .ev{font-size:12px}
.win-body .sc-subs{padding:22px 24px}
.win-body .prose>ul,.win-body .prose>ol{margin:0;padding:18px 24px 18px 46px;display:grid;gap:12px;font-size:17px;line-height:1.45;color:#d7dbee}
.win-body .prose li::marker{color:var(--tone);font-weight:700}
.win-body .prose>p{margin:0;padding:16px 24px 0;font-size:17px;line-height:1.5;color:#d7dbee}
.win-body .prose>p strong{color:#fff}

/* The library: the plan, one tile per section, sized by its words. */
.pmap{display:flex;flex-wrap:wrap;gap:5px;align-content:flex-start}
.pmap i{display:flex;align-items:flex-end;height:44px;min-width:6px;padding:0 0 5px 6px;box-sizing:border-box;border-radius:6px;background:linear-gradient(180deg,color-mix(in srgb,var(--k) 85%,#fff),color-mix(in srgb,var(--k) 55%,#05050b));font:600 12px/1 var(--mono);font-style:normal;color:rgb(5 5 11/.82);overflow:hidden;white-space:nowrap}
.pkey{display:grid;grid-template-columns:1fr 1fr;gap:7px 16px;margin-top:20px;font:500 14px/1.2 var(--sans);color:#aab0cc}
.pkey span{display:flex;align-items:center;gap:8px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.pkey span::before{content:"";flex:none;width:10px;height:10px;border-radius:3px;background:var(--k)}

/* Home: the beaker, with a stack of the engine's receipts beside it. */
.sc-home{grid-template-columns:minmax(0,1fr) 640px;gap:0 20px}
.sc-home h1{font-size:${h < 630 ? 60 : 64}px}
.hc-stats{display:grid;grid-template-columns:repeat(2,max-content);gap:${h < 630 ? 16 : 20}px 34px;margin-top:${h < 630 ? 26 : 32}px}
.hc-stats p{display:grid;gap:6px}
.hc-stats b{font:700 40px/1 var(--mono);letter-spacing:-.045em;color:#fff}
.hc-stats span{font:500 16px/1.2 var(--sans);color:#aab0cc}
.hc{position:absolute;inset:-14px 0 -16px 0}
.hc-photo{position:absolute;left:-6px;top:50%;translate:0 -50%;width:386px;mask-image:radial-gradient(64% 54% at 50% 50%,#000 74%,transparent 100%),linear-gradient(90deg,transparent 1%,#000 17%);mask-composite:intersect}
.hc-photo img{display:block;width:100%}
.hc-stack{position:absolute;right:0;top:0;bottom:0;width:318px;display:flex;flex-direction:column;justify-content:center;gap:${h < 630 ? 14 : 17}px}
.hc-r{--k:#5cc8ff;position:relative;padding:${h < 630 ? "15px 16px 11px" : "18px 17px 13px"};border:1px solid color-mix(in srgb,var(--k) 52%,transparent);border-radius:15px;background:linear-gradient(180deg,color-mix(in srgb,var(--k) 11%,transparent),transparent 70%),rgb(8 9 18/.92);box-shadow:0 20px 44px -18px #000,0 0 44px -12px color-mix(in srgb,var(--k) 75%,transparent)}
.hc-r::before{content:"";position:absolute;left:14px;right:14px;top:-1px;height:2px;background:linear-gradient(90deg,transparent,var(--k),transparent)}
.hc-r:nth-child(1){rotate:-1.6deg;translate:-10px 0}
.hc-r:nth-child(2){rotate:1.3deg;translate:4px 0}
.hc-r:nth-child(3){rotate:-1.1deg;translate:-14px 0}
.hc-r:nth-child(4){rotate:1.5deg;translate:2px 0}
.hc-h{display:flex;align-items:center;justify-content:space-between;gap:8px;font:600 12.5px/1.2 var(--mono);letter-spacing:.1em;text-transform:uppercase;color:color-mix(in srgb,var(--k) 70%,#fff);white-space:nowrap}
.hc-r>.cs{--k:var(--verified);position:absolute;top:-12px;right:14px;font-size:12.5px;letter-spacing:.01em;background:color-mix(in srgb,var(--verified) 14%,#07080f);box-shadow:0 4px 14px -4px #000}
.hc-h sub{font-size:.75em;vertical-align:-.2em}
.hc-eq{margin-top:8px;display:grid;gap:4px;font:650 ${h < 630 ? 21 : 23}px/1.05 var(--sans);letter-spacing:-.01em;color:#fff;white-space:nowrap}
.hc-eq b{margin-right:2px;color:var(--k);font-weight:800}
.hc-eq sub{font-size:.62em;vertical-align:-.26em;color:#c9d6ff}
.hc-eq .op{font-style:normal;margin:0 6px;color:#8187a4}
.hc-eq .to{font-style:normal;margin-right:8px;color:var(--k)}
.hc-f{margin-top:8px;display:flex;gap:9px;align-items:baseline;font:500 13.5px/1.2 var(--sans);color:#9ba1be;white-space:nowrap;overflow:hidden}
.hc-f code{font:600 14px/1 var(--mono);color:#9ef0c8}
.hc-v{margin-top:8px;font:600 15.5px/1.2 var(--mono);color:#fff;white-space:nowrap}
.hc-v i{font-style:normal;color:#8187a4}
.hc-big{margin-top:8px;font:700 24px/1 var(--mono);letter-spacing:-.035em;color:#fff;white-space:nowrap}
.hc-big small{margin-left:6px;font:500 14px/1 var(--mono);letter-spacing:0;color:#aab0cc}
.hc-dots{display:flex;gap:6px;margin-top:9px}
.hc-dots i{width:24px;height:16px;border-radius:5px;background:var(--d);box-shadow:0 0 12px -3px var(--d)}
.hc-txt{margin-top:8px;font:500 14px/1.25 var(--sans);color:#c9cde0}
.hc-txt b{color:#fff}
.hc-dose{position:absolute;left:14px;bottom:${h < 630 ? 22 : 30}px;padding:12px 16px;border:1px solid rgb(251 191 36/.4);border-radius:14px;background:rgb(8 9 18/.88);box-shadow:0 0 40px -14px #fbbf24;rotate:-1deg}
.hc-dose b{display:block;font:700 28px/1 var(--mono);letter-spacing:-.03em;color:#fbbf24}
.hc-dose>span{display:block;margin-top:6px;font:500 13.5px/1.2 var(--sans);color:#aab0cc}
</style></head><body><div class="sc${c.kind ? ` sc-${c.kind}` : ""}"><div class="sc-top"><div class="sc-brand">${mark}FrankenChemistry</div><span class="sc-url">frankenchemistry.com</span></div><div class="sc-left"><p class="sc-kick${c.kick.length > 36 ? " long" : ""}"><i></i><span>${escape(c.kick)}</span></p>${
  c.num ? `<p class="sc-num${c.num.length > 4 ? " long" : ""}">${escape(c.num)}</p>` : ""
}<h1>${title(c.title)}</h1>${c.sub ? `<p class="sc-sub">${escape(c.sub)}</p>` : ""}${c.chips?.length ? `<p class="sc-chips">${c.chips.map((x) => `<span>${x}</span>`).join("")}</p>` : ""}${c.foot ?? ""}</div>${c.art ? `<div class="sc-right">${c.art}</div>` : ""}</div></body></html>`;

const tone: Record<string, string> = { held: "#5fd38d", mixed: "#fbbf24", missed: "#fb7185", reversed: "#c4a7ff", open: "#7cc4ff" };
const list: Card[] = [];
const n = (v: number) => v.toLocaleString("en-US");
const chip = (v: number, one: string, many = `${one}s`) => `<b>${n(v)}</b> ${v === 1 ? one : many}`;
/** The plan opens and sometimes closes a paragraph with its kind (FACT., DESIGN. and so on); a card does not need it. */
const MARKER = "(?:FACT|DESIGN|HYPOTHESIS|TARGET|DERIVATION)";
// The plan starts sentences with lowercase units and names (pphp, fchem-admit) on purpose, so the case is kept.
const summary = (t: string) => t.replace(new RegExp(`^${MARKER}[.,]\\s+`), "").replace(new RegExp(`\\s+${MARKER}\\.$`), "");

/* ---------- Home ---------- */
const r = homeReceipts();
const home: Card = {
  name: "home",
  kind: "home",
  kick: "Virtual chemistry lab · Pure Rust",
  title: "Every number in the lab, with its *receipts.*",
  foot: `<div class="hc-stats">${r.stats
    .slice(0, 4)
    .map(([v, label]) => `<p><b>${escape(v)}</b><span>${escape(label)}</span></p>`)
    .join("")}</div>`,
  art: "",
  wide: 640,
};
home.key = JSON.stringify(r);
home.art = homeArt(r, "");
list.push(home);

/* ---------- The lab notebook ---------- */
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
  chips: ["Forecast records", "Controls", "Misses kept"].map(escape),
  tone: "#2dd4bf",
});
type Chart = (typeof cards)[number]["charts"][number];
/** About how many rows a chart takes when drawn, less a little for a threshold, which shows the test at a glance. */
const rows = (x: Chart) =>
  (x.kind === "bars" ? x.items.length : x.kind === "tally" ? x.items.length * 1.4 + 1 : x.kind === "grouped" ? x.categories.length * (1 + x.series.length * 0.6) : 7) -
  ("threshold" in x && x.threshold ? 2 : 0);
/** The study's chart that reads best at card size, drawn as the study page draws it; the first one on a tie. */
const chartOf = (c: (typeof cards)[number]) => c.charts.reduce<Chart | undefined>((a, x) => (!a || rows(x) < rows(a) ? x : a), undefined);
for (const c of cards) {
  const ch = chartOf(c);
  list.push({
    name: `notebook-${c.slug}`,
    kind: "study",
    kick: `Lab notebook · ${GROUPS.find((g) => g[0] === c.group)![1]}`,
    title: c.title,
    sub: c.question,
    art: `<div class="sc-panel"><p class="st-vd"><i></i>${escape(VERDICTS[c.verdict][0])}</p><p class="sc-big" style="font-size:${c.headline.value.length <= 12 ? 46 : c.headline.value.length <= 16 ? 40 : 34}px">${escape(c.headline.value)}</p><p class="sc-lab">${escape(c.headline.label)}</p>${
      ch
        ? `<div class="st-chart"><div class="st-fit" data-fit>${chart(ch, 0)}</div></div>`
        : `<div class="sc-rows">${c.numbers
            .slice(0, 2)
            .map((x) => `<p><i style="background:var(--tone)"></i><span>${escape(x.value)} · ${escape(x.label)}</span></p>`)
            .join("")}</div>`
    }</div>`,
    chips: c.tags.slice(0, 3).map(escape),
    tone: tone[c.verdict],
    wide: 470,
  });
}

/* ---------- Uses ---------- */
{
  const u = usesData();
  const pick = ["Foam blowing", "Haber-Bosch ammonia", "Dichromate titration"].map((name) => u.reactions.find((x) => x.name === name)!);
  const side = (species: string[], coef: string[]) =>
    species.map((x, i) => `${coef[i] === "1" ? "" : `<b style="color:#9ef0c8">${coef[i]}</b>`}${fhtml(x)}`).join(" + ");
  const tdi = u.molecules.find((m) => m.name.startsWith("TDI"))!;
  list.push({
    name: "uses",
    kick: "Uses · computed by the Rust engine",
    title: "What it does for *your lab.*",
    sub: `${u.reactions.length} reactions balanced, ${u.molecules.length} molecules identified and ${u.catches.length} mistakes brought to light.`,
    art: `<div class="sc-panel"><div style="display:grid;place-items:center;height:150px;margin:-6px 0 10px">${tdi.svg.replace('class="skel"', 'class="skel" style="max-height:150px;width:auto"')}</div><div class="sc-rows">${pick
      .map((x) => `<p style="font:500 16px/1.3 var(--mono)"><i style="background:var(--tone)"></i><span>${side(x.left, x.coef)} → ${side(x.right, x.coef.slice(x.left.length))}</span></p>`)
      .join("")}</div></div><style>.skel .bonds line{stroke:#d5dbf0;stroke-width:1.8;stroke-linecap:round}.skel text{font-family:var(--sans);font-weight:650;text-anchor:middle}.sc-rows sub{font-size:.7em;vertical-align:-.25em;line-height:0}.sc-rows sup{font-size:.7em;vertical-align:.45em;line-height:0}</style>`,
    chips: ["Balanced with certificates", "MoleculeIds", "Typed refusals"].map(escape),
    tone: "#fbbf24",
    wide: 520,
  });
}

/* ---------- The plan ---------- */
const words = entries.reduce((a, e) => a + e.words, 0);
const tables = entries.reduce((a, e) => a + e.tables, 0);
const map = planMap();
const parts = [...new Map(map.map((e) => [e.group, e.tone])).entries()];
const planPanel = `<div class="sc-panel"><div class="pmap">${map
  .map((e) => `<i style="--k:${e.tone};flex:${Math.max(1, Math.round(e.words / 100))} 1 ${Math.max(6, Math.round(e.words / 260))}px">${e.words > 5000 ? escape(e.label.replace(/^Appendix /, "")) : ""}</i>`)
  .join("")}</div><div class="pkey">${parts.map(([g, k]) => `<span style="--k:${k}">${escape(g.replace(/^Part (\S+) · .*/, "Part $1"))}</span>`).join("")}</div></div>`;
list.push({
  name: "library",
  kick: "The plan",
  title: `Every section of *the plan.*`,
  sub: "The bets, the gates and the acceptance criteria, readable and searchable section by section.",
  art: planPanel,
  chips: [`${chip(entries.length - 1, "section")} and appendices`, `<b>${n(Math.round(words / 1000))}k</b> words`, chip(tables, "table")],
  tone: "#a8e1ff",
  wide: 470,
});
list.push({
  name: "search",
  kick: "Search",
  title: "Search the plan and *the notebook.*",
  sub: "Every section of the design and every study, searched in your browser.",
  art: `<div class="sc-panel"><p class="sc-search">${icon("search")}supercooling<span class="caret"></span><kbd>/</kbd></p><div class="sc-stats" style="margin-top:22px"><p><b>${entries.length}</b>plan entries</p><p><b>${cards.length}</b>studies</p></div></div>`,
  chips: ["Runs in your browser", "Press / on any page"].map(escape),
  tone: "#7cc4ff",
});
for (const e of entries) {
  const fig = planFigure(e);
  const top = Math.min(...e.sub.map((x) => x.level));
  const subs = e.sub.filter((x) => x.level === top).slice(0, 7);
  const headings = `<div class="sc-subs">${subs
    .map((x) => `<p><em>${escape(x.title.match(/^[\dA-Z]+(?:\.\d+)+/)?.[0] ?? "§")}</em><span>${escape(x.title.replace(/^[\dA-Z]+(?:\.\d+)+\s*/, ""))}</span></p>`)
    .join("")}</div>`;
  const what = fig.kind === "code" ? (fig.html.match(/data-lang="([^"]+)"/)?.[1] ?? "listing") : fig.kind === "headings" ? "contents" : fig.kind;
  const art =
    e.id === "introduction"
      ? planPanel
      : fig.kind === "headings" && !subs.length
      ? ""
      : `<div class="win"><p class="win-bar"><i></i><i></i><i></i><span>${escape(fig.under || e.title)}</span><em>${escape(what)}</em></p><div class="win-body">${
          fig.kind === "headings" ? headings : `<div class="prose">${fig.html}</div>`
        }</div></div>`;
  list.push({
    name: e.id,
    kind: "plan",
    kick: `The plan · ${partName(e.group)}`,
    num: e.label,
    title: e.title,
    sub: art ? undefined : summary(e.summary),
    art: art || undefined,
    chips: [chip(e.words, "word"), ...(e.tables ? [chip(e.tables, "table")] : []), ...(e.figures ? [chip(e.figures, "listing")] : []), ...(e.sub.length ? [chip(e.sub.length, "subsection")] : [])].slice(0, 3),
    tone: toneOf(e),
    wide: 520,
  });
}

/* ---------- Render ---------- */
/** A card is redrawn only when its content changes, unless --all. */
const sums = join(dir, ".text.json");
const seen: Record<string, string> = existsSync(sums) ? JSON.parse(readFileSync(sums, "utf8")) : {};
const page: Page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
let drawn = 0;
/** What the FW-69.03 card check saw: each checked card, and how many numbers it checked. */
const checked: { card: string; intervals: number }[] = [];
const started = performance.now();
// The key holds the content, not the template: bump v when the card design changes.
const keyOf = (c: Card) => JSON.stringify({ v: 4, ...c, art: c.key ?? c.art });
const due = (c: Card, suffix: string) =>
  all || Boolean(only) || !existsSync(join(dir, `${c.name}${suffix}.jpg`)) || seen[c.name + suffix] !== keyOf(c);
let photo = "";
for (const c of list) {
  if (only && !only.includes(c.name)) continue;
  if (c.name === "home" && (due(c, "") || due(c, "-wide"))) c.art = homeArt(r, (photo ||= await beaker()));
  for (const [suffix, h] of [
    ["", 630],
    ["-wide", 600],
  ] as const) {
    if (!due(c, suffix)) continue;
    const path = join(dir, `${c.name}${suffix}.jpg`);
    await page.setViewportSize({ width: 1200, height: h });
    // A card holds its numbers to the pages' rule before it is drawn (FW-69.03); the home card has two.
    const doc = html(c, h);
    checked.push({ card: c.name + suffix, intervals: checkCard(doc, c.name + suffix, c.name === "home" ? 2 : 0).intervals });
    await page.setContent(doc, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    // A chart taller than its box is scaled down until it fits, never cut. Widening reflows it, so the scale is searched.
    await page.evaluate(() => {
      for (const box of document.querySelectorAll<HTMLElement>("[data-fit]")) {
        const inner = box.firstElementChild as HTMLElement | null;
        if (!inner) continue;
        const plot = inner.querySelector<HTMLElement>(".xy-plot");
        if (plot) {
          plot.style.aspectRatio = "auto";
          plot.style.height = "0px";
          plot.style.height = `${Math.max(110, box.clientHeight - inner.scrollHeight - 2)}px`;
        }
        const fits = (s: number) => {
          inner.style.width = `${box.clientWidth / s}px`;
          return inner.scrollHeight * s <= box.clientHeight;
        };
        let lo = 0.3;
        let hi = 1;
        if (!fits(1)) {
          for (let i = 0; i < 14; i++) {
            const mid = (lo + hi) / 2;
            if (fits(mid)) lo = mid;
            else hi = mid;
          }
          hi = lo;
        }
        fits(hi);
        inner.style.transform = `scale(${hi})`;
      }
      for (const tile of document.querySelectorAll<HTMLElement>(".pmap i")) if (tile.scrollWidth > tile.clientWidth) tile.textContent = "";
    });
    writeFileSync(path, await page.screenshot({ type: "jpeg", quality: 88 }));
    seen[c.name + suffix] = keyOf(c);
    drawn++;
  }
}
writeFileSync(sums, JSON.stringify(seen, null, 1) + "\n");
console.log(`Drew ${drawn} share cards; ${list.length} pages have one.`);
console.log(`Checked ${checked.reduce((s, c) => s + c.intervals, 0)} displayed numbers on ${checked.length} cards against their exact endpoints.`);
if (process.env.FW69_LOG) logCardCheck(process.env.FW69_LOG);
await browser.close();
server.stop();

/** One §56.0 row for the card check (FW-69.03), appended to `log` only when asked. Its inputs are the checking code and
 * each card it drew. */
function logCardCheck(log: string) {
  const repo = resolve(root, "..");
  const run = (cmd: string[]) => {
    const r = Bun.spawnSync(cmd, { cwd: repo });
    if (r.exitCode !== 0) throw Error(`${cmd.join(" ")}: ${r.stderr.toString()}`);
    return r.stdout.toString();
  };
  const files = [
    "web/src/stills.ts",
    "web/src/share-home.ts",
    "web/src/page-check.ts",
    "web/src/figures/shared.ts",
    ...checked.map((c) => relative(repo, join(dir, `${c.card}.jpg`))),
  ];
  const sums = run(["b3sum", "--num-threads", "1", "--no-names", ...files]).trim().split("\n");
  const ts = new Date().toISOString().replace(/\.\d+Z$/, "Z");
  const row = {
    bead: "BD-001",
    budget: { cores: 1, rss_mib: 2048, wall_s: 600 },
    colour: null,
    crate: null,
    detail: {
      cards: checked,
      command: `FW69_LOG=docs/delivery/FW-69/log.jsonl bun run stills ${process.argv.slice(2).join(" ")}`.trim(),
      exit_code: 0,
      fw_bead: "FW-69.03",
      intervals: checked.reduce((s, c) => s + c.intervals, 0),
      problems: 0,
    },
    elapsed_ms: Math.round(performance.now() - started),
    git_rev: process.env.FCHEM_GIT_REV ?? run(["git", "rev-parse", "HEAD"]).trim(),
    grants: [],
    inputs: Object.fromEntries(files.map((f, i) => [f, `b3:${sums[i]}`])),
    journey: null,
    outcome: "PASS",
    policy: null,
    refusal: null,
    run: `card-check-${ts}`,
    stage: "FW-69.03/card-check",
    ts,
  };
  appendFileSync(resolve(repo, log), JSON.stringify(row) + "\n");
}
