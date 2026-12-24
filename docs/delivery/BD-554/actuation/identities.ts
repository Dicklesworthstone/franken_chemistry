/** Fix the molecular inventory with FrankenChemistry's Rust parser before any electronic calculation. */
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { wrap } from "../../../../web/src/figures/engine";

const bytes = readFileSync(new URL("../../../../web/wasm/pkg/engine.wasm", import.meta.url));
const engine = wrap(new WebAssembly.Instance(new WebAssembly.Module(bytes), {}));
const inventory = [
  ["acetonitrile", "CC#N", "H3C2N"],
  ["benzonitrile", "N#Cc1ccccc1", "H5C7N"],
  ["N-methylacetamide", "CNC(=O)C", "H7C3NO"],
  ["ethane", "CC", "H6C2"],
] as const;

const rotors = [
  ["biphenyl", "c1ccccc1-c1ccccc1", "H10C12"],
  ["2-CN", "c1ccccc1-c1c(C#N)cccc1", "H9C13N"],
  ["3-CN", "c1ccccc1-c1cc(C#N)ccc1", "H9C13N"],
  ["4-CN", "c1ccccc1-c1ccc(C#N)cc1", "H9C13N"],
  ["2,3-CN", "c1ccccc1-c1c(C#N)c(C#N)ccc1", "H8C14N2"],
  ["2,6-CN", "c1ccccc1-c1c(C#N)cccc1C#N", "H8C14N2"],
] as const;

const substitutions = [
  ["N2-2,3-CN", "n1cccnc1-c1c(C#N)c(C#N)ccc1", "H6C12N4"],
  ["N2-3-CN", "n1cccnc1-c1cc(C#N)ccc1", "H7C11N3"],
  ["3-CN-5-NH2", "c1ccccc1-c1cc(C#N)cc(N)c1", "H10C13N2"],
] as const;

// The axle in these explicit two-terminal probes is 7-8, except for the bare 5-6 core.
const anchors = [
  ["N1-core", "c1cccnc1-c1c(C#N)c(C#N)ccc1", "H7C13N3"],
  ["Ph-45", "c1cc(C#C)ccc1-c1c(C#N)c(C#N)cc(C#C)c1", "H8C18N2"],
  ["N1-45", "c1cc(C#C)cnc1-c1c(C#N)c(C#N)cc(C#C)c1", "H7C17N3"],
  ["N2-45", "n1cc(C#C)cnc1-c1c(C#N)c(C#N)cc(C#C)c1", "H6C16N4"],
  ["N2-44", "n1cc(C#C)cnc1-c1c(C#N)c(C#N)c(C#C)cc1", "H6C16N4"],
] as const;

const planar = [
  ["N2-35", "n1c(C#C)ccnc1-c1c(C#N)c(C#N)cc(C#C)c1", "H6C16N4"],
  ["N2-34", "n1c(C#C)ccnc1-c1c(C#N)c(C#N)c(C#C)cc1", "H6C16N4"],
  ["N1-35", "c1c(C#C)ccnc1-c1c(C#N)c(C#N)cc(C#C)c1", "H7C17N3"],
  ["Ph-35", "c1c(C#C)cccc1-c1c(C#N)c(C#N)cc(C#C)c1", "H8C18N2"],
] as const;

// Neutral free monomer connectivity interpreted from arXiv:2608.07942 Fig. 2a.
function mesogen(n: number, rearranged = false, cyano = true): readonly [string, string, string] {
  const link = rearranged ? "C".repeat(n + 1) + "O" : "C".repeat(n) + "OC";
  const group = cyano ? "(C#N)" : "";
  const smiles = "C=CC(=O)O" + link + "c1cc(F)c(C(=O)Oc2ccc(C(=O)Oc3cc(F)c" + group + "c(F)c3)cc2)c(F)c1";
  const name = rearranged ? "aryl-ether" : cyano ? "RFM-" + n : "no-CN";
  return [name, smiles, cyano ? `H${2*n + 13}C${n + 25}NO7F4` : `H${2*n + 14}C${n + 24}O7F4`];
}

const mesogens = [
  mesogen(4), mesogen(5), mesogen(6), mesogen(5, true), mesogen(5, false, false),
  ["HDDA", "C=CC(=O)OCCCCCCOC(=O)C=C", "H18C12O4"],
] as const;

const commonHead = "OCc1cc(F)c(C(=O)Oc2ccc(C(=O)Oc3cc(F)c(C#N)c(F)c3)cc2)c(F)c1";
const junctions = [
  ["J2", "C=CC(=O)OCC(COC(=O)C=C)C" + commonHead, "H23C32NO9F4"],
  ["J3", "C=CC(=O)OCC(COC(=O)C=C)(COC(=O)C=C)C" + commonHead, "H27C36NO11F4"],
  ["PETA", "C=CC(=O)OCC(COC(=O)C=C)(COC(=O)C=C)CO", "H18C14O7"],
] as const;

