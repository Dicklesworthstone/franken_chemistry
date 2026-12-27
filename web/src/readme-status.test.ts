import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { greenJourney, metRows, readmeStatus, registryRows } from "./readme-status";

const read = (path: string) => readFileSync(join(import.meta.dir, "../..", path));

const readme = read("README.md").toString();

test("the README's status words follow the claim registry", () => {
  expect(readmeStatus(readme, registryRows())).toEqual([]);
});

test("a rank word as a maturity level fails", () => {
  expect(readmeStatus(readme + "\nThe film reached L3-RANK and then L4-COUPON.", registryRows())).toEqual([
    "L3-RANK is no maturity level (DR-X2-10)", "L4-COUPON is no maturity level (DR-X2-10)"]);
});

test("a definition without one of its seven items fails", () => {
  const items = readme.slice(readme.indexOf("only when all seven items")).match(/^[1-7]\. .*$/gm)!.slice(0, 7);
  expect(items.map(item => readmeStatus(readme.replace(item, ""), registryRows()))).toEqual(
    Array(7).fill(["the seven items of plan §0.2 are not all there"]));
});

test("a capability called implemented that the registry does not call so fails", () => {
  expect(readmeStatus(readme.replace("6 are `green`", "7 are `green`"), registryRows())).toHaveLength(1);
  const promoted = registryRows();
  promoted.find(row => row.implementation_status !== "implemented")!.implementation_status = "implemented";
  expect(readmeStatus(readme, promoted)).toHaveLength(1);
});

test("a named capability needs both a green row and its journey receipt", () => {
  const rows = registryRows();
  const check = (claim: string) => readmeStatus(readme + "\n\n" + claim, rows);
  expect(check("The `sol-fraction` capability is *partial*.")).toEqual([]);
  expect(check("The `sol-fraction` capability is not implemented.")).toEqual([]);
  expect(check("The `sol-fraction` capability is *implemented*.")).toEqual(["sol-fraction has no green implementation row"]);
  expect(check("| `structure-identity` | implemented |")).toEqual(["structure-identity needs a journey receipt"]);
  expect(check("The `commanded-isocyanate-index` capability is implemented.")).toEqual([
    "commanded-isocyanate-index needs a journey receipt",
  ]);
  expect(readmeStatus(readme.replace("M0 is partially implemented", "M0 is implemented"), rows)).toHaveLength(1);
  expect(readmeStatus(readme.replace("no older than 14 days", "of any age"), rows)).toHaveLength(1);
});

