import { expect, test } from "bun:test";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { type WasmManifest, manifestProblem, readBuildManifest } from "./check-wasm";
import { engineProblem, localCrates, sourceLag } from "./engine-pin";
import { wasmSource } from "./wasm-source";

test("only the reviewed engine passes, and a wrong or missing one is named with the command that fixes it", () => {
  const bytes = new TextEncoder().encode("engine");
  const reviewed = Bun.SHA256.hash(bytes, "hex");
  expect(engineProblem(bytes, reviewed)).toBeNull();
  const stale = engineProblem(bytes.subarray(1), reviewed);
  expect(stale).toContain(`expected SHA-256 ${reviewed}`);
  expect(stale).toContain(`found SHA-256    ${Bun.SHA256.hash(bytes.subarray(1), "hex")}`);
  expect(stale).toContain("cd web && bun run wasm");
  expect(engineProblem(null, reviewed)).toContain("engine.wasm is missing");
});

test("planted stale WASM mock fails preflight immediately with the exact wasm-manifest mismatch message", () => {
  const expected: WasmManifest = {
    schema: "fchem.wasm-manifest.v1",
    closure_b3: "b3:" + "a".repeat(64),
    crates: ["fchem-web", "fchem-elements", "fchem-xcheck"],
    file_count: 100,
  };
  const staleGot: WasmManifest = { ...expected, closure_b3: "b3:" + "b".repeat(64) };
  expect(manifestProblem(expected, expected)).toBeNull();
  const mismatch = manifestProblem(staleGot, expected);
  expect(mismatch).toContain("wasm-manifest mismatch");
  expect(mismatch).toContain("cd web && bun run wasm");
  const missingExport = manifestProblem(null, expected);
  expect(missingExport).toContain("wasm-manifest mismatch");
  expect(missingExport).toContain("fc_build_manifest");

  // Live installed engine.wasm must agree with web/src/wasm-manifest.json once built.
  const manifestUrl = new URL("./wasm-manifest.json", import.meta.url);
  const wasmUrl = new URL("../wasm/pkg/engine.wasm", import.meta.url);
  if (existsSync(manifestUrl) && existsSync(wasmUrl)) {
    const pinned = JSON.parse(readFileSync(manifestUrl, "utf8")) as WasmManifest;
    const mod = new WebAssembly.Module(readFileSync(wasmUrl));
    const got = readBuildManifest(new WebAssembly.Instance(mod));
    expect(manifestProblem(got, pinned)).toBeNull();
  }
});

test("the engine's lockfile names every crate of ours that it compiles", () => {
  const crates = localCrates(readFileSync(new URL("../wasm/Cargo.lock", import.meta.url), "utf8"));
  expect(crates).toContain("fchem-web");
  // Reached only through other crates.
  expect(crates).toContain("fchem-xcheck");
  expect(crates).not.toContain("fs-blake3");
  for (const name of crates.filter(c => c !== "fchem-web"))
    expect(existsSync(new URL(`../../crates/${name}/Cargo.toml`, import.meta.url))).toBeTrue();
});

test("engine-pin CLI warns on source lag by default and refuses under --require-fresh-source (fc-bd-001-9nll1)", () => {
  const repo = resolve(import.meta.dir, "../..");
  const realWasm = join(repo, "web/wasm/pkg/engine.wasm");

  const base = process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "scratch") : tmpdir();
  const root = mkdtempSync(join(base, "fchem-engine-pin-cli-"));
  const write = (rel: string, contents = "") => {
    const p = join(root, rel);
    mkdirSync(dirname(p), { recursive: true });
    writeFileSync(p, contents);
    return p;
  };
  write("web/wasm/build.rs", 'const CONSUMED_CRATES: [&str; 1] = ["fchem-example"];\nconst INCLUDED_EXAMPLES: [&str; 1] = ["table.txt"];');
  write("table.txt", "example\n");
  write("web/wasm/Cargo.lock", '[[package]]\nname = "fchem-web"\n[[package]]\nname = "fchem-example"\n');
  write("web/wasm/Cargo.toml", "[package]\nname = \"fchem-web\"\n");
  write("web/wasm/src/lib.rs", "// web\n");
  write("crates/fchem-example/Cargo.toml", "[package]\nname = \"fchem-example\"\n");
  const crateSrc = write("crates/fchem-example/src/lib.rs", "pub const X: u32 = 1;\n");

  // Keep the reviewed pins and the embedded manifest in agreement. Only the source tree differs.
  const pins = readFileSync(join(repo, "web/src/wasm-manifest.json"), "utf8");
  const realManifest = JSON.parse(pins) as WasmManifest;
  write("web/src/wasm-manifest.json", pins);
  write("web/src/claim-review.json", readFileSync(join(repo, "web/src/claim-review.json"), "utf8"));

  const cli = (extra: string[]) => Bun.spawnSync(
    ["bun", join(import.meta.dir, "engine-pin.ts"), "--root", root, ...extra],
    { stdout: "pipe", stderr: "pipe" },
  );

  const absent = cli(["--require-fresh-source"]);
  expect(absent.exitCode).toBe(1);
  expect(absent.stderr.toString()).toContain("engine.wasm is missing");
  const fresh = wasmSource(root);
  expect(sourceLag(root, fresh)).toBeNull();
  writeFileSync(crateSrc, "pub const X: u32 = 2;\n");
  expect(sourceLag(root, fresh)).not.toBeNull();
  writeFileSync(crateSrc, "pub const X: u32 = 1;\n");
  expect(sourceLag(root, fresh)).toBeNull();

  // The full web test command requires the installed engine. A source export can still check the cases above.
  if (existsSync(realWasm)) {
    const wasmDest = join(root, "web/wasm/pkg/engine.wasm");
    mkdirSync(dirname(wasmDest), { recursive: true });
    copyFileSync(realWasm, wasmDest);

    const warnRun = cli([]);
    expect(warnRun.exitCode).toBe(0);
    expect(warnRun.stderr.toString()).toContain("WARNING:");
    expect(warnRun.stderr.toString()).toContain(realManifest.closure_b3);

    const strictRun = cli(["--require-fresh-source"]);
    expect(strictRun.exitCode).toBe(1);
    expect(strictRun.stderr.toString()).toContain(realManifest.closure_b3);
    expect(strictRun.stderr.toString()).toContain(fresh.closure_b3);
  }
});
