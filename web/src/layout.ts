import { escape } from "./html";
import { icon } from "./parts";

export { escape };
export const origin = "https://frankenchemistry.com";
/** Where this build is served. Link previews are fetched from here; the canonical address is always `origin`. */
export const host = process.env.SITE_ORIGIN?.replace(/\/$/, "") || origin;
export const repo = "https://github.com/Dicklesworthstone/franken_chemistry";
/** A repository file on GitHub, at main. */
export const blob = (path: string) => `${repo}/blob/main/${path}`;

/** An Erlenmeyer flask. site.js sways its surface and lifts its bubbles as the page scrolls; without scripts it stands still. */
export const mark = `<svg class="mark" viewBox="0 0 42 34" aria-hidden="true"><path class="liquid" d="M14.6 21 C17.6 21 19.9 21 21 21 S24.4 21 27.4 21 L31.3 29.4 Q32.3 31.6 29.9 31.6 H12.1 Q9.7 31.6 10.7 29.4 Z"/><circle class="bubble" cx="18.6" cy="27" r="1.1"/><circle class="bubble" cx="23.4" cy="24.2" r="0.8"/><path class="glass" d="M16.8 2.6h8.4M18.6 3v10.1L9.4 29.2Q8 32.4 11.6 32.4h18.8q3.6 0 2.2-3.2L23.4 13.1V3"/></svg>`;

export interface Shell {
  title: string;
  path: string;
  body: string;
  description?: string;
  /** The middle of the header: the chapters of the home page, or the site's sections. */
  nav?: string;
  dock?: string;
  head?: string;
  solid?: boolean;
  /** The page's share card, with its content hash, and what it shows. */
  share: { src: string; wide?: string; alt: string };
  version: (file: string) => string;
}

const site = (path: string, inMenu = false) =>
  (
  [
    ["/", "Overview"],
    ["/uses/", "Uses"],
    ["/notebook/", "Lab notebook"],
    ["/plan/", "The plan"],
    ["/search/", "Search"],
  ] as [string, string][]
)
    .filter(([to]) => !(inMenu && path === "" && to === "/"))
    .map(
      ([to, label]) =>
        `<a href="${to}"${path === to || (to !== "/" && path.startsWith(to)) ? ' aria-current="page"' : ""}><span class="joint" aria-hidden="true"></span>${label}</a>`,
    )
    .join("");

/** Chrome paints a page while its HTML is still being parsed, so a first frame could show the header over an empty
 *  page (with the browser's own "Details" where the menu goes), and the content a frame later. The page instead
 *  blocks rendering (link rel=expect, blocking=render) until the parser reaches the first element with an id this
 *  many characters into the main content, past the first screen of every page, or else the footer. Text that holds
 *  no elements (scripts, styles, templates, comments) is skipped. */
const FIRST_SCREEN = 6000;
const INERT = /<(script|style|template|textarea|noscript)\b[\s\S]*?<\/\1>|<!--[\s\S]*?-->/gi;
const expect = (body: string) => {
  const tag = /<[a-zA-Z][^>]*?\sid="([A-Za-z][\w.:-]*)"/g;
  tag.lastIndex = FIRST_SCREEN;
  const id = tag.exec(body.replace(INERT, (m) => " ".repeat(m.length)))?.[1] ?? "end";
  return `<link rel="expect" href="#${id}" blocking="render">`;
};

/** The web fonts the first layout needs, preloaded so they arrive with the stylesheet instead of being found during
 *  that layout. Chrome lays out the whole page at once, and a face that arrives after it makes the browser lay out
 *  every line again and redraw the text in the new face. Every page sets mono text on its first screen. A Greek face
 *  is needed when Greek letters appear in rendered prose (Inter) or code (JetBrains Mono); text in scripts,
 *  templates and closed details is not laid out at load. */
