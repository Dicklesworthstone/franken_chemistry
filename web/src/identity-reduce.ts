/** FW-65 post-reveal diagnosis. Only previously failed walks enter the engine.
 * Never substitute this for a new holdout. The immutable v1 score is in log.jsonl. */
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { wrap } from "./figures/engine";
import { shrinkIdentity } from "./identity-shrink";
import { variants } from "./identity-variants";

export const digest = (input: string | Buffer) =>
  "b3:" + execFileSync("b3sum", ["--no-names"], { input }).toString().trim();
export const logPath = "docs/delivery/FW-65/log.jsonl";
const original = "b3:0243bdca154665718d58a027705b5b5a671a2b5f98032adbd96e76b0efea6393";

export function recorded(run: string, hash: string) {
  const rows = readFileSync(logPath, "utf8").split("\n").filter(line => line && JSON.parse(line).run === run);
  if (rows.length !== 1 || digest(rows[0] + "\n") !== hash) throw Error("missing or changed evaluation " + run);
  return JSON.parse(rows[0]!);
}

export function failures() {
  const row = recorded("fw65-sealed-2026-12-16T02:12:14Z", original);
  const pinned = (path: string) => {
    const data = readFileSync(path);
    if (digest(data) !== row.inputs[path]) throw Error("changed input " + path);
    return data;
  };
  pinned("web/src/identity-variants.ts");
  const records = new Map<string, string>();
  for (const line of pinned("docs/delivery/FW-65/pubchem.tsv").toString().trimEnd().split("\n").slice(1)) {
    const [cid, text] = line.split("\t");
    records.set(cid!, text!);
  }
  const cases = (row.detail.failures as {cid: string; arm: string; outcome: string}[]).map(({ cid, arm, outcome }) => {
    const text = records.get(cid);
    if (!text || !/^walk[12]$/.test(arm) || outcome !== "refused/FCHEM-IO-SMILES-STEREO-AMBIG")
      throw Error("unexpected case " + cid + "/" + arm);
    return { cid, arm, text };
  });
  if (cases.length !== 60 || new Set(cases.map(c => c.cid + "/" + c.arm)).size !== cases.length)
    throw Error("incomplete or duplicated failure set");
  return { cases, pinned, inputs: row.inputs };
}

if (import.meta.main) {
  if (process.argv.length !== 3 || process.argv[2] !== "--post-reveal") throw Error("specify --post-reveal");
  const { cases, pinned } = failures();
  pinned("web/src/identity-shrink.ts");
  const e = wrap(new WebAssembly.Instance(new WebAssembly.Module(pinned("web/wasm/pkg/engine.wasm"))));
  const start = performance.now();
  const results = [];
  for (const { cid, arm, text } of cases) {
    let probes = 0;
    const probe = (s: string) => {
      if (++probes > 8192 || performance.now() - start >= 600000) throw Error("reduction budget");
      const a = e.smiles(s);
      if (a.status !== 0 || !/^fchem:molecule:[a-f0-9]{64}$/.test(String(a.json.molecule_id))
          || typeof a.json.canonical !== "string") return null;
      let alt;
      try { alt = variants(s, cid).get(arm); } catch { return null; }
      if (!alt || alt === s) return null;
      const b = e.smiles(alt);
      if (b.status !== 2 || b.json.code !== "FCHEM-IO-SMILES-STEREO-AMBIG" ||
          !/^directional bond on ring closure \d+ is not read$/.test(String(b.json.reason))) return null;
      return "directional-closure";
    };
    // The first pass classifies the original. The reducer repeats that probe,
    // verifies the last witness and checks every single edit before declaring a fixed point.
    const reduced = probe(text) ? shrinkIdentity(text, probe, 8192 - 3) : null;
    results.push({ cid, arm, probes, reduced });
  }
  console.log(JSON.stringify({ budget_comment: 1277, post_reveal: true, results,
    probes: results.reduce((n, x) => n + x.probes, 0) }));
  if (results.some(r => !r.reduced?.minimal)) process.exitCode = 1;
}
