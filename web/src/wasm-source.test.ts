import { expect, test } from "bun:test";
import { lstatSync, mkdirSync, mkdtempSync, readFileSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { wasmInputs, wasmSource, sourceLag } from "./wasm-source";

test("the engine covers locked crates, nested Rust examples and files read at compile time", () => {
  const root = resolve(import.meta.dir, "../..");
  const { crates, files } = wasmInputs(root);
  expect(crates).toContain("fchem-registry");
  expect(crates).toContain("fchem-xcheck");
  expect(files).toContain(".cargo/config.toml");
  expect(files).toContain("crates/fchem-admit/build.rs");
  expect(files).toContain("crates/fchem-registry/src/state.rs");
  expect(files).toContain("crates/fchem-formulation/examples/recipe/weighed/sample.rs");
  for (const file of files.filter(f => f.endsWith(".rs"))) {
    const code = readFileSync(join(root, file), "utf8");
    for (const match of code.matchAll(/(?:#\[path\s*=\s*|include(?:_str|_bytes)?!\(\s*)"([^"]+)"/g)) {
      const input = relative(root, resolve(root, dirname(file), match[1]!));
      expect(files, file).toContain(input);
    }
  }
});

test("source identity follows bytes and membership even at a fixed modification time", () => {
  const base = process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "scratch") : tmpdir();
  const root = mkdtempSync(join(base, "fchem-closure-"));
  const write = (name: string, contents = "") => {
    const path = join(root, name);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, contents, { flag: "wx" });
    return path;
  };
  write("web/wasm/build.rs", 'const CONSUMED_CRATES: [&str; 1] = ["fchem-example"];\nconst INCLUDED_EXAMPLES: [&str; 1] = ["table.txt"];');
  const lock = write("web/wasm/Cargo.lock", '[[package]]\nname = "fchem-web"\n[[package]]\nname = "fchem-example"\n');
  write("web/wasm/Cargo.toml");
  write("web/wasm/src/lib.rs");
  write("crates/fchem-example/Cargo.toml");
  write("crates/fchem-example/src/lib.rs");
  write("crates/fchem-example/data/items.txt");
  const table = write("table.txt", "original");
  const at = new Date("2020-01-01T00:00:00Z");
  utimesSync(table, at, at);
  const first = wasmSource(root);
  expect(sourceLag(root, first)).toBeNull();
  writeFileSync(table, " change", { flag: "a" });
  utimesSync(table, at, at);
  expect(lstatSync(table).mtimeMs).toBe(at.getTime());
  const second = wasmSource(root);
  expect(second.file_count).toBe(8);
  expect(second.closure_b3).not.toBe(first.closure_b3);
  const lag = sourceLag(root, first);
  expect(lag).not.toBeNull();
  expect(lag!.message).toContain(first.closure_b3);
  expect(lag!.message).toContain(second.closure_b3);
  writeFileSync(table, "original");
  utimesSync(table, at, at);
  expect(sourceLag(root, first)).toBeNull();
  writeFileSync(table, "original change");
  utimesSync(table, at, at);
  write("crates/fchem-example/src/sub/added.rs");
  expect(wasmSource(root).file_count).toBe(9);
  write("crates/fchem-example/build.rs", "fn main() {}");
  expect(() => wasmSource(root)).toThrow("Unlisted build script");
  writeFileSync(lock, '[[package]]\nname = "fchem-missing"\n', { flag: "a" });
  expect(() => wasmSource(root)).toThrow("local packages");
});
