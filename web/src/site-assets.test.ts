import { expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { join, resolve } from "node:path";
import { staticCopyFilter } from "./site-assets";

const dir = resolve(import.meta.dir, "../static");

test("a read-only home.css must never reach the raw copy before the combined sheet", () => {
  const copy = staticCopyFilter(dir, ["/home.css"]);
  expect(existsSync(join(dir, "home.css"))).toBe(true);
  expect(copy(join(dir, "home.css"))).toBe(false);
  expect(copy(join(dir, "fig"))).toBe(false);
  for (const file of ["site.css", "catalog.css", "calorimeter.css", "icon.svg"]) {
    expect(existsSync(join(dir, file))).toBe(true);
    expect(copy(join(dir, file))).toBe(true);
  }
});

test("only the generated paths and the figure input directory are skipped", () => {
  const generated = new Map([["/a/b.css", "built"], ["/new.css", "also built"]]);
  const copy = staticCopyFilter(dir, generated.keys());
  expect(copy(dir)).toBe(true);
  for (const f of ["a/b.css", "new.css", "fig"]) expect(copy(join(dir, f))).toBe(false);
  for (const f of ["a", "a/new.css", "new.css.map", "home.css", "figure.css"]) expect(copy(join(dir, f))).toBe(true);
});
