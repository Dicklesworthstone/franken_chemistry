/** The nitrogen scene must be liquid as often as the archived distributions say, at every activity its slider offers. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { rng } from "../figures/lib";
import { draw, liquidShare, reweighted, visits, type Box } from "./boxes";

const folder = join(import.meta.dir, "../../../docs/delivery/BD-554/origin/diagnostics");
const load = (name: string) => JSON.parse(readFileSync(join(folder, name), "utf8"));
const study = load("rounding.json");
const boxes: Box[] = ["crossing.json", "bridge-score.json"].map((name) => {
  const r = load(name);
  return { side: r.length_A, split: r.split_after, at: r.activity_A3_inv, odds: r.unbiased_probability };
});

test("each box is liquid as often as the archived curves say", () => {
  study.activity_A3_inv.forEach((z: number, j: number) => {
    boxes.forEach((b, i) => expect(liquidShare(b, reweighted(b, z))).toBeCloseTo(study.boxes[i].liquid[j], 10));
  });
});

test("counts drawn for the scene follow those odds", () => {
  const random = rng(11);
  for (const b of boxes) {
    const odds = reweighted(b, 704e-6);
    let liquid = 0;
    for (let i = 0; i < 40000; i++) if (draw(random, odds) > b.split) liquid++;
    expect(Math.abs(liquid / 40000 - liquidShare(b, odds))).toBeLessThan(0.012);
  }
});

test("the time a box spends as a liquid stays close to its odds", () => {
  const random = rng(4);
  for (const b of boxes) {
    const odds = reweighted(b, 703e-6);
    const v = visits(random, 0);
    let liquid = 0;
    const frames = 600000;
    for (let i = 0; i < frames; i++) {
      v.step(odds, 0.05);
      if (v.n > b.split) liquid++;
    }
    expect(Math.abs(liquid / frames - liquidShare(b, odds))).toBeLessThan(0.04);
  }
});
