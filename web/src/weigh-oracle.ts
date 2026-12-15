/** bun src/weigh-oracle.ts [cases] [--allow-legacy] — check the packaged Rust module via real TOML.
 * Synthetic arithmetic only. No formulation or measurement is admitted by this exercise.
 */
import assert from "node:assert/strict";
import { rustAtBuild } from "./facts";
import { explanation } from "./figures/weigh-evidence";

type Plane = [number, number, number]; // a scale + b offset ≤ c
type Fraction = [number, number];

// All input coefficients are integers |a,b,c| ≤ 1100. A determinant is at most
// 2·1100² and every product below (even two determinants) is < 2^53.
function extrema(lines: Plane[]) {
  let lo: Fraction | undefined, hi: Fraction | undefined;
  for (let i = 0; i < lines.length; i++) {
    const [a, b, c] = lines[i]!;
    for (let j = 0; j < i; j++) {
      const [d, e, f] = lines[j]!;
      const det = a * e - b * d;
      if (!det) continue;
      const s = (c * e - b * f) * Math.sign(det);
      const o = (a * f - c * d) * Math.sign(det);
      const den = Math.abs(det);
      if (!lines.every(([x, y, z]) => x * s + y * o <= z * den)) continue;
      if (!lo || s * lo[1] < lo[0] * den) lo = [s, den];
      if (!hi || s * hi[1] > hi[0] * den) hi = [s, den];
    }
  }
  return lo && hi ? { lo, hi } : undefined;
}

function equals(actual: string, [n, d]: Fraction) {
  const [a, b = "1"] = actual.split("/");
  return BigInt(a!) * BigInt(d) === BigInt(n) * BigInt(b);
}

const engine = rustAtBuild();
const recipes = Array.from({ length: 5 }, (_, k) => {
  const masses = [7, 3, 5, 4, 6, 8].slice(0, k + 2);
  const recipe = `schema = "fchem.recipe.v1"
values = "illustrative"
entry_basis = "mass_g"
conversions = "PU-CONV-1"
slot = [
${masses.map((m, i) => `{ name="slot${i}", role="catalyst", package="A", smiles="CC", amount="${m}" }`).join(",\n")}
]`;
  const compiled = engine.recipe(recipe);
  assert.equal(compiled.status, 0, compiled.line);
  return { masses, prefix: `${recipe}
%%RECORD%%
schema="fchem.weighing.v1"
origin="illustrative"
formulation_id="${compiled.json.formulation_id}"
programmed_total_g="${masses.reduce((a, b) => a + b)}"
source="synthetic arithmetic control"
calibration_source="synthetic common balance"
` };
});

const cases = Number(process.argv[2] ?? 100_000);
const allowLegacy = process.argv[3] === "--allow-legacy";
assert(Number.isSafeInteger(cases) && cases >= 100 && cases <= 100_000);
const counts = { cases, seed: 570002, compatible: 0, incompatible: 0, certificates: 0, bySlots: [0, 0, 0, 0, 0] };
let state = counts.seed;
function below(n: number) {
  state ^= state << 13;
  state ^= state >>> 17;
  state ^= state << 5;
  return (state >>> 0) % n;
}
for (let t = 0; t < cases; t++) {
  const k = t % recipes.length;
  const { masses, prefix } = recipes[k]!;
  const d = 4 + below(97);
  const span = (lo: number, hi: number) => `["${lo}/${d}","${hi}/${d}"]`;
  // One quarter deliberately contains the identity calibration. The rest can be degenerate.
  const control = t % 4 === 0, h = Math.floor(d / 4);
  const sl = d - h + below((control ? h : 2 * h) + 1);
  const sh = (control ? d : sl) + below(3 * h + 1);
  const ol = below((control ? d : d + 2 * h) + 1) - d;
  const oh = (control ? 0 : ol) + below(3 * h + 1);
  const lines: Plane[] = [[-d, 0, -sl], [d, 0, sh], [0, -d, -ol], [0, d, oh]];
  let record = prefix + `scale=${span(sl, sh)}\noffset_g=${span(ol, oh)}\n[indicated_g]\n`;
  masses.forEach((m, i) => {
    const l = m * d - d + below((control ? d : 2 * d) + 1);
    const u = (control ? m * d : l) + below(d + 1);
    lines.push([-u, -d, -m * d], [l, d, m * d]);
    record += `slot${i}=${span(l, u)}\n`;
  });
  const answer = engine.weighed(record + "%%ARGS%%\n--check-command");
  const expected = extrema(lines);
  const cm = answer.json.command_match as Record<string, any>;
  try {
    assert.equal(answer.status, 0);
    assert.equal(cm.status, expected ? "compatible" : "incompatible");
    if (expected) {
      assert(equals(cm.feasible_scale.lo, expected.lo) && equals(cm.feasible_scale.hi, expected.hi));
      explanation(answer.json, true);
      counts.compatible++;
    } else {
      assert.equal(cm.witness, null);
      assert.equal(cm.feasible_scale, null);
      if (!allowLegacy || "conflict" in cm) {
        assert.equal(explanation(answer.json, true)?.source, "engine");
        counts.certificates++;
      }
      counts.incompatible++;
    }
    counts.bySlots[k]!++;
  } catch (cause) {
    throw Error(`case ${t} of seed ${counts.seed}\n${record}\n${answer.line}`, { cause });
  }
}
assert(counts.compatible >= cases / 10 && counts.incompatible >= cases / 10);
assert(counts.certificates === counts.incompatible || counts.certificates === 0);
console.log(JSON.stringify({ ...counts, allowLegacy }));
