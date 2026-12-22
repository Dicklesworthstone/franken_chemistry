/** Check the changing Rust totals on the home page against the checkout at verification time. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";

type Counts = { lines: number; tests: number };

// Count again from disk. facts.ts renders a snapshot when the module first loads.
// Use a different walk and count individual physical lines, including an unterminated last line.
export function recountRust(root: string): Counts {
  const base = join(root, "crates");
  const manifests = new Bun.Glob("*/Cargo.toml");
  const sources = new Bun.Glob("**/*.rs");
  let lines = 0, tests = 0;
  for (const manifest of manifests.scanSync({ cwd: base, dot: true })) {
    const cwd = join(base, dirname(manifest));
    for (const file of sources.scanSync({ cwd, dot: true })) {
      const rows = readFileSync(join(cwd, file), "utf8").split("\n");
      if (rows.at(-1) === "") rows.pop();
      lines += rows.length;
      for (const row of rows) {
        const comment = row.indexOf("//");
        if ((comment < 0 ? row : row.slice(0, comment)).trim() === "#[test]") tests++;
      }
    }
  }
  if (!lines) throw Error("No Rust source lines under " + base);
  return { lines, tests };
}

/** Replace only an exact, independently checked numeric prefix in the review digest.
 * Keep the actual sentences for the public record and the review command. An object
 * cannot be imitated by inserting a literal placeholder into the page. */
export function bindSourceCounts(id: string, sentences: string[], counts: Counts) {
  if (id !== "stats" && id !== "stack") return sentences;
  const bound: (string | { source: keyof Counts; text: string })[] = [...sentences];
  function bind(source: keyof Counts, label: string) {
    const value = source === "lines" ? Math.floor((counts.lines + 500) / 1000) + "k"
      : new Intl.NumberFormat("en-US").format(counts.tests);
    const prefix = value + label;
    const index = sentences.findIndex(s => s.startsWith(prefix));
    if (index < 0 || sentences.some((s, i) => i !== index && s.startsWith(prefix)))
      throw Error(`/#${id}: expected one current source count for ${label.trim()} (${value})`);
    bound[index] = { source, text: sentences[index]!.slice(value.length) };
  }
  if (id === "stats") {
    bind("lines", "lines of Rust");
    bind("tests", "standalone test attributes");
  } else {
    bind("tests", " standalone #[test] lines");
  }
  return bound;
}
