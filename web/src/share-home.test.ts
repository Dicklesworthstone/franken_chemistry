/** FW-69.03: the home share card's numbers pass the pages' check, and planted inward rounding fails it. */
import { expect, test } from "bun:test";
import { ivHtml, span } from "./figures/shared";
import { checkCard, homeArt, homeReceipts } from "./share-home";

const r = homeReceipts();
const card = homeArt(r, "");

test("the real home card shows its dose and molar mass as checked intervals", () => {
  const report = checkCard(card, "home", 2);
  expect(report.problems).toEqual([]);
  expect(report.intervals).toBe(2);
});

test("a card whose dose is rounded inward fails", () => {
  const m = /(<span data-iv="[^"]*" data-iv-d="1">)([\d.]+)(–[\d.]+<\/span>)/.exec(card);
  if (!m) throw Error("dose span not found");
  const inward = (Number(m[2]) + 0.1).toFixed(1);
  const planted = card.replace(m[0], `${m[1]}${inward}${m[3]}`);
  expect(() => checkCard(planted, "home", 2)).toThrow(/starts above the exact lower end/);
});

test("rounding doubles near the exact ends can narrow a range, so cards round the exact ends", () => {
  // The exact lower end sits just below 45; its nearest double is 45 itself.
  const lo = "449999999999999999999/10000000000000000000";
  const hi = "4604/100";
  expect(Number(449999999999999999999n) / 1e19).toBe(45);
  const fromDoubles = `<span data-iv="${lo} ${hi}" data-iv-d="1">${span([45, 46.04], 1)}</span>`;
  expect(() => checkCard(fromDoubles, "planted", 1)).toThrow(/starts above the exact lower end/);
  const fromExact = ivHtml([lo, hi], 1);
  expect(fromExact).toContain(">44.9–46.1<");
  expect(checkCard(fromExact, "honest", 1).intervals).toBe(1);
});

test("a card that drops a number's endpoints fails its floor", () => {
  const bare = card.replace(/<span data-iv="[^"]*" data-iv-d="1">([^<]*)<\/span>/, "$1");
  expect(bare).not.toBe(card);
  expect(() => checkCard(bare, "home", 2)).toThrow(/1 checked numbers, expected at least 2/);
});
