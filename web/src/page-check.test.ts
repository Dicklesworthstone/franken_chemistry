/** FW-69.02: the page check passes real figure output and fails each planted disagreement with the engine. */
import { expect, test } from "bun:test";
import { recipeToml, rustAtBuild, weighingToml } from "./facts";
import { admitHtml, admitText, FOAM, foamArgs, ivProblem, moleculeCard, outward, weighHtml, weighText, WEIGH } from "./figures/shared";
import { landingPage } from "./claims";
import { checkPage, heroProblems } from "./page-check";

const e = rustAtBuild();
/** Real figure output: an identity, a refused spelling, an admission, a denied admission and a weighing. */
function honest() {
  const ok = moleculeCard(e.smiles("Cc1ccc(N=C=O)cc1N=C=O").json as Record<string, any>);
  const bad = moleculeCard(e.smiles("C1CC(").json as Record<string, any>);
  const admitted = admitHtml(e.admit(admitText("C9H6N2O2", "honest")).json as Record<string, any>);
  const denied = admitHtml(e.admit(admitText("C9H6N2O2", "wide")).json as Record<string, any>);
  const weighed = weighHtml(e.weighed(weighText(recipeToml, weighingToml, WEIGH.record)).json as Record<string, any>, WEIGH.record);
  return [ok, bad, admitted, denied, weighed].map((h) => `<section>${h}</section>`).join("");
}
const once = (page: string, a: string | RegExp, b: string) => {
  const n = typeof a === "string" ? page.split(a).length - 1 : (page.match(new RegExp(a, "g")) ?? []).length;
  if (n < 1) throw Error(`plant site not found: ${a}`);
  return page.replace(a, b);
};

test("real figure output passes, with every kind of display counted", () => {
  const page = honest();
  const r = checkPage(page, "honest");
  expect(r.problems).toEqual([]);
  // Molar mass, admitted value, five weigh readings and the achieved index: predeclared, so a figure that stops
  // tagging its numbers fails here instead of passing with nothing checked.
  expect(r.intervals).toBeGreaterThanOrEqual(4);
  expect(r.verdicts).toBe(5);
  expect(r.refusals).toBe(2);
});

