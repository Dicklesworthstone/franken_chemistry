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

test("a row of the M0 exit on its fallback is not told as met", () => {
  expect(metRows("## The nine rows\n| 1 | a | b | CriterionMet | c |\n| 4 | a | b | CriterionNotMet | c |\n\n## Next\n| 5 | a | CriterionMet | c |")).toBe(1);
  const told = readme.replace(/finds \w+ of the nine\n> criteria of plan §37\.5 met\./,
    "finds the nine\n> criteria of plan §37.5 met, structure parsing on its fallback.");
  expect(told).not.toBe(readme);
  expect(readmeStatus(told, registryRows())).toEqual([`the M0 exit record has ${metRows()} of its nine rows met`]);
  expect(readmeStatus(readme, registryRows(), 9)).toHaveLength(1);
});
