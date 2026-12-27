import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { calculate, reviewedEngine } from "./calculate";
import { enginePins } from "./engine-pin";
import { type Answer, wrap } from "./figures/engine";

const root = resolve(import.meta.dir, "../..");
const program = join(import.meta.dir, "calculate.ts");
const data = join(root, "crates/fchem-formulation/tests/data");
const recipe = join(data, "recipes/illustrative-2k-pu-a.toml");
const record = join(data, "weighings/illustrative-2k-pu-a.toml");
const recipeText = readFileSync(recipe, "utf8");
const recordText = readFileSync(record, "utf8");
const pins = enginePins();
const bytes = readFileSync(pins.path);
const bridge = wrap(new WebAssembly.Instance(new WebAssembly.Module(bytes)));
const foam = "--polyol triol 100 54 58 --water 3.5 --nco 48 48.6 --index 105".split(" ");

function same(got: Answer, expected: Answer, status = 0) {
  expect(got.status, got.line.slice(0, 220)).toBe(status);
  expect(got.status).toBe(expected.status);
  expect(got.line).toBe(expected.line);
  expect(got.json).toEqual(expected.json);
}

function cli(args: string[], input?: string | Uint8Array) {
  const child = Bun.spawnSync([process.execPath, program, ...args], {
    cwd: dirname(root), stdin: input === undefined ? "ignore" : Buffer.from(input),
    stderr: "pipe", stdout: "pipe", timeout: 60_000,
  });
  expect(child.stderr.toString()).toBe("");
  const text = child.stdout.toString();
  expect(text.endsWith("\n")).toBe(true);
  expect(text.split("\n")).toHaveLength(2);
  const line = text.slice(0, -1);
  if (child.exitCode === null) throw Error("Calculator did not exit normally");
  return { line, status: child.exitCode, json: JSON.parse(line) };
}

test("weighing-form takes only a recipe and returns a separate incomplete document", () => {
  const result = calculate(["weighing-form", recipe, "--pu"]);
  same(cli(["weighing-form", "-", "--pu"], recipeText), result);
  expect(result.json.programmed_total_g).toBe("3391989195887/20984712700");
  expect(result.json.toml).toContain("[pu.inactive]");
  expect(calculate(["weighing-form", recipe]).json.toml).not.toContain("[pu]");
  for (const args of [[], [recipe, record], ["-", "--check-command"], [recipe, "--pu", "--pu"], [record]]) {
    const problem = calculate(["weighing-form", ...args]);
    expect(problem.status).toBe(2);
    expect(problem.json.toml).toBeUndefined();
  }
}, 60_000);

test("the only module is the reviewed one, including its embedded source manifest", () => {
  const answer = calculate(["--engine"]);
  expect(answer.status).toBe(0);
  expect(answer.json.manifest).toEqual(pins.manifest);
  expect(answer.json.operations).toEqual(["formula", "pu", "recipe", "weighed", "smiles", "mwd", "history", "admit"]);
  expect(calculate(["--help"]).line).toContain("web/CALCULATOR.md");
  expect(calculate(["--engine", "other.wasm"]).status).toBe(2);
  expect(() => reviewedEngine(null, pins)).toThrow("is missing");
  const altered = new Uint8Array(bytes);
  altered[altered.length - 1] = altered[altered.length - 1]! ^ 1;
  expect(() => reviewedEngine(altered, pins)).toThrow("not the build");
  const conflict = { ...pins.manifest, wasm_sha256: "0".repeat(64) };
  expect(() => reviewedEngine(bytes, { ...pins, manifest: conflict })).toThrow("Conflicting engine pins");
  const wrong = { ...pins.manifest, closure_b3: "b3:" + "0".repeat(64) };
  expect(() => reviewedEngine(bytes, { ...pins, manifest: wrong })).toThrow("wasm-manifest mismatch");
}, 60_000);

