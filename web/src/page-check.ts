/**
 * FW-69.02: a page against the engine answers written into it. `check.ts` runs this on every built page and the smoke
 * runs it on the live page after the figures recompute.
 *
 * - Every element with `data-iv` holds only the number it shows, and that number stands for the exact endpoints in
 *   the attribute (`ivProblem`: contains them, and is no wider than rounding them outward).
 * - Every verdict carries the engine's own `ok`, refusal `code` and weighing `match` status, and its badge agrees
 *   with them under the mapping below, written here and not shared with the code that picks the badge.
 * - Every refused verdict is followed by its code.
 *
 * Pages agree with the engine; whether the engine is right is the engine's own evidence.
 */
import { exactOf, ivData, ivProblem } from "./figures/shared";

export type PageReport = { problems: string[]; intervals: number; verdicts: number; refusals: number };

const ENTITIES: Record<string, string> = { amp: "&", lt: "<", gt: ">", quot: '"', "#39": "'" };
const unescape = (s: string) => s.replace(/&(amp|lt|gt|quot|#39);/g, (_, e: string) => ENTITIES[e]!);
/** An attribute's value, "" for a bare attribute, or undefined when the tag lacks it. */
function attr(tag: string, name: string) {
  const m = new RegExp(`\\s${name}(?:="([^"]*)")?(?=[\\s>/]|$)`).exec(tag);
  return m ? unescape(m[1] ?? "") : undefined;
}
const CODE = /^FCHEM-[A-Z0-9]+(?:-[A-Z0-9]+)*$/;

type PuAnswer = { status: number; json: unknown };
type Pu = { code?: string; quantities: Record<string, { lo: string; hi: string }>; receipts: { output: { lo: string; hi: string } }[] };

/** The hero against the engine's answer for the recipe it shows (the caller computes `answer` for that recipe):
 * the status, the refusal code, and the exact endpoints behind the dose, the urethane links, the four receipts,
 * and CO2 and urea, which are half the water equivalents. */
export function heroProblems(html: string, answer: PuAnswer, where = "/"): string[] {
  const problems: string[] = [];
  const fail = (why: string) => problems.push(`${where}: the hero ${why}`);
  const start = html.indexOf('id="fig-hero"');
  if (start < 0) return [`${where}: no hero`];
  const end = html.indexOf("</section>", start);
  if (end < 0) return [`${where}: incomplete hero`];
  const hero = html.slice(start, end);
  const status = /data-status="(\d+)"/.exec(hero)?.[1];
  if (status !== String(answer.status)) fail(`shows status ${status}, the engine answers ${answer.status}`);
  const j = answer.json as Pu;
  if (answer.status !== 0) {
    let code = "", label = "";
    new HTMLRewriter()
      .on("#fig-hero [data-refusal]", { element(el) { if (el.hasAttribute("hidden")) fail("hides its refusal"); } })
      .on("#fig-hero [data-refusal] [data-code]", { text(t) { code += t.text; } })
      .on("#fig-hero .receipts-head .cs.refused", { text(t) { label += t.text; } })
      .on("#fig-hero [data-iv]", { element() { fail("retains a computed interval after refusal"); } })
      .on("#fig-hero .receipts [data-v], #fig-hero [data-n]", {
        text(t) { if (/\d/.test(t.text)) fail("retains a number after refusal"); },
      })
      .transform(html);
    if (code !== j.code) fail(`shows refusal "${code}", the engine refused with ${j.code}`);
    if (label !== "Refused") fail("does not mark its receipts refused");
    return problems;
  }
  // Some receipts repeat a pin or the final dose. A matching value elsewhere
  // cannot establish that the correct quantity appears beside this label.
  const q = (k: string) => ivData([j.quantities[k]!.lo, j.quantities[k]!.hi]);
  const want: [string, string, string][] = [
    ["dose", '[data-n="iso"]', q("required_isocyanate_mass")],
    ["dose pin", '[data-pin="iso"] [data-iv]', q("required_isocyanate_mass")],
    ["urethane links", '[data-pin="urethane"] [data-iv]', q("hydroxyl_equivalents")],
  ];
  j.receipts.forEach((r, i) => {
    want.push([`receipt ${i + 1}`, `[data-r="${i}"] [data-v]`, ivData([r.output.lo, r.output.hi])]);
  });
  const site = new HTMLRewriter();
  const readings = new Map<string, (string | null)[]>();
  const watch = (name: string, selector: string) => {
    const values: (string | null)[] = [];
    readings.set(name, values);
    site.on("#fig-hero " + selector, { element(el) { values.push(el.getAttribute("data-iv")); } });
  };
  for (const [name, selector] of want) watch(name, selector);
  for (const id of ["co2", "urea"]) watch(id, `[data-pin="${id}"] [data-iv]`);
  site.transform(html);
  for (const [name, , iv] of want) {
    const values = readings.get(name)!;
    if (values.length !== 1 || values[0] !== iv) fail(`${name} is not the engine's ${iv}`);
  }
  const [wn, wd] = exactOf(j.quantities.water_equivalents!.lo);
  for (const id of ["co2", "urea"]) {
    const values = readings.get(id)!;
    const iv = values[0];
    if (values.length !== 1 || !iv) {
      fail(`${id} carries no exact value`);
      continue;
    }
    try {
      const [n, d] = exactOf(iv);
      if (n * wd * 2n !== wn * d) fail(`${id} ${iv} is not half the engine's water equivalents ${j.quantities.water_equivalents!.lo}`);
    } catch {
      fail(`${id} has a malformed exact value`);
    }
  }
  return problems;
}

export function checkPage(html: string, where = "page"): PageReport {
  const problems: string[] = [];
  const fail = (why: string) => problems.push(`${where}: ${why}`);
  let intervals = 0;
  let verdicts = 0;
  let refusals = 0;

  for (const m of html.matchAll(/<([a-z]+)((?:\s[^>]*?)?\sdata-iv="[^"]*"[^>]*)>([^<]*)<\/\1>/g)) {
    intervals++;
    const tag = m[2]!;
    const d = Number(attr(tag, "data-iv-d"));
    if (!Number.isInteger(d) || d < 0 || d > 12) {
      fail(`data-iv-d is "${attr(tag, "data-iv-d")}"`);
      continue;
    }
    const why = ivProblem(unescape(m[3]!), attr(tag, "data-iv")!, d, attr(tag, "data-iv-trim") !== undefined);
    if (why) fail(why);
  }
  const tagged = html.match(/\sdata-iv="/g)?.length ?? 0;
  if (tagged !== intervals) fail(`${tagged - intervals} data-iv element(s) hold markup instead of the number they stand for`);

  const opens = [...html.matchAll(/<div class="mol-verdict[^"]*"([^>]*)>/g)];
  opens.forEach((m, i) => {
    verdicts++;
    const tag = m[1]!;
    const at = m.index! + m[0].length;
    const chip = /^\s*<span class="cs ([a-z]+)"[^>]*>([^<]*)/.exec(html.slice(at, at + 400));
    const ok = attr(tag, "data-ok");
    if (ok === undefined) return fail(`a verdict carries no engine status ("${chip?.[2] ?? ""}")`);
    if (!chip) return fail("a verdict has no badge");
    const [, cls, text] = chip;
    if (ok === "0") {
      refusals++;
      const code = attr(tag, "data-code") ?? "";
      if (!CODE.test(code)) return fail(`a refused verdict carries code "${code}"`);
      if (cls !== "refused") return fail(`the engine refused (${code}) but the badge reads "${text}" (${cls})`);
      const next = opens[i + 1]?.index ?? html.length;
      const shown = /<code class="rc">([^<]*)<\/code>/.exec(html.slice(at, next));
      if (shown?.[1] !== code) return fail(`refusal ${code} is shown as "${shown?.[1] ?? "nothing"}"`);
      return;
    }
    if (ok !== "1") return fail(`data-ok is "${ok}"`);
    const match = attr(tag, "data-match");
    if (match !== undefined) {
      // A weighing the engine could not explain with one calibration is flagged; only "compatible" reads Consistent.
      const want = match === "compatible" ? "verified" : "refused";
      if (cls !== want) fail(`the engine's weighing match is "${match}" but the badge reads "${text}" (${cls})`);
      return;
    }
    if (cls !== "verified" && cls !== "computed") fail(`the engine answered but the badge reads "${text}" (${cls})`);
  });

  for (const m of html.matchAll(/<section[^>]*\sdata-status="([^"]*)"[^>]*>/g)) {
    const status = m[1]!;
    if (!/^\d+$/.test(status)) fail(`data-status is "${status}"`);
    else if (status !== "0") {
      const end = html.indexOf("</section>", m.index!);
      const code = /data-code[^>]*>([^<]*)</.exec(html.slice(m.index!, end < 0 ? undefined : end))?.[1] ?? "";
      if (!CODE.test(code)) fail(`status ${status} shows refusal code "${code}"`);
      else refusals++;
    }
  }
  return { problems, intervals, verdicts, refusals };
}
