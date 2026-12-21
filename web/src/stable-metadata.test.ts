/**
 * The two halves of the path-independent engine build (fc-bd-001-hwyd4). Without either one, checkouts at different
 * paths compile different modules from the same sources, and the reviewed digest holds in only one of them.
 */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const web = resolve(import.meta.dir, "..");
const wrapper = join(web, "wasm", "stable-metadata.sh");

/** The arguments the wrapper hands to rustc. `printf` stands in for rustc and prints one per line. */
function passed(...args: string[]): string[] {
  const p = Bun.spawnSync([wrapper, "printf", "%s\\n", ...args]);
  expect(p.stderr.toString()).toBe("");
  expect(p.exitCode).toBe(0);
  return p.stdout.toString().split("\n").slice(0, -1);
}

/** A rustc call as cargo writes it, with the metadata value that cargo derives from the checkout's path. */
const call = (name: string, metadata: string) => [
  "--crate-name", name, "--edition=2024", "a path/src/lib.rs", "--cfg", 'feature="x"',
  "-C", `metadata=${metadata}`, "-C", "extra-filename=-0123", "--out-dir", "deps",
];

test("two checkouts give each of our crates the same identity, and no other argument changes", () => {
  const here = passed(...call("fchem_formula", "aaaa1111"));
  expect(here).toEqual(call("fchem_formula", "fchem-web-engine/fchem_formula"));
  expect(passed(...call("fchem_formula", "bbbb2222"))).toEqual(here);
  expect(passed("--crate-name", "fchem_formula", "-Cmetadata=aaaa1111")).toEqual(
    ["--crate-name", "fchem_formula", "-Cmetadata=fchem-web-engine/fchem_formula"],
  );
  // Distinct crates must keep distinct identities.
  expect(passed(...call("fchem_elements", "aaaa1111"))).not.toContain("metadata=fchem-web-engine/fchem_formula");
});

test("other crates and cargo's own version query reach rustc unchanged", () => {
  const other = call("fs_blake3", "cccc3333");
  expect(passed(...other)).toEqual(other);
  expect(passed("-vV")).toEqual(["-vV"]);
});

test("the engine build uses the wrapper and keeps the builder's directories out of panic locations", () => {
  expect(readFileSync(join(web, "src", "wasm.ts"), "utf8")).toContain('build.rustc-wrapper="web/wasm/stable-metadata.sh"');
  expect(readFileSync(join(web, "wasm", "Cargo.toml"), "utf8")).toMatch(/^\[profile\.release\]\n(?:(?!\[).*\n)*?trim-paths = "all"$/m);
});