test("the cited journey must have exercised that row in the last fourteen days", () => {
  const file = "ledger/journeys/J-B-01/7889c5c66c6afdd3daa96f4c948693bcba4eb88f1b4959d8196b15d6799230ed.30adb7000d44.json";
  const known = "ledger/journeys/J-A-01/0574049214ba0aa44f2fbd0db90e9b1b02d991e42829a4777dc00dfe9a515a93.known-answer.30adb7000d44.json";
  const anchor = "ledger/journeys/J-A-01/0574049214ba0aa44f2fbd0db90e9b1b02d991e42829a4777dc00dfe9a515a93.real-anchor.30adb7000d44.json";
  const at = Date.parse("2026-12-26T06:47:00.110Z");
  const knownAt = Date.parse("2026-12-26T06:46:56.119Z");
  const rows = registryRows(), met = metRows();
  const check = (path: string, delta = 0, qoi = "commanded-isocyanate-index", base = at) =>
    readmeStatus(`${readme}\n\n${qoi} is implemented [receipt](${path}).`, rows, met, base + delta);
  expect(check(file)).toEqual([]);
  expect(check(file, 14 * 86_400_000)).toEqual([]);
  expect(check(file, -1)).toHaveLength(1);
  expect(check(file, 14 * 86_400_000 + 1)).toHaveLength(1);
  expect(check(file.replace("30adb7000d44", "000000000000"))).toHaveLength(1);
  expect(check("ledger/journeys/J0-network/")).toHaveLength(1);
  for (const ch of ["_", "`", "*"]) {
    expect(check(file.replace("7889", `78${ch}89`))).toEqual(["commanded-isocyanate-index needs a journey receipt"]);
  }
  expect(readmeStatus(
    `${readme}\n\nThe \`commanded-isocyanate-index\` capability is _implemented_ ([receipt](${file})).`,
    rows, met, at,
  )).toEqual([]);
  expect(readmeStatus(
    `${readme}\n\n| [note](unclosed | sol-fraction | *implemented* |`,
    rows, met, at,
  )).toEqual(["sol-fraction has no green implementation row"]);
  expect(check(file, 0, "pcm-capsule-feed-mass-fraction")).toHaveLength(1);
  // Real J-A-01 (alias J0-touch) known-answer evaluates pcm-capsule-feed-mass-fraction; real-anchor refuses as required.
  expect(check(known, 0, "pcm-capsule-feed-mass-fraction", knownAt)).toEqual([]);
  expect(check(known, 14 * 86_400_000, "pcm-capsule-feed-mass-fraction", knownAt)).toEqual([]);
  expect(check(known, 14 * 86_400_000 + 1, "pcm-capsule-feed-mass-fraction", knownAt)).toHaveLength(1);
  expect(check(known, 0, "latent-budget-j-per-kg-composite", knownAt)).toEqual([
    "latent-budget-j-per-kg-composite has no green implementation row",
  ]);
  expect(check(anchor, 86_400_000, "pcm-capsule-feed-mass-fraction")).toHaveLength(1);
});

test("a sentence combining two claims checks the unlinked second claim", () => {
  const file = "ledger/journeys/J-B-01/7889c5c66c6afdd3daa96f4c948693bcba4eb88f1b4959d8196b15d6799230ed.30adb7000d44.json";
  const at = Date.parse("2026-12-26T06:47:00.110Z");
  const rows = registryRows(), met = metRows();
  const sentence = (text: string) => readmeStatus(`${readme}\n\n${text}`, rows, met, at);
  expect(sentence(`commanded-isocyanate-index and active-hydrogen-equivalents are implemented [receipt](${file}).`)).toEqual([]);
  expect(sentence(`commanded-isocyanate-index and pcm-capsule-feed-mass-fraction are implemented [receipt](${file}).`)).toEqual([
    "pcm-capsule-feed-mass-fraction needs a journey receipt",
  ]);
  expect(sentence(`commanded-isocyanate-index is implemented [receipt](${file}) and pcm-capsule-feed-mass-fraction is implemented.`)).toEqual([
    "pcm-capsule-feed-mass-fraction needs a journey receipt",
  ]);
  expect(sentence(`commanded-isocyanate-index is implemented [receipt](${file}) and sol-fraction is implemented.`)).toEqual([
    "sol-fraction has no green implementation row",
  ]);
});

test("a row of the M0 exit on its fallback is not told as met", () => {
  expect(metRows("## The nine rows\n| 1 | a | b | CriterionMet | c |\n| 4 | a | b | CriterionNotMet | c |\n\n## Next\n| 5 | a | CriterionMet | c |")).toBe(1);
  const told = readme.replace(/\b\w+ of the nine(?=(?:\s|>)+criteria of plan §37\.5)/, "the nine");
  expect(told).not.toBe(readme);
  expect(readmeStatus(told, registryRows())).toEqual([`the M0 exit record has ${metRows()} of its nine rows met`]);
  expect(readmeStatus(readme, registryRows(), 9)).toHaveLength(1);
});

