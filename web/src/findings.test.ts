/** The findings are written by hand around archived numbers. These checks go back to the raw records. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { findings, progress, research } from "./findings";
import { cards, readNotebookRecord } from "./notebook";
import { verdict } from "./scenes/coat-view";

const record = (name: string) => JSON.parse(readFileSync(join(import.meta.dir, "../../docs/lab-notebook/coating-mechanics", name), "utf8"));

/** The rows of one column of the scoreboard, as printed. */
function column(tone: "yes" | "no") {
  const rows: { what: string; result: string; limit: string }[] = [];
  let stated = "";
  const at = `.tallies [data-tone=${tone}]`;
  new HTMLRewriter()
    .on(`${at} h3 b`, { text: (t) => void (stated += t.text) })
    .on(`${at} li`, { element: () => void rows.push({ what: "", result: "", limit: "" }) })
    .on(`${at} li span`, { text: (t) => void (rows.at(-1)!.what += t.text) })
    .on(`${at} li b`, { text: (t) => void (rows.at(-1)!.result += t.text) })
    .on(`${at} li small`, { text: (t) => void (rows.at(-1)!.limit += t.text) })
    .transform(progress());
  return { stated: Number(stated), rows };
}

/** Whether a result meets its printed limit, or undefined when the study's own verdict is all the row prints. */
function meets(result: string, limit: string) {
  const needed = limit.match(/^needed (\d+)%/);
  const share = result.match(/^(\d+) of (\d+)/);
  if (needed && share) return (100 * Number(share[1])) / Number(share[2]) >= Number(needed[1]);
  const most = limit.match(/^limit ([\d.]+)/);
  if (most) return parseFloat(result) <= Number(most[1]);
}

test("every forecast sits on the side of the scoreboard that its own numbers put it on", () => {
  let checked = 0;
  for (const [tone, side] of [["yes", true], ["no", false]] as const) {
    const { stated, rows } = column(tone);
    expect(rows.length).toBe(stated);
    for (const row of rows) {
      const answer = meets(row.result, row.limit);
      if (answer === undefined) continue;
      expect([row.what, answer]).toEqual([row.what, side]);
      checked++;
    }
  }
  expect(checked).toBe(8);
});

test("the coating scene plays the archived run that kept the most and joined up again", () => {
  const two = 5;
  const runs = record("rest.json").filter((r: any) => r.model === "layered" && r.r === 0.474 && r.days === 1 && r.n === 6 && r.step === 24);
  const joined = runs.filter((r: any) => r.hit[two]);
  expect([runs.length, joined.length, joined[0].rest[two]]).toEqual([20, 13, 7200]);
  const most = Math.max(...joined.map((r: any) => r.share[two]));
  const drawn = JSON.parse(research().match(/data-coat='([^']+)'/)![1]!);
  expect(drawn[0]).toEqual({ at: -1, kept: 1, skin: true });
  expect(drawn.length).toBe(9);
  const same = joined.filter((r: any) => r.share.every((v: number, i: number) => Math.abs(v - drawn[i + 1].kept) < 1e-6 && r.restore[i] === drawn[i + 1].skin && r.rest[i] === drawn[i + 1].at));
  expect(same.some((r: any) => r.share[two] === most)).toBe(true);
  // The page says the skin comes apart and is whole again within half an hour.
  expect(drawn.slice(1).map((d: any) => d.skin)).toEqual([false, false, false, true, true, true, true, true]);
  expect(verdict(drawn[1]).tone).not.toBe(verdict(drawn[6]).tone);
});

test("no layered design in either archived screen kept a tenth and got back half", () => {
  for (const [file, designs] of [["redistribute.json", 144], ["warm.json", 192]] as const) {
    const layered = record(file).filter((r: any) => r.model === "layered");
    expect(layered.length).toBe(designs);
    for (const r of layered) {
      const [body, skin] = [r.body_share, r.skin_share].map((v) => [v].flat() as number[]);
      expect(body!.length).toBe(skin!.length);
      expect(body!.some((v, i) => v >= 0.1 && skin![i]! >= 0.5)).toBe(false);
    }
  }
});

test("every tile opens its own study and carries that study's verdict", () => {
  const html = findings();
  const links = [...html.matchAll(/href="\/notebook\/([a-z-]+)\/"[\s\S]*?class="chip ([a-z]+)"/g)];
  expect(links.length).toBe(5);
  for (const [, slug, shown] of links) expect([slug, shown!]).toEqual([slug, cards.find((c) => c.slug === slug)!.verdict]);
  expect(html).toContain(`holds ${cards.length} studies`);
});

test("the pooled liquidus row matches cold-scores.json and surfaces the 19/26 and 5/5 split", () => {
  const { "alkane/last_K": alk, "ester/last_K": est, "fresh/last_K": fresh } =
    JSON.parse(readNotebookRecord("thermal-memory/extension/cold-scores.json").toString()).summary;
  expect([alk.card.within + est.card.within, alk.n + est.n]).toEqual([fresh.card.within, fresh.n]);
  expect([alk.passed, est.passed, fresh.passed]).toEqual([false, true, true]);
  const tally = cards.find((c) => c.slug === "thermal-memory-extension")!.charts[0]!;
  expect(tally.kind === "tally" && tally.items.slice(0, 2).map((i) => [i.label.split(" with ")[0]!.toLowerCase(), i.hit, i.total]))
    .toEqual([["octadecane", alk.card.within, alk.n], ["butyl stearate", est.card.within, est.n]]);
  const row = column("yes").rows.find((r) => r.result.startsWith(`${fresh.card.within} of ${fresh.n}`))!;
  expect(row.what).toBe("Liquidus temperatures with pure-component data held back");
  expect(row.limit).toBe(`needed 75% overall (${alk.card.within}/${alk.n} octadecane, ${est.card.within}/${est.n} butyl stearate)`);
  expect(meets(row.result, row.limit)).toBe(true);
  expect(meets(`${alk.card.within} of ${alk.n} within 3 K`, row.limit)).toBe(false);
});
