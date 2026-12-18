/** Run the existing Rust/WASM engine, without compiling it or inferring thermal properties. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { rustAtBuild, wasmBytes } from "../../../../web/src/facts";

const engine = rustAtBuild();
const doc = await Bun.file(import.meta.dir + "/contact.toml").text();
const docs = [doc.replace(', "mix A:B"', ""), doc];
const [separate, contact] = docs.map((text, i) => {
  const answer = engine.recipe(text);
  assert.equal(answer.status, 0, answer.line);
  const report = JSON.parse(answer.line);
  assert.equal(report.authority, "unadmitted");
  assert.equal(report.admitted, false);
  assert.equal(report.bases.feed.total, "100");
  assert.equal(report.route.operation_count, i + 2);
  return report;
});
assert.equal(separate.formulation_id, contact.formulation_id);
assert.deepEqual(separate.slots, contact.slots);
assert.notEqual(separate.route.id, contact.route.id);
assert.notEqual(separate.input.document_blake3, contact.input.document_blake3);
assert.equal(engine.recipe(doc.replace("54.874", "-54.874")).status, 2);
const parsed = Bun.TOML.parse(doc) as { slot: { name: string; smiles: string }[] };
assert.equal(parsed.slot.length, 4);
const structures = parsed.slot.map(({ smiles, name }, i) => {
  const graph = JSON.parse(engine.smiles(smiles).line);
  assert.equal(graph.molecule_id, contact.slots[i].ingredient.reference);
  assert.equal(name, contact.slots[i].name);
  assert.equal(graph.formula, ["H14C8O4", "H18C10O4", "H10C6O4", "H18C10O4"][i]);
  const claim = engine.admit(`formula ${graph.formula}\nunit g/mol\nsubmit honest`);
  const mass = JSON.parse(claim.line);
  assert.equal(mass.colour, "Verified");
  assert.equal(mass.admitted.lo, graph.molar_mass.lo_f64);
  assert.equal(mass.admitted.hi, graph.molar_mass.hi_f64);
  return { name, smiles, canonical: graph.canonical, stereo: graph.stereo, mass };
});
assert.equal(contact.slots[1].ingredient.id, contact.slots[3].ingredient.id);
console.log(JSON.stringify({
  wasm: createHash("sha256").update(wasmBytes).digest("hex"), structures, separate, contact,
}));