test("an unbacked capability cannot borrow credit from another clause or coordinated row", () => {
  const file = "ledger/journeys/J-B-01/7889c5c66c6afdd3daa96f4c948693bcba4eb88f1b4959d8196b15d6799230ed.30adb7000d44.json";
  const at = Date.parse("2026-12-26T06:47:00.110Z");
  const rows = registryRows(), met = metRows();
  const sentence = (text: string) => readmeStatus(`${readme}\n\n${text}`, rows, met, at);
  const missing = ["an implemented capability needs its claims-registry row and journey receipt"];
  expect(sentence(
    `Although \`commanded-isocyanate-index\` is not a coating-lifetime model ([receipt](${file})), coating service-life prediction is implemented.`,
  )).toEqual(missing);
  expect(sentence(
    `\`commanded-isocyanate-index\` and coating service-life prediction are implemented [receipt](${file}).`,
  )).toEqual(missing);
  expect(sentence(`| commanded-isocyanate-index [receipt](${file}) | service life | implemented |`)).toEqual(missing);
  expect(sentence(`| commanded-isocyanate-index | implemented | [receipt](${file}) |`)).toEqual([]);
  const other = ["active-hydrogen-equivalents needs a journey receipt"];
  expect(sentence(
    `| commanded-isocyanate-index [receipt](${file}) | active-hydrogen-equivalents | implemented | — |`,
  )).toEqual(other);
  expect(sentence(
    `> | commanded-isocyanate-index | implemented | [receipt](${file}) |\n> | active-hydrogen-equivalents | implemented | — |`,
  )).toEqual(other);
  expect(sentence(
    `commanded-isocyanate-index is implemented [receipt](${file}) and active-hydrogen-equivalents is implemented.`,
  )).toEqual(["active-hydrogen-equivalents needs a journey receipt"]);
  expect(sentence(
    `commanded-isocyanate-index and active-hydrogen-equivalents are implemented [receipt](${file}).`,
  )).toEqual([]);
});

test("an explicit status still needs evidence when qualified or linked", () => {
  const file = "ledger/journeys/J-B-01/7889c5c66c6afdd3daa96f4c948693bcba4eb88f1b4959d8196b15d6799230ed.30adb7000d44.json";
  const at = Date.parse("2026-12-26T06:47:00.110Z");
  const rows = registryRows(), met = metRows();
  const check = (text: string) => readmeStatus(`${readme}\n\n${text}`, rows, met, at);
  const ungated = ["sol-fraction has no green implementation row"];
  for (const status of ["is fully implemented", "has been implemented", "is now implemented", "is implemented only when dry"]) {
    expect(check(`The sol-fraction capability ${status}.`)).toEqual(ungated);
    expect(check(`commanded-isocyanate-index ${status}.`)).toEqual(["commanded-isocyanate-index needs a journey receipt"]);
    expect(check(`commanded-isocyanate-index ${status} [receipt](${file}).`)).toEqual([]);
  }
  for (const status of ["is not fully implemented", "is partly implemented", "has not been implemented"]) {
    expect(check(`The sol-fraction capability ${status}.`)).toEqual([]);
  }
  for (const status of [`[implemented](${file})`, `implemented ([receipt](${file}))`]) {
    expect(check(`| sol-fraction | ${status} |`)).toEqual(ungated);
    expect(check(`| commanded-isocyanate-index | ${status} |`)).toEqual([]);
    expect(check(`| pcm-capsule-feed-mass-fraction | ${status} |`)).toEqual([
      "pcm-capsule-feed-mass-fraction needs a journey receipt",
    ]);
  }
  const missingReceipt = ["commanded-isocyanate-index needs a journey receipt"];
  for (const malformed of [
    `commanded-isocyanate-index is implemented ](${file}).`,
    `| commanded-isocyanate-index | implemented](${file}) |`,
    `| commanded-isocyanate-index | implemented | [   ](${file}) |`,
    `| commanded-isocyanate-index | [implemented | ](${file}) |`,
  ]) {
    expect(check(malformed)).toEqual(missingReceipt);
  }
  expect(check(`| [note](unclosed | sol-fraction | *implemented* (M0) |`)).toEqual(ungated);
});

