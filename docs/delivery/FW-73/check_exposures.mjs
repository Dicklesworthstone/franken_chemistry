// Run with Bun. Verify the exclusion list against the website's actual Rust graph engine.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { wrap } from "../../../web/src/figures/engine.ts";

const input = name => readFileSync(new URL(name, import.meta.url));
const engine = input("../../../web/wasm/pkg/engine.wasm");
const { smiles } = wrap(new WebAssembly.Instance(new WebAssembly.Module(engine)));
const source = input("exposed_structures.tsv");
const [head, ...rows] = source.toString().trimEnd().split("\n");
assert.equal(head, "MoleculeId\tfamily\tcarbon\tformula_Hill\tinput_smiles\texposure");
const ids = new Set();
const counts = new Map();
for (const line of rows) {
  const [id, group, size, hill, key, role] = line.split("\t");
  const n = Number(size);
  const carbon = "C".repeat(n);
  const [expected, alternate, formula] = {
    acid: [carbon + "(=O)O", "OC(=O)" + carbon.slice(1), "C" + n + "H" + (2*n) + "O2"],
    alcohol: [carbon + "O", "O" + carbon, "C" + n + "H" + (2*n+2) + "O"],
    alkane: [carbon, "C(C)" + carbon.slice(2), "C" + n + "H" + (2*n+2)],
    ketone: ["CC(=O)" + carbon.slice(2), "O=C(C)" + carbon.slice(2), "C" + n + "H" + (2*n) + "O"],
    biphenyl: ["c1ccccc1-c2ccccc2", "c1ccc(-c2ccccc2)cc1", "C12H10"],
  }[group];
  assert.equal(key, expected);
  assert.equal(hill, formula);
  const [, c, h, o] = /^C(\d+)H(\d+)(O2?)?$/.exec(hill);
  function verify(text) {
    const result = smiles(text);
    assert.equal(result.status, 0, text);
    assert.equal(result.json.admission, "unadmitted");
    assert.equal(result.json.molecule_id, id);
    assert.equal(result.json.formula, "H" + h + "C" + c + (o ?? ""));
    return result.json.canonical;
  }
  const canonical = verify(key);
  assert.equal(verify(alternate), canonical);
  assert.equal(verify(canonical), canonical);
  ids.add(id);
  counts.set(role, 1 + (counts.get(role) || 0));
}
assert.equal(ids.size, 59);
assert.deepEqual(counts, new Map([
  ["CRYSTAL:even", 20], ["CRYSTAL:partner", 5],
  ["TRANSFER:target", 19], ["TRANSFER:anchor", 14], ["TRANSFER:partner", 1],
]));
const sha = raw => createHash("sha256").update(raw).digest("hex");
console.log(JSON.stringify({ structures: ids.size, readings: 3 * rows.length, engine: sha(engine), tsv: sha(source) }));
