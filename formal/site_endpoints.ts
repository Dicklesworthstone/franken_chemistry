/**
 * FW-59.02: the five-formula comparison. Runs K-VER (the compiled engine's `admit`) on every formula the admission
 * figure offers (`web/src/chapters.ts`, `ADMIT_FORMULAS`) and compares its exact endpoints, as reduced fractions,
 * with the ones `FChem/MolarMassSite.lean` proves the Lean model computes. Every admitted formula must have exactly
 * one theorem, and every theorem exactly one admitted formula.
 *
 *   bun formal/site_endpoints.ts [--wasm FILE] [--lean FILE] [--binary64] [--log FILE]
 *
 * Exit 0 when all match. With --log, one §56.0 JSON line is appended.
 */
import { readFileSync, appendFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { basename, join, relative, resolve } from "node:path";
import { wrap } from "../web/src/figures/engine";
import { admitText } from "../web/src/figures/shared";

const repo = resolve(import.meta.dir, "..");
const flag = (name: string, fallback?: string) => {
  const i = process.argv.indexOf(name);
  return i < 0 ? fallback : process.argv[i + 1];
};
const wasm = resolve(flag("--wasm", join(repo, "web/wasm/pkg/engine.wasm"))!);
const site = join(import.meta.dir, "FChem/MolarMassSite.lean");
const lean = resolve(flag("--lean", site)!);
const chapters = join(repo, "web/src/chapters.ts");
const log = flag("--log");
const binary64 = process.argv.includes("--binary64");
if (binary64 && lean !== site) throw Error("--binary64 requires the audited MolarMassSite source");
const started = Date.now();

const gcd = (a: bigint, b: bigint): bigint => (b === 0n ? a : gcd(b, a % b));
/** "a/b" or "a / b" in lowest terms, as "a/b". */
function reduced(text: string): string {
  if (!/^\d+(?:\s*\/\s*\d+)?$/.test(text)) throw Error("invalid mass fraction");
  const [n, d = "1"] = text.split("/").map((s) => s.trim());
  const num = BigInt(n!);
  const den = BigInt(d);
  if (den === 0n) throw Error("zero denominator");
  const g = gcd(num, den);
  return `${num / g}/${den / g}`;
}

const block = /const ADMIT_FORMULAS[^=]*=\s*\[([\s\S]*?)\n\];/.exec(readFileSync(chapters, "utf8"));
if (!block) throw Error(`no ADMIT_FORMULAS in ${chapters}`);
const preset = /\[\s*"[^"]*",\s*"([^"]+)"\s*\]/g;
if (block[1]!.replace(preset, "").replace(/[,\s]/g, "")) throw Error("unreadable admission preset");
const offered = [...block[1]!.matchAll(preset)].map((m) => m[1]!);
if (new Set(offered).size !== offered.length) throw Error("duplicate admission formula");

const proved = new Map<string, [string, string]>();
const theorem =
  /, (\S+), matches K-VER exactly\. -\/\s*theorem \w+ :\s*molarMass \[[^\]]*\] Mu =\s*⟨(\d+ \/ \d+), (\d+ \/ \d+)⟩/g;
for (const m of readFileSync(lean, "utf8").matchAll(theorem)) {
  if (proved.has(m[1]!)) throw Error(`two theorems for ${m[1]}`);
  proved.set(m[1]!, [reduced(m[2]!), reduced(m[3]!)]);
}

const e = wrap(new WebAssembly.Instance(new WebAssembly.Module(readFileSync(wasm)), {}));
const problems: string[] = [];
const examples: string[] = [];
function bits(x: number) {
  if (!Number.isFinite(x)) throw Error("invalid reported endpoint");
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, x);
  return "0x" + view.getBigUint64(0).toString(16);
}

// Use the exact pair already compared to the site theorem. Have Lean perform the kg
// conversion and the comparisons, with no decimal approximation to the fractions.
function comparePair(formula: string, unit: string, json: Record<string, unknown>, pair: [string, string]) {
  const r = json.recomputed as { exact_lo: string; exact_hi: string; lo: number; hi: number };
  const a = json.admitted as { lo: number; hi: number };
  if (json.unit !== unit || json.colour !== "Verified" || !a || !r || a.lo !== r.lo || a.hi !== r.hi) {
    problems.push(`${formula} ${unit}: admission does not match recomputation`);
    return;
  }
  const [lo, hi] = [bits(a.lo), bits(a.hi)];
  const grams = `(⟨${pair[0]}, ${pair[1]}⟩ : QI)`;
  const model = unit === "g/mol" ? grams : `toKgPerMol ${grams}`;
  // Both endpoints are distinct for these presets. Collapsing either side to the
  // opposite endpoint must lose coverage, even when the engine's pair is wider.
  examples.push(`example :
    let I := ${model}
    I = ⟨${reduced(r.exact_lo)}, ${reduced(r.exact_hi)}⟩ ∧ passes I ${lo} ${hi} ∧
    ¬ passes I ${hi} ${hi} ∧ ¬ passes I ${lo} ${lo} := by
  dsimp only
  unfold passes
  decide +kernel`);
  console.log(`pair ${examples.length}  ${formula} ${unit} [${lo}, ${hi}]`);
}

