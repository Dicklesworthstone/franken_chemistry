/** FW-66.03. Derive the display independently from element counts, never from the canonical string. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { censusEngine } from "./census-engine";
import { hill } from "./figures/shared";

type Atom = { symbol: string; isotope: number | null; count: string };
type Formula = { atoms: Atom[]; charge: string; canonical: string };
const engine = censusEngine();
const read = (name: string) => readFileSync(new URL("../../crates/fchem-elements/" + name, import.meta.url), "utf8");

function reference({ atoms, charge }: Formula) {
  const groups = new Map<string, Atom[]>();
  for (const a of atoms) {
    if (!groups.has(a.symbol)) groups.set(a.symbol, []);
    groups.get(a.symbol)!.push(a);
  }
  const order = [...groups.keys()].sort();
  if (groups.has("C")) {
    for (const key of ["H", "C"]) {
      const i = order.indexOf(key);
      if (i >= 0) order.unshift(...order.splice(i, 1));
    }
  }
  let text = "";
  for (const key of order) {
    for (const { isotope, count } of groups.get(key)!.sort((a, b) => (a.isotope ?? 0) - (b.isotope ?? 0))) {
      if (isotope !== null) text += "[" + isotope + "]";
      text += key;
      if (count !== "1") text += count;
    }
  }
  const q = BigInt(charge);
  if (q) text += q > 0n ? "+" : "-";
  if (q > 1n || q < -1n) text += String(q > 0n ? q : -q);
  return text;
}

function compare(input: string, write = hill) {
  const result = engine.formula([input]);
  if (result.status) throw Error(input + " refused: " + result.line);
  const f = result.json as Formula;
  const expected = reference(f);
  const shown = write(f.canonical);
  if (expected !== shown) throw Error(input + " expected " + expected + ", saw " + shown);
  const replay = engine.formula([shown]);
  expect(replay.status, input).toBe(0);
  expect(replay.json.canonical, input).toBe(f.canonical);
  return shown;
}

test("FW-66.03 every element alone and in every ordered pair retains its count and identity", () => {
  const rows = [...read("data/ciaaw-2024.tsv").matchAll(/^(weight|absent)\t(\d+)\t([A-Z][a-z]?)\t/gm)];
  expect(rows.filter(r => r[1] === "weight")).toHaveLength(84);
  const elements = rows.map(r => r[3]!);
  expect(new Set(elements).size).toBe(118);
  expect(elements).toHaveLength(118);
  for (const a of elements) {
    expect(compare(a)).toBe(a);
    for (const b of elements) compare(a + "2" + b + "3");
  }
}, 30_000);

test("FW-66.03 formula fixtures, molecular formulas, isotope labels and sign-first charges", () => {
  const cases = Bun.TOML.parse(read("tests/data/edges.toml")) as {
    formula: [string, string, string][];
    smiles: [string, string, string, string][];
  };
  expect(cases.formula).toHaveLength(33);
  expect(cases.smiles).toHaveLength(26);
  for (const [text, expected] of cases.formula) {
    const a = engine.formula([text]);
    if (expected.startsWith("FCHEM-")) {
      expect(a.status, text).toBe(2);
      expect(a.json.code, text).toBe(expected);
    } else {
      expect(a.json.canonical, text).toBe(expected);
      compare(text);
    }
  }
  for (const [text, expected] of cases.smiles) {
    if (!expected.startsWith("FCHEM-")) {
      expect(engine.smiles(text).json.formula, text).toBe(expected);
      compare(expected);
    }
  }
  for (const [input, want] of [
    ["HFBr", "BrFH"], ["ClCBr", "CBrCl"], ["[2]H2O", "[2]H2O"],
    ["[14]C[13]CCH[2]H2-3", "C[13]C[14]CH[2]H2-3"], ["[13]CBrH3", "[13]CH3Br"],
    ["CuSO4·5H2O", "CuH10O9S"], ["[2]HB+9007199254740993", "B[2]H+9007199254740993"],
  ] as const) expect(compare(input)).toBe(want);
  expect(engine.formula(["D2O"]).json.code).toBe("FCHEM-ID-UNKNOWN-ELEMENT");
});

test("FW-66.03 hydrogen before carbon fails even when the composition round trips", () => {
  expect(() => compare("CH4", () => "H4C")).toThrow("expected CH4, saw H4C");
  expect(hill("[14]C[13]CC")).toBe("C[13]C[14]C");
});
