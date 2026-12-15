/** Facts read from the repository at build time, so the page follows the code and the data it describes. */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { wrap, type Engine } from "./figures/engine";

export const root = resolve(import.meta.dir, "../..");
const read = (path: string) => readFileSync(join(root, path), "utf8");

/* ---------- The crates ---------- */
export const crates = readdirSync(join(root, "crates"))
  .filter((d) => existsSync(join(root, "crates", d, "Cargo.toml")))
  .sort();
const sources = (dir: string): string[] =>
  readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? sources(join(dir, e.name)) : e.name.endsWith(".rs") ? [join(dir, e.name)] : [],
  );
const rust = crates.flatMap((c) => sources(join(root, "crates", c)));
/** Lines of Rust in the crates, tests included. */
export const lines = rust.reduce((n, f) => n + readFileSync(f, "utf8").split("\n").length, 0);
/** Test functions in the crates' sources and test files. */
export const tests = rust.reduce((n, f) => n + (readFileSync(f, "utf8").match(/#\[test\]/g)?.length ?? 0), 0);
/** Refusal codes spelled in a match arm: the canonical `as_str` tables, not mentions in comments. */
export const codes = new Set(
  rust
    .filter((f) => f.includes("/src/"))
    .flatMap((f) => [...readFileSync(f, "utf8").matchAll(/=>\s*(?:Some\()?"(FCHEM-[A-Z0-9]+(?:-[A-Z0-9]+)+)"/g)].map((m) => m[1]!)),
);
/** Crates whose root forbids unsafe code. */
export const safe = crates.filter((c) => /forbid\(unsafe_code\)/.test(read(`crates/${c}/src/lib.rs`))).length;
/** The crate's Cargo description, or else the first sentence of its crate documentation. */
export const description = (crate: string) =>
  read(`crates/${crate}/Cargo.toml`).match(/^description\s*=\s*"(.*)"/m)?.[1] ??
  read(`crates/${crate}/src/lib.rs`).match(/^\/\/! (.+?\.)\s/m)?.[1] ??
  "";

/* ---------- Journey J-B-02 ---------- */
const JB = "data/journeys/j-b-02-coating-refusal";
interface Stage {
  stage: string;
  crate: string;
  outcome: string;
  refusal: string | null;
  elapsed_ms: number;
  verdict?: string;
  git_rev: string;
  ts: string;
}
export const jb02 = {
  stages: read(`${JB}/transcript.jsonl`)
    .split("\n")
    .filter(Boolean)
    .map((l) => JSON.parse(l) as Stage & { journey: string | null })
    .filter((s) => s.journey === "J-B-02"),
  question: read(`${JB}/tasks/TASK-J-B-02-01.req`).match(/\(source "(.+?)"\)/)![1]!,
  protocols: Bun.TOML.parse(read(`${JB}/protocols.toml`)) as {
    cost_unit: string;
    protocol: { id: string; instrument: string; phase: string; control?: string }[];
    step: { label: string; protocols: string[]; cost_expected: string; cost_lo: string; cost_hi: string }[];
    contingency: { after: string; if_observed: string; then: string }[];
  },
  foils: (Bun.TOML.parse(read(`${JB}/foils.toml`)) as { foil: { id: string; defeats: string }[] }).foil,
  nulls: (Bun.TOML.parse(read(`${JB}/nulls.toml`)) as { null_arm: { id: string; description: string }[] }).null_arm,
  path: JB,
};
if (jb02.stages.length < 5 || !jb02.stages.some((s) => s.refusal === "FCHEM-DUR-SERVICE-LIFE"))
  throw Error("J-B-02's transcript no longer refuses the service-life question; the page says it does.");

/* ---------- The engine, at build time ---------- */
const wasm = join(import.meta.dir, "../wasm/pkg/engine.wasm");
let engine: Engine | undefined;
/** FrankenChemistry's Rust, run once here so the page shows real output before any script loads. */
export function rustAtBuild() {
  if (!engine) {
    const module = new WebAssembly.Module(readFileSync(wasm));
    engine = wrap(new WebAssembly.Instance(module, {}));
  }
  return engine;
}
/** The engine's size as the browser downloads it, gzipped, in KB. */
export const engineKB = Math.round(Bun.gzipSync(new Uint8Array(readFileSync(wasm))).length / 1024);
export const recipePath = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
export const recipeToml = read(recipePath);
/** The synthetic weighing record for the same coating, checked against the recipe by the batch figure. */
export const weighingPath = "crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml";
export const weighingToml = read(weighingPath);
