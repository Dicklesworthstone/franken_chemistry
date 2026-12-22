import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { renderChapters } from "./chapters";
import { evidencePage, topics, usesTopics } from "./claims";
import { ref } from "./plan";
import { CLAIM_STATEMENTS, claimEvidenceSummary, compositeClass } from "./rigor";

const classes = JSON.parse(
  readFileSync(join(import.meta.dir, "../../docs/rigor/classes.json"), "utf8"),
) as { statements: Record<string, { rung: "consistency" | "certified" | "independent" }> };

test("composite public claim classes equal the weakest link across statements and render on /evidence/", () => {
  const allTopics = new Set([...Object.keys(topics), ...Object.keys(usesTopics)]);
  for (const id of Object.keys(CLAIM_STATEMENTS)) {
    expect(allTopics.has(id)).toBe(true);
  }

  // Every chapter section with inline claimDetails must have its statements covered in CLAIM_STATEMENTS.
  const html = renderChapters(ref);
  const bySection = new Map<string, Set<string>>();
  for (const section of ["molecules", "balance", "compiler", "weigh", "admit"]) {
    const found = new Set<string>();
    new HTMLRewriter()
      .on(`#${section} .rg-claims [data-statement]`, {
        element(el) {
          found.add(el.getAttribute("data-statement")!);
        },
      })
      .transform(html);
    bySection.set(section, found);
    for (const stmt of found) {
      expect(CLAIM_STATEMENTS[section]).toContain(stmt);
    }
  }

  // Spot-check weakest-link calculations directly.
  expect(compositeClass(CLAIM_STATEMENTS.wall!)).toEqual({
    rung: "independent",
    weakest: ["molar-mass-enclosure", "standard-atomic-weight-interval"],
    statements: ["molar-mass-enclosure", "standard-atomic-weight-interval"],
  });
  expect(compositeClass(CLAIM_STATEMENTS.molecules!)).toEqual({
    rung: "certified",
    weakest: ["kver-unit-conversion"],
    statements: ["kver-unit-conversion", "molar-mass-enclosure", "standard-atomic-weight-interval"],
  });
  expect(compositeClass(CLAIM_STATEMENTS.try!)).toEqual({
    rung: "certified",
    weakest: ["kver-balance", "kver-molar-mass"],
    statements: ["kver-balance", "kver-molar-mass", "molar-mass-enclosure", "standard-atomic-weight-interval"],
  });
  expect(compositeClass(CLAIM_STATEMENTS.rigor!)).toEqual({
    rung: "consistency",
    weakest: ["weighing-command-match"],
    statements: ["kver-molar-mass", "molar-mass-enclosure", "weighing-command-match"],
  });

  // How-we-know (/evidence/) page renders computed class and weakest link for every mapped public claim.
  const page = evidencePage("engine.wasm");
  for (const [id, stmts] of Object.entries(CLAIM_STATEMENTS)) {
    const comp = compositeClass(stmts);
    const section = page.split(`<section id="${id}">`)[1]?.split("</section>")[0];
    expect(section).toBeDefined();
    expect(section).toContain(`data-claim="${id}"`);
    expect(section).toContain(`data-rung="${comp.rung}"`);
    expect(section).toContain(`data-weakest="${comp.weakest.join(",")}"`);
    for (const w of comp.weakest) {
      expect(section).toContain(`<code>${w}</code>`);
    }
  }
});

test("a planted weak dependency lowers the composite class and updates the rendered evidence summary", () => {
  // Adding a `consistency` statement to `wall` (otherwise `independent`) lowers it to `consistency`.
  const planted = compositeClass([...CLAIM_STATEMENTS.wall!, "weighing-command-match"]);
  expect(planted.rung).toBe("consistency");
  expect(planted.weakest).toEqual(["weighing-command-match"]);

  const plantedSummary = claimEvidenceSummary("wall", classes.statements, {
    ...CLAIM_STATEMENTS,
    wall: [...CLAIM_STATEMENTS.wall!, "weighing-command-match"],
  });
  expect(plantedSummary).toContain('data-rung="consistency"');
  expect(plantedSummary).toContain('data-weakest="weighing-command-match"');

  // Lowering a single underlying statement lowers every composite that depends on it.
  const weakened = {
    ...classes.statements,
    "kver-balance": { rung: "consistency" as const },
  };
  const loweredTry = compositeClass(CLAIM_STATEMENTS.try!, weakened);
  expect(loweredTry.rung).toBe("consistency");
  expect(loweredTry.weakest).toEqual(["kver-balance"]);

  // Empty, duplicate, or unknown statement lists fail closed.
  expect(() => compositeClass([])).toThrow();
  expect(() => compositeClass(["unknown-statement"])).toThrow();
  expect(() => compositeClass(["kver-balance", "kver-balance"])).toThrow();
});
