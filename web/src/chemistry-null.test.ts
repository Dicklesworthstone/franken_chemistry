/** FW-60.02. Public Rust WASM paths only. A passing example does not qualify a whole gate. */
import { expect, test } from "bun:test";
import { rustAtBuild } from "./facts";

const engine = rustAtBuild();

function spellings(tokens: string[]): string[] {
  if (!tokens.length) return [""];
  return tokens.flatMap((token, i) => spellings(tokens.filter((_, j) => j !== i)).map(rest => token + rest));
}

test("FW-60.02 equal exposures retain history identity across decimal formats but not reversals", () => {
  // Public history ID upstream of G-ID-01. Same wet and hot segments as the Rust bridge test.
  const wet = ["604800", "313.15", "0.85", "0", "0"];
  const hot = ["7200", "353.15", "0", "0", "0"];
  function segment(values: string[], mask: number) {
    const v = values.map((s, i) => mask & (1 << i) ? s + (s.includes(".") ? "0" : ".0") : s);
    return `exposure ${v[0]} ${v[1]} ${v[2]} air ${v[3]} ${v[4]}`;
  }
  const histories = new Set<string>();
  const ids = [new Set<string>(), new Set<string>()] as const;
  for (let mask = 0; mask < 1024; mask++) {
    const a = segment(wet, mask);
    const b = segment(hot, mask >> 5);
    for (const order of [0, 1] as const) {
      const text = (order === 0 ? [a, b] : [b, a]).join("\n");
      histories.add(text);
      const result = engine.history(text);
      expect(result.status, text).toBe(0);
      expect(result.json.total_duration_s).toBe("612000");
      expect(result.json.segments).toBe(2);
      const id = result.json.id as string;
      expect(id).toMatch(/^fchem:exposure:[0-9a-f]{64}$/);
      ids[order].add(id);
    }
  }
  expect(histories.size).toBe(2048);
  expect(ids[0].size).toBe(1);
  expect(ids[1].size).toBe(1);
  expect(new Set([...ids[0], ...ids[1]]).size).toBe(2);
});

test("FW-60.02 conservation survives reordered formulas and still detects every missing H", () => {
  // G-VV-CG0-01 / CG3-01. Exercise the PD-13 pair through the public reaction checker.
  const reference = engine.formula(["--reaction", "-1", "C2H3NO", "-1", "CH4O", "1", "C3H7NO2"]);
  expect(reference.status, reference.line).toBe(0);
  expect(reference.json.grants).toEqual([]);
  const seen = new Set<string>();
  for (const a of spellings(["C2", "H3", "N", "O"])) {
    for (const b of spellings(["C", "H4", "O"])) {
      for (const product of ["C3H7NO2", "NO2H7C3"]) {
        for (const order of spellings(["0", "1", "2"])) {
          const terms = [["-1", a], ["-1", b], ["1", product]];
          const args = ["--reaction", ...Array.from(order).flatMap(i => terms[Number(i)]!)];
          seen.add(args.join(" "));
          expect(engine.formula(args).line, args.join(" ")).toBe(reference.line);
          const broken = engine.formula(args.map(s => s.replace("H7", "H6")));
          expect(broken.status, broken.line).toBe(2);
          expect(broken.json.code).toBe("FCHEM-ID-COMPOSITION-UNCLOSED");
          expect(broken.json.reason).toContain("element H");
        }
      }
    }
  }
  expect(seen.size).toBe(1728);
}, 30000);

test("FW-60.02 alternate graph traversals preserve identity and isotope position", () => {
  // G-RUNG-01 and the permutation arm of CG3-01. The oxygen is closer to
  // the first chain end, so reversal cannot identify two different label sites.
  const ids = new Set<string>();
  const inputs = new Set<string>();
  for (let n = 6; n <= 14; n++) {
    for (let oh = 2; oh <= Math.floor(n / 2); oh++) {
      for (let label = 1; label <= n; label++) {
        if (label === oh) continue;
        const isotope = label === 1 || label === n ? "[13CH3]" : "[13CH2]";
        const chain = Array.from({ length: n }, (_, i) => i + 1 === label ? isotope : "C");
        const left = chain.slice(0, oh - 1);
        const right = chain.slice(oh);
        const labels = new Set<string>();
        const canonical = new Set<string>();
        for (const [near, far] of [[left, right], [[...right].reverse(), [...left].reverse()]] as const) {
          const begin = near.join("");
          const end = far.join("");
          const branch = [...near].reverse().join("");
          // Read from one end or from oxygen. The labelled arm must stay attached to its site.
          for (const text of [begin + "C(O)" + end, begin + "C(" + end + ")O", "OC(" + branch + ")" + end]) {
            inputs.add(text);
            const graph = engine.smiles(text);
            expect(graph.status, text).toBe(0);
            const { formula, molecule_id, canonical: written } = JSON.parse(graph.line);
            expect(formula).toBe(`H${2*n+2}C${n-1}[13]CO`);
            labels.add(molecule_id);
            canonical.add(written);
            const back = engine.smiles(written);
            expect(back.status, written).toBe(0);
            expect(back.json.molecule_id).toBe(molecule_id);
            expect(back.json.canonical).toBe(written);
          }
        }
        expect(labels.size).toBe(1);
        expect(canonical.size).toBe(1);
        const id = [...labels][0]!;
        expect(ids.has(id)).toBe(false);
        ids.add(id);
      }
    }
  }
  expect(ids.size).toBe(336);
  expect(inputs.size).toBe(2016);
}, 30000);

function ratio(a: number, b: number) {
  let x = a, y = b;
  while (y) [x, y] = [y, x % y];
  const value = b === x ? String(a / x) : `${a / x}/${b / x}`;
  return { lo: value, hi: value };
}

test("FW-60.02 two-slice GPC moments agree for number and weight traces", () => {
  // CG0-12 tabulated distributions. Exact integer products here are below 2^53.
  for (let a = 1; a <= 32; a++) {
    for (let b = 1; b <= 32; b++) {
      const count = a + b, mass = 100*a + 300*b, second = 10000*a + 90000*b;
      for (const [basis, x, y] of [["number", a, b], ["weight", 100*a, 300*b]] as const) {
        const trace = engine.mwd(`${basis}\nsynthetic\n100 ${x}\n300 ${y}`);
        expect(trace.status, trace.line).toBe(0);
        expect(trace.json.mn).toEqual(ratio(mass, count));
        expect(trace.json.mw).toEqual(ratio(second, mass));
        expect(trace.json.dispersity).toEqual(ratio(second*count, mass*mass));
      }
    }
  }
  for (const rows of ["100 1\n100 1", "300 1\n100 1", "100 1\n300 -1", "100 0\n300 0"]) {
    const invalid = engine.mwd("number\nsynthetic\n" + rows);
    expect(invalid.status, invalid.line).toBe(2);
    expect(invalid.json.code).toBe("FCHEM-IO-MWD-INVALID");
  }
}, 15000);
