/** The README's status words, held to the claim registry (BD-074.05). `check.ts` runs this in every merge lane. */
import { read } from "./claims";

type Row = { implementation_status: string };
const STARTS = ["code in", "a `CONTRACT.md`", "tests against", "every gate", "a green row", "a journey receipt", "docs:"];

export const registryRows = (): Row[] => JSON.parse(read("fchem-claims.json").toString()).rows;

/** What the README says wrongly: a rank word as a maturity level, an item missing from the definition, or a wrong count. */
export function readmeStatus(readme: string, rows: Row[]) {
  const errors = (readme.match(/L3-RANK|L4-COUPON/g) ?? []).map(word => word + " is no maturity level (DR-X2-10)");
  const text = readme.replace(/\s+/g, " ");
  const definition = text.match(/\*implemented\* only when all seven items of plan §0\.2 hold: (.*?) Anything less is \*partial\*\./);
  const items = (definition?.[1] ?? "").split(/ ?\b\d\. /).slice(1);
  if (items.length !== STARTS.length || !STARTS.every((start, i) => items[i]!.startsWith(start)))
    errors.push("the seven items of plan §0.2 are not all there");
  const done = rows.filter(row => row.implementation_status === "implemented").length;
  if (!text.includes(`Of the ${rows.length} claims-registry rows, ${done} are \`green\`:`) ||
      !text.includes(`The other ${rows.length - done} are not implemented and stay \`ungated\`.`))
    errors.push(`the registry has ${rows.length} rows, ${done} of them implemented`);
  return errors;
}

export function checkReadme() {
  const errors = readmeStatus(read("README.md").toString(), registryRows());
  if (errors.length) throw Error("README.md: " + errors.join("; "));
}
