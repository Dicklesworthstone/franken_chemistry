import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { catalog, readCatalog } from "./catalog";
import { escape } from "./html";

const data = readCatalog();
const html = catalog(data);
const extract = JSON.parse(data);
const all = extract.sources.flatMap((s: { rows: unknown[] }) => s.rows);

test("the source projection includes only the four reviewed packs, their scope and no grants", () => {
  expect(Object.keys(extract)).toEqual(["seal", "scope", "grants", "sources"]);
  expect(extract.grants).toEqual([]);
  expect(extract.scope).toContain("Publication extracts only");
  expect(extract.sources).toHaveLength(4);
  expect(data).not.toContain("fsri-memory-foam");
  expect(all).toHaveLength(344);
  expect(html.match(/<details /g)).toHaveLength(344);
  expect(html.match(/data-spread="missing"/g)).toHaveLength(209);
  expect(html.match(/data-model="true"/g)).toHaveLength(28);
  expect(html).toContain("disputed apparent heat capacity of PUF-PCM5.0");
  expect(html).toContain("unreported affine crosslink density for D1");
  expect(all.some((row: { property: string }) => row.property === "cp_apparent")).toBe(false);
});

test("the download and the no-script table agree with the separately checked article numbers", () => {
  const path = resolve(import.meta.dir, "../../docs/rigor/citations/numbers.json");
  const transcriptions = JSON.parse(readFileSync(path, "utf8")).entries;
  const display = (text: string) => Number(text).toLocaleString("en-US", { maximumSignificantDigits: 12 });
  const entries = new Map([...html.matchAll(/<details [^>]*id="([^"]+)">([\s\S]*?)<\/details>/g)]
    .map(m => [m[1], m[2]!]));
  expect(entries.size).toBe(344);
  for (const study of extract.sources) {
    const paper = transcriptions[study.pack];
    expect(study.doi).toBe(paper.doi);
    expect(html).toContain(escape(study.attribution));
    expect(html).toContain(`href="https://doi.org/${paper.doi}"`);
    expect(study.attribution).toContain("CC-BY-4.0");
    expect(study.rows).toHaveLength(paper.values.length);
    for (const [id, sample, property, value, sd] of paper.values) {
      const row = study.rows.find((r: { claim: string }) => r.claim === id);
      // Four diffusivities use E in the article check and e in the source table.
      // Keep every digit and the exponent, including the sign, for this comparison.
      expect([row.specimen, row.property, row.value, row.uncertainty?.half_width ?? null])
        .toEqual([sample, property, value.replace("E", "e"), sd]);
      const block = entries.get(`${study.pmcid}-${id}`)!;
      const amount = display(value) + (sd === null ? "" : ` ± ${display(sd)}`);
      expect(block).toContain(`class="cat-value">${amount} <span>`);
      expect(block.includes("Spread unstated")).toBe(sd === null);
      for (const field of [row.specimen, row.property, row.method, row.context, row.unit, row.model ?? ""])
        expect(block).toContain(escape(field));
    }
  }
});

test("a single change to a paper, rights record, value, spread, method or grant blocks rendering", () => {
  const bad = (mutate: (report: typeof extract) => void) => {
    const copy = JSON.parse(data);
    mutate(copy);
    const changed = JSON.stringify(copy) + "\n";
    expect(changed).not.toEqual(data);
    expect(() => catalog(changed)).toThrow("Unreviewed published material data");
  };
  bad(x => x.sources.pop());
  bad(x => x.sources[0].attribution = "");
  bad(x => x.sources[1].rights = "unreviewed");
  bad(x => x.sources[0].rows[0].value = "104.0");
  bad(x => x.sources[0].rows[0].uncertainty = null);
  bad(x => x.sources[0].rows[0].method = "other");
  bad(x => x.sources[0].rows[0].context = "</p><script>1</script>");
  bad(x => x.sources[0].exclusions = []);
  bad(x => x.grants.push("admit"));
  expect(() => catalog("")).toThrow();
});
