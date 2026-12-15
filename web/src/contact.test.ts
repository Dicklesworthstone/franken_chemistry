import { expect, test } from "bun:test";
import { checkContactChart, contactDecision, contactLimit, nulls } from "./contact";
import { cards, readNotebookRecord, study } from "./notebook";
import { keep } from "./html";

const original = () => JSON.parse(readNotebookRecord("contact/robot.json").toString()).scores;

test("the published contact chart and table include the metal and perfect-contact controls", () => {
  const html = keep(study(cards.find(c => c.slug === "contact")!));
  checkContactChart(html);
  for (const value of ["<b>4.085</b>", "<td>6.419</td>", "Metal response for all materials"])
    expect(() => checkContactChart(html.replace(value, "0.001"))).toThrow("differs");
});

test("the contact study displays every forecast on the correct set of trials", () => {
  const scores = original();
  expect(contactDecision(scores)).toEqual({ passed: true, total: 240 });
  const html = nulls();
  for (const name of ["all", "M", "W", "CW"]) {
    const view = html.split(`data-condition="${name}"`)[1]!.split("data-condition=")[0]!;
    for (const m of ["primary", "nominal", "rough", "unchanged", "ideal", "metal"]) {
      expect(view.split(`data-method="${m}"`)[1]!.split("</p>")[0]).toContain(scores[name][m].mae.toFixed(3) + " K");
    }
  }
});

test("a passing pooled mean cannot conceal a wood transfer failure or an ignored foil", () => {
  for (const foil of ["unchanged", "metal"]) {
    const scores = original();
    scores.W[foil].mae = 0.1;
    scores.all[foil].mae = (60 * scores.M[foil].mae + 9 + 90 * scores.CW[foil].mae) / 240;
    expect(scores.all.primary.mae).toBeLessThan(0.5);
    expect(() => contactDecision(scores)).toThrow("disagrees with archive for W");
    scores.W.passes = false;
    expect(contactDecision(scores).passed).toBe(false);
  }
});

test("the absolute threshold and relative thresholds use unrounded values", () => {
  const scores = original();
  expect(contactLimit("M", scores.M)).toBe(0.5);
  expect(contactLimit("CW", scores.CW)).toBe(0.5);
  expect(contactLimit("W", scores.W)).toBeCloseTo(0.220833567233957, 12);
  for (const extra of [0, 1e-12]) {
    scores.W.primary.mae = contactLimit("W", scores.W) + extra;
    scores.all.primary.mae = (2 * scores.M.primary.mae + 3 * scores.W.primary.mae + 3 * scores.CW.primary.mae) / 8;
    scores.W.passes = extra === 0;
    expect(contactDecision(scores).passed).toBe(extra === 0);
  }
});

test("contact controls refuse a changed denominator, unweighted pool or missing comparison", () => {
  const counts = original();
  counts.W.ideal.n = 89;
  expect(() => contactDecision(counts)).toThrow("W/ideal");
  const pooled = original();
  pooled.all.primary.mae = (pooled.M.primary.mae + pooled.W.primary.mae + pooled.CW.primary.mae) / 3;
  expect(() => contactDecision(pooled)).toThrow("pooled score");
  const missing = original();
  delete missing.CW.metal;
  expect(() => contactDecision(missing)).toThrow("forecasts");
});
