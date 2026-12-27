/** The README's status words, held to the claim registry and the M0 exit record (BD-074.05). `check.ts` runs this in every merge lane. */
import { readFileSync } from "node:fs";
import { join } from "node:path";

const read = (path: string) => readFileSync(join(import.meta.dir, "../..", path));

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

// Journey evidence uses the compact machine encoding. Reading it through
// JSON.parse alone would silently choose the last occurrence of a field.
function record(text: string) {
  const row = JSON.parse(text);
  if (JSON.stringify(row) !== text) throw Error("ambiguous journey record");
  return row;
}

function logTime(ts: string) {
  const date = /^(\d{4}-\d\d-\d\d)T(?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d+)?(?:Z|[+-](?:[01]\d|2[0-3]):[0-5]\d)$/.exec(ts)?.[1];
  if (!date || new Date(date).toISOString().slice(0, 10) !== date) return NaN;
  return Date.parse(ts);
}

/** Check the receipt against the whole execution log before dating a claim.
 * See xtask's verify_log and checked_verdict. An expected refusal may coexist
 * with a green evaluation. An absent stage must have done no work. */
export function greenJourney(bytes: Uint8Array, logBytes: Uint8Array, now: number) {
  const decode = new TextDecoder("utf-8", { fatal: true });
  const r = record(decode.decode(bytes));
  if (r.schema !== "fchem.journey-receipt.v1" || !/^[0-9a-f]{40}$/.test(r.git_rev) ||
      typeof r.journey !== "string" || !r.journey.trim() || !/^[0-9a-f]{64}$/.test(r.spec_hash) ||
      (r.profile !== null && (typeof r.profile !== "string" || !r.profile.trim())) ||
      r.integrity.status !== "pass" || r.run_outcome.status !== "completed" || r.verdict.colour !== "green" ||
      !Array.isArray(r.invalidations) || r.invalidations.length || !Array.isArray(r.stages) || !r.stages.length ||
      !Array.isArray(r.crates_exercised) || !Array.isArray(r.contexts) || r.contexts.length !== r.stages.length) return;
  const lines = decode.decode(logBytes).replace(/\r?\n$/, "").split(/\r?\n/).map(record);
  const last = lines.at(-1);
  const age = now - logTime(last.ts);
  if (typeof last.run !== "string" || !last.run || /\s/.test(last.run) || !(age >= 0 && age <= 14 * 86_400_000) ||
      lines.length !== 2 + 3 * r.stages.length ||
      lines.some(row => row.git_rev !== r.git_rev || row.run !== last.run || !Number.isFinite(logTime(row.ts)))) return;
  const belongs = (row: typeof last) => row.journey === r.journey && row.inputs.spec_hash === "b3:" + r.spec_hash;
  const bookend = (row: typeof last, name: string) =>
    belongs(row) && row.stage === name && row.profile === r.profile && row.crate === "fchem-vv" &&
    row.outcome === "Evaluated" && row.refusal === null;
  if (!bookend(lines[0], "spec-hash") || !bookend(last, "receipt") || last.verdict !== "green") return;

  const seen = new Set<string>();
  let ran = false;
  for (const [i, s] of r.stages.entries()) {
    const [row, reach, stub] = lines.slice(1 + 3 * i, 4 + 3 * i);
    const kind = s.outcome.kind, absent = kind === "Absent", colour = absent ? "neither" : "green";
    if (typeof s.name !== "string" || !s.name.trim() || s.name === "receipt" || s.name === "spec-hash" ||
        seen.has(s.name) || r.contexts[i]?.stage !== s.name ||
        typeof s.owner_crate !== "string" || !/^[a-z][a-z0-9_-]*$/.test(s.owner_crate) ||
        !/^b3:[0-9a-f]{64}$/.test(r.contexts[i].context) || !belongs(row) || row.stage !== s.name ||
        row.crate !== s.owner_crate ||
        row.outcome !== kind || row.verdict !== colour || s.verdict.colour !== colour ||
        row.attempts !== s.attempts || !Number.isSafeInteger(s.attempts) || s.attempts < 0 ||
        !Number.isSafeInteger(s.charged_ms) || s.charged_ms < 0 || !Array.isArray(s.produced) || !Array.isArray(s.spans) ||
        row.refusal !== (kind === "Refused" ? s.outcome.code : null) || !Array.isArray(s.consumed) ||
        s.consumed.some((use: { crate: string }) => typeof use?.crate !== "string" || !use.crate.trim())) return;
    seen.add(s.name);
    ran ||= !absent;
    if (kind !== "Evaluated" && (s.admission_policy != null || s.claim_colour != null)) return;
    if (absent) {
      if (s.outcome.crate_name !== s.owner_crate || s.attempts || s.charged_ms || s.consumed.length ||
          s.produced.length || s.spans.length) return;
    } else if (kind === "Refused") {
      if (typeof s.outcome.code !== "string" || typeof s.outcome.decides !== "string") return;
    } else if (kind === "Indeterminate") {
      if (!Array.isArray(s.outcome.flipping) || s.outcome.flipping.some((v: unknown) => typeof v !== "string")) return;
    } else if (kind !== "Evaluated") return;
    const digest = row.inputs.stage_record;
    if (!/^b3:[0-9a-f]{64}$/.test(digest) || reach.stage !== "reach/" + s.name || stub.stage !== "no-stub/" + s.name ||
        [reach, stub].some(check => check.inputs.stage_record !== digest || check.journey_id !== r.journey ||
          check.crate !== "fchem-vv" || check.journey !== null || check.refusal !== null) ||
        reach.outcome !== "PASS" || reach.consumed !== s.consumed.length ||
        reach.counted !== s.consumed.filter((use: { crate: string }) => r.crates_exercised.includes(use.crate)).length ||
        stub.outcome !== (absent ? "Unavailable" : "PASS")) return;
  }
  if (!ran) return;
  const hash = Bun.spawnSync(["b3sum", "--num-threads", "1", "--no-names", "-"], { stdin: bytes });
  if (hash.exitCode === 0 && "b3:" + hash.stdout.toString().trim() === last.inputs.receipt) return r;
}

