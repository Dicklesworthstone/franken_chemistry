import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { weighingText } from "./batch-input";
import { calculate, reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import type { Answer } from "./figures/engine";
import { padWeighing } from "./pad-weighing";

const data = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data");
const recipe = resolve(data, "recipes/illustrative-visco-pcm-b.toml");
const doc = resolve(import.meta.dir, "../examples/paired-melt.toml");
const pad = readFileSync(recipe, "utf8");
const record = readFileSync(doc, "utf8");
const possible = record.split("[article]")[0]!.replace('scale = "1"', 'scale = ["0.98", "1.02"]')
  .replace('pmdi = "46.4"', 'pmdi = ["45", "47"]');
const pins = enginePins();
const engine = reviewedEngine(readFileSync(pins.path), pins);

test("a real feed and two usable scans do not imply that the programmed masses fit", () => {
  const { weighing, check, html } = padWeighing(engine, pad, record);
  expect(weighing.line).toBe(calculate(["weighed", recipe, doc]).line);
  expect(check).toBe(calculate(["weighed", recipe, doc, "--check-command"]).line);
  const { command_match, ...original } = JSON.parse(check);
  expect(original).toEqual(weighing.json);
  expect(original.article.latent_capacity.total).toEqual({ lo: "213840/101", hi: "24543/10", unit: "J/article" });
  expect(command_match).toMatchObject({ status: "incompatible", conflict: { kind: "crossing", slots: ["pmdi"] } });
  const slot = original.slots.find((s: { slot: string }) => s.slot === "pmdi");
  // The recipe doses 1434706003860957/31374455730100 pphp. Convert to the 165 g batch.
  const program = 165n * 1434706003860957n;
  const total = 5155716453450817n;
  expect(slot.programmed_g).toBe(`${program}/${total}`);
  expect(slot.indicated.lo).toBe("232/5");
  expect(program * 5n < total * 232n).toBe(true);
  expect(command_match.conflict.ceiling.scale).toBe(`${program * 5n}/${total * 232n}`);
  expect(html).toContain("50%");
  expect(html).toContain("8 of 8 programmed masses");
  expect(html).toContain("45.9153–45.9154");
  expect(html).toContain("46.4 g");
  expect(html).toContain("Article calculations use the recorded feed");
  expect(html.match(/Outside range/g)).toHaveLength(8);
});

test("a single calibration can fit the ratio recipe, while individually possible gram doses can conflict", () => {
  const ok = padWeighing(engine, pad, possible);
  expect(ok.html).toContain("can match the recipe");
  expect(ok.html).not.toContain("Article calculations");
  expect(JSON.parse(ok.check).command_match.witness).toMatchObject({ scale: "5176785195466500/5155716453450817", offset_g: "0" });
  const coating = readFileSync(resolve(data, "recipes/illustrative-2k-pu-a.toml"), "utf8");
  const source = readFileSync(resolve(data, "weighings/illustrative-2k-pu-a.toml"), "utf8");
  const run = (water: string) => padWeighing(engine, coating, source.replace('water = "0.06"', 'water = "' + water + '"'));
  expect(run("0.06").html).toContain("scale 1 and offset 0");
  const joint = run("0.061");
  expect(joint.html).toContain("Each programmed mass fits on its own");
  expect(joint.html).toContain("scale ≤ 10/11");
  expect(joint.html).not.toContain("Outside range");
  expect(run("0.05").html).toContain("different offsets");
});

test("one refusal cannot leave a verdict, a stale weighing or a changed certificate on screen", () => {
  const request = weighingText(pad, record);
  const original = engine.weighed(request);
  const good = engine.weighed(request + "--check-command");
  const refused = engine.weighed(weighingText(pad, "bad record"));
  const render = (answer: Answer) => padWeighing({ weighed: s => s === request ? original : answer }, pad, record);
  const unavailable = render(refused);
  expect(unavailable.check).toBe("");
  expect(unavailable.html).toContain("Command check unavailable");
  expect(unavailable.html).toContain("50%");
  expect(unavailable.html).not.toContain("id=\"pad-check\"");
  const invalid = padWeighing(engine, pad, "bad record");
  expect(invalid.weighing.status).toBe(2);
  expect(invalid.check).toBe("");
  expect(invalid.html).not.toContain("50%");
  expect(() => render(engine.weighed(weighingText(pad, possible) + "--check-command"))).toThrow();
  expect(() => render({ ...good, line: original.line })).toThrow();
  for (const change of [
    (j: typeof good.json) => { j.admitted = true; },
    (j: typeof good.json) => { j.recipe_blake3 = "foreign"; },
    (j: typeof good.json) => { j.command_match = null; },
  ]) {
    const json = structuredClone(good.json);
    change(json);
    expect(() => render({ ...good, json, line: JSON.stringify(json) })).toThrow();
  }
  const match = good.json.command_match as {
    conflict?: { ceiling: { scale: string } }; projections: { corrected: { unit: string }; contains_programmed: boolean }[];
  };
  for (const change of [
    (m: typeof match) => { delete m.conflict; },
    (m: typeof match) => { m.conflict!.ceiling.scale = "1"; },
    (m: typeof match) => { m.projections[0]!.corrected.unit = "mg"; },
    (m: typeof match) => { m.projections[0]!.contains_programmed = true; },
  ]) {
    const command_match = structuredClone(match);
    change(command_match);
    const json = { ...good.json, command_match };
    expect(() => render({ ...good, json, line: JSON.stringify(json) })).toThrow();
  }
});
