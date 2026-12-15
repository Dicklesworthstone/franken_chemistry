/**
 * What a plan page's share card shows beside its title: a piece of the page itself, rendered by the reader's own
 * renderer. A typed listing (Rust, TOML or JSON) that reads at card size comes first, then the first table, then any
 * listing, then the first list; a page of prose shows its first paragraphs.
 */
import { entries, groups, render, type Entry } from "./plan";

/** One colour per part of the plan, in order along the site's gradient, so neighbouring parts look different. */
const TONES = ["#a8e1ff", "#8b9cff","#5cc8ff", "#6ee7b7", "#bef264", "#fbbf24", "#ff8f70", "#fb7185", "#f0abfc", "#c4a7ff", "#7cc4ff", "#2dd4bf"];
export const toneOf = (e: Entry) => TONES[groups.indexOf(e.group) % TONES.length]!;
/** A part's name without the subsystem's codename: "Part II · The epistemic core (assayer)" → "Part II · The epistemic core". */
export const partName = (group: string) => group.replace(/\s*\([^()]*\)$/, "");

type Token = Entry["body"][number];
const text = (t: Token | undefined) => (t?.children ?? []).map((c) => (c.type === "text" || c.type === "code_inline" ? c.content : "")).join("");
const lang = (t: Token) => (t.info ?? "").trim().split(/\s+/)[0] ?? "";
const isListing = (t: Token) => t.type === "fence" || t.type === "code_block";
/** A card is narrower than the page, so the padding that lines comments up in a column is closed up. Only spaces change. */
const tidy = (code: string) =>
  code
    .split("\n")
    .map((l) => l.replace(/^(\s*\S.*?)\s{3,}(\/\/.*)$/, "$1  $2").replace(/^\s{12,}(\/\/.*)$/, "      $1"))
    .join("\n");
/** A listing that fills a card's window: eight lines or more, most of them starting within the window's width. */
const readable = (t: Token) => {
  const lines = tidy(t.content)
    .split("\n")
    .filter((l) => l.trim());
  return lines.length >= 8 && lines.filter((l) => l.search(/\S/) < 30).length >= lines.length * 0.8;
};

export interface PlanFigure {
  kind: "code" | "table" | "list" | "text" | "headings";
  /** The figure as the reader page renders it. */
  html: string;
  /** The heading it sits under, such as "38.0 Summary". */
  under: string;
}

export function planFigure(e: Entry): PlanFigure {
  const body = e.body;
  const typed = body.findIndex((t) => isListing(t) && /^(rust|toml|json)$/.test(lang(t)) && readable(t));
  const table = body.findIndex((t) => t.type === "table_open");
  const listing = body.findIndex(isListing);
  const list = body.findIndex((t) => (t.type === "bullet_list_open" || t.type === "ordered_list_open") && t.level === 0);
  const at = [typed, table, listing, list].find((i) => i >= 0) ?? -1;
  if (at < 0) {
    // Prose only: its first paragraphs that open in bold, such as "E.1 Flory–Stockmayer gel point.", else its first ones.
    const paragraphs = body.flatMap((t, i) => (t.type === "paragraph_open" && t.level === 0 ? [i] : []));
    const lead = paragraphs.filter((i) => body[i + 1]?.children?.find((c) => c.type !== "text" || c.content)?.type === "strong_open");
    const from = (lead.length ? lead : paragraphs).slice(0, 3);
    if (!from.length) return { kind: "headings", html: "", under: "" };
    const html = from.map((i) => render({ ...e, body: body.slice(i, i + 3) }).html).join("");
    return { kind: "text", html, under: e.title };
  }
  const open = body[at]!;
  const close = open.type.replace(/_open$/, "_close");
  const end = open.type.endsWith("_open") ? body.findIndex((t, i) => i > at && t.type === close && t.level === open.level) : at;
  const slice = body.slice(at, end + 1);
  if (isListing(open)) slice[0] = Object.assign(Object.create(Object.getPrototypeOf(open)), open, { content: tidy(open.content) });
  let under = "";
  for (let i = at; i >= 0; i--)
    if (body[i]!.type === "heading_open") {
      under = text(body[i + 1]);
      break;
    }
  const kind = isListing(open) ? "code" : open.type === "table_open" ? "table" : "list";
  return { kind, html: render({ ...e, body: slice }).html, under };
}

/** Every entry of the plan, by its length in words, for the library card's map. */
export const planMap = () => entries.map((e) => ({ id: e.id, label: e.label, words: e.words, tone: toneOf(e), group: e.group }));