/** A receipt belongs to a particular registry row. A green journey can also
 * be an honest refusal, with no evaluation of the advertised quantity. */
function citesEvaluation(statement: string, row: Row, now: number) {
  const key = [row.subject_family, row.numerical_image, row.qoi].join("/");
  const links = statement.matchAll(/(?<![!\\])\[([^\[\]|\n]+)\]\((ledger\/journeys\/([A-Z0-9-]+)\/([0-9a-f]{64})(?:\.([a-z0-9-]+))?\.([0-9a-f]{12})\.json)\)/g);
  for (const [, label, file, id, spec, profile, revision] of links) {
    if (!label?.trim() || !file || !id || !spec || !revision) continue;
    const index = Bun.TOML.parse(read("data/journeys/INDEX.toml").toString()) as {
      journey: { id: string; aliases: string[] }[];
    };
    const entry = index.journey.find(j => j.id === id);
    if (!entry || !row.journeys.some(name => name === id || entry.aliases.includes(name))) continue;
    try {
      const bytes = read(file);
      const receipt = greenJourney(bytes, read(file + "l"), now);
      if (!receipt || receipt.journey !== id || receipt.spec_hash !== spec ||
          receipt.profile !== (profile ?? null) || !receipt.git_rev.startsWith(revision)) continue;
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
  // Strip emphasis from prose and labels only. Repairing a misspelled
  // destination here would give the claim credit for a different file.
  const plain = readme.replace(/\][`*_]+\(/g, "] (")
    .replace(/\]\([^\s()|]+\)|[`*_]/g, part => part.length === 1 ? "" : part)
    .replace(/^(?:> ?)+/gm, "");
  for (const sentence of plain.split(/\n\s*\n|(?<=[.!?])\s+|\n(?=\|)/)) {
    const predicates = /\b(?:is|are|has\s+been|have\s+been|status)\s*:?\s+(?:not\s+)?(?:(?:now|fully|already)\s+)?\[?implemented\b|\|[ \t]*\[?implemented(?=[\]\s|]|$)/gi;
    const claims = [...sentence.matchAll(predicates)];
    let start = 0;
    for (const [i, claim] of claims.entries()) {
      // A single predicate may cover a list of quantities. Separate predicates
      // need their own evidence, even when a receipt evaluates both quantities.
      const after = claim.index + claim[0].length;
      const next = claims[i + 1]?.index;
      const gap = sentence.slice(after, next);
      const split = next === undefined ? -1 : gap.search(/[,;]|\b(?:and|or|but)\b/i);
      const end = split < 0 ? next ?? sentence.length : after + split;
      const before = sentence.slice(start, claim.index);
      const cell = claim[0].startsWith("|");
      const subjectCell = cell ? before.split("|").at(-1)! : before;
      // Include an inline citation in the status cell or its evidence cell.
      const statement = cell ? subjectCell + claim[0] + gap.split("|", 2).join("|") : sentence.slice(start, end);
      // A linked quantity still names the subject. Strip only standalone evidence labels.
      const prefix = subjectCell.replace(/\[([^\]]*)\]\(ledger\/journeys\/[^)]*\)/g,
        (_, label: string) => /^receipt$/i.test(label) ? "" : label);
      start = end;
      if (/\bnot\b/i.test(claim[0])) continue;
      if (before.trim() === "A capability" && /^\s+only when all seven items of plan §0\.2 hold:/.test(gap)) continue;
      // For a table the subject is the cell immediately before the status.
      // In prose require every named item to be a registry quantity. A mention
      // elsewhere in the sentence cannot vouch for an unnamed capability.
      const subject = prefix.trim().toLowerCase()
        .replace(/^[,;]?\s*(?:(?:and|or|but)\s+)?/, "");
      const names = subject.split(/\s*,\s*(?:(?:and|or)\s+)?|\s+(?:and|or)\s+/)
        .map(name => name.replace(/^(?:the|both)\s+/, "").replace(/\s+capabilit(?:y|ies)$/, ""));
      const named = rows.filter(row => names.includes(row.qoi.toLowerCase()));
      if (!named.length || names.some(name => !named.some(row => row.qoi.toLowerCase() === name))) {
        errors.push("an implemented capability needs its claims-registry row and journey receipt");
        continue;
      }
      for (const row of named) {
        if (row.implementation_status !== "implemented" || row.gate !== "green")
          errors.push(`${row.qoi} has no green implementation row`);
        else if (!citesEvaluation(statement, row, now))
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
  if (rows.some(row => row.gate !== (row.implementation_status === "implemented" ? "green" : "ungated")) ||
      !text.includes(`Of the ${rows.length} claims-registry rows, ${done} are \`green\`:`) ||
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