test("the equation solver and checker preserve exact coefficients and ambiguous reactions", () => {
  same(calculate(["formula", "CuSO4·5H2O"]), bridge.formula(["CuSO4·5H2O"]));
  const answer = calculate(["balance", "C3H8 + O2 -> CO2 + H2O"]);
  same(answer, bridge.formula(["--balance", "C3H8", "O2", "--to", "CO2", "H2O"]));
  expect(answer.json.reactants).toMatchObject([{ coefficient: "1" }, { coefficient: "5" }]);
  expect(answer.json.products).toMatchObject([{ coefficient: "3" }, { coefficient: "4" }]);
  const check = calculate(["balance", "H2 + 1/2 O2 → H2O"]);
  same(check, bridge.formula(["--reaction", "-1", "H2", "-1/2", "O2", "1", "H2O"]));
  expect(check.json.schema).toBe("fchem.conservation.v1");
  for (const arrow of ["⟶", "⇄", "↔", "⇒", "⇔"]) {
    same(calculate(["balance", `H2 + O2 ${arrow} H2O`]),
      bridge.formula(["--balance", "H2", "O2", "--to", "H2O"]));
  }
  same(calculate(["balance", "H2 + O2 -> 2H2O"]),
    bridge.formula(["--reaction", "-1", "H2", "-1", "O2", "2", "H2O"]), 2);
  same(calculate(["balance", "H2 + O2 -> H2O + H2O2"]),
    bridge.formula(["--balance", "H2", "O2", "--to", "H2O", "H2O2"]), 2);
  for (const text of ["H2 + + O2 -> H2O", "H2 -> O2 -> H2O", "H2 + O2 -> H2O +", "0 H2 + O2 -> O2"]) {
    expect(calculate(["balance", text]).status).toBe(2);
  }
}, 90_000);

test("the terminal disambiguates reaction charges and preserves the formula reader's JSON", () => {
  for (const equation of ["Fe2+ + Ce4+ -> Fe3+ + Ce3+", "3Fe2+ + 3Ce4+ → 2Fe3+ + 4Ce3+",
    "Fe+2 + Ce+4 -> Fe3+ + Ce+3", "1/2 [Cu(NH3)4]2+ -> NH3", "SO42- + Ba+2 -> BaSO4"]) {
    const r = calculate(["balance", equation]);
    expect(r.status).toBe(2);
    expect(r.json.code).toBe("FCHEM-ID-FORMULA-SYNTAX");
    expect(r.json.reason).toContain("charge sign first");
    expect(r.json.certificate).toBeUndefined();
  }
  const warning = cli(["balance", "Fe2+ + Ce4+ -> Fe3+ + Ce3+"]);
  expect(warning.status).toBe(2);
  for (const term of ["Fe+2", "Fe2+1", "Ce+4", "Ce4+1", "Fe+3", "Fe3+1", "Ce+3", "Ce3+1"])
    expect(warning.json.reason).toContain(term);
  same(calculate(["balance", "Fe+2 + Ce+4 -> Fe+3 + Ce+3"]),
    bridge.formula(["--balance", "Fe+2", "Ce+4", "--to", "Fe+3", "Ce+3"]));
  same(calculate(["balance", "3Fe2+1 + 3Ce4+1 -> 2Fe3+1 + 4Ce3+1"]),
    bridge.formula(["--reaction", "-3", "Fe2+1", "-3", "Ce4+1", "2", "Fe3+1", "4", "Ce3+1"]));
  const parsed = Bun.spawnSync([process.execPath, program, "formula", "Fe2+"], {timeout: 60_000});
  expect(parsed.exitCode).toBe(0);
  expect(parsed.stdout.toString().trimEnd()).toBe(bridge.formula(["Fe2+"]).line.trimEnd());
  expect(parsed.stderr.toString()).toContain("Fe2+1 (charge +1)");
  expect(parsed.stderr.toString()).toContain("write Fe+2");
  same(cli(["formula", "NH4+"]), bridge.formula(["NH4+"]));
}, 90_000);

