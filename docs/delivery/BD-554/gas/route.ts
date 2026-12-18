/** Issue five nominal compositions and two routes to the center with existing Rust/WASM.
 * Prefer molecular identity. Older engines need the two illustrative specifications below.
 */
import assert from "node:assert/strict";
import { rustAtBuild } from "../../../../web/src/facts";

const engine = rustAtBuild();
const { recipes } = await Bun.file("blends.json").json();
const specs: Record<string, string> = {};
const graphStatus: Record<string, string | number> = {};
function identity(formula: string) {
  const smiles = formula === "CO2" ? "O=C=O" : `[${formula}]`;
  const { status, json, line } = engine.smiles(smiles);
  if (status === 0) {
    assert.equal(json.formula, formula, line);
    assert.equal(json.admission, "unadmitted", line);
    graphStatus[smiles] = 0;
    return `smiles = "${smiles}"`;
  }
  // Never turn an unrelated parse, valence or recipe error into a grade.
  assert.ok(formula === "He" || formula === "Ar", line);
  assert.equal(status, 2, line);
  assert.equal(json.code, "FCHEM-IO-SMILES-VALENCE", line);
  assert.equal(json.reason, `atom 0 (${formula}, charge +0) has no allowed-valence row; computed valence 0`, line);
  graphStatus[smiles] = json.code;
  const text = `Illustrative single component ${formula}. Normal terrestrial isotope composition. No lot or purity certificate. Revision 1.\n`;
  specs[formula] = text;
  const result = Bun.spawnSync(["b3sum", "--no-names"], { stdin: Buffer.from(text) });
  assert.equal(result.exitCode, 0);
  const digest = result.stdout.toString().trim();
  return `grade = "ILLUSTRATIVE-${formula}", spec = "blake3:${digest}", spec_revision = "1", tier = "T-OPEN"`;
}

const gases = ["Ar", "CO2", "He"];
const identities = Object.fromEntries(gases.map(g => [g, identity(g)]));
function issue(names: string[]) {
  const slots: string[] = [], ops: string[] = [];
  names.forEach((name, index) => {
    const bank = index ? "B" : "A";
    for (const g of gases) {
      const amount = (recipes[name].grams_per_mol[g] / names.length).toFixed(9);
      slots.push(`{ name = "${bank}_${g}", package = "${bank}", role = "matrix", ${identities[g]}, amount = "${amount}" }`);
    }
    ops.push("premix " + gases.map(g => bank + "_" + g).join("+"));
  });
  if (names.length === 2) ops.push("mix A:B");
  const doc = [
    'schema = "fchem.recipe.v1"', 'values = "illustrative"', 'entry_basis = "mass_g"',
    'conversions = "PU-CONV-1"', 'slot = [', slots.join(",\n"), "]", "[route]",
    "ops = " + JSON.stringify(ops), "",
  ].join("\n");
  const answer = engine.recipe(doc);
  assert.equal(answer.status, 0, answer.line);
  const result = JSON.parse(answer.line);
  assert.equal(result.admitted, false);
  assert.equal(result.route.operation_count, ops.length);
  assert.equal(result.slots.length, slots.length);
  return { doc, result };
}

const reports = Object.fromEntries(Object.keys(recipes).map(name => [name, issue([name])]));
for (const axis of ["speed", "density"]) {
  reports[axis + "_pool"] = issue([axis + "-1", axis + "1"]);
}
console.log(JSON.stringify({ specs, graphStatus, reports }));
