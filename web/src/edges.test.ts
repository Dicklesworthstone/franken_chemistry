/** FW-63. The package and a pre-install candidate use the same calls and rows. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { censusEngine } from "./census-engine";
import type { Answer, BridgeExports } from "./figures/engine";
import { explanation } from "./figures/weigh-evidence";

const engine = censusEngine();
const source = new URL("../../crates/fchem-elements/tests/data/edges.toml", import.meta.url);
const cases = Bun.TOML.parse(readFileSync(source, "utf8")) as {
  formula: [string, string, string][];
  absent: string[];
  smiles: [string, string, string, string][];
  balance: [string, string, string][];
  admission: [string, string][];
  weighing: [string, string, string, string, string][];
};

function check(answer: Answer, expected: string, actual: unknown, label: string) {
  const rejected = expected.startsWith("FCHEM-");
  const { json, line, status } = answer;
  expect(JSON.parse(line), label).toEqual(json);
  expect(status, label).toBe(rejected ? 2 : 0);
  expect(json.ok, label).toBe(!rejected);
  expect(rejected ? json.code : actual, label).toBe(expected);
  if (rejected) {
    expect(json.receipt, label).toBeUndefined();
    expect(json.admitted, label).toBeUndefined();
    expect(json.molecule_id, label).toBeUndefined();
  }
}

function admit(text: string, outcome: string) {
  const a = engine.admit(text);
  check(a, outcome, a.json.colour, text);
  if (outcome === "Verified") {
    const exact = a.json.recomputed as { lo: number; hi: number };
    expect(a.json.admitted).toEqual({ lo: exact.lo, hi: exact.hi });
    expect(a.json.receipt).toMatch(/^fchem:admission-receipt:[0-9a-f]{64}$/);
  }
  return a.json;
}

test("FW-63.01 formula identity and molar mass have different domains", () => {
  expect(cases.formula).toHaveLength(33);
  const pack = readFileSync(new URL("../../crates/fchem-elements/data/ciaaw-2024.tsv", import.meta.url), "utf8");
  expect(cases.absent).toEqual([...pack.matchAll(/^absent\t\d+\t(\w+)\t/gm)].map(m => m[1]!));
  expect(cases.absent).toHaveLength(34);
  for (const [text, canonical, outcome] of cases.formula) {
    const a = engine.formula([text]);
    check(a, canonical, a.json.canonical, text);
    if (a.status === 0) expect(a.json.grants).toEqual([]);
    admit("formula " + text, outcome);
  }
  for (const symbol of cases.absent) {
    const a = engine.formula([symbol]);
    check(a, symbol, a.json.canonical, symbol);
    admit("formula " + symbol, "FCHEM-ID-UNKNOWN-ELEMENT");
  }
  expect(engine.formula(["Fe+2"]).json.charge).toBe("2");
  expect(engine.formula(["Fe2+"]).json.charge).toBe("1");
  expect(engine.formula(["H".repeat(16384)]).json.canonical).toBe("H16384");
  expect(engine.formula(["H".repeat(16385)]).json.code).toBe("FCHEM-ID-FORMULA-SYNTAX");
  const incorrect = engine.formula(["Xx"]);
  expect(() => check(incorrect, "FCHEM-NUM-OVERFLOW", null, "planted wrong code")).toThrow();
});

test("install checks see the exact status and line the WebAssembly exports produced", () => {
  // Compare against the ABI directly. A browser workaround must never make
  // a broken candidate pass, even when checking the installed bytes locally.
  const path = process.env.FCHEM_CENSUS_WASM ?? fileURLToPath(new URL("../wasm/pkg/engine.wasm", import.meta.url));
  const bytes = readFileSync(path);
  const candidate = censusEngine(path, Bun.SHA256.hash(bytes, "hex"));
  expect(() => censusEngine(path, Bun.SHA256.hash(bytes.subarray(1), "hex"))).toThrow("differs");
  const raw = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports as unknown as BridgeExports;
  function compare(call: () => number, input: string, answer: Answer) {
    const data = new TextEncoder().encode(input);
    const ptr = raw.fc_input(data.length);
    new Uint8Array(raw.memory.buffer, ptr, data.length).set(data);
    expect(answer.status, input).toBe(call());
    const output = new Uint8Array(raw.memory.buffer, raw.fc_output_ptr(), raw.fc_output_len());
    expect(answer.line, input).toBe(new TextDecoder().decode(output));
  }
  for (const args of [["CO2"], ["C02"], ["--balance", "C02", "O2", "--to", "CO2"],
    ["--reaction", "-2", "H02", "-1", "O2", "2", "H2O"]]) {
    compare(raw.fc_formula, args.join("\x1f"), candidate.formula(args));
  }
  for (const text of ["formula C02", "formula Xx\nformula H2O", "formula "]) {
    compare(raw.fc_admit, text, candidate.admit(text));
  }
  const large = "C".repeat(201);
  compare(raw.fc_smiles, large, candidate.smiles(large));
  for (const [s] of cases.smiles) compare(raw.fc_smiles, s, candidate.smiles(s));
});

test("an invalid count cannot acquire a receipt for a different formula", () => {
  const code = "FCHEM-ID-FORMULA-SYNTAX";
  for (const [text, offset] of [["C02", 1], ["Ca(OH)02", 6], ["CuSO4·5H02O", 9]] as const) {
    const a = engine.formula([text]);
    check(a, code, null, text);
    expect(a.json.reason).toContain("formula byte " + offset + ":");
    admit("unit kg/mol\nformula " + text + "\nsubmit honest", code);
  }
  const reaction = (s: string) => engine.formula(["--reaction", "-2", s, "-1", "O2", "2", "H2O"]);
  const invalid = reaction("H02");
  check(invalid, code, null, "H02");
  expect(invalid.json.certificate).toBeUndefined();
  expect(reaction("H2").json.certificate).toBeDefined();
  admit("formula C02\nformula H2O", "FCHEM-IO-BRIDGE");
});

test("only explicit bonds join two hydrogen atoms in SMILES", () => {
  for (const text of ["[HH]", "[HH1]", "[2HH]", "[HH0]C", "[HH0+]", "[HH2]", "CC.[3HH]"]) {
    const a = engine.smiles(text);
    check(a, "FCHEM-IO-SMILES-SYNTAX", null, text);
    expect(a.json.canonical).toBeUndefined();
  }
  for (const [text, formula] of [
    ["[H][H]", "H2"], ["[2H][H]", "H[2]H"], ["[CH4]", "H4C"], ["[H+]", "H+"], ["[ClH]", "HCl"],
  ] as const) {
    const a = engine.smiles(text);
    check(a, formula, a.json.formula, text);
  }
});

test("a marked cumulene axis cannot silently acquire the unmarked molecule's identity", () => {
  for (const text of [
    "F/C=C=C=C/F", "F/C=C=C=C\\F", "F\\C=C=C=C\\F", "C(\\F)=C=C=C/F",
    "F/C=C=C=C(/Br)Cl", "F/1.C1=C=C=C/F", "F1.C/1=C=C=C/F", "F/C=C=C=C/C=C/F",
    "Cl/[13CH]=C=C=C/Br", "F/C=1.C1=C=C/F", "F/C(=C=C=C/F)Cl",
  ]) {
    const a = engine.smiles(text);
    check(a, "FCHEM-IO-SMILES-STEREO-AMBIG", null, text);
    expect(a.json.canonical).toBeUndefined();
  }
  for (const text of ["FC=C=C=CF", "F/C=C=C=CF", "C=1/C=C1", "F/C=C/C.C=C=C", "F/C=C/C=C/F", "F/C=C(/Cl)C=C=C"]) {
    expect(engine.smiles(text).status, text).toBe(0);
  }
  for (const prefix of ["F/C=C", "F/C=C/C=C", "C=C=C.F/C=C"]) {
    expect(engine.smiles(prefix + "/F").json.molecule_id).not.toBe(engine.smiles(prefix + "\\F").json.molecule_id);
  }
});

test("FW-63.02 a record cannot become a different SMILES by trimming its boundary", () => {
  for (const [text, offset] of [
    [" C", 1], ["\tCCO", 1], ["\n OC", 2], ["CC\nO", 3], ["\u00a0C", 0], ["C\u00a0", 1],
    ["C\u0085", 1], ["C\v", 1], ["\u3000C", 0], ["C\u2028", 1], ["C\uFEFF", 1],
  ] as const) {
    const a = engine.smiles(text);
    check(a, "FCHEM-IO-SMILES-SYNTAX", null, text);
    expect(a.json.offset, text).toBe(offset);
  }
  const id = engine.smiles("CCO").json.molecule_id;
  for (const end of [" ", "\t", "\n", "\r\n", "\f", " \t \r\n"]) {
    const text = "CCO" + end;
    const a = engine.smiles(text);
    check(a, "H6C2O", a.json.formula, text);
    expect(a.json.input).toBe(text);
    expect(a.json.molecule_id).toBe(id);
  }
});

test("FW-63.02 graph identity preserves ring closures, disconnected parts and stereo state", () => {
  expect(cases.smiles).toHaveLength(26);
  for (const [text, expected, specified, unspecified] of cases.smiles) {
    const a = engine.smiles(text);
    check(a, expected, a.json.formula, text);
    if (a.status) continue;
    expect(a.json.input, text).toBe(text);
    const states = (a.json.stereo as { state: string }[]).map(s => s.state);
    expect(states.sort(), text).toEqual([...Array(Number(specified)).fill("specified"), ...Array(Number(unspecified)).fill("unspecified")]);
    expect(a.json.molecule_id).toMatch(/^fchem:molecule:[0-9a-f]{64}$/);
    expect(engine.smiles(a.json.canonical as string).json.molecule_id, text).toBe(a.json.molecule_id);
  }
  const id = (text: string) => engine.smiles(text).json.molecule_id;
  expect(id("C%10CC%10")).toBe(id("C1CC1"));
  expect(id("C.O")).toBe(id("O.C"));
  expect(new Set(["CC(O)F", "C[C@H](O)F", "C[C@@H](O)F"].map(id)).size).toBe(3);
  const incorrect = engine.smiles("C");
  expect(() => check(incorrect, "H3C", incorrect.json.formula, "planted missing hydrogen")).toThrow();
});

// Identical commanded masses make the shared offset identifiable from any
// exact reading. Vary the carbon skeleton so every slot has a distinct identity.
function lot(n: number) {
  const fields = Array.from({ length: n }, (_, i) =>
    `  { name = "s${i}", role = "catalyst", smiles = "${"C".repeat(i + 1)}", amount = "1" }`);
  return [
    'schema = "fchem.recipe.v1"', 'values = "illustrative"', 'entry_basis = "mass_g"',
    'conversions = "PU-CONV-1"', 'slot = [', fields.join(",\n"), ']',
  ].join("\n");
}

function reading(n: number, id: string, last: string, box: string) {
  const rows = Array.from({ length: n }, (_, i) => `s${i} = "${i === n - 1 ? last : "1"}"`);
  return [
    'schema = "fchem.weighing.v1"', 'origin = "illustrative"', `formulation_id = "${id}"`,
    `programmed_total_g = "${n}"`, 'source = "synthetic readings"', 'calibration_source = "synthetic scale"',
    'scale = ["1", "1"]', `offset_g = ["0", "${box}"]`, '[indicated_g]', ...rows,
  ].join("\n");
}

function weigh(n: number, last: string, box: string) {
  const doc = lot(n);
  const recipe = engine.recipe(doc);
  expect(recipe.status, recipe.line).toBe(0);
  const record = reading(n, recipe.json.formulation_id as string, last, box);
  const a = engine.weighed(doc + "\n%%RECORD%%\n" + record + "\n%%ARGS%%\n--check-command");
  expect(a.status, a.line).toBe(0);
  const match = a.json.command_match as {
    status: string; all_slots_individually_compatible: boolean;
    witness: { indicated_g: Record<string, string> } | null;
    conflict?: object;
  };
  explanation(a.json, true); // reconstruct the shared scale or verify its conflict
  return match;
}

test("FW-63.03 declared sides, shared weighing and single-subject admission", () => {
  expect([cases.balance.length, cases.weighing.length, cases.admission.length]).toEqual([9, 5, 13]);
  for (const [left, right, expected] of cases.balance) {
    const a = engine.formula(["--balance", ...left.split(" "), "--to", ...right.split(" ")]);
    const coefficients = (terms: unknown) => (terms as { coefficient: string }[]).map(t => t.coefficient);
    const values = a.status === 0 ? [...coefficients(a.json.reactants), ...coefficients(a.json.products)] : [];
    check(a, expected, values.join(" "), left + " -> " + right);
  }
  for (const [n, last, box, joint, separate] of cases.weighing) {
    const m = weigh(Number(n), last, box);
    expect(m.status).toBe(joint);
    expect(m.all_slots_individually_compatible).toBe(separate === "true");
    expect(Boolean(m.witness)).toBe(joint === "compatible");
  }
  for (const [request, expected] of cases.admission) admit(request.replaceAll("|", "\n"), expected);
  expect(() => admit("formula H2O\nsubmit model", "Verified")).toThrow();
  for (const fn of [engine.formula, engine.pu]) {
    const a = fn(["--balance\x1fH2\x1fO2\x1f--to\x1fH2O"]);
    check(a, "FCHEM-IO-BRIDGE", null, "one argument cannot become five");
    expect(a.json.next_actions).not.toHaveLength(0);
  }
});

// For Hₙ, both endpoints are positive normal binary64 values. At most six
// outward steps affect an endpoint (weight, product, sum, Mᵤ, product, unit
// conversion). Even allowing 2ε per step, (1+2ε)^6 - 1 < 13ε, ε = 2^-52.
// Scale by 2^64 to make every float on this grid an exact integer.
function endpoint(value: number, target: bigint, denominator: bigint, upper: boolean) {
  const actual = BigInt(value * 2**64) * denominator;
  const exact = target << 64n;
  const slack = upper ? actual - exact : exact - actual;
  if (slack < 0n) throw Error("inward rounding");
  if ((slack << 52n) > 13n * exact) throw Error("excess interval widening");
}

test("FW-63.04 exact H counts and rational endpoint bounds in both units", () => {
  // The binary64 immediately above 1 cannot be used as a lower bound for 1.
  expect(() => endpoint(1 + Number.EPSILON, 1n, 1n, false)).toThrow("inward rounding");
  let cases = 0;
  for (const n of [...Array.from({ length: 10 }, (_, i) => 10n**BigInt(i)), 2n**53n]) {
    for (const unit of ["g/mol", "kg/mol"]) {
      const request = "formula H" + n + "\nunit " + unit;
      const out = admit(request, "Verified");
      const bounds = out.admitted as { lo: number; hi: number };
      const exact = out.recomputed as { exact_lo: string; exact_hi: string };
      const denominator = unit === "g/mol" ? 10n**16n : 10n**19n;
      for (const upper of [false, true]) {
        // Pinned H interval in 10^-5 and Mᵤ in 10^-11 g/mol.
        const target = n * (upper ? 100811n : 100784n) * (100000000105n + (upper ? 155n : -155n));
        const [a, b = "1"] = (upper ? exact.exact_hi : exact.exact_lo).split("/");
        expect(BigInt(a!) * denominator).toBe(target * BigInt(b));
        endpoint(upper ? bounds.hi : bounds.lo, target, denominator, upper);
      }
      const narrow = admit(request + "\nsubmit narrow", "FCHEM-CLM-VERIFIER-DENY");
      const submitted = narrow.submitted as { lo: number; hi: number };
      const bits = (x: number) => new BigUint64Array(new Float64Array([x]).buffer)[0]!;
      expect(bits(submitted.lo)).toBe(bits(bounds.lo) + 1n);
      expect(submitted.hi).toBe(bounds.hi);
      cases++;
    }
  }
  console.info("FW-63.04 mass " + JSON.stringify({ cases, endpoints: 2*cases, ulp_refusals: cases }));
});

// Each symbol occurs in two adjacent formulas on opposite sides. Its
// conservation equation gives c[i] = q*c[i+1], hence c[n-1] = 1 in the
// primitive solution. These are formal compositions, not reaction claims.
const symbols = "H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc Ti V Cr Mn Fe Co Ni Cu Zn Ga Ge As Se Br Kr Rb Sr Y Zr Nb Mo Tc Ru Rh Pd Ag Cd In Sn Sb Te I Xe Cs Ba La Ce Pr Nd Pm Sm Eu Gd".split(" ");
function ladder(n: number, q: bigint) {
  const species = [symbols[0]!];
  for (let i = 0; i < n - 1; i++) {
    species.push(symbols[i]! + String(q) + (i === n - 2 ? "" : symbols[i + 1]!));
  }
  const side = (p: number) => species.filter((_, i) => i % 2 === p);
  return ["--balance", ...side(0), "--to", ...side(1)];
}

test("FW-63.04 exact coefficient growth through and beyond u64 and i128", () => {
  let accepted = 0, overflow = 0;
  const max = (1n << 127n) - 1n;
  for (const n of [2, 3, 4, 8, 16, 20, 21, 32, 39, 40, 63, 64]) {
    for (const q of [2n, 4n, 5n, 10n, 2n**63n, 2n**64n, max]) {
      const a = engine.formula(ladder(n, q));
      const limit = q**BigInt(n - 1);
      const label = n + " species, ratio " + q;
      if (limit > max) {
        check(a, "FCHEM-NUM-OVERFLOW", null, label);
        overflow++;
        continue;
      }
      expect(a.status, label + " " + a.line).toBe(0);
      const sequence = Array.from({ length: n }, (_, i) => String(q**BigInt(n - 1 - i)));
      for (const [i, side] of [a.json.reactants, a.json.products].entries()) {
        const terms = side as { coefficient: string }[];
        expect(terms.map(t => t.coefficient), label).toEqual(sequence.filter((_, j) => j % 2 === i));
      }
      accepted++;
    }
  }
  check(engine.formula(ladder(65, 2n)), "FCHEM-ID-FORMULA-SYNTAX", null, "species cap");
  console.info("FW-63.04 coefficients " + JSON.stringify({ accepted, overflow, species_cap: 64 }));
});

test("FW-63.04 every slot count has a checked witness and a checked conflict", () => {
  const sizes = [];
  for (let n = 1; n <= 64; n++) {
    const start = performance.now();
    const ok = weigh(n, "1", "0");
    const bad = weigh(n, "0.999", "0");
    expect(ok.status).toBe("compatible");
    expect(bad.status).toBe("incompatible");
    expect(Object.keys(ok.witness!.indicated_g)).toHaveLength(n);
    expect(bad.conflict).toBeDefined();
    // Both certificates contain ASCII-only labels and exact rational strings.
    sizes.push([n, JSON.stringify(ok.witness).length, JSON.stringify(bad.conflict).length,
      Math.round(1000 * (performance.now() - start))]);
  }
  check(engine.recipe(lot(65)), "FCHEM-ID-COMPOSITION-UNCLOSED", null, "slot cap");
  console.info("FW-63.04 slots " + JSON.stringify({ columns: ["slots", "witness_bytes", "conflict_bytes", "pair_us"], sizes }));
}, 30_000);
