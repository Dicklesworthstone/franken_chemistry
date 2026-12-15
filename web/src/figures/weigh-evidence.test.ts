import { expect, test } from "bun:test";
import { recipeToml, rustAtBuild, weighingToml } from "../facts";
import { weighingStrip, weighHtml, weighText, weighView } from "./shared";
import { explanation } from "./weigh-evidence";
import type { CommandConflict } from "./engine";

const module = rustAtBuild();
function report(mg: number): Record<string, any> {
  const result = module.weighed(weighText(recipeToml, weighingToml, mg));
  expect(result.status).toBe(0);
  return result.json;
}

// Independently written fixtures for the wire format. The page's production certificate
// check also runs on the final WASM bytes in src/wasm.ts before the module is installed.
function certificate(mg: 50 | 61 | 78): CommandConflict {
  const catalyst = { slot: "catalyst", mass_g: "1/20", reading_g: "1/20" };
  const water = { slot: "water", mass_g: "3/50", reading_g: mg === 50 ? "1/20" : mg === 61 ? "61/1000" : "39/500" };
  if (mg === 50) return { kind: "parallel", slots: ["water", "catalyst"], lower: water, upper: catalyst };
  const lower = mg === 61 ? catalyst : { slot: null, mass_g: "-1/100", reading_g: "0" };
  return {
    kind: "crossing", slots: mg === 61 ? ["catalyst", "water"] : ["water"],
    floor: { source: "calibration", scale: "99/100" },
    ceiling: { source: "pair", lower, upper: water, scale: mg === 61 ? "10/11" : "35/39" },
  };
}

test("the real engine reproduces the entire strip including the two individual-fit boundaries", () => {
  const outcomes = weighingStrip(module, recipeToml, weighingToml, false);
  expect(outcomes).toEqual([
    ...Array(5).fill("alone"), ...Array(10).fill("joint"), "ok", ...Array(10).fill("joint"), ...Array(10).fill("alone"),
  ]);
  if ("conflict" in report(61).command_match)
    expect(weighingStrip(module, recipeToml, weighingToml, true)).toEqual(outcomes);
  else expect(() => weighingStrip(module, recipeToml, weighingToml, true)).toThrow("Missing engine conflict");
});

test("conflict provenance is explicit and malformed evidence never falls back to geometry", () => {
  for (const mg of [50, 61, 78] as const) {
    const j = report(mg);
    const { conflict: _, ...legacy } = j.command_match;
    const old = { ...j, command_match: legacy };
    expect(explanation(old)?.conflict).toEqual(certificate(mg));
    expect(weighHtml(old, mg)).toContain("Geometry from the readings");
    expect(() => explanation(old, true)).toThrow("Missing engine conflict");
    j.command_match.conflict = certificate(mg);
    const view = weighView(j, mg);
    expect(view.cited).toEqual(certificate(mg).slots);
    expect(view.html).toContain("Engine certificate");
    expect(view.html).not.toContain("Geometry from the readings");
    j.command_match.conflict = null;
    expect(() => weighView(j, mg)).toThrow();
  }
});

test("foreign evidence, incorrect projections and swapped, reversed or barely altered bounds are rejected", () => {
  const j = report(61);
  j.command_match.conflict = certificate(61);
  expect(explanation(j, true)?.source).toBe("engine");
  for (const change of [
    (cm: any) => { cm.conflict.slots.reverse(); },
    (cm: any) => { cm.conflict.slots.pop(); },
    (cm: any) => { cm.conflict.ceiling.lower.slot = "water"; },
    (cm: any) => { cm.conflict.ceiling.upper.reading_g = "3/50"; },
    (cm: any) => { cm.conflict.ceiling.scale = "100000000000000000001/110000000000000000000"; },
    (cm: any) => { const c = cm.conflict; [c.floor, c.ceiling] = [c.ceiling, c.floor]; },
    (cm: any) => { cm.conflict.floor.scale = "1"; },
    (cm: any) => { cm.conflict = certificate(78); },
    (cm: any) => { cm.projections[0].contains_programmed = false; },
    (cm: any) => { cm.projections[0].corrected.lo = "1/20"; },
    (cm: any) => { cm.projections[1] = cm.projections[0]; },
    (cm: any) => { cm.all_slots_individually_compatible = false; },
    (cm: any) => { cm.status = "unknown"; },
  ]) {
    const other = structuredClone(j);
    change(other.command_match);
    expect(() => weighView(other, 61)).toThrow();
  }
  const parallel = report(50);
  parallel.command_match.conflict = certificate(50);
  parallel.command_match.conflict.lower.reading_g = "51/1000";
  expect(() => explanation(parallel)).toThrow();
  const single = report(78);
  single.command_match.conflict = certificate(78);
  single.command_match.conflict.ceiling.lower.mass_g = "1/100";
  expect(() => explanation(single)).toThrow();
});

