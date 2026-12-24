import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { weighingText } from "./batch-input";
import { reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { wrap, type Answer } from "./figures/engine";
import { exampleDuty, heatDuty } from "./heat-duty";
import { indexWindow } from "./index-window";
import { padWeighing } from "./pad-weighing";

const pins = enginePins();
const bytes = readFileSync(pins.path);
const raw = wrap(new WebAssembly.Instance(new WebAssembly.Module(bytes)), "candidate");
const engine = reviewedEngine(bytes, pins);
const data = resolve(import.meta.dir, "../../crates/fchem-formulation/tests/data");
const recipe = readFileSync(resolve(data, "recipes/illustrative-visco-pcm-b.toml"), "utf8");
const record = readFileSync(resolve(import.meta.dir, "../examples/paired-melt.toml"), "utf8");
const gain = 'correction_gain = ["0.99", "1.01"]';
const mass = 'sample_mass_mg = ["1", "1.01"]';
const rest = 'temperature_k = ["289", "291"]';

function refuse(answer: Answer, field: string, value: string, convention: string) {
  expect(answer.status).toBe(2);
  expect(answer.json).toMatchObject({ schema: "fchem.refusal.v1", ok: false, code: "FCHEM-DATA-COMPOSITION-ENCLOSURE" });
  for (const text of [field, value]) expect(answer.json.reason).toContain(text);
  expect(answer.line).toContain(convention);
  expect(JSON.parse(answer.line)).toEqual(answer.json);
  expect(answer.line).not.toMatch(/"article"|"command_match"|"window"|"slots"|"verdict"/);
}

for (const [field, source, value, printed, convention] of [
  ["scale", 'scale = "1"', '"100"', "100", "100%"],
  ["correction_gain", gain, '["99", "101"]', "99", "0.99"],
  ["sample_mass_mg", mass, '["0.001", "0.00101"]', "0.00101", "1 mg"],
  ["temperature_k", rest, '["16", "18"]', "16", "293.15 K"],
] as const) {
  test("weighing units refuse the wrong convention for " + field, () => {
    const edited = record.replaceAll(source, field + " = " + value);
    const request = weighingText(recipe, edited);
    for (const flag of ["", "--check-command"]) {
      refuse(raw.weighed(request + flag), field, printed, convention);
      expect(engine.weighed(request + flag)).toEqual(raw.weighed(request + flag));
    }
    const pad = padWeighing(engine, recipe, edited);
    expect(pad.check).toBe("");
    expect(pad.html).toContain(convention);
    expect(pad.html).not.toContain('id="ratio"');
  });
}

test("weighing units check both endpoints and retain the original exact reports at the limits", () => {
  // At 0.01 mg sample mass, scale the trace power by 1/100 so specific enthalpy stays physically valid (180 J/g-core).
  const microMass = record
    .replaceAll(mass, 'sample_mass_mg = "1/100"')
    .replace('[["0","1","1"], ["10","16","2"], ["20","7","3"]]', '[["0","0.01","0.01"], ["10","0.16","0.02"], ["20","0.07","0.03"]]')
    .replace('[["0","1","1"], ["10","9","2"], ["20","5","3"]]', '[["0","0.01","0.01"], ["10","0.09","0.02"], ["20","0.05","0.03"]]');
  const directBase = record.replace(/\[article\.latent\.dsc\.trace\][\s\S]*/, "");
  const direct3000 = directBase.replace('scan_rate_k_per_min = "5"', 'scan_rate_k_per_min = "5"\nenthalpy = ["180", "3000"]');
  for (const doc of [
    record, record.split("[article]")[0]!, record.replace('scale = "1"', 'scale = ["1/2", "2"]'),
    record.replaceAll(gain, 'correction_gain = ["0.5", "2"]'),
    microMass, direct3000, record.replace(rest, 'temperature_k = "100"'),
    record + '\n# scale = "100"\n# sample_mass_mg = "0.001"\n',
  ]) {
    const request = weighingText(recipe, doc);
    const expected = raw.weighed(request);
    expect(expected.status).toBe(0);
    expect(engine.weighed(request)).toEqual(expected);
  }
  for (const [source, changed, field] of [
    ['scale = "1"', 'scale = ["0.499999999999", "1"]', "scale"],
    ['scale = "1"', 'scale = ["1", "2.000000000001"]', "scale"],
    [gain, 'correction_gain = ["0.49", "1"]', "correction_gain"],
    [gain, 'correction_gain = ["1", "2.01"]', "correction_gain"],
    [mass, 'sample_mass_mg = ["0.009", "1"]', "sample_mass_mg"],
    [rest, 'temperature_k = ["99", "290"]', "temperature_k"],
  ] as const) {
    const request = weighingText(recipe, record.replaceAll(source, changed));
    const answer = raw.weighed(request);
    expect(answer.status).toBe(2);
    expect(answer.json.reason).toContain(field);
    expect(engine.weighed(request)).toEqual(answer);
  }
  // A disagreement between the two scans is a Rust refusal, even when one has a suspect gain.
  const unmatched = weighingText(recipe, record.replace(gain, 'correction_gain = "100"'));
  expect(raw.weighed(unmatched).status).toBe(2);
  expect(engine.weighed(unmatched)).toEqual(raw.weighed(unmatched));
});

test("weighing units refuse J/kg, uW, and g-in-mg DSC enthalpies above 3000 J/g-core (fc-bd-001-bz0dj)", () => {
  const directBase = record.replace(/\[article\.latent\.dsc\.trace\][\s\S]*/, "");
  const directJkg = directBase.replace('scan_rate_k_per_min = "5"', 'scan_rate_k_per_min = "5"\nenthalpy = "200000"');
  const directOver = directBase.replace('scan_rate_k_per_min = "5"', 'scan_rate_k_per_min = "5"\nenthalpy = ["180", "3000.000001"]');
  const gAsMg20 = record.replaceAll(mass, 'sample_mass_mg = "0.02"');
  const refMicroWatt = record.replace(
    '[["0","1","1"], ["10","16","2"], ["20","7","3"]]',
    '[["0","1000","1000"], ["10","16000","2000"], ["20","7000","3000"]]',
  );
  const repeatMicroWatt = record.replace(
    '[["0","1","1"], ["10","9","2"], ["20","5","3"]]',
    '[["0","1000","1000"], ["10","9000","2000"], ["20","5000","3000"]]',
  );

  for (const [doc, value] of [
    [directJkg, "200000 J/g-core"],
    [directOver, "3000.000001 J/g-core"],
    [gAsMg20, "from the DSC trace"],
    [refMicroWatt, "from the DSC trace"],
    [repeatMicroWatt, "from the DSC trace"],
  ] as const) {
    const request = weighingText(recipe, doc);
    for (const answer of [raw.weighed(request), engine.weighed(request), engine.weighed(request + "--check-command"),
      heatDuty(engine.weighed(request), engine.recipe(recipe), exampleDuty)]) {
      refuse(answer, "core enthalpy", value, "200000 J/kg is 200 J/g-core");
      expect(answer.json.reason).toContain("above 3000 J/g-core");
    }
  }
});

test("weighing units block a percentage calibration even without a finished article", () => {
  const pu = readFileSync(resolve(data, "recipes/illustrative-2k-pu-a.toml"), "utf8");
  const original = readFileSync(resolve(data, "weighings/illustrative-2k-pu-a.toml"), "utf8");
  const altered = original.split("[article]")[0]!.replace('scale = ["0.99", "1.01"]', 'scale = "100"');
  const limits = ["100", "110", "0.01", "0.01"];
  refuse(indexWindow(engine, pu, limits, altered), "scale", "100", "100%");
  expect(indexWindow(engine, pu, limits, original).status).toBe(0);
});