let admitted = 0;
for (const formula of offered) {
  const a = e.admit(admitText(formula, "honest"));
  const kg = binary64 ? e.admit(`formula ${formula}\nunit kg/mol\nsubmit honest`) : undefined;
  if (a.status !== 0) {
    if (formula !== "Xx2O" || proved.has(formula) || [a, kg].some(answer => answer &&
        (answer.status !== 2 || answer.json.code !== "FCHEM-ID-UNKNOWN-ELEMENT")))
      problems.push(`${formula}: unexpected refusal or missing unknown-element control`);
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
  else {
    console.log(`match    ${formula} [${rust[0]}, ${rust[1]}]`);
    if (kg) {
      comparePair(formula, "g/mol", a.json, leanPair);
      if (kg.status !== 0) problems.push(`${formula}: K-VER refuses kg/mol`);
      else comparePair(formula, "kg/mol", kg.json, leanPair);
    }
  }
}
if (!offered.includes("Xx2O") || proved.has("Xx2O")) problems.push("missing unknown-element control");
for (const formula of proved.keys())
  if (!offered.includes(formula)) problems.push(`${formula}: a theorem for a formula the figure does not offer`);
if (binary64 && !problems.length && examples.length === 2 * admitted && admitted > 0) {
  const cwd = import.meta.dir;
  // Use the audit's import order, so a stale project olean cannot supply the decoder.
  const source = execFileSync("python3", ["-IB", "-c",
    "import runpy; print(runpy.run_path('check.py')['source_program']())"],
    { cwd, encoding: "utf8", timeout: 10000 });
  const checked = Bun.spawnSync(["lake", "env", "lean", "-j2", "-M6144", "-DautoImplicit=false",
    "-DrelaxedAutoImplicit=false", "--stdin"], {
    cwd, timeout: 300_000, stdout: "pipe", stderr: "pipe",
    stdin: Buffer.from(source + "\nopen FChem.Interval FChem.Binary64\n" + examples.join("\n") + "\n"),
  });
  if (!checked.success) {
    console.error(checked.stdout.toString(), checked.stderr.toString());
    problems.push("Lean refused the binary64 comparison");
  } else console.log(`binary64: PASS pairs=${examples.length} inward_controls=${2 * examples.length}`);
} else if (binary64) problems.push("incomplete binary64 input");
for (const p of problems) console.log(`MISMATCH ${p}`);
const code = problems.length === 0 && admitted > 0 ? 0 : 1;
console.log(`site-endpoints: ${code === 0 ? "PASS" : "FAIL"} admitted=${admitted} theorems=${proved.size} mismatches=${problems.length}`);

if (log) {
  const b3 = (p: string) =>
    "b3:" + execFileSync("b3sum", ["--num-threads", "1", "--no-names", p], { encoding: "utf8" }).trim();
  const rev = execFileSync("git", ["rev-parse", "HEAD"], { cwd: repo, encoding: "utf8" }).trim();
  const label = (p: string) => relative(repo, p).startsWith("../") ? "outside-repo/" + basename(p) : relative(repo, p);
  const command = "bun formal/site_endpoints.ts" + (binary64 ? " --binary64" : "")
    + (flag("--wasm") ? " --wasm " + label(wasm) : "") + (flag("--lean") ? " --lean " + label(lean) : "");
  const ts = new Date().toISOString().replace(/\.\d+Z$/, "Z");
  const inputs = Object.fromEntries(
    [wasm, lean, chapters, join(import.meta.dir, "site_endpoints.ts"),
      join(repo, "web/src/figures/engine.ts"), join(repo, "web/src/figures/shared.ts"),
      ...(binary64 ? ["check.py", "lean-toolchain", "lake-manifest.json", "lakefile.lean",
        ...new Bun.Glob("FChem*.lean").scanSync({ cwd: import.meta.dir }),
        ...new Bun.Glob("FChem*/**/*.lean").scanSync({ cwd: import.meta.dir })].map(p => join(import.meta.dir, p)) : []),
    ].map((p) => [label(p), b3(p)]),
  );
  const row = {
    ts, run: `site-endpoints-${ts}`, bead: "BD-001", journey: null, stage: "FW-59.02/site-endpoints", crate: null,
    git_rev: rev || null, inputs, outcome: code === 0 ? "PASS" : "FAIL", refusal: null, colour: null, grants: [],
    policy: null, budget: { wall_s: 600, rss_mib: 16384, cores: 8 }, elapsed_ms: Date.now() - started,
    detail: { command,
      ...(binary64 ? { binary64_pairs: examples.length, inward_controls: 2 * examples.length } : {}),
      exit_code: code, offered: offered.length, admitted,
      theorems: proved.size, mismatches: problems },
  };
  appendFileSync(log, JSON.stringify(row) + "\n");
}
process.exit(code);