test("each planted disagreement with the engine fails", () => {
  const page = honest();
  const plants: [name: string, page: string, why: RegExp][] = [
    ["inward range", once(page, /(<span data-iv="8707217995646391[^>]*>)174\.1443/, "$1174.1444"), /starts above/],
    ["stale wider range", once(page, /(<span data-iv="8707217995646391[^>]*>)174\.1443/, "$1174.1400"), /wider than rounding/],
    ["wrong precision", once(page, /(<span data-iv="8707217995646391[^>]*>)174\.1443–174\.1672/, "$1174.14–174.17"), /decimals/],
    ["upgraded badge", once(page, '<span class="cs refused">Refused, not repaired', '<span class="cs verified">Exact identity'), /badge reads/],
    ["upgraded denial", once(page, '<span class="cs refused">Denied', '<span class="cs verified">Verified · admitted'), /badge reads/],
    ["dropped refusal code", once(page, /<code class="rc">FCHEM-[A-Z0-9-]+<\/code>/, '<code class="rc"></code>'), /is shown as/],
    ["untagged verdict", once(page, /<div class="mol-verdict" data-ok="1">/, '<div class="mol-verdict">'), /no engine status/],
    ["flagged weighing shown consistent", once(page, /data-match="compatible"/, 'data-match="incompatible"'), /weighing match/],
    ["markup inside a number", once(page, /(<span data-iv="[^"]*" data-iv-d="4">)/, "$1<b>"), /hold markup/],
  ];
  for (const [name, planted, why] of plants) {
    const r = checkPage(planted, name);
    expect(r.problems.length, name).toBeGreaterThan(0);
    expect(r.problems.join("\n"), name).toMatch(why);
  }
});

test("the rendered hero is the engine's answer, and planted drift from it fails", () => {
  const landing = landingPage();
  const answer = e.pu(foamArgs(FOAM.water, FOAM.index, "tdi"));
  expect(heroProblems(landing, answer)).toEqual([]);
  expect(checkPage(landing, "/").problems).toEqual([]);
  // A different recipe's answer: every engine number on the hero is now stale.
  const other = e.pu(foamArgs(FOAM.water + 1, FOAM.index, "tdi"));
  expect(heroProblems(landing, other).join("\n")).toMatch(/dose is not the engine's[\s\S]*co2 .* is not half/);
  // The hero claiming success while the engine refuses.
  const refused = e.pu(foamArgs(null, FOAM.index, "tdi"));
  expect(refused.status).not.toBe(0);
  expect(heroProblems(landing, refused).join("\n")).toMatch(/shows status 0, the engine answers/);
  // A receipt from somewhere else.
  const iv = /data-r="1".*?data-iv="([^"]*)"/s.exec(landing)![1]!;
  expect(heroProblems(landing.replace(`data-iv="${iv}"`, 'data-iv="1/4 1/2"'), answer).join("\n")).toMatch(/receipt 2 is not/);
});

test("the right answers in the wrong receipt or a missing dose cannot pass by duplication", () => {
  const html = landingPage();
  const answer = e.pu(foamArgs(FOAM.water, FOAM.index, "tdi"));
  const rows = [...html.matchAll(/<span data-v data-iv="[^"]+"[^>]*>[^<]*<\/span>/g)];
  expect(rows).toHaveLength(4);
  const swapped = html.replace(rows[0]![0], "@FIRST@").replace(rows[1]![0], rows[0]![0]).replace("@FIRST@", rows[1]![0]);
  expect(checkPage(swapped).problems).toEqual([]); // Both intervals still round correctly.
  expect(heroProblems(swapped, answer).join("\n")).toMatch(/receipt 1 is not.*\n.*receipt 2 is not/);
  for (const [marker, reason] of [
    ['data-n="iso"', "dose"], ['data-pin="iso"', "dose pin"], ['data-pin="urethane"', "urethane links"],
    ['data-r="0"', "receipt 1"], ['data-r="3"', "receipt 4"],
  ]) {
    expect(heroProblems(once(html, marker!, ""), answer).join("\n")).toContain(reason + " is not");
  }
  expect(heroProblems(once(html, rows[0]![0], rows[0]![0].repeat(2)), answer).join("\n")).toContain("receipt 1");
});

test("a refusal clears the old numbers and computed label and shows the engine code", () => {
  const answer = e.pu(foamArgs(null, FOAM.index, "tdi"));
  const ok = `<section id="fig-hero" data-status="${answer.status}">
    <p data-refusal><code data-code>FCHEM-ID-MISSING-AXIS</code></p>
    <div class="receipts-head"><span class="cs refused">Refused</span></div>
    <ol class="receipts"><li><span data-v>—</span></li></ol></section>`;
  expect(heroProblems(ok, answer)).toEqual([]);
  for (const [changed, reason] of [
    [ok.replace("data-refusal", "data-refusal hidden"), "hides its refusal"],
    [ok.replace("cs refused", "cs computed"), "mark its receipts refused"],
    [ok.replace("MISSING-AXIS", "OTHER"), "engine refused with"],
    [ok.replace("—", "44.1"), "retains a number"],
    [ok.replace("data-v", 'data-v data-iv="1 2"'), "retains a computed interval"],
  ] as const) expect(heroProblems(changed, answer).join("\n")).toContain(reason);
});

test("a hero that refuses must show the refusal code", () => {
  const ok = '<section id="fig-hero" data-status="0"><p data-refusal hidden><code data-code></code></p></section>';
  expect(checkPage(ok).problems).toEqual([]);
  const refused = ok.replace('data-status="0"', 'data-status="2"');
  expect(checkPage(refused).problems.join("\n")).toMatch(/refusal code ""/);
  const shown = refused.replace("<code data-code></code>", "<code data-code>FCHEM-ID-MISSING-AXIS</code>");
  expect(checkPage(shown)).toMatchObject({ problems: [], refusals: 1 });
});

test("ivProblem accepts what outward prints, over random exact intervals", () => {
  // outward is the formatter under test; ivProblem checks it in exact arithmetic without calling it.
  let s = 0x6902;
  const next = () => {
    s ^= s << 13;
    s ^= s >>> 17;
    s ^= s << 5;
    return s >>> 0;
  };
  for (let i = 0; i < 4000; i++) {
    const den = (next() % 9973) + 1;
    const lo = (next() % 2_000_000) - 1_000_000;
    const hi = lo + (next() % 50_000);
    const d = next() % 6;
    const [a, b] = [`${lo}/${den}`, `${hi}/${den}`];
    const text = outward(a, b, d, { group: true });
    expect(ivProblem(text, `${a} ${b}`, d), `${a} ${b} at ${d}: ${text}`).toBeNull();
  }
  expect(ivProblem("0.111", "0.11104", 3)).toBeNull();
  expect(ivProblem("0.112", "0.11104", 3)).toMatch(/not 0.11104 rounded/);
  expect(ivProblem("n/a", "1 2", 1)).toMatch(/not a number/);
  expect(ivProblem("1.0", "x", 1)).toMatch(/endpoints/);
});
