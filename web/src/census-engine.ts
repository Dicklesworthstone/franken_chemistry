/** Shared by the FW-63 and FW-64 tests. A first build has no installed engine yet. */
import { readFileSync } from "node:fs";
import { wrap } from "./figures/engine";

export function censusEngine(path = process.env.FCHEM_CENSUS_WASM, expected = process.env.FCHEM_CENSUS_SHA256) {
  if ((path === undefined) !== (expected === undefined)) {
    throw Error("A census candidate requires both the WASM file and its SHA-256");
  }
  const bytes = readFileSync(path ?? new URL("../wasm/pkg/engine.wasm", import.meta.url));
  if (expected !== undefined && Bun.SHA256.hash(bytes, "hex") !== expected) {
    throw Error("The census candidate differs from the WASM bytes selected for installation");
  }
  return wrap(new WebAssembly.Instance(new WebAssembly.Module(bytes), {}), path === undefined ? "installed" : "candidate");
}
