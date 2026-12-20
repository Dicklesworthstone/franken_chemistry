import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { type WasmManifest, manifestProblem, readBuildManifest } from "./check-wasm";
import { engineProblem, localCrates } from "./engine-pin";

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
