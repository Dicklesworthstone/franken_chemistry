/** Complete the issued blank with new observations. Only Rust decides whether a record can be read and fits. */
import { BadInput, fileLimit, weighingText } from "./batch-input";
import type { Engine } from "./figures/engine";
import { checkedCommand } from "./weighing-check";
import type { prepareWeighing } from "./weighing-form";

export type Sheet = NonNullable<ReturnType<typeof prepareWeighing>["sheet"]>;

export class EntryError extends BadInput {
  constructor(readonly index: number, reason: string) { super(reason); }
}

export function checkEntry(engine: Pick<Engine, "weighed">, sheet: Sheet, values: readonly string[]) {
  if (values.length !== sheet.fields.length) throw new BadInput("Complete every field in this weighing.");
  let size = 0;
  const filled = sheet.fields.map(({ kind, label }, i) => {
    const text = values[i]!;
    size += text.length;
    if (size > fileLimit) throw new BadInput("Input exceeds 256 KiB.");
    if (kind === "origin") {
      if (text !== "illustrative" && text !== "batch_record")
        throw new EntryError(i, "Choose the origin of these readings.");
      return text;
    }
    if (!text.trim() || /[\x00-\x1f\x7f]/.test(text))
      throw new EntryError(i, `Enter ${label} on one line.`);
    if (kind === "text") return text;
    // Keep the spelling and exact precision. TOML arrays and quotes are generated here, never accepted as markup.
    const parts = text.split("..").map(part => part.trim());
    if (text.includes("...") || parts.some(part => !part) || parts.length > (kind === "mass" ? 1 : 2))
      throw new EntryError(i, kind === "mass" ? "Give a single programmed mass in grams."
        : `Give ${label} as one value or two bounds separated by ..`);
    return parts.length === 1 ? parts[0]! : parts;
  });
  const toml = sheet.render(filled);
  const answer = engine.weighed(weighingText(sheet.recipe, toml) + "--check-command");
  const j = answer.json;
  if (answer.status === 2 && j.ok === false) return { answer };
  if (answer.status !== 0 || j.formulation_id !== sheet.formulation_id || j.recipe_blake3 !== sheet.digest ||
      j.origin !== filled[sheet.fields.findIndex(f => f.kind === "origin")] || "article" in j)
    throw Error("The reply does not identify this recipe, origin and feed.");
  const evidence = checkedCommand(j);
  return { answer, evidence, toml };
}