test("full identities and denials survive the installed web safeguards", () => {
  const mol = calculate(["smiles", "OCCO"]);
  same(mol, bridge.smiles("OCCO"));
  expect(mol.json.molecule_id).toMatch(/^fchem:molecule:[a-f0-9]{64}$/);
  const mass = calculate(["admit", "H2O"]);
  same(mass, bridge.admit("formula H2O\nunit g/mol\nsubmit honest"));
  expect(mass.json.receipt).toMatch(/^fchem:admission-receipt:[a-f0-9]{64}$/);
  for (const mode of ["wide", "narrow", "shift", "model"]) {
    const denied = calculate(["admit", "H2O", "--submit", mode]);
    same(denied, bridge.admit(`formula H2O\nunit g/mol\nsubmit ${mode}`), 2);
    expect(denied.json.code).toBe("FCHEM-CLM-VERIFIER-DENY");
  }
  same(calculate(["formula", "C02"]), bridge.formula(["C02"]), 2);
  for (const raw of ["C1CC", "F/C=C=C/F", "OCCO another", " C"]) {
    same(calculate(["smiles", raw]), bridge.smiles(raw), 2);
  }
}, 90_000);

test("recipe, pu and real TOML inputs including a joint weighing conflict", () => {
  same(calculate(["pu", ...foam]), bridge.pu(foam));
  same(calculate(["pu", "--water", "-1"]), bridge.pu(["--water", "-1"]), 2);
  same(calculate(["recipe", recipe]), bridge.recipe(recipeText));
  const request = (r: string) => bridge.weighed(recipeText + "\n%%RECORD%%\n" + r + "\n%%ARGS%%\n--check-command");
  const good = calculate(["weighed", recipe, record, "--check-command"]);
  same(good, request(recordText));
  expect(good.json.command_match).toMatchObject({ status: "compatible" });
  const mismatch = recordText.replace('water = "0.06"', 'water = "0.061"');
  const other = cli(["weighed", recipe, "-", "--check-command"], mismatch);
  same(other, request(mismatch));
  expect(other.json.command_match).toMatchObject({
    status: "incompatible", all_slots_individually_compatible: true, conflict: { kind: "crossing" },
  });
  expect(other.json.admitted).toBe(false);
}, 120_000);

test("an index in ratio units cannot produce a dose, a weighing, a new form or a band", () => {
  const ratio = recipeText.replace('value = "105"', 'count_amines = true, value = "21/20"');
  for (const args of [
    ["recipe", "-"], ["weighing-form", "-", "--pu"], ["weighed", "-", record, "--check-command"],
    ["index-window", "-", "100", "110", "0.01", "0.01"],
  ]) {
    const answer = cli(args, ratio);
    expect(answer.status, args.join(" ")).toBe(2);
    expect(answer.json).toMatchObject({ ok: false, code: "FCHEM-ID-COMPOSITION-UNCLOSED" });
    expect(answer.json.reason).toContain("target isocyanate index");
    expect(answer.line).toContain("1.05");
    expect(answer.line).toContain("105");
    expect(answer.line).not.toMatch(/"slots"|"window"|"toml"|"command_match"/);
  }
}, 60_000);

test("a strict MWD cutoff reports the chain and mass shares on the declared basis", () => {
  const known = "number\nPS\n100 1\n300 1";
  const weight = known.replace("number", "weight");
  for (const [input, number_fraction, mass_fraction] of [[known, "1/2", "1/4"], [weight, "3/4", "1/2"]] as const) {
    const a = cli(["mwd", "-", "--below-g-mol", "300."], input);
    expect(a.status, a.line).toBe(0);
    expect(a.json).toEqual({ ...bridge.mwd(input).json, below: { cutoff_g_mol: "300", number_fraction, mass_fraction } });
  }
  for (const bad of ["2", ".3", "2e2", "200 g/mol", "100.0000000000001"]) {
    const a = cli(["mwd", "-", "--below-g-mol", bad], known);
    expect(a.status).toBe(2);
    expect(a.json.code).toBe("FCHEM-IO-MWD-INVALID");
    expect(a.json.mn).toBeUndefined();
  }
  expect(cli(["mwd", "-", "--below-g-mol"], known).status).toBe(2);
}, 120_000);

