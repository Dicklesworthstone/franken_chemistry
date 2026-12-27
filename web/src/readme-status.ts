/** The README's status words, held to the claim registry and the M0 exit record (BD-074.05). `check.ts` runs this in every merge lane. */
import { read } from "./claims";

type Row = {
  implementation_status: string; gate: string; qoi: string; journeys: string[];
  subject_family: string; numerical_image: string; owner_crates: string[];
};
const STARTS = ["code in", "a `CONTRACT.md`", "tests against", "every gate", "a green row", "a journey receipt", "docs:"];

const NUMBERS = ["none", "one", "two", "three", "four", "five", "six", "seven", "eight", "all"];

/** How many of the nine rows the M0 exit record calls met. A row that exits on its fallback is not met. */
export const metRows = (record = read("docs/delivery/G-WEDGE-00.md").toString()) =>
  record.split("## The nine rows")[1]!.split("\n## ")[0]!.match(/^\| [1-9] \|.*\| CriterionMet \|/gm)?.length ?? 0;

export const registryRows = (): Row[] => JSON.parse(read("fchem-claims.json").toString()).rows;

/** A receipt belongs to a particular registry row. A green journey can also
 * be an honest refusal, with no evaluation of the advertised quantity. */
function citesEvaluation(statement: string, row: Row, now: number) {
  const key = [row.subject_family, row.numerical_image, row.qoi].join("/");
  const links = statement.matchAll(/\]\((ledger\/journeys\/([A-Z0-9-]+)\/([0-9a-f]{64})(?:\.([a-z0-9-]+))?\.([0-9a-f]{12})\.json)\)/g);
  for (const [, file, id, spec, profile, revision] of links) {
    if (!file || !id || !spec || !revision) continue;
    const index = Bun.TOML.parse(read("data/journeys/INDEX.toml").toString()) as {
      journey: { id: string; aliases: string[] }[];
    };
    const entry = index.journey.find(j => j.id === id);
    if (!entry || !row.journeys.some(name => name === id || entry.aliases.includes(name))) continue;
    try {
      const bytes = read(file);
      const receipt = JSON.parse(bytes.toString());
      const log = JSON.parse(read(file + "l").toString().trimEnd().split("\n").at(-1)!);
      const age = now - Date.parse(log.ts);
      if (!(age >= 0 && age <= 14 * 86_400_000) || log.stage !== "receipt" || log.verdict !== "green" ||
          receipt.schema !== "fchem.journey-receipt.v1" || (receipt.profile ?? undefined) !== profile ||
          !/^[0-9a-f]{40}$/.test(receipt.git_rev) || log.inputs.spec_hash !== "b3:" + spec ||
          log.journey !== id || log.git_rev !== receipt.git_rev || !log.git_rev.startsWith(revision) ||
          receipt.journey !== id || receipt.spec_hash !== spec || receipt.integrity.status !== "pass" ||
          receipt.run_outcome.status !== "completed" || receipt.verdict.colour !== "green") continue;
      const digest = Bun.spawnSync(["b3sum", "--num-threads", "1", "--no-names", "-"], { stdin: bytes });
      if (digest.exitCode !== 0 || "b3:" + digest.stdout.toString().trim() !== log.inputs.receipt) continue;
      for (const stage of receipt.stages) {
        if (stage.outcome.kind !== "Evaluated" || stage.verdict.colour !== "green" ||
            !row.owner_crates.includes(stage.owner_crate) || !receipt.crates_exercised.includes(stage.owner_crate)) continue;
        for (const output of stage.produced) {
          if (output.kind !== "number" || output.claims_row !== key || typeof output.value !== "string" ||
              !output.value || receipt.properties[output.key] !== output.value) continue;
          if (stage.consumed.some((use: { crate: string; into: string; target: string }) =>
            use.crate === stage.owner_crate && use.into === "quantity" && use.target === output.key)) return true;
        }
      }
    } catch {
      // Missing or unreadable evidence does not support an implementation claim.
    }
  }
  return false;
}

/** Check explicit status statements and table cells. A green row by itself
 * does not establish that the capability has a journey receipt (§0.2). */
function unsupportedClaims(readme: string, rows: Row[], now: number): string[] {
  const errors: string[] = [];
  const plain = readme.replace(/[`*_]/g, "").replace(/\n> ?/g, " ");
  for (const sentence of plain.split(/\n\s*\n|(?<=[.!?])\s+|\n(?=\|)/)) {
    const predicates = /\b(?:is|are|status)\s*:?\s+(?:not\s+)?implemented\b(?!\s+only when)|\|\s*implemented\s*\|/gi;
    let start = 0;
    for (const claim of sentence.matchAll(predicates)) {
      const subject = sentence.slice(start, claim.index).replace(/\[[^\]]*\]\(ledger\/journeys\/[^)]*\)/g, "");
      start = claim.index + claim[0].length;
      if (/\bnot\s+implemented/i.test(claim[0])) continue;
      const terms = new Set(subject.toLowerCase().match(/[a-z0-9]+(?:-[a-z0-9]+)*/g));
      const named = rows.filter(row => terms.has(row.qoi.toLowerCase()));
      if (!named.length) {
        errors.push("an implemented capability needs its claims-registry row and journey receipt");
        continue;
      }
      for (const row of named) {
        if (row.implementation_status !== "implemented" || row.gate !== "green")
          errors.push(`${row.qoi} has no green implementation row`);
        else if (!citesEvaluation(sentence, row, now))
          errors.push(`${row.qoi} needs a journey receipt`);
      }
    }
  }
  return errors;
}

export function readmeStatus(readme: string, rows: Row[], met = metRows(), now = Date.now()) {
  const errors = (readme.match(/L3-RANK|L4-COUPON/g) ?? []).map(word => word + " is no maturity level (DR-X2-10)");
  const text = readme.replace(/\n> ?/g, " ").replace(/\s+/g, " ");
  const definition = text.match(/\*implemented\* only when all seven items of plan §0\.2 hold: (.*?) Anything less is \*partial\*\./);
  const items = (definition?.[1] ?? "").split(/ ?\b\d\. /).slice(1);
  if (items.length !== STARTS.length || !STARTS.every((start, i) => items[i]!.startsWith(start)) ||
      !items[5]?.includes("no older than 14 days"))
    errors.push("the seven items of plan §0.2 are not all there");
  const done = rows.filter(row => row.implementation_status === "implemented").length;
  if (!text.includes(`Of the ${rows.length} claims-registry rows, ${done} are \`green\`:`) ||
      !text.includes(`The other ${rows.length - done} are not implemented and stay \`ungated\`.`))
    errors.push(`the registry has ${rows.length} rows, ${done} of them implemented`);
  if (!text.includes(`${NUMBERS[met]} of the nine criteria of plan §37.5 met`))
    errors.push(`the M0 exit record has ${met} of its nine rows met`);
  errors.push(...unsupportedClaims(readme, rows, now));
  return errors;
}

export function checkReadme() {
  const errors = readmeStatus(read("README.md").toString(), registryRows());
  if (errors.length) throw Error("README.md: " + errors.join("; "));
}
