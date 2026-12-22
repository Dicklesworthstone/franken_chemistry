import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { checkClaims, checkEvidence, claims, landingPage, read } from "./claims";
import { codes, lines, root, rustCounts, tests } from "./facts";
import { bindSourceCounts, recountRust } from "./source-claims";

test("a new Rust file changes both independent counts without touching a review record", () => {
  const base = process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "scratch") : tmpdir();
  const dir = mkdtempSync(join(base, "fchem-line-count-"));
  function file(rel: string, text: string) {
    const path = join(dir, "crates", rel);
    mkdirSync(join(path, ".."), { recursive: true });
    writeFileSync(path, text, { flag: "wx" });
  }
  file("a/Cargo.toml", '[package]\nname = "a"\n');
  const sample = "// #[test]\r\n    #[test]  // one\r\nfn test_case() {}\r\n";
  const comments = "//\u2028#[test]\n//\u2029#[test]\n// \r#[test]\n";
  expect(rustCounts(sample)).toEqual({ lines: 3, tests: 1 });
  expect(rustCounts(comments)).toEqual({ lines: 3, tests: 0 });
  expect(rustCounts("")).toEqual({ lines: 0, tests: 0 });
  file("a/src/lib.rs", sample);
  file("a/src/comments.rs", comments);
  file("a/src/empty.rs", "");
  file("a/README.md", "#[test]\n");
  file("outside/src/lib.rs", "#[test]\n");
  expect(recountRust(dir)).toEqual({ lines: 6, tests: 1 });
  file("b/Cargo.toml", '[package]\nname = "b"\n');
  const more = "#[test] fn inline() {}\n#[test]\n#[test] // two\nfn case() {}";
  expect(rustCounts(more)).toEqual({ lines: 4, tests: 2 });
  file("b/tests/nested/case.rs", more);
  expect(recountRust(dir)).toEqual({ lines: 10, tests: 3 });
  expect(recountRust(root)).toEqual({ lines, tests });
});

test("only the three matching source counts can change in the reviewed sentences", () => {
  const before = { lines: 1499, tests: 999 }, after = { lines: 1500, tests: 1000 };
  const stats = ["1klines of RustIn 13 crates.", "999standalone test attributesCounted in Rust source."];
  const more = ["2klines of RustIn 13 crates.", "1,000standalone test attributesCounted in Rust source."];
  const stack = ["999 standalone #[test] lines in their Rust source files."];
  const next = ["1,000 standalone #[test] lines in their Rust source files."];
  const saved = structuredClone(more);
  const bound = bindSourceCounts("stats", more, after);
  expect(bound).toEqual(bindSourceCounts("stats", stats, before));
  expect(bindSourceCounts("stack", next, after)).toEqual(bindSourceCounts("stack", stack, before));
  expect(more).toEqual(saved);
  expect(() => bindSourceCounts("stats", stats, after)).toThrow("/#stats");
  expect(() => bindSourceCounts("stack", stack, after)).toThrow("/#stack");
  expect(() => bindSourceCounts("stats", more.slice(1), after)).toThrow("/#stats");
  expect(() => bindSourceCounts("stack", [...next, ...next], after)).toThrow("/#stack");
  expect(() => bindSourceCounts("stats", ["{lines}lines of Rust", more[1]!], after)).toThrow("/#stats");
  expect(bindSourceCounts("stats", more.toReversed(), after)).not.toEqual(bound);
  expect(bindSourceCounts("stats", [more[0]!.replace("13", "14"), more[1]!], after)).not.toEqual(bound);
  expect(bindSourceCounts("readme", more, after)).toEqual(more);
});

const page = "<main>" + landingPage() + "</main>";

test("the rendered counts must agree with a fresh source scan in both page sections", () => {
  const n = tests.toLocaleString("en-US"), k = Math.round(lines / 1000) + "k";
  const stats = claims(page).find(row => row.id === "stats")!.sentences;
  expect(stats.some(s => s.startsWith(n + "standalone test attributes"))).toBeTrue();
  expect(stats.some(s => s.startsWith(k + "lines of Rust"))).toBeTrue();
  for (const [field, section] of [
    [k + "</b><strong>lines of Rust", "/#stats"],
    [n + "</b><strong>standalone test attributes", "/#stats"],
    [n + " standalone #[test] lines", "/#stack"],
    [codes.size + "</b><strong>refusal codes", "/#stats"],
    ["Counted in Rust source.", "/#stats"],
  ] as const) {
    const wrong = page.replace(field, "9" + field);
    expect(wrong).not.toBe(page);
    expect(() => checkClaims(wrong)).toThrow(section);
  }
}, 20000);

test("changed evidence for the independent count fails both sections", () => {
  for (const name of ["web/src/source-claims.ts", "web/src/source-claims.test.ts"])
    expect(() => checkEvidence(path => path === name ? Buffer.from("changed") : read(path)))
      .toThrow("stats, stack: changed evidence " + name);
});
