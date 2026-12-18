/** Issue the molecular graphs and isotope-aware stoichiometry through FrankenChemistry. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { rustAtBuild, wasmBytes } from "../../../../web/src/facts";

const engine = rustAtBuild();
const structures = {
  reporter: "COC(=O)COC(C)=O", acetyl13: "COC(=O)CO[13C](C)=O", glycolyl13: "CO[13C](=O)COC(C)=O",
  vinyl: "C=COC(C)=O", vinyl13: "C=CO[13C](C)=O", glycolate: "COC(=O)CO", glycolate13: "CO[13C](=O)CO",
  acetate: "CC(=O)O", acetate13: "C[13C](=O)O", acetoxy13: "OC(=O)CO[13C](C)=O",
  acid13: "O[13C](=O)COC(C)=O", water: "O", methanol: "CO",
  formaldehyde: "C=O", acetaldehyde: "CC=O", acetone: "CC(C)=O", butanone: "CCC(C)=O",
  methyl_formate: "COC=O", ethyl_formate: "CCOC=O", methyl_acetate: "COC(C)=O",
  ethyl_acetate: "CCOC(C)=O", methyl_propionate: "CCC(=O)OC", dimethyl_carbonate: "COC(=O)OC",
};
const graphs = Object.fromEntries(Object.entries(structures).map(([name, smiles]) => {
  const result = engine.smiles(smiles);
  assert.equal(result.status, 0, result.line);
  return [name, JSON.parse(result.line)];
}));
assert.equal(graphs.acetyl13.formula, graphs.glycolyl13.formula);
assert.notEqual(graphs.acetyl13.molecule_id, graphs.glycolyl13.molecule_id);

const paths = [
  ["vinyl13", "glycolate", "acetyl13", "acetaldehyde"],
  ["vinyl", "glycolate13", "glycolyl13", "acetaldehyde"],
  ["acetyl13", "water", "acetate13", "glycolate"],
  ["acetyl13", "water", "acetoxy13", "methanol"],
  ["glycolyl13", "water", "acetate", "glycolate13"],
  ["glycolyl13", "water", "acid13", "methanol"],
];
function balance(names: string[]) {
  const terms = names.map(name => graphs[name].formula);
  return engine.formula(["--balance", ...terms.slice(0, 2), "--to", ...terms.slice(2)]);
}
const routes = paths.map(path => {
  const result = balance(path);
  assert.equal(result.status, 0, result.line);
  return { path, balance: result.json };
});
const negative = balance(["acetyl13", "water", "acetate", "glycolate"]);
assert.notEqual(negative.status, 0);
console.log(JSON.stringify({ graphs, routes, negative: negative.json,
  wasm: createHash("sha256").update(wasmBytes).digest("hex") }));
