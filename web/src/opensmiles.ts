/** Read external examples in memory. Exercise the installed bridge and unmodified module separately. */
import { readFileSync } from "node:fs";
import { wrap } from "./figures/engine";

const [path, expected] = process.argv.slice(2);
if (process.argv.length !== 4 || !path || !expected) throw Error("supply a module and its SHA-256");
const bytes = readFileSync(path);
const sha256 = Bun.SHA256.hash(bytes, "hex");
if (sha256 !== expected) throw Error("OpenSMILES module SHA-256 mismatch");
const module = new WebAssembly.Module(bytes);
const requests: string[] = await Bun.stdin.json();
const output = (mode: "installed" | "candidate") => {
  const engine = wrap(new WebAssembly.Instance(module, {}), mode);
  return requests.map(text => {
    const { json, status } = engine.smiles(text);
    if (json.ok !== (status === 0) || (status !== 0 && status !== 2)) throw Error("invalid bridge response");
    if (status === 2) {
      if (json.molecule_id !== undefined || json.canonical !== undefined || json.admitted !== undefined ||
          !Array.isArray(json.next_actions) || !json.next_actions.length) throw Error("incomplete refusal");
      return { code: json.code };
    }
    const { canonical, molecule_id, formula, stereo, admission } = json;
    if (typeof canonical !== "string" || !canonical || json.input !== text ||
        typeof molecule_id !== "string" || !/^fchem:molecule:[0-9a-f]{64}$/.test(molecule_id) ||
        admission !== "unadmitted" || !Array.isArray(stereo)) throw Error("incomplete SMILES reading");
    const again = engine.smiles(canonical);
    return {
      id: molecule_id, formula, atoms: json.atoms, bonds: json.bonds,
      specified: stereo.filter(s => s.state === "specified").length,
      unspecified: stereo.filter(s => s.state === "unspecified").length,
      stable: again.status === 0 && again.json.molecule_id === molecule_id &&
        again.json.formula === formula && again.json.canonical === canonical,
    };
  });
};
console.log(JSON.stringify({ sha256, raw: output("candidate"), browser: output("installed") }));