function isomer(name: "Near" | "Middle" | "Far"): readonly [string, string, string] {
  const branch = (pos: string) => name === pos ? "(OC(=O)C=C)" : "";
  const [n, m, f] = ["Near", "Middle", "Far"].map(branch);
  const head = "Oc3c" + f + "c(F)c(C#N)c(F)c3" + f;
  const mid = "Oc2c" + m + "cc(C(=O)" + head + ")cc2" + m;
  const smiles = "C=CC(=O)OCCOCc1c" + n + "c(F)c(C(=O)" + mid + ")c(F)c1" + n;
  return [name, smiles, "H21C33NO11F4"];
}
const isomers = [isomer("Near"), isomer("Middle"), isomer("Far")] as const;
const nearRing = isomer("Near")[1].slice("C=CC(=O)OCCOC".length);
const caps = [
  isomer("Near"),
  ["Benzyl", "C=CC(=O)OC" + nearRing, "H17C31NO10F4"],
  ["Direct", "C=CC(=O)O" + nearRing, "H15C30NO10F4"],
] as const;

const core = commonHead.slice("OC".length);
const adamantane = (group: string) =>
  "C12(" + group + ")CC3(" + group + ")CC(" + group + ")(C1)CC(C3)(C2)" + core;
const tripods = [
  ["C3", "C(C#C)(C#C)(C#C)" + core, "H11C28NO4F4"],
  ["A3", adamantane("C#C"), "H23C37NO4F4"],
  ["A2", adamantane("C=C"), "H29C37NO4F4"],
  ["A1", adamantane("CC"), "H35C37NO4F4"],
  ["AA", adamantane("OC(=O)C=C"), "H29C40NO10F4"],
] as const;

const threeleg = adamantane("C#C").slice(0, -core.length);
const axial = [
  ["F", threeleg + "F", "H15C16F"],
  ["CF3", threeleg + "C(F)(F)F", "H15C17F3"],
  ["CN", threeleg + "C#N", "H15C17N"],
  ["YCN", threeleg + "C#CC#N", "H15C19N"],
  ["TC", threeleg + "C(C#N)(C#N)C#N", "H15C20N3"],
  ["PhCN", threeleg + "c1ccc(C#N)cc1", "H19C23N"],
  ["ArF", threeleg + "c1c(F)c(F)c(C#N)c(F)c1F", "H15C23NF4"],
] as const;

function identity([name, smiles, formula]: readonly [string, string, string]) {
  const { status, json } = engine.smiles(smiles);
  if (status || json.schema !== "fchem.smiles.v1" || json.admission !== "unadmitted"
      || json.formula !== formula || typeof json.canonical !== "string" || !json.molecule_id) {
    throw new Error(name + " graph or formula mismatch " + JSON.stringify(json));
  }
  const back = engine.smiles(json.canonical);
  if (back.status || back.json.molecule_id !== json.molecule_id || back.json.formula !== formula)
    throw new Error(name + " canonical identity changed");
  return { name, smiles, formula, canonical: json.canonical, id: json.molecule_id,
    atoms: json.atoms, bonds: json.bonds };
}

try {
  const args = process.argv.slice(2);
  const selection = args[0]?.startsWith("--") ? args.shift() : undefined;
  const group = selection === "--rotors" ? rotors : selection === "--substitutions" ? substitutions :
    selection === "--anchors" ? anchors : selection === "--mesogens" ? mesogens :
    selection === "--planar" ? planar : selection === "--junctions" ? junctions :
    selection === "--isomers" ? isomers : selection === "--caps" ? caps :
    selection === "--tripods" ? tripods : selection === "--axial" ? axial : inventory;
  if (selection && group === inventory) throw new Error("Unknown inventory");
  const molecules = group.map(identity);
  if (new Set(molecules.map(m => m.id)).size !== molecules.length || args.length > 1)
    throw new Error("Repeated molecule or unrecognized argument");
  const result = JSON.stringify({ schema: "quiet.identities.v1", admitted: false, grants: [],
    wasm_sha256: createHash("sha256").update(bytes).digest("hex"), molecules }, null, 2);
  if (args[0]) writeFileSync(args[0], result + "\n", { flag: "wx" });
  else console.log(result);
} catch (error) {
  console.error(JSON.stringify({ refusal: "FCHEM-RUNG-OUT-OF-DOMAIN", reason: String(error),
    next: "Check the pinned WASM, graph identities and exact neutral formulae.", grants: [] }));
  process.exitCode = 2;
}