test("registry gate drift, terminal table cells and linked table subjects are checked", () => {
  const file = "ledger/journeys/J-B-01/7889c5c66c6afdd3daa96f4c948693bcba4eb88f1b4959d8196b15d6799230ed.30adb7000d44.json";
  const at = Date.parse("2026-12-26T06:47:00.110Z");
  const rows = registryRows(), met = metRows();

  const ungated = registryRows();
  ungated.find(row => row.implementation_status === "implemented")!.gate = "ungated";
  expect(readmeStatus(readme, ungated, met, at)).toHaveLength(1);

  const greened = registryRows();
  greened.find(row => row.implementation_status !== "implemented")!.gate = "green";
  expect(readmeStatus(readme, greened, met, at)).toHaveLength(1);

  const sentence = (text: string) => readmeStatus(`${readme}\n\n${text}`, rows, met, at);
  expect(sentence(`| commanded-isocyanate-index | implemented`)).toEqual([
    "commanded-isocyanate-index needs a journey receipt",
  ]);
  expect(sentence(`| sol-fraction | implemented`)).toEqual([
    "sol-fraction has no green implementation row",
  ]);
  expect(sentence(`| [commanded-isocyanate-index](${file}) | implemented |`)).toEqual([]);
  expect(sentence(`| [commanded-isocyanate-index](${file}) | implemented`)).toEqual([]);
  expect(sentence(`| [pcm-capsule-feed-mass-fraction](${file}) | implemented |`)).toEqual([
    "pcm-capsule-feed-mass-fraction needs a journey receipt",
  ]);
  expect(sentence(`| [pcm-capsule-feed-mass-fraction](${file}) | implemented`)).toEqual([
    "pcm-capsule-feed-mass-fraction needs a journey receipt",
  ]);
  expect(sentence(`| [sol-fraction](${file}) | implemented |`)).toEqual([
    "sol-fraction has no green implementation row",
  ]);
  expect(sentence(`| [sol-fraction](${file}) | implemented`)).toEqual([
    "sol-fraction has no green implementation row",
  ]);
  expect(sentence(`| [sol-fraction](${file}) commanded-isocyanate-index | implemented |`)).toHaveLength(1);
  expect(sentence(`| [sol-fraction](${file}) and commanded-isocyanate-index | implemented |`)).toEqual([
    "sol-fraction has no green implementation row",
  ]);
});

