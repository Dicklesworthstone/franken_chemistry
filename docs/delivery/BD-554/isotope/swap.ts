/** Can atom balance detect the wrong carbonyl position? Read the original graph packet on stdin. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { rustAtBuild, wasmBytes } from "../../../../web/src/facts";

const { graphs, wasm, routes } = JSON.parse(readFileSync(0, "utf8"));
assert.equal(createHash("sha256").update(wasmBytes).digest("hex"), wasm);
const engine = rustAtBuild();
// Each product heavy atom points to its proposed precursor index, counting
// consecutively across reactants. Acyl–oxygen cleavage is a hypothesis.
const transfer = [6, 7, 8, 9, 10, 11, 3, 4, 5, 0, 1, 2];
const acetylCut = [7, 6, 8, 9, 0, 1, 2, 3, 4, 5];
const methylCut = [9, 2, 3, 4, 5, 6, 7, 8, 0, 1];
const maps = [transfer, transfer, acetylCut, methylCut, acetylCut, methylCut];

function followsMap(path: string[], map: number[]) {
  const atoms = (names: string[]) => names.flatMap(name => graphs[name].atoms);
  const before = atoms(path.slice(0, 2));
  const after = atoms(path.slice(2));
  assert.equal(before.length, after.length);
  assert.deepEqual([...map].sort((a,b) => a - b), before.map((_, i) => i));
  return map.every((source, k) =>
    before[source].el === after[k].el && before[source].iso === after[k].iso);
}
assert.equal(routes.length, maps.length);
for (const [i, map] of maps.entries()) assert.ok(followsMap(routes[i].path, map));
const counterfactuals = [
  ["vinyl13", "glycolate", "glycolyl13", "acetaldehyde"],
  ["vinyl", "glycolate13", "acetyl13", "acetaldehyde"],
];
for (const [i, path] of counterfactuals.entries()) {
  const terms = path.map(name => graphs[name].formula);
  const result = engine.formula(["--balance", ...terms.slice(0, 2), "--to", ...terms.slice(2)]);
  assert.equal(result.status, 0);
  assert.deepEqual(result.json, routes[i].balance);
  assert.ok(!followsMap(path, transfer));
}
console.log("6/6 proposed heavy-atom maps preserve isotopes. Both swaps pass formula balance and fail the maps.");
