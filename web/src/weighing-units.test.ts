import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { weighingText } from "./batch-input";
import { reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { wrap, type Answer } from "./figures/engine";
import { exactOf } from "./figures/shared";
import { exampleDuty, heatDuty } from "./heat-duty";
import { indexWindow } from "./index-window";
import { padWeighing } from "./pad-weighing";
import { weighingUnitProblem } from "./weighing-units";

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

test("weighing units accept valid zero-lower-bound DSC enthalpies while preserving negative, reversed and >3000 controls (fc-bd-001-7unao)", () => {
  type Json = Record<string, any>;
  const directBase = record.replace(/\[article\.latent\.dsc\.trace\][\s\S]*/, "");
  const direct = (value: string) => {
    const edited = directBase.replace('scan_rate_k_per_min = "5"', `scan_rate_k_per_min = "5"\nenthalpy = ${value}`);
    expect(edited).not.toBe(directBase);
    return edited;
  };
  const [beforeRepeat, repeatSection] = record.split("[article.latent.repeat]");
  expect(beforeRepeat).toBeDefined();
  expect(repeatSection).toBeDefined();
  const editRepeat = (from: string, to: string) => {
    const edited = `${beforeRepeat!}[article.latent.repeat]${repeatSection!.replace(from, to)}`;
    expect(edited).not.toBe(record);
    return edited;
  };

  const flatRepeat = editRepeat(
    '[["0","1","1"], ["10","9","2"], ["20","5","3"]]',
    '[["0","1","1"], ["10","1","1"], ["20","1","1"]]',
  );
  const uncertainZeroRepeat = editRepeat('window_correction_mj = "0"', 'window_correction_mj = ["-90", "0"]');
  const directZero = direct('"0"');
  const directZeroTo180 = direct('["0", "180"]');
  const directZeroTo3000 = direct('["0", "3000"]');

  const compiled = engine.recipe(recipe);
  expect(compiled.status).toBe(0);

  for (const [doc, checkJson, checkHtml, checkDuty] of [
    [
      flatRepeat,
      (json: Json) => {
        const repeat = json.article.latent_capacity.rest_repeat;
        expect(repeat.reference_indicated_heat).toEqual({ lo: "180", hi: "180", unit: "mJ" });
        expect(repeat.repeat_indicated_heat).toEqual({ lo: "0", hi: "0", unit: "mJ" });
        expect(repeat.repeat_over_reference).toEqual({ lo: "0", hi: "0", unit: "1" });
        expect(repeat.extraction.full).toEqual({ lo: "0", hi: "0", unit: "J/g-core" });
      },
      (html: string) => {
        expect(html).toContain('<strong id="ratio">0%</strong>');
        expect(html).toContain("Repeat <strong>0 mJ</strong>");
        expect(html).not.toContain("NaN");
      },
      (duty: Json) => {
        expect(duty.calculation).toBe("heat-duty");
        expect(duty.article.full_melting.unit).toBe("J/article");
      },
    ],
    [
      uncertainZeroRepeat,
      (json: Json) => {
        const repeat = json.article.latent_capacity.rest_repeat;
        expect(repeat.repeat_indicated_heat).toEqual({ lo: "0", hi: "90", unit: "mJ" });
        expect(repeat.repeat_over_reference).toEqual({ lo: "0", hi: "1/2", unit: "1" });
        expect(repeat.extraction.full).toEqual({ lo: "0", hi: "909/10", unit: "J/g-core" });
      },
      (html: string) => {
        expect(html).toContain('<strong id="ratio">0–50%</strong>');
        expect(html).not.toContain("NaN");
      },
      (duty: Json) => {
        expect(duty.calculation).toBe("heat-duty");
      },
    ],
    [
      directZero,
      (json: Json) => {
        const cap = json.article.latent_capacity;
        expect(cap.dsc.enthalpy).toEqual({ lo: "0", hi: "0", unit: "J/g-core" });
        expect(cap.total).toEqual({ lo: "0", hi: "0", unit: "J/article" });
      },
      (html: string) => {
        expect(html).toContain("One scan only.");
        expect(html).toContain("Estimated heat<strong>0 J</strong>");
      },
      (duty: Json) => {
        expect(duty.calculation).toBe("heat-duty");
        expect(duty.full_latent_upper_J_m2).toBe("0");
        expect(duty.verdict).toBe("Excluded");
      },
    ],
    [
      directZeroTo180,
      (json: Json) => {
        const cap = json.article.latent_capacity;
        expect(cap.dsc.enthalpy).toEqual({ lo: "0", hi: "180", unit: "J/g-core" });
        expect(cap.total).toEqual({ lo: "0", hi: "2430", unit: "J/article" });
      },
      (html: string) => {
        expect(html).toContain("One scan only.");
        expect(html).toContain("Estimated heat<strong>0–2,430 J</strong>");
      },
      (duty: Json) => {
        expect(duty.calculation).toBe("heat-duty");
        expect(duty.full_latent_upper_J_m2).toBe("48600");
        expect(duty.verdict).toBe("Excluded");
      },
    ],
    [
      directZeroTo3000,
      (json: Json) => {
        const cap = json.article.latent_capacity;
        expect(cap.dsc.enthalpy).toEqual({ lo: "0", hi: "3000", unit: "J/g-core" });
        expect(cap.total).toEqual({ lo: "0", hi: "40500", unit: "J/article" });
      },
      (html: string) => {
        expect(html).toContain("One scan only.");
        expect(html).toContain("Estimated heat<strong>0–40,500 J</strong>");
      },
      (duty: Json) => {
        expect(duty.calculation).toBe("heat-duty");
        expect(duty.full_latent_upper_J_m2).toBe("810000");
      },
    ],
  ] as const) {
    const request = weighingText(recipe, doc);
    const rawReply = raw.weighed(request);
    expect(rawReply.status).toBe(0);
    const reviewedReply = engine.weighed(request);
    expect(reviewedReply).toEqual(rawReply);
    checkJson(reviewedReply.json);

    const rawCmd = raw.weighed(request + "--check-command");
    expect(rawCmd.status).toBe(0);
    expect(engine.weighed(request + "--check-command")).toEqual(rawCmd);

    const pad = padWeighing(engine, recipe, doc);
    expect(pad.weighing).toEqual(rawReply);
    expect(pad.check).toBe(rawCmd.line);
    checkHtml(pad.html);

    const duty = heatDuty(reviewedReply, compiled, exampleDuty);
    expect(duty.status).toBe(0);
    expect(duty).toEqual(heatDuty(rawReply, compiled, exampleDuty));
    checkDuty(duty.json);
  }

  // Negative, reversed and zero-reference controls must remain refused identically across all entry points.
  const zeroRefPaired = record.replace(
    '[["0","1","1"], ["10","16","2"], ["20","7","3"]]',
    '[["0","1","1"], ["10","1","1"], ["20","1","1"]]',
  );
  expect(zeroRefPaired).not.toBe(record);
  for (const [doc, expectedReason] of [
    [direct('"-1"'), "nonnegative"],
    [direct('["-1", "180"]'), "nonnegative"],
    [direct('["180", "0"]'), ""],
    [editRepeat('window_correction_mj = "0"', 'window_correction_mj = ["-91", "0"]'), "negative"],
    [zeroRefPaired, "reference full melting heat can be zero"],
  ] as const) {
    const request = weighingText(recipe, doc);
    const rawReply = raw.weighed(request);
    expect(rawReply.status).toBe(2);
    expect(rawReply.json).toMatchObject({ schema: "fchem.refusal.v1", ok: false });
    if (expectedReason) expect(rawReply.json.reason).toContain(expectedReason);
    expect(JSON.parse(rawReply.line)).toEqual(rawReply.json);
    expect(rawReply.line).not.toMatch(/"article"|"command_match"|"verdict"/);
    expect(engine.weighed(request)).toEqual(rawReply);
    const rawCmd = raw.weighed(request + "--check-command");
    expect(rawCmd.status).toBe(2);
    expect(engine.weighed(request + "--check-command")).toEqual(rawCmd);
    expect(heatDuty(engine.weighed(request), compiled, exampleDuty)).toEqual(rawReply);
  }

  // >3000 J/g-core controls with lo = 0 (direct and repeat-trace) must still be refused everywhere.
  for (const [doc, value] of [
    [direct('["0", "3000.000001"]'), "3000.000001 J/g-core"],
    [editRepeat('window_correction_mj = "0"', 'window_correction_mj = ["-90", "3000"]'), "from the DSC trace"],
  ] as const) {
    const request = weighingText(recipe, doc);
    for (const answer of [
      raw.weighed(request),
      engine.weighed(request),
      engine.weighed(request + "--check-command"),
      heatDuty(engine.weighed(request), compiled, exampleDuty),
    ]) {
      refuse(answer, "core enthalpy", value, "200000 J/kg is 200 J/g-core");
      expect(answer.json.reason).toContain("above 3000 J/g-core");
    }
  }

  // Direct unit checks on weighingUnitProblem (independent of Rust pre-checks) for reference and repeat enthalpy.
  const baseDirectReport = raw.weighed(weighingText(recipe, directZeroTo180)).json;
  const baseRepeatReport = raw.weighed(weighingText(recipe, flatRepeat)).json;
  for (const [source, setEnthalpy, label] of [
    [
      baseDirectReport,
      (copy: Json, q: { lo: string; hi: string; unit: string }) => { copy.article.latent_capacity.dsc.enthalpy = q; },
      "Reference DSC",
    ],
    [
      baseRepeatReport,
      (copy: Json, q: { lo: string; hi: string; unit: string }) => { copy.article.latent_capacity.rest_repeat.extraction.full = q; },
      "Repeat DSC",
    ],
  ] as const) {
    for (const q of [
      { lo: "0", hi: "0", unit: "J/g-core" },
      { lo: "0", hi: "180", unit: "J/g-core" },
      { lo: "0", hi: "3000", unit: "J/g-core" },
    ]) {
      const copy = structuredClone(source);
      setEnthalpy(copy, q);
      expect(weighingUnitProblem(copy)).toBeUndefined();
    }
    const over = structuredClone(source);
    setEnthalpy(over, { lo: "0", hi: "3000.000001", unit: "J/g-core" });
    expect(weighingUnitProblem(over)).toContain(`${label} enthalpy (0–3000.000001 J/g-core) exceeds`);
    for (const bad of [
      { lo: "-1", hi: "180", unit: "J/g-core" },
      { lo: "180", hi: "0", unit: "J/g-core" },
      { lo: "0", hi: "180", unit: "J/kg" },
    ]) {
      const copy = structuredClone(source);
      setEnthalpy(copy, bad);
      expect(() => weighingUnitProblem(copy)).toThrow();
    }
  }
});

test("repeat ratio display preserves exact >0% and >100% bounds on both limits without altering ordinary or zero cases", () => {
  const [beforeRepeat, repeatSection] = record.split("[article.latent.repeat]");
  const withCorrection = (value: string) =>
    `${beforeRepeat!}[article.latent.repeat]${repeatSection!.replace('window_correction_mj = "0"', `window_correction_mj = ${value}`)}`;
  const sign = (x: bigint) => x < 0n ? -1 : x > 0n ? 1 : 0;
  const shownPercent = (html: string) => {
    const match = html.match(/<div data-ratio="([^"]+)">[\s\S]*?<strong id="ratio">([^<]+)%<\/strong>/);
    expect(match).not.toBeNull();
    const parts = match![2]!.replace(/,/g, "").split("–");
    expect(parts.length === 1 || parts.length === 2).toBeTrue();
    return {
      state: match![1]!,
      text: match![2]!,
      lo: exactOf(parts[0]!),
      hi: exactOf(parts[1] ?? parts[0]!),
    };
  };
  for (const [doc, expectedState, expectedText] of [
    [record, "positive", "50"],
    [withCorrection('"-90"'), "zero", "0"],
    [withCorrection('["-90", "0"]'), "open", "0–50"],
    [withCorrection('"90"'), "positive", "100"],
    [withCorrection('"-89.99"'), "positive", "0.0055–0.0056"],
    [withCorrection('"89.99"'), "positive", "99.9944–99.9945"],
    [withCorrection('"90.01"'), "exceeds", "100.0055–100.0056"],
    [withCorrection('["-89.99", "90.01"]'), "exceeds", "0.0055–100.0056"],
    [withCorrection('["-89.9999999999999", "90.0000000000001"]'), "exceeds", null],
    [withCorrection('"90.0000000000001"'), "exceeds", null],
  ] as const) {
    const pad = padWeighing(engine, recipe, doc);
    expect(pad.weighing.status).toBe(0);
    const repeat = (pad.weighing.json.article as {
      latent_capacity: { rest_repeat: { repeat_over_reference: { lo: string; hi: string } } };
    }).latent_capacity.rest_repeat.repeat_over_reference;
    const shown = shownPercent(pad.html);
    expect(shown.state).toBe(expectedState);
    if (expectedText !== null) expect(shown.text).toBe(expectedText);
    const [eLoN, eLoD] = exactOf(repeat.lo), [eHiN, eHiD] = exactOf(repeat.hi);
    const [sLoN, sLoD] = shown.lo, [sHiN, sHiD] = shown.hi;
    // Outward enclosure in percent: sLo <= 100 * repeat.lo and 100 * repeat.hi <= sHi.
    expect(sLoN * eLoD <= 100n * eLoN * sLoD).toBeTrue();
    expect(100n * eHiN * sHiD <= sHiN * eHiD).toBeTrue();
    // Exact boundary sign preservation against 0% and 100% on both limits.
    expect(sign(sLoN)).toBe(sign(eLoN));
    expect(sign(sHiN)).toBe(sign(eHiN));
    expect(sign(sLoN - 100n * sLoD)).toBe(sign(eLoN - eLoD));
    expect(sign(sHiN - 100n * sHiD)).toBe(sign(eHiN - eHiD));
  }
});
