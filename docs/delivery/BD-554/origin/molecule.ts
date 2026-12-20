/** Serialize the actual FrankenChemistry graph, without thermodynamic data. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { wrap } from "../../../../web/src/figures/engine";

// Keep graph export independent of the website's ingredient and journey files.
function refuse(cause: string, fix: string): never {
  console.error(JSON.stringify({
    colour: "Estimated", admitted: false, grants: [],
    refusal: "FCHEM-RUNG-OUT-OF-DOMAIN", cause, fix,
  }));
  process.exit(2);
}
if (process.argv.length > 3 || process.argv[2] === "") {
  refuse("Wrong number of graphs", "Supply one nonempty SMILES string.");
}
function load() {
  try {
    const source = process.env.FCHEM_GRAPH_WASM ?? new URL("../../../../web/wasm/pkg/engine.wasm", import.meta.url);
    const bytes = readFileSync(source);
    const module = new WebAssembly.Module(new Uint8Array(bytes));
    return { bytes, engine: wrap(new WebAssembly.Instance(module, {})) };
  } catch {
    return refuse("Graph engine unavailable", "Provide the repository's engine.wasm or set FCHEM_GRAPH_WASM to its reviewed build.");
  }
}
const { bytes, engine } = load();
const result = engine.smiles(process.argv[2] ?? "N#N");
if (result.status !== 0) {
  console.error(result.line);
  process.exit(2);
}
console.log(JSON.stringify({
  graph: result.json,
  wasm_sha256: createHash("sha256").update(bytes).digest("hex"),
}));
