/** Exposed failures only. Check the original and reduced walks, with a
 * positive success condition for candidates and a separate historical control. */
import { readFileSync } from "node:fs";
import { wrap, type Answer } from "./figures/engine";
import { checkOriginalIdentities } from "./identity-closure";
import { digest, failures, recorded } from "./identity-reduce";
import { variants } from "./identity-variants";

const mode = process.argv[2];
if (process.argv.length !== 3 || !["--inventory", "--historical", "--candidate"].includes(mode ?? ""))
  throw Error("choose --inventory, --historical or --candidate");

const { cases, pinned, inputs } = failures();
const diagnostic = recorded("fw65-reduction-2026-12-16T02:35:17Z",
  "b3:faea3c7bdba91c2852f9069a0342cff0bd6a6d3b0799fafc11e71144bacb6703");
const reductions = diagnostic.detail.results;
if (reductions.length !== cases.length) throw Error("missing reductions");
const pairs = cases.flatMap(({ cid, arm, text }, i) => {
  const result = reductions[i];
  if (result.cid !== cid || result.arm !== arm || result.reduced?.minimal !== true
      || result.reduced.failure !== "directional-closure") throw Error("lost reduction " + cid + "/" + arm);
  return [text, result.reduced.text as string].map((source, j) => {
    const name = cid + "/" + arm + (j ? "/minimal" : "/original");
    const alt = variants(source, cid).get(arm);
    if (!alt || alt === source) throw Error("lost walk " + name);
    return { name, source, alt, cid, original: j === 0 };
  });
});

const summary = { failures: cases.length, original_and_minimal_pairs: pairs.length };
if (mode === "--inventory") {
  console.log(JSON.stringify(summary));
} else {
  const historical = mode === "--historical";
  const candidate = () => {
    const path = process.env.FCHEM_CENSUS_WASM;
    const expected = process.env.FCHEM_CENSUS_SHA256;
    if (!path || !expected) throw Error("select a candidate and its SHA-256");
    const bytes = readFileSync(path);
    if (Bun.SHA256.hash(bytes, "hex") !== expected) throw Error("candidate digest mismatch");
    if (digest(bytes) === inputs["web/wasm/pkg/engine.wasm"]) throw Error("use replacement bytes");
    return bytes;
  };
  const bytes = historical ? pinned("web/wasm/pkg/engine.wasm") : candidate();
  const engine = wrap(new WebAssembly.Instance(new WebAssembly.Module(bytes)), historical ? "installed" : "candidate");
  function valid(a: Answer) {
    return a.status === 0 && a.json.ok === true && typeof a.json.canonical === "string" &&
      a.json.canonical.length > 0 && /^fchem:molecule:[a-f0-9]{64}$/.test(String(a.json.molecule_id)) &&
      typeof a.json.formula === "string" && a.json.formula.length > 0;
  }
  function same(a: Answer, b: Answer) {
    return valid(a) && valid(b) && a.json.molecule_id === b.json.molecule_id &&
      a.json.formula === b.json.formula && a.json.canonical === b.json.canonical;
  }
  const failed = [];
  const originals: { cid: string; id: string }[] = [];
  for (const { name, source, alt, cid, original } of pairs) {
    const a = engine.smiles(source), b = engine.smiles(alt);
    const sourceOk = valid(a) && a.json.input === source;
    if (original && sourceOk) originals.push({ cid, id: String(a.json.molecule_id) });
    const matched = sourceOk && (historical
      ? b.status === 2 && b.json.code === "FCHEM-IO-SMILES-STEREO-AMBIG" &&
        /^directional bond on ring closure \d+ is not read$/.test(String(b.json.reason))
      : b.json.input === alt && same(a, b) && same(a, engine.smiles(a.json.canonical as string)));
    if (!matched) failed.push({ name, source: a.json.code, walk: b.json.code });
  }
  const distinct_originals = checkOriginalIdentities(originals, 46);
  console.log(JSON.stringify({ ...summary, historical, distinct_originals, matched: pairs.length - failed.length,
    sha256: Bun.SHA256.hash(bytes, "hex"), failed }));
  if (failed.length) process.exitCode = 1;
}
