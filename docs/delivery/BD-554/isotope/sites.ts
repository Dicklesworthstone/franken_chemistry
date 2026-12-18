/** Enumerate distinct carbonyl-13C placements using Rust identities and atom/bond checks. */
import { createHash } from "node:crypto";
import { isDeepStrictEqual } from "node:util";
import { readFileSync } from "node:fs";
import { wrap } from "../../../../web/src/figures/engine";

const bytes = readFileSync(new URL("../../../../web/wasm/pkg/engine.wasm", import.meta.url));
const engine = wrap(new WebAssembly.Instance(new WebAssembly.Module(bytes), {}));
const wasm = createHash("sha256").update(bytes).digest("hex");

type Atom = { el: string; h: number; q: number; iso: number | null };
type Bond = { a: number; b: number; o: number; aromatic: boolean };
type Graph = {
  canonical: string; molecule_id: string; atoms: Atom[]; bonds: Bond[]; formula: string;
  stereo: unknown[]; rings: number; admission: "unadmitted";
};
const unadmitted = { admitted: false, grants: [] };

function refusal(reason: string, action: string, code = "FCHEM-RUNG-OUT-OF-DOMAIN") {
  return { ...unadmitted, refusal: code, reason, action };
}
function read(text: string) {
  const { status, json } = engine.smiles(text);
  if (status !== 0)
    return refusal(String(json.reason), (json.next_actions as string[]).join(" "), String(json.code));
  if (json.schema !== "fchem.smiles.v1" || json.admission !== "unadmitted")
    return refusal("Unsupported engine response", "Check the Rust SMILES engine version.");
  return json as Graph;
}

export function sites(input: string) {
  const action = "Use a neutral open-chain C/O molecule with two different C=O sites, no other multiple bonds, " +
    "no stereo or isotope annotations, at most 9 heavy atoms and 17 atoms including hydrogens.";
  if (!input || input.length > 96 || !/^[CO()=\-]+$/.test(input))
    return refusal("Unsupported structure or SMILES token", action);
  const original = read(input);
  if ("refusal" in original) return original;
  // Index the canonical spelling so a different input order cannot change the recommended site.
  const parent = read(original.canonical);
  if ("refusal" in parent) return parent;
  const { canonical, atoms, bonds } = parent;
  if (parent.molecule_id !== original.molecule_id || !/^[CO()=\-]+$/.test(canonical)
      || canonical.replace(/[^CO]/g, "") !== atoms.map(a => a.el).join("")
      || atoms.some(a => a.q !== 0 || a.iso !== null) || parent.rings || parent.stereo.length
      || atoms.length > 9 || atoms.reduce((n, a) => n + a.h + 1, 0) > 17 || bonds.length !== atoms.length - 1)
    return refusal("Parent graph outside the supported calculation", action);

  const indices: number[] = [];
  for (const edge of bonds) {
    const a = atoms[edge.a], b = atoms[edge.b];
    if (!a || !b) return refusal("Bond refers to a missing atom", "Check the Rust graph version.");
    if (edge.o === 1 && !edge.aromatic && !(a.el === "O" && b.el === "O")) continue;
    if (edge.o !== 2 || edge.aromatic || a.el === b.el)
      return refusal("Unsupported bond", action);
    indices.push(a.el === "C" ? edge.a : edge.b);
  }
  if (indices.length !== 2 || indices[0] === indices[1])
    return refusal("Expected two separate carbonyl carbons", action);

  const candidates: { index: number; graph: Graph }[] = [];
  for (const index of indices.sort((a, b) => a - b)) {
    const carbon = atoms[index];
    if (!carbon || carbon.el !== "C" || ![0, 1].includes(carbon.h))
      return refusal("Unexpected carbonyl carbon", action);
    let i = 0;
    const label = carbon.h === 1 ? "[13CH]" : "[13C]";
    const marked = canonical.replace(/[CO]/g, el => i++ === index ? label : el);
    const graph = read(marked);
    if ("refusal" in graph) return graph;
    const expected = atoms.map((atom, n) => n === index ? { ...atom, iso: 13 } : atom);
    if (!isDeepStrictEqual(graph.atoms, expected) || !isDeepStrictEqual(graph.bonds, bonds)
        || graph.molecule_id === parent.molecule_id)
      return refusal("The isotope substitution changed the graph", "Inspect the parent and labeled atom maps.");
    candidates.push({ index, graph });
  }
  const [left, right] = candidates.map(c => c.graph);
  if (!left || !right) return refusal("Missing label candidate", action);
  if (left.formula !== right.formula)
    return refusal("Unequal isotope inventories", "Check both molecular formulas.");
  if (left.molecule_id === right.molecule_id)
    return refusal("Symmetry gives both label placements the same molecular identity", action);
  return { ...unadmitted, wasm, parent, candidates };
}

if (import.meta.main) {
  const result = sites(process.argv.length === 3 ? process.argv[2] ?? "" : "");
  console.log(JSON.stringify(result));
  if ("refusal" in result) process.exitCode = 2;
}
