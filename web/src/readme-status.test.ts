import { expect, test } from "bun:test";
import { read } from "./claims";
import { metRows, readmeStatus, registryRows } from "./readme-status";

const readme = read("README.md").toString();

test("the README's status words follow the claim registry", () => {
  expect(readmeStatus(readme, registryRows())).toEqual([]);
});

test("a rank word as a maturity level fails", () => {
  expect(readmeStatus(readme + "\nThe film reached L3-RANK and then L4-COUPON.", registryRows())).toEqual([
    "L3-RANK is no maturity level (DR-X2-10)", "L4-COUPON is no maturity level (DR-X2-10)"]);
});

test("a definition without one of its seven items fails", () => {
  const items = readme.slice(readme.indexOf("only when all seven items")).match(/^[1-7]\. .*$/gm)!.slice(0, 7);
  expect(items.map(item => readmeStatus(readme.replace(item, ""), registryRows()))).toEqual(
    Array(7).fill(["the seven items of plan §0.2 are not all there"]));
});

test("a capability called implemented that the registry does not call so fails", () => {
  expect(readmeStatus(readme.replace("6 are `green`", "7 are `green`"), registryRows())).toHaveLength(1);
  const promoted = registryRows();
  promoted.find(row => row.implementation_status !== "implemented")!.implementation_status = "implemented";
  expect(readmeStatus(readme, promoted)).toHaveLength(1);
});

test("a named capability needs both a green row and its journey receipt", () => {
  const rows = registryRows();
  const check = (claim: string) => readmeStatus(readme + "\n\n" + claim, rows);
  expect(check("The `sol-fraction` capability is *partial*.")).toEqual([]);
  expect(check("The `sol-fraction` capability is not implemented.")).toEqual([]);
  expect(check("The `sol-fraction` capability is *implemented*.")).toEqual(["sol-fraction has no green implementation row"]);
  expect(check("| `structure-identity` | implemented |")).toEqual(["structure-identity needs a journey receipt"]);
  expect(check("The `commanded-isocyanate-index` capability is implemented.")).toEqual([
    "commanded-isocyanate-index needs a journey receipt",
  ]);
  expect(readmeStatus(readme.replace("M0 is partially implemented", "M0 is implemented"), rows)).toHaveLength(1);
  expect(readmeStatus(readme.replace("no older than 14 days", "of any age"), rows)).toHaveLength(1);
});

test("the cited journey must have exercised that row in the last fourteen days", () => {
  const file = "ledger/journeys/J-B-01/7889c5c66c6afdd3daa96f4c948693bcba4eb88f1b4959d8196b15d6799230ed.30adb7000d44.json";
  const known = "ledger/journeys/J-A-01/0574049214ba0aa44f2fbd0db90e9b1b02d991e42829a4777dc00dfe9a515a93.known-answer.30adb7000d44.json";
  const anchor = "ledger/journeys/J-A-01/0574049214ba0aa44f2fbd0db90e9b1b02d991e42829a4777dc00dfe9a515a93.real-anchor.30adb7000d44.json";
  const at = Date.parse("2026-12-26T06:47:00.110Z");
  const knownAt = Date.parse("2026-12-26T06:46:56.119Z");
  const rows = registryRows(), met = metRows();
  const check = (path: string, delta = 0, qoi = "commanded-isocyanate-index", base = at) =>
    readmeStatus(`${readme}\n\n${qoi} is implemented [receipt](${path}).`, rows, met, base + delta);
  expect(check(file)).toEqual([]);
  expect(check(file, 14 * 86_400_000)).toEqual([]);
  expect(check(file, -1)).toHaveLength(1);
  expect(check(file, 14 * 86_400_000 + 1)).toHaveLength(1);
  expect(check(file.replace("30adb7000d44", "000000000000"))).toHaveLength(1);
  expect(check("ledger/journeys/J0-network/")).toHaveLength(1);
  expect(check(file, 0, "pcm-capsule-feed-mass-fraction")).toHaveLength(1);
  // Real J-A-01 (alias J0-touch) known-answer evaluates pcm-capsule-feed-mass-fraction; real-anchor refuses as required.
  expect(check(known, 0, "pcm-capsule-feed-mass-fraction", knownAt)).toEqual([]);
  expect(check(known, 14 * 86_400_000, "pcm-capsule-feed-mass-fraction", knownAt)).toEqual([]);
  expect(check(known, 14 * 86_400_000 + 1, "pcm-capsule-feed-mass-fraction", knownAt)).toHaveLength(1);
  expect(check(known, 0, "latent-budget-j-per-kg-composite", knownAt)).toEqual([
    "latent-budget-j-per-kg-composite has no green implementation row",
  ]);
  expect(check(anchor, 86_400_000, "pcm-capsule-feed-mass-fraction")).toHaveLength(1);
});

test("a sentence combining two claims checks the unlinked second claim", () => {
  const file = "ledger/journeys/J-B-01/7889c5c66c6afdd3daa96f4c948693bcba4eb88f1b4959d8196b15d6799230ed.30adb7000d44.json";
  const at = Date.parse("2026-12-26T06:47:00.110Z");
  const rows = registryRows(), met = metRows();
  const sentence = (text: string) => readmeStatus(`${readme}\n\n${text}`, rows, met, at);
  expect(sentence(`commanded-isocyanate-index and active-hydrogen-equivalents are implemented [receipt](${file}).`)).toEqual([]);
  expect(sentence(`commanded-isocyanate-index and pcm-capsule-feed-mass-fraction are implemented [receipt](${file}).`)).toEqual([
    "pcm-capsule-feed-mass-fraction needs a journey receipt",
  ]);
  expect(sentence(`commanded-isocyanate-index is implemented [receipt](${file}) and pcm-capsule-feed-mass-fraction is implemented.`)).toEqual([
    "pcm-capsule-feed-mass-fraction needs a journey receipt",
  ]);
  expect(sentence(`commanded-isocyanate-index is implemented [receipt](${file}) and sol-fraction is implemented.`)).toEqual([
    "sol-fraction has no green implementation row",
  ]);
});

test("a row of the M0 exit on its fallback is not told as met", () => {
  expect(metRows("## The nine rows\n| 1 | a | b | CriterionMet | c |\n| 4 | a | b | CriterionNotMet | c |\n\n## Next\n| 5 | a | CriterionMet | c |")).toBe(1);
  const told = readme.replace(/\b\w+ of the nine(?=(?:\s|>)+criteria of plan §37\.5)/, "the nine");
  expect(told).not.toBe(readme);
  expect(readmeStatus(told, registryRows())).toEqual([`the M0 exit record has ${metRows()} of its nine rows met`]);
  expect(readmeStatus(readme, registryRows(), 9)).toHaveLength(1);
});
