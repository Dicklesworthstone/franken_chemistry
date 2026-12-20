/**
 * `bun run wasm`: builds web/wasm (the bridge to FrankenChemistry's own Rust: the formula, pu and recipe examples and the SMILES reader) for wasm32-unknown-unknown,
 * shrinks it with `wasm-opt -Oz` and writes web/wasm/pkg/engine.wasm, which src/build.ts fingerprints into
 * out/assets/.
 *
 * The plain cargo command goes through the RCH shim. RCH may run it
 * on a worker and copy the artefact back, so the script checks that the .wasm it reads was written by this build.
 * The target directory follows AGENTS.md: under ${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}, never a bare /tmp.
 *
 *   bun run wasm            build, optimise, write pkg/engine.wasm
 *   bun run wasm --no-opt   skip wasm-opt (copies the raw module)
 */
import { existsSync, mkdirSync, mkdtempSync, readFileSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { checkCandidate, readBuildManifest } from "./check-wasm";
import { localCrates } from "./engine-pin";

const web = resolve(import.meta.dir, "..");
const repo = resolve(web, "..");
const crate = join(web, "wasm");
const manifest = join("web", "wasm", "Cargo.toml");
const pkg = join(crate, "pkg");
const out = join(pkg, "engine.wasm");
const base = process.env.RCH_TARGET_BASE || (process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "build/rch-target") : "") || process.env.TMPDIR || tmpdir();
const targetDir = join(base, "fchem_web_wasm");
const built = join(targetDir, "wasm32-unknown-unknown", "release", "fchem_web.wasm");

const which = (name: string) => Bun.which(name);
const wasmOpt = ["/opt/homebrew/bin/wasm-opt", which("wasm-opt")].find((p): p is string => !!p && existsSync(p));

async function sh(cmd: string[], cwd: string, env: Record<string, string> = {}) {
  console.log("$ " + cmd.join(" "));
  const p = Bun.spawn(cmd, { cwd, env: { ...process.env, ...env }, stdout: "inherit", stderr: "inherit" });
  const code = await p.exited;
  if (code !== 0) throw Error(`${cmd[0]} exited with ${code}`);
}

const kb = (bytes: number) => (bytes / 1024).toFixed(1) + " KB";

const started = Date.now();
const cargo = [
  "cargo",
  "build",
  "--locked",
  "--release",
  "-j",
  "1",
  "--target",
  "wasm32-unknown-unknown",
  "--manifest-path",
  manifest,
  // Path-independent identities for the crates/fchem-* crates (see the script), so every checkout builds the same
  // module. Cargo leaves the wrapper out of its fingerprint, so the cfg (read by no code) keeps it from reusing a
  // crate compiled without the wrapper.
  "--config",
  'build.rustc-wrapper="web/wasm/stable-metadata.sh"',
  "--config",
  'build.rustflags=["--cfg", "fchem_stable_metadata"]',
];
// Run from the repo root so the shim syncs crates/fchem-* alongside the bridge.
await sh(cargo, repo, { RCH_SYNC_TIMEOUT_MS: "400000", CARGO_TARGET_DIR: targetDir });
if (!existsSync(built)) throw Error(`the build reported success but ${built} is missing (did RCH copy it back?)`);
// A no-op rebuild leaves an older file in place; that is fine when the sources are older still.
const age = statSync(built).mtimeMs;
if (age < started - 1000) {
  const newest = (dir: string): number =>
    Math.max(...[...new Bun.Glob("**/*.{rs,toml}").scanSync({ cwd: dir, absolute: true })].map((f) => statSync(f).mtimeMs));
  const src = Math.max(newest(join(crate, "src")), statSync(join(crate, "Cargo.toml")).mtimeMs);
  if (src > age) throw Error(`${built} is older than the bridge sources; the build did not refresh it`);
  // A newer file here may be one the engine does not compile, such as a test module, so this only warns.
  const newer = localCrates(readFileSync(join(crate, "Cargo.lock"), "utf8")).filter((name) => name !== "fchem-web" &&
    [...new Bun.Glob("{src,data}/**/*").scanSync({ cwd: join(repo, "crates", name), absolute: true })]
      .some((file) => statSync(file).mtimeMs > age));
  if (newer.length) console.warn(`cargo rebuilt nothing, but these crates have newer files: ${newer.join(", ")}`);
  else console.log("(cargo had nothing to rebuild)");
}

mkdirSync(pkg, { recursive: true });
const raw = statSync(built).size;
// rustc's wasm32-unknown-unknown defaults, every one in all current browsers. Named one by one rather than
// --all-features, so wasm-opt cannot introduce an instruction the input did not already need.
const features = [
  "--enable-bulk-memory",
  "--enable-bulk-memory-opt",
  "--enable-multivalue",
  "--enable-mutable-globals",
  "--enable-nontrapping-float-to-int",
  "--enable-reference-types",
  "--enable-sign-ext",
];
let candidate = built;
if (wasmOpt && !process.argv.includes("--no-opt")) {
  candidate = join(mkdtempSync(join(targetDir, "optimized-")), "engine.wasm");
  await sh([wasmOpt, "-Oz", ...features, "--strip-debug", "--strip-producers", built, "-o", candidate], crate);
} else {
  if (!process.argv.includes("--no-opt")) console.warn("wasm-opt not found; writing the unoptimised module");
}
// Install only the bytes held in memory throughout qualification, even if a
// concurrent build reused the original path.
const bytes = await checkCandidate(candidate);
// The bridge is a separate workspace. Root workspace tests do not exercise
// its shared parser / CLI / bridge rows. Run them before replacing the module.
await sh(["cargo", "test", "--locked", "-j", "1", "--manifest-path", manifest], repo,
  { RCH_SYNC_TIMEOUT_MS: "400000", CARGO_TARGET_DIR: targetDir, RUST_TEST_THREADS: "1" });
await Bun.write(out, bytes);
const wasmSha = Bun.SHA256.hash(new Uint8Array(bytes), "hex");
const builtManifest = readBuildManifest(new WebAssembly.Instance(new WebAssembly.Module(bytes)));
if (!builtManifest) throw Error("built engine.wasm did not emit a valid fc_build_manifest()");
const manifestOut = join(web, "src", "wasm-manifest.json");
await Bun.write(manifestOut, JSON.stringify({ ...builtManifest, wasm_sha256: wasmSha }, null, 2) + "\n");
const gz = Bun.gzipSync(new Uint8Array(bytes)).length;
console.log(`engine.wasm: ${kb(raw)} raw, ${kb(bytes.byteLength)} packaged, ${kb(gz)} gzipped -> ${out} (closure ${builtManifest.closure_b3.slice(0, 15)})`);
