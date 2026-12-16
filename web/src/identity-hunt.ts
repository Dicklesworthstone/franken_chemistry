/** Offline FW-65 v1. Run from the repository root, with exactly one explicit mode. */
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { wrap } from "./figures/engine";
import { variants } from "./identity-variants";
import { shrinkIdentity } from "./identity-shrink";

const revision = "eb35ad1e50fc78111f4df084d29309bf289f89e9";
const dir = "docs/delivery/FW-65/";
const digest = (data: Buffer) => execFileSync("b3sum", ["--no-names"], { input: data }).toString().trim();
const start = performance.now();
const sealed = process.argv[2] === "--sealed";
if (process.argv.length !== 3 || (!sealed && process.argv[2] !== "--discovery")) throw Error("specify --sealed or --discovery");
if (process.env.FCHEM_CENSUS_WASM !== undefined || process.env.FCHEM_CENSUS_SHA256 !== undefined) throw Error("use frozen engine");
const moduleBytes = readFileSync("web/wasm/pkg/engine.wasm");
if (digest(moduleBytes) !== "7891a68d358bcab2f00fb9c3821f631ee378dd454974748476563b7186d23a54") throw Error("engine changed");
const engine = wrap(new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)));
function source() {
  if (!sealed) return readFileSync("crates/fchem-molgraph/tests/fixtures/pubchem_nih_smoke.tsv", "utf8");
  // No fallback to mutable bytes or to an arbitrary path.
  const files = ["SEAL.md","check_seal.py","pubchem.tsv"].map(f => {
    const committed = execFileSync("git", ["show", revision + ":" + dir + f]);
    if (!committed.equals(readFileSync(dir + f))) throw Error("holdout changed");
    return committed;
  });
  if (digest(files[2]!) !== "86a2582768ec782a2141295cfd8dbed438cf00070c89c100a2926af371d8c92e") throw Error("wrong corpus");
  return files[2]!.toString();
}

const opposite = new Set(["charge", "isotope", "stereo"]);
function evaluate(a: ReturnType<typeof engine.smiles>, alt: string, arm: string) {
  const b = engine.smiles(alt);
  if (b.status) return "refused/" + b.json.code;
  for (const answer of [a,b]) {
    if (!/^fchem:molecule:[0-9a-f]{64}$/.test(String(answer.json.molecule_id)) ||
        typeof answer.json.canonical !== "string") throw Error("incomplete engine result");
  }
  const equal = a.json.molecule_id === b.json.molecule_id;
  if (opposite.has(arm)) return equal ? "collision" : null;
  if (!equal) return "split";
  if (a.json.formula !== b.json.formula) return "formula";
  if (a.json.canonical !== b.json.canonical) return "canonical";
  return null;
}

const rows = source().trimEnd().split("\n").slice(1);
if (rows.length !== (sealed ? 4096 : 20)) throw Error("wrong row count");
const accepted = new Map<string, string[]>();
const originalRefusals: Record<string,string[]> = {};
const inchiKeys = new Set<string>();
const arms: Record<string,{tried:number; matched:number; identical:number; refused:Record<string,string[]>}> = {};
const generatorGaps: string[] = [];
const failures = [];
let probes = 0, visited = 0;
const remain = () => performance.now() - start < 900000;
for (const line of rows) {
  if (!remain()) break;
  const [cid, text, key] = line.split("\t") as [string,string,string?];
  if (sealed) {
    if (!key || inchiKeys.has(key)) throw Error("expected distinct source keys");
    inchiKeys.add(key);
  }
  const original = engine.smiles(text);
  visited++;
  if (original.status) {
    (originalRefusals[String(original.json.code)] ??= []).push(cid);
    continue;
  }
  const id = original.json.molecule_id as string;
  if (!accepted.has(id)) accepted.set(id, []);
  accepted.get(id)!.push(cid);
  let choices: Map<string,string>;
  try { choices = variants(text, cid); }
  catch (e) {
    if (!sealed) throw e;
    generatorGaps.push(cid);
    choices = new Map();
  }
  choices.set("canonical", original.json.canonical as string);
  for (const [arm, alt] of choices) {
    const counts = arms[arm] ??= { tried: 0, matched: 0, identical: 0, refused: {} };
    counts.tried++;
    if (alt === text) counts.identical++;
    const outcome = evaluate(original, alt, arm);
    if (!outcome) { counts.matched++; continue; }
    if (outcome.startsWith("refused/")) {
      (counts.refused[outcome] ??= []).push(cid);
      if (opposite.has(arm)) continue; // No second ID to compare.
    }
    const reproduce = (s: string) => {
      const a = engine.smiles(s);
      if (a.status) return null;
      let other: string | undefined;
      try { other = arm === "canonical" ? a.json.canonical as string : variants(s, cid).get(arm); }
      catch { return null; }
      return other === undefined ? null : evaluate(a, other, arm);
    };
    const budget = Math.min(2048, 8192 - probes);
    // Reserve the initial reproduction and final confirmation too.
    const reduced = budget > 2 && remain() ? shrinkIdentity(text, reproduce, budget - 2) : null;
    if (reduced) probes += reduced.attempts + 2;
    failures.push({ cid, arm, outcome, reduced });
  }
  if (visited % 256 === 0) console.error("visited", visited, "elapsed_ms", Math.round(performance.now()-start));
}
// The selection excluded duplicate source keys. Therefore any repeated ID
// among accepted originals is exactly an equality-class disagreement.
const keyDisagreements = [...accepted.values()].filter(cids => cids.length > 1);
const complete = visited === rows.length && remain();
const report = { sealed, revision, visited, complete, uniqueIds: accepted.size, keys: inchiKeys.size,
  originalRefusals, generatorGaps, arms, failures, keyDisagreements, probes };
console.log(JSON.stringify(report));
if (!complete || failures.length || keyDisagreements.length || generatorGaps.length) process.exitCode = 1;
