/** FW-64.04. Finite bookkeeping test. No inference about whether a reaction occurs. */
import { expect, test } from "bun:test";
import { censusEngine } from "./census-engine";

// The four columns after the two names are explicit H, C, N, O atom counts.
// The reference equations never call the engine's formula parser.
const pool = [
  ["H2",   "H2",   2, 0, 0, 0],
  ["O2",   "O2",   0, 0, 0, 2],
  ["H2O",  "H2O",  2, 0, 0, 1],
  ["CO2",  "CO2",  0, 1, 0, 2],
  ["CO",   "CO",   0, 1, 0, 1],
  ["CH4",  "H4C",  4, 1, 0, 0],
  ["C2H6", "H6C2", 6, 2, 0, 0],
  ["N2",   "N2",   0, 0, 2, 0],
  ["NH3",  "H3N",  3, 0, 1, 0],
  ["NO2",  "NO2",  0, 0, 1, 2],
  ["HNO3", "HNO3", 1, 0, 1, 3],
  ["H2O2", "H2O2", 2, 0, 0, 2],
] as const;
type Species = (typeof pool)[number];
const elements = [2, 3, 4, 5] as const;

function determinant(rows: bigint[][]): bigint {
  if (rows.length === 1) return rows[0]![0]!;
  return rows[0]!.reduce((sum, a, i) => {
    const minor = rows.slice(1).map(row => row.filter((_, j) => j !== i));
    return sum + (i % 2 ? -a : a) * determinant(minor);
  }, 0n);
}

function conserves(rows: bigint[][], coefficients: bigint[]): boolean {
  return rows.every(row => row.reduce((sum, a, i) => sum + a * coefficients[i]!, 0n) === 0n);
}

// For k species, any k-1 independent rows give a nonzero signed vector
// of maximal minors spanning their rational kernel. If it fails another
// row, rank is k. If every such minor vanishes, rank is at most k-2.
// This is independent of the Rust solver's exact row elimination.
function classify(rows: bigint[][]) {
  const k = rows[0]!.length;
  for (let mask = 1; mask < 1 << rows.length; mask++) {
    const chosen = rows.filter((_, i) => mask & (1 << i));
    if (chosen.length !== k - 1) continue;
    const ray = rows[0]!.map((_, i) => {
      const minor = chosen.map(row => row.filter((_, j) => i !== j));
      return (i % 2 ? -1n : 1n) * determinant(minor);
    });
    if (ray.every(x => x === 0n)) continue;
    if (!conserves(rows, ray)) return "full_rank";
    if (ray.includes(0n)) return "unused_species";
    return ray.every(x => (x > 0n) === (ray[0]! > 0n)) ? "unique" : "wrong_sides";
  }
  return "ambiguous";
}

function gcd(a: bigint, b: bigint): bigint {
  return b === 0n ? a : gcd(b, a % b);
}

const engine = censusEngine();
function solve(left: Species[], right: Species[]): bigint[] | null {
  const args = ["--balance", ...left.map(x => x[0]), "--to", ...right.map(x => x[0])];
  const { status, json, line } = engine.formula(args);
  if (status !== 0) {
    expect(status, line).toBe(2);
    expect(json.ok, line).toBe(false);
    expect(json.code, line).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
    expect(json.next_actions, line).toBeArray();
    expect(json.next_actions, line).not.toHaveLength(0);
    return null;
  }
  expect(json.schema, line).toBe("fchem.balance.v1");
  expect(json.ok, line).toBe(true);
  expect(json.authority, line).toBe("unadmitted");
  expect(json.grants, line).toEqual([]);
  function side(field: string, expected: Species[]): bigint[] {
    const terms = json[field] as { canonical: string; coefficient: string }[];
    expect(terms.map(t => t.canonical), line).toEqual(expected.map(s => s[1]));
    return terms.map(term => {
      expect(term.coefficient, line).toMatch(/^[1-9][0-9]*$/);
      return BigInt(term.coefficient);
    });
  }
  return [...side("reactants", left), ...side("products", right)];
}

function check(left: Species[], right: Species[], balance: typeof solve) {
  const rows = elements.map(i => [...left.map(s => -BigInt(s[i])), ...right.map(s => BigInt(s[i]))]);
  const kind = classify(rows);
  const coefficients = balance(left, right);
  const label = left.map(s => s[0]).join("+") + " -> " + right.map(s => s[0]).join("+");
  if (coefficients === null) {
    if (kind === "unique") throw new Error("refused a unique positive balance for " + label);
  } else {
    if (coefficients.length !== left.length + right.length || !conserves(rows, coefficients)) {
      throw new Error("conservation failure for " + label);
    }
    expect(coefficients.every(c => c > 0n), label).toBe(true);
    expect(coefficients.reduce(gcd), label).toBe(1n);
    expect(kind, label).toBe("unique");
  }
  return kind;
}

test("FW-64.04 the checker rejects all ones, blanket refusal and nonprimitive multiples", () => {
  const water = (balance: typeof solve) => check([pool[0], pool[1]], [pool[2]], balance);
  expect(() => water(() => [1n, 1n, 1n])).toThrow("conservation failure");
  expect(() => water(() => null)).toThrow("refused a unique positive balance");
  expect(() => water(() => [4n, 2n, 4n])).toThrow();
});

test("FW-64.04 every disjoint one or two species per side in the twelve-species pool", () => {
  const sides: Species[][] = [];
  for (const [i, a] of pool.entries()) {
    sides.push([a]);
    for (const b of pool.slice(i + 1)) sides.push([a, b]);
  }
  const counts = { unique: 0, full_rank: 0, unused_species: 0, wrong_sides: 0, ambiguous: 0 };
  for (const left of sides) {
    for (const right of sides) {
      if (left.some(s => right.includes(s))) continue;
      counts[check(left, right, solve)]++;
    }
  }
  // Unordered species within a side. The reverse reaction is a separate case.
  const total = 12 * (11 + 55) + 66 * (10 + 45);
  const refused = counts.full_rank + counts.unused_species + counts.wrong_sides + counts.ambiguous;
  expect(counts.unique + refused).toBe(total);
  for (const n of Object.values(counts)) expect(n).toBeGreaterThan(0);
  console.info("FW-64.04 census " + JSON.stringify({ total, answered: counts.unique, refused, counts }));
});