test("mwd --against accepts a pipe on either side and rejects an unusable pair as a whole", () => {
  const file = join(root, "annex/fchem-cli/examples/inputs/oligomer.gpc");
  const other = "weight\r\npolystyrene\r\n100 2\r\n1000 10\r\n";
  const a = cli(["mwd", file, "--against", "-", "--below-g-mol", "200"], other);
  expect(a.status, a.line).toBe(0);
  expect(a.json).toMatchObject({
    below: { number_fraction: "1/2", mass_fraction: "1/3" },
    comparison: {
      second: { below: { number_fraction: "2/3", mass_fraction: "1/6" } },
      number: { order: "crosses", first_leads: { gap: "1/3" }, second_leads: { gap: "1/6" } },
      mass: { order: "first_never_lower", first_leads: { gap: "5/6", cutoff_g_mol: "1000" } },
    },
  });
  const swapped = cli(["mwd", "-", "--below-g-mol", "200", "--against", file], other);
  expect(swapped.json.comparison.mass.order).toBe("second_never_lower");
  expect(swapped.json.comparison.mass.second_leads.gap).toBe("5/6");
  const equal = cli(["mwd", file, "--against", file]);
  expect(equal.json.comparison.mass).toEqual({ order: "equal" });
  expect(equal.json.comparison.second.below).toBeUndefined();
  for (const opts of [["-", "--against", "-"], [file, "--against"], [file, "--against", "-", "--against", file],
    [file, "--below-g-mol", "200", "--below-g-mol", "300"], [file, "--against", "-"], ["-", "--against", file]]) {
    const bad = cli(["mwd", ...opts], other.replace("polystyrene", "PS"));
    expect(bad.status, bad.line).toBe(2);
    expect(bad.json.mn).toBeUndefined();
    expect(bad.json.comparison).toBeUndefined();
  }
}, 60_000);

test("piped documents outside the workspace retain order, units, calibration and the original exit", () => {
  const trace = "number\npolystyrene\n100 1\n200 1\n";
  const answer = cli(["mwd", "-"], trace);
  same(answer, bridge.mwd(trace));
  expect(answer.json).toMatchObject({ mn: { lo: "150" }, mw: { hi: "500/3" }, dispersity: { lo: "10/9" } });
  const empty = trace.replace("polystyrene", "");
  same(cli(["mwd", "-"], empty), bridge.mwd(empty), 2);
  const a = "exposure 86400 305.15 0.5 artificial-sebum 0 0";
  const b = "recovery 86400 296.15 0.5 air 0 0";
  const history = cli(["history", "-"], a + "\n" + b);
  same(history, bridge.history(a + "\n" + b));
  expect(history.line).not.toBe(bridge.history(b + "\n" + a).line);
  const duplicate = "formula C\nformula H2O\n";
  same(cli(["admit", "--input", "-"], duplicate), bridge.admit(duplicate), 2);
}, 180_000);

test("history checks kelvin on every exposure and recovery before returning an ID", () => {
  const run = (doc: string) => cli(["history", "-"], doc);
  const exposure = "exposure 86400 305.15 0.5 artificial-sebum 0 0";
  const recovery = "recovery 86400 296.15 0.5 air 0 0";
  for (const [value, segment, doc] of [
    ["32", 1, exposure.replace("305.15", "32")],
    ["23", 2, exposure + "\r\n\r\n" + recovery.replace("296.15", "23")],
    ["99", 1, recovery.replace("296.15", "99")],
    ["99999999999999/1000000000000", 2, recovery + "\n" + exposure.replace(" 305.15 ", "\u008500099.999999999999\t")],
  ] as const) {
    const result = run(doc);
    expect(result.status, value).toBe(2);
    expect(result.json.code).toBe("FCHEM-ID-OUT-OF-DOMAIN");
    expect(result.json.reason).toBe(`segment ${segment}: temperature_k = ${value} is outside its domain`);
    same(result, bridge.history(doc), 2);
    expect(result.line).toContain("305.15 K");
    expect(result.line).not.toContain("fchem:exposure:");
    expect(result.json.id).toBeUndefined();
  }
  const allowed = [exposure.replace("305.15", "00100."), recovery.replace("296.15", "200"),
    exposure, recovery].join("\r\n");
  same(run(allowed), bridge.history(allowed));
  const malformed = exposure.replace("305.15", "32") + "\nrecovery 60";
  same(run(malformed), bridge.history(malformed), 2);
});

