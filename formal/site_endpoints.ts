/**
 * FW-59.02: the five-formula comparison. Runs K-VER (the compiled engine's `admit`) on every formula the admission
 * figure offers (`web/src/chapters.ts`, `ADMIT_FORMULAS`) and compares its exact endpoints, as reduced fractions,
 * with the ones `FChem/MolarMassSite.lean` proves the Lean model computes. Every admitted formula must have exactly
 * one theorem, and every theorem exactly one admitted formula.
 *
 *   bun formal/site_endpoints.ts [--wasm FILE] [--lean FILE] [--log FILE]
 *
 * Exit 0 when all match. With --log, one §56.0 JSON line is appended.
 */
import { readFileSync, appendFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { wrap } from "../web/src/figures/engine";
import { admitText } from "../web/src/figures/shared";

const repo = resolve(import.meta.dir, "..");
const flag = (name: string, fallback?: string) => {
  const i = process.argv.indexOf(name);
  return i < 0 ? fallback : process.argv[i + 1];
};
const wasm = resolve(flag("--wasm", join(repo, "web/wasm/pkg/engine.wasm"))!);
const lean = resolve(flag("--lean", join(import.meta.dir, "FChem/MolarMassSite.lean"))!);
const chapters = join(repo, "web/src/chapters.ts");
const log = flag("--log");
const started = Date.now();

const gcd = (a: bigint, b: bigint): bigint => (b === 0n ? a : gcd(b, a % b));
/** "a/b" or "a / b" in lowest terms, as "a/b". */
function reduced(text: string): string {
  const [n, d = "1"] = text.split("/").map((s) => s.trim());
  let num = BigInt(n!);
  let den = BigInt(d);
  if (den < 0n) [num, den] = [-num, -den];
  const g = gcd(num < 0n ? -num : num, den);
  return `${num / g}/${den / g}`;
}

const block = /const ADMIT_FORMULAS[^=]*=\s*\[([\s\S]*?)\n\];/.exec(readFileSync(chapters, "utf8"));
if (!block) throw Error(`no ADMIT_FORMULAS in ${chapters}`);
const offered = [...block[1]!.matchAll(/\[\s*"[^"]*",\s*"([^"]+)"\s*\]/g)].map((m) => m[1]!);

const proved = new Map<string, [string, string]>();
const theorem =
  /, (\S+), matches K-VER exactly\. -\/\s*theorem \w+ :\s*molarMass \[[^\]]*\] Mu =\s*⟨(\d+ \/ \d+), (\d+ \/ \d+)⟩/g;
for (const m of readFileSync(lean, "utf8").matchAll(theorem)) {
  if (proved.has(m[1]!)) throw Error(`two theorems for ${m[1]}`);
  proved.set(m[1]!, [reduced(m[2]!), reduced(m[3]!)]);
}

const e = wrap(new WebAssembly.Instance(new WebAssembly.Module(readFileSync(wasm)), {}));
const problems: string[] = [];
let admitted = 0;
for (const formula of offered) {
  const a = e.admit(admitText(formula, "honest"));
  if (a.status !== 0) {
    if (proved.has(formula)) problems.push(`${formula}: K-VER refuses it, yet a theorem claims endpoints`);
    console.log(`refused  ${formula}`);
    continue;
  }
  admitted++;
  const r = a.json.recomputed as { exact_lo?: string; exact_hi?: string } | undefined;
  if (!r?.exact_lo || !r.exact_hi) {
    problems.push(`${formula}: no exact endpoints in K-VER's answer`);
    continue;
  }
  const rust: [string, string] = [reduced(r.exact_lo), reduced(r.exact_hi)];
  const leanPair = proved.get(formula);
  if (!leanPair) problems.push(`${formula}: no theorem in ${relative(repo, lean)}`);
  else if (leanPair[0] !== rust[0] || leanPair[1] !== rust[1])
    problems.push(`${formula}: Lean [${leanPair}] but Rust [${rust}]`);
  else console.log(`match    ${formula} [${rust[0]}, ${rust[1]}]`);
}
for (const formula of proved.keys())
  if (!offered.includes(formula)) problems.push(`${formula}: a theorem for a formula the figure does not offer`);
for (const p of problems) console.log(`MISMATCH ${p}`);
const code = problems.length === 0 && admitted > 0 ? 0 : 1;
console.log(`site-endpoints: ${code === 0 ? "PASS" : "FAIL"} admitted=${admitted} theorems=${proved.size} mismatches=${problems.length}`);

if (log) {
  const b3 = (p: string) =>
    "b3:" + new TextDecoder().decode(Bun.spawnSync(["b3sum", "--no-names", p]).stdout).trim();
  const rev = new TextDecoder().decode(Bun.spawnSync(["git", "rev-parse", "HEAD"], { cwd: repo }).stdout).trim();
  const ts = new Date().toISOString().replace(/\.\d+Z$/, "Z");
  const inputs = Object.fromEntries(
    [wasm, lean, chapters, join(import.meta.dir, "site_endpoints.ts")].map((p) => [relative(repo, p), b3(p)]),
  );
  const row = {
    ts, run: `site-endpoints-${ts}`, bead: "BD-001", journey: null, stage: "FW-59.02/site-endpoints", crate: null,
    git_rev: rev || null, inputs, outcome: code === 0 ? "PASS" : "FAIL", refusal: null, colour: null, grants: [],
    policy: null, budget: { wall_s: 600, rss_mib: 16384, cores: 8 }, elapsed_ms: Date.now() - started,
    detail: { command: "bun formal/site_endpoints.ts", exit_code: code, offered: offered.length, admitted,
      theorems: proved.size, mismatches: problems },
  };
  appendFileSync(log, JSON.stringify(row) + "\n");
}
process.exit(code);