test("greenJourney verifies the whole log and fails closed on a red sibling stage", () => {
  const file = "ledger/journeys/J-B-01/7889c5c66c6afdd3daa96f4c948693bcba4eb88f1b4959d8196b15d6799230ed.30adb7000d44.json";
  const at = Date.parse("2026-12-26T06:47:00.110Z");
  const bytes = read(file), logBytes = read(file + "l");
  const enc = new TextEncoder();
  type LogRow = {
    profile?: string | null; crate?: string | null; stage?: string;
    outcome?: string; verdict?: string; refusal?: string | null;
    consumed?: number; inputs: { receipt?: string };
  };
  const b3 = (data: Uint8Array) => {
    const res = Bun.spawnSync(["b3sum", "--num-threads", "1", "--no-names", "-"], { stdin: data });
    expect(res.exitCode).toBe(0);
    return "b3:" + res.stdout.toString().trim();
  };
  const baseRows = (): LogRow[] => logBytes.toString().replace(/\r?\n$/, "").split(/\r?\n/).map(line => JSON.parse(line));
  const pack = (rows: LogRow[]) => enc.encode(rows.map(row => JSON.stringify(row)).join("\n") + "\n");
  const editLog = (mutate: (rows: LogRow[]) => void) => {
    const rows = baseRows();
    mutate(rows);
    return pack(rows);
  };

  expect(greenJourney(bytes, logBytes, at)?.journey).toBe("J-B-01");
  expect(greenJourney(bytes, pack([baseRows().at(-1)!]), at)).toBeUndefined();
  for (const mutate of [
    (rows: LogRow[]) => { rows.at(-1)!.profile = "known-answer"; },
    (rows: LogRow[]) => { rows.at(-1)!.crate = "xtask"; },
    (rows: LogRow[]) => { rows[0]!.refusal = "FCHEM-CLM-NO-ADMISSION"; },
    (rows: LogRow[]) => { rows.at(-1)!.refusal = "FCHEM-CLM-NO-ADMISSION"; },
    (rows: LogRow[]) => { rows[1]!.crate = `${rows[1]!.crate}-other`; },
    (rows: LogRow[]) => { rows[1]!.stage = `${rows[1]!.stage}-other`; },
    (rows: LogRow[]) => { rows[3]!.outcome = "FAIL"; },
  ]) {
    expect(greenJourney(bytes, editLog(mutate), at)).toBeUndefined();
  }

  const red = JSON.parse(bytes.toString()) as {
    stages: { verdict: { colour: string; reason: string | null }; produced?: { claims_row?: string }[] }[];
  };
  const sibling = red.stages.findIndex(s => !s.produced?.some(p => p.claims_row?.endsWith("/commanded-isocyanate-index")));
  expect(sibling).toBeGreaterThanOrEqual(0);
  red.stages[sibling]!.verdict = { colour: "red", reason: "stale" };
  const redBytes = enc.encode(JSON.stringify(red));
  const redLog = editLog(rows => {
    rows[1 + 3 * sibling]!.verdict = "red";
    rows.at(-1)!.inputs.receipt = b3(redBytes);
  });
  expect(greenJourney(redBytes, redLog, at)).toBeUndefined();

  type Receipt = {
    stages: {
      name: string; owner_crate: string | null;
      outcome: { kind: string; crate_name?: string | null };
      charged_ms?: number | null; consumed: Record<string, unknown>[];
    }[];
    contexts: { stage: string }[];
  };
  const baseReceipt = JSON.parse(bytes.toString()) as Receipt;
  const evalIdx = baseReceipt.stages.findIndex(s => s.outcome.kind === "Evaluated");
  const absentIdx = baseReceipt.stages.findIndex(s => s.outcome.kind === "Absent");
  expect(evalIdx).toBeGreaterThanOrEqual(0);
  expect(absentIdx).toBeGreaterThanOrEqual(0);
  for (const mutate of [
    (r: Receipt, rows: LogRow[]) => {
      r.stages[absentIdx]!.owner_crate = null;
      r.stages[absentIdx]!.outcome.crate_name = null;
      rows[1 + 3 * absentIdx]!.crate = null;
    },
    (r: Receipt, rows: LogRow[]) => {
      r.stages[evalIdx]!.owner_crate = "";
      rows[1 + 3 * evalIdx]!.crate = "";
    },
    (r: Receipt) => { r.stages[absentIdx]!.charged_ms = null; },
    ...(["receipt", "spec-hash"] as const).map(reserved => (r: Receipt, rows: LogRow[]) => {
      r.stages[evalIdx]!.name = reserved;
      r.contexts[evalIdx]!.stage = reserved;
      rows[1 + 3 * evalIdx]!.stage = reserved;
      rows[2 + 3 * evalIdx]!.stage = "reach/" + reserved;
      rows[3 + 3 * evalIdx]!.stage = "no-stub/" + reserved;
    }),
    (r: Receipt, rows: LogRow[]) => {
      r.stages[evalIdx]!.consumed.push({});
      rows[2 + 3 * evalIdx]!.consumed = r.stages[evalIdx]!.consumed.length;
    },
  ]) {
    const r = JSON.parse(bytes.toString()) as Receipt;
    const rows = baseRows();
    mutate(r, rows);
    const altered = enc.encode(JSON.stringify(r));
    rows.at(-1)!.inputs.receipt = b3(altered);
    expect(greenJourney(altered, pack(rows), at)).toBeUndefined();
  }

  expect(() => greenJourney(enc.encode("{"), logBytes, at)).toThrow();
  expect(() => greenJourney(enc.encode(bytes.toString().replace("{", '{"journey":"J-Z-01",')), logBytes, at)).toThrow("ambiguous journey record");
  expect(() => greenJourney(bytes, enc.encode(logBytes.toString().replace("{", '{"stage":"other",')), at)).toThrow("ambiguous journey record");
});