test("mwd never consumes the first slice as the calibration standard (fc-bd-001-oaj6r)", () => {
  for (const row of ["100 1", "2 1", "100. 0.5", "100\u00851", "1e2 1", "1/2 2", "2,5 1", "9".repeat(80) + " 1",
    "PS\tlot 8"]) {
    const doc = "weight\r\n" + row + "\r\n200 1\r\n";
    const refused = cli(["mwd", "-"], doc);
    same(refused, bridge.mwd(doc), 2);
    expect(refused.status, row).toBe(2);
    expect(refused.json.code).toBe("FCHEM-IO-MWD-INVALID");
    expect(refused.json.reason).toContain("calibration");
    expect(refused.json.next_actions.join(" ")).toContain("polystyrene");
    for (const key of ["mn", "mw", "dispersity", "slices"]) expect(refused.json[key]).toBeUndefined();
  }
  const valid = 'number\r\nPS "batch 1"\r\n100. 1\r\n200 1\r\n';
  const result = cli(["mwd", "-"], valid);
  same(result, bridge.mwd(valid));
  expect(result.json).toMatchObject({ calibration: 'PS "batch 1"', slices: 2, mn: { lo: "150" } });
  const malformed = "weight\n100 1\nbad\n";
  same(cli(["mwd", "-"], malformed), bridge.mwd(malformed), 2);
}, 60_000);

test("mwd normalizes each declared slice unit without changing the cutoff unit", () => {
  const file = join(root, "annex/fchem-cli/examples/inputs/standard-kda.gpc");
  const scaled = "weight g/mol\nPS\n10000 1\n20000 3\n50000 4\n100000 3\n200000 1";
  const pair = cli(["mwd", file, "--against", "-", "--below-g-mol", "20000"], scaled);
  expect(pair.status, pair.line).toBe(0);
  expect(pair.json).toMatchObject({
    mn: { lo: "2400000/73" }, mw: { lo: "192500/3" },
    below: { number_fraction: "20/73", mass_fraction: "1/12" },
    comparison: { number: { order: "equal" }, mass: { order: "equal" } },
  });
  same(cli(["mwd", "-"], "number kg/mol\nPS\n0.01 1\n0.2 3"), bridge.mwd("number\nPS\n10 1\n200 3"));
  expect(cli(["mwd", "-"], "weight kda\nPS\n10 1").json.code).toBe("FCHEM-IO-MWD-INVALID");
}, 60_000);

test("mwd checks molar mass in g/mol on every slice before returning moments (fc-bd-001-pa2ay)", () => {
  const run = (doc: string) => cli(["mwd", "-"], doc);
  for (const [value, doc] of [
    ["1/10", "number\npolystyrene\n0.1 1\n0.2 1\n"],
    ["3/2", "weight\nPS-narrow\r\n1.5 1\r\n2.5 1\r\n"],
    ["2", "number\npolystyrene\r\n\r\n2 1\r\n1000 1\r\n"],
    ["9999999999999/1000000000000", "weight\npolystyrene\n\u008500009.999999999999\t1\n500 1\n"],
  ] as const) {
    const result = run(doc);
    same(result, bridge.mwd(doc), 2);
    expect(result.status, value).toBe(2);
    expect(result.json.code).toBe("FCHEM-IO-MWD-INVALID");
    expect(result.json.reason).toContain(`molar mass ${value} g/mol is below the minimum of 10 g/mol`);
    expect(result.line).toContain("2000");
    expect(result.json.mn).toBeUndefined();
    expect(result.json.mw).toBeUndefined();
  }
  const allowed = ["number", "polystyrene", "00010. 1", "200 1"].join("\r\n") + "\r\n";
  same(run(allowed), bridge.mwd(allowed));
  const malformed = "number\npolystyrene\n0.1 1\nbad\n";
  same(run(malformed), bridge.mwd(malformed), 2);
});