test("a valid witness belongs only to its actual reading and scale range", () => {
  const j = report(60);
  expect(weighView(j, 60).cited).toEqual([]);
  expect(() => weighView(j, 61)).toThrow("does not match the slider");
  const cm = j.command_match;
  cm.feasible_scale.hi = "1001/1000";
  expect(() => weighHtml(j, 60)).toThrow();
  cm.feasible_scale.hi = "1";
  cm.witness.offset_g = "1/100000000000000000000";
  expect(() => weighHtml(j, 60)).toThrow();
  cm.witness.offset_g = "0";
  cm.witness.indicated_g.water = "61/1000";
  expect(() => weighHtml(j, 60)).toThrow();
});

test("two slot pairs can exclude every calibration even if neither bound comes from the scale limits", () => {
  const a = { slot: "a", reading_g: "4", mass_g: "7" };
  const b = { slot: "b", reading_g: "2", mass_g: "3" };
  const zero = { slot: null, reading_g: "0", mass_g: "0" };
  const conflict = {
    kind: "crossing", slots: ["a", "b"],
    floor: { source: "pair", lower: a, upper: b, scale: "2" },
    ceiling: { source: "pair", lower: zero, upper: b, scale: "3/2" },
  } satisfies CommandConflict;
  const record = {
    ok: true, calibration: { scale: { lo: "1/2", hi: "2" }, offset: { lo: "0", hi: "2" } },
    slots: [a, b].map((l) => ({ slot: l.slot, programmed_g: l.mass_g, indicated: { lo: l.reading_g, hi: l.reading_g } })),
    command_match: {
      status: "incompatible", conflict, witness: null, feasible_scale: null, all_slots_individually_compatible: true,
      projections: [
        { slot: "a", corrected: { lo: "2", hi: "10" }, contains_programmed: true },
        { slot: "b", corrected: { lo: "1", hi: "6" }, contains_programmed: true },
      ],
    },
  };
  expect(explanation(record, true)?.conflict).toEqual(conflict);
  conflict.floor = { ...conflict.floor, upper: a, lower: b };
  expect(() => explanation(record, true)).toThrow();
});

test("feasible endpoints alone do not certify a complete interval", () => {
  // Zero on a fixes the offset to 1. Thus 6 <= 8 / scale <= 8 on b.
  const record = {
    ok: true, calibration: { scale: { lo: "1", hi: "2" }, offset: { lo: "0", hi: "1" } },
    slots: [
      { slot: "a", programmed_g: "1", indicated: { lo: "0", hi: "0" } },
      { slot: "b", programmed_g: "9", indicated: { lo: "6", hi: "8" } },
    ],
    command_match: {
      status: "compatible", feasible_scale: { lo: "1", hi: "4/3" }, all_slots_individually_compatible: true,
      witness: { scale: "1", offset_g: "1", indicated_g: { a: "0", b: "8" } },
      projections: [
        { slot: "a", corrected: { lo: "0", hi: "1" }, contains_programmed: true },
        { slot: "b", corrected: { lo: "6", hi: "17" }, contains_programmed: true },
      ],
    },
  };
  expect(explanation(record, true)).toBeUndefined();
  const match = record.command_match;
  match.feasible_scale.hi = "1";
  expect(() => explanation(record, true)).toThrow();
  match.feasible_scale = { lo: "4/3", hi: "4/3" };
  match.witness.scale = "4/3";
  match.witness.indicated_g.b = "6";
  expect(() => explanation(record, true)).toThrow();
});