const GREEK = /[\u0370-\u03ff]/;
const CODE = /<(pre|code|kbd|samp)\b[\s\S]*?<\/\1>/gi;
const CLOSED = /<details\b(?![^>]*\sopen\b)[^>]*>([\s\S]*?)<\/details>/gi;
const TAG = /<[^>]*>/g;
const fonts = (body: string) => {
  const shown = body.replace(INERT, " ").replace(CLOSED, (_, inner: string) => inner.match(/<summary\b[\s\S]*?<\/summary>/i)?.[0] ?? " ");
  const code = (shown.match(CODE) ?? []).join(" ").replace(TAG, " ");
  const prose = shown.replace(CODE, " ").replace(TAG, " ");
  return ["inter-latin", "mono-latin", GREEK.test(prose) && "inter-greek", GREEK.test(code) && "mono-greek"]
    .filter(Boolean)
    .map((face) => `<link rel="preload" href="/fonts/${face}.woff2" as="font" type="font/woff2" crossorigin>`)
    .join("");
};

export const DESCRIPTION =
  "Explore Rust chemistry calculators in your browser. Check a reaction, a polymer trace or a weighed batch, then compare research forecasts with published results.";

export function pageMetadata(o: Pick<Shell, "title" | "description" | "path" | "share">) {
  const description = o.description ?? DESCRIPTION;
  const full = o.path === "/" ? o.title : `${o.title} · FrankenChemistry`;
  return `<title>${escape(full)}</title><meta name="description" content="${escape(description)}"><link rel="canonical" href="${origin + o.path}"><meta property="og:type" content="website"><meta property="og:site_name" content="FrankenChemistry"><meta property="og:title" content="${escape(full)}"><meta property="og:description" content="${escape(description)}"><meta property="og:url" content="${host + o.path}"><meta property="og:image" content="${host + o.share.src}"><meta property="og:image:type" content="image/jpeg"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="630"><meta property="og:image:alt" content="${escape(o.share.alt)}"><meta name="twitter:card" content="summary_large_image"><meta name="twitter:title" content="${escape(full)}"><meta name="twitter:description" content="${escape(description)}"><meta name="twitter:image" content="${host + (o.share.wide ?? o.share.src)}"><meta name="twitter:image:alt" content="${escape(o.share.alt)}">`;
}

export function shell(o: Shell) {
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"><meta name="theme-color" content="#05050b">${expect(o.body)}${pageMetadata(o)}<link rel="icon" href="/icon.svg" type="image/svg+xml">${fonts(o.body)}<link rel="stylesheet" href="${o.version("/site.css")}">${o.head ?? ""}<script type="module" src="${o.version("/site.js")}"></script></head>
<body class="${[o.solid && "solid", o.dock && "docked"].filter(Boolean).join(" ")}"><a class="skip" href="#main">Skip to content</a><header class="top"><div class="bar"><a href="/" class="brand">${mark}FrankenChemistry</a><nav class="chapters" aria-label="${o.nav ? "Chapters" : "Site"}">${o.nav ?? site(o.path)}</nav><div class="tools"><a class="find" href="/search/" data-palette aria-label="Search the plan and the lab notebook">${icon("search")}<span>Search</span><kbd>/</kbd></a><a class="btn go sm" href="${repo}">GitHub${icon("out")}</a><details class="menu"><summary aria-label="Menu">${icon("menu")}</summary><nav aria-label="Menu">${o.nav ? o.nav + site("", true) : site(o.path, true)}<a class="btn go" href="${repo}">GitHub${icon("out")}</a></nav></details></div></div><span class="progress" aria-hidden="true"><i></i></span></header>
<main id="main">${o.body}</main><footer class="end" id="end"><div class="wrap"><a href="/" class="brand">${mark}FrankenChemistry</a><span>The calculators run Rust in your browser. The lab notebook reports recorded studies.</span><a href="/notebook/">Lab notebook</a><a href="/plan/">The plan</a><a href="/plan.md" download>Markdown</a><a href="${repo}">GitHub</a></div></footer>${o.dock ? `<nav class="dock" aria-label="Quick navigation"><ul>${o.dock}</ul></nav>` : ""}</body></html>`;
}