test("missing inputs and an invalid GPC cutoff take precedence over a piped document", () => {
  const absent = join(root, "no-such-calculator-document.toml");
  const heat = ["0.05", "25", "1620", "0.039", "0.03", "12", "50", "1800"];
  const band = ["100", "110", "0.01", "0.01"];
  // Invalid UTF-8 makes even a single accidental read observable.
  const bad = new Uint8Array([0xff]);
  for (const args of [
    ["mwd", "-", "--against", absent], ["mwd", absent, "--against", "-"],
    ["weighed", "-", absent], ["weighed", absent, "-"],
    ["index-window", "-", ...band, absent], ["index-window", absent, ...band, "-"],
    ["heat-duty", "-", absent, ...heat], ["heat-duty", absent, "-", ...heat],
    ["heat-duty", "-", record, ...heat, "--check", absent],
    ["heat-duty", recipe, "-", ...heat, "--check", absent],
  ]) {
    const answer = cli(args, bad);
    expect(answer.status).toBe(2);
    expect(answer.json.code).toBe("FCHEM-IO-BRIDGE");
    expect(answer.json.reason).toContain("Cannot read " + absent);
  }
  const cutoff = cli(["mwd", "-", "--below-g-mol", "200 g/mol"], bad);
  expect(cutoff.status).toBe(2);
  expect(cutoff.json.code).toBe("FCHEM-IO-MWD-INVALID");
  expect(cutoff.json.reason).toContain("cutoff");
}, 120_000);

test("bad batch settings are refused before opening a document or consuming a pipe", () => {
  const missing = join(root, "does-not-exist-batch.toml");
  const heat = ["heat-duty", missing, record, "0.05", "25", "1620", "0.039", "0", "12"];
  const cases: [string[], string][] = [
    [[...heat, "1/0", "1800"], "inward flux"],
    [[...heat, "1/" + "9".repeat(401), "1800"], "inward flux"],
    [[...heat, "50", "0"], "duty duration"],
    [[...heat, "50", "1800", "--check"], "Supply RECIPE"],
    [["index-window", missing, "110", "100", "1", "0"], "lower index exceeds"],
    [["index-window", missing, "100", "110", "0", "0"], "display spacing"],
    [["index-window", missing, "100", "110", "1", "-0.1"], "total half-error"],
  ];
  for (const [args, reason] of cases) {
    const refused = calculate(args);
    expect(refused.status).toBe(2);
    expect(refused.json).toMatchObject({ code: "FCHEM-IO-BRIDGE", ok: false });
    expect(refused.json.reason).toContain(reason);
  }
  for (const [args, reason] of [cases[0]!, cases[4]!]) {
    const result = cli([args[0]!, "-", ...args.slice(2)], new Uint8Array([0xff]));
    expect(result.status).toBe(2);
    expect(result.json.reason).toContain(reason);
  }
  // Once settings are valid (including a zero resistance or error), document checks still run.
  for (const args of [[...heat, "50", "1800"], ["index-window", missing, "100", "110", "1", "0"]])
    expect(calculate(args).json.reason).toContain("Cannot read " + missing);
}, 60_000);

test("argument boundaries cannot add or replace an input", () => {
  for (const args of [["foo"], ["formula", "H2O", "O2"], ["pu", "--water\x1f3.5"],
    ["admit", "H2O\nsubmit honest"], ["admit", "H2O", "--submit", "model", "--submit", "honest"],
    ["weighed", "-", "-"], ["weighed", recipe, record, "--check-command\n--check-co2"],
    ["weighed", recipe, record, "--check-command", "--check-command"], ["history", root],
    ["mwd", join(root, "does-not-exist.fc-gpc")], ["recipe", recipe, "extra"], ["formula", "C".repeat(262145)]]) {
    const result = calculate(args);
    expect(result.status).toBe(2);
    expect(result.json).toMatchObject({ ok: false, schema: "fchem.refusal.v1", code: "FCHEM-IO-BRIDGE" });
  }
}, 90_000);

test("neither TOML file may inject a second document or an option, and partial input is never used", () => {
  for (const [args, input] of [
    [["weighed", "-", record], recipeText + "\n%%RECORD%%\n" + recordText],
    [["weighed", recipe, "-"], recordText + "\n%%ARGS%%\n--check-command"],
    [["recipe", "-"], Buffer.from([0xc3, 0x28])],
    [["mwd", "-"], "number\ncalibration\n100 1\n" + " ".repeat(262144)],
  ] as const) {
    const result = cli([...args], input);
    expect(result.status).toBe(2);
    expect(result.json.code).toBe("FCHEM-IO-BRIDGE");
    if (args[0] === "mwd") expect(result.json.reason).toContain("exceeds 262144");
    if (args[0] === "weighed") expect(result.json.reason).toContain("delimiter");
  }
}, 180_000);
