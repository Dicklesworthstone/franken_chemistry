/** Start a new record from the issued command. No weighing is ever an input to this operation. */
import { BadInput, validateDocument } from "./batch-input";
import type { Answer, Engine } from "./figures/engine";
import type { RecipeSlot } from "./weighing-check";

type Recipe = {
  formulation_id: string;
  input: { document_blake3: string };
  entry_basis: { kind: string; amount_unit: string };
  bases: { feed: { total: string; amount_unit: string } };
  target_index: { value: string } | null;
  slots: (RecipeSlot & { datasheet_inputs: { kind: string }[] })[];
};

export interface EntryField {
  section: "Batch" | "Balance" | "Separate net readings · g" | "Additional water" | "Exclusion evidence";
  name: string;
  label: string;
  kind: "origin" | "text" | "mass" | "quantity";
}

function key(name: string) {
  // The Rust TOML subset accepts quoted keys with \", \\, \n and \t escapes.
  if (!name.trim() || /[\x00-\x08\x0b-\x1f\x7f]/.test(name))
    throw Error("Unexpected slot name in the recipe.");
  return /^[A-Za-z0-9_-]+$/.test(name) ? name : JSON.stringify(name);
}

export function weighingForm(engine: Pick<Engine, "recipe">, recipe: string, pu: boolean): Answer {
  return prepareWeighing(engine, recipe, pu).answer;
}

/** One layout for the terminal blank and the editable sheet. User values never supply keys or sections. */
export function prepareWeighing(engine: Pick<Engine, "recipe">, recipe: string, pu: boolean) {
  validateDocument(recipe);
  const compiled = engine.recipe(recipe);
  if (compiled.status === 2) return { answer: compiled };
  const j = compiled.json;
  if (compiled.status !== 0 || j.schema !== "fchem.recipe.report.v1" || j.ok !== true ||
      j.origin !== "computed" || j.admitted !== false || j.authority !== "unadmitted")
    throw Error("Expected an unadmitted recipe report.");
  const { input, formulation_id, slots, entry_basis: basis, bases, target_index } = j as Recipe;
  const unit = basis.kind === "mass_g" ? "g" : basis.kind === "pphp" ? "pphp" : basis.kind === "mass_fraction" ? "1" : null;
  const feed = bases.feed;
  if (!unit || basis.amount_unit !== unit || feed.amount_unit !== unit ||
      typeof feed.total !== "string" || !/^[1-9]\d*(?:\/[1-9]\d*)?$/.test(feed.total) ||
      !/^fchem:formulation:[a-f0-9]{64}$/.test(formulation_id) || !/^[a-f0-9]{64}$/.test(input.document_blake3) ||
      !slots.length || new Set(slots.map(s => s.name)).size !== slots.length ||
      slots.some(s => s.commanded_amount.unit !== unit))
    throw Error("Unexpected recipe identity, slots or feed basis.");
  if (pu && !target_index)
    throw new BadInput("A PU record needs a recipe with target_index. Omit --pu for a feed weighing alone.");

  // The feed already includes the solved isocyanate dose. Only a gram recipe fixes the batch size.
  const total = unit === "g" ? feed.total : null;
  const field = (section: EntryField["section"], name: string, label: string, kind: EntryField["kind"]): EntryField =>
    ({ section, name, label, kind });
  const lines: (string | EntryField)[] = [
    "# New weighing only. Never relabel an earlier record to match a revised recipe.",
    `# Recipe BLAKE3 ${input.document_blake3}`,
    'schema = "fchem.weighing.v1"',
    '# Choose "illustrative" for an example or "batch_record" for your own observation.',
    field("Batch", "origin", "Origin", "origin"),
    `formulation_id = "${formulation_id}"`,
    total ? "# Keep the programmed gram total as written, including any fraction."
      : `# This recipe uses ${basis.kind}. Supply the programmed batch mass in grams.`,
    total ? `programmed_total_g = "${total}"` : field("Batch", "programmed_total_g", "Programmed mass · g", "mass"),
    field("Batch", "source", "Weighing source", "text"),
    field("Balance", "calibration_source", "Calibration source", "text"),
    '',
    '# Use a quoted value or a pair of quoted lower and upper bounds for each quantity.',
    '# One balance for all slots. Corrected grams = scale × indicated grams + offset_g.',
    field("Balance", "scale", "Scale factor", "quantity"),
    field("Balance", "offset_g", "Offset · g", "quantity"),
    '',
    '# Record each separate net reading in grams. Do not copy commanded doses.',
    '[indicated_g]',
    ...slots.map(s => field("Separate net readings · g", s.name, s.name, "quantity")),
  ];
  if (pu) {
    lines.push('', '[pu]', '# Water already in the feeds, additional to the water slots. Cite even a zero assumption.',
      field("Additional water", "residual_water_g", "Water already in feeds · g", "quantity"),
      field("Additional water", "residual_water_source", "Water source or assumption", "text"));
    // Match RecipeDecl::bind_pu. A role alone cannot tell us whether a slot has reactive sites.
    const exclusions = slots.filter(s => s.role !== "water" && s.role !== "isocyanate" &&
      s.commanded_amount.value !== "0" &&
      !s.datasheet_inputs.some(d => ["oh_number", "equivalent_weight", "acid_number"].includes(d.kind)));
    if (exclusions.length) lines.push('', '# Give evidence for excluding each slot from the active hydrogen balance.',
      '[pu.inactive]', ...exclusions.map(s => field("Exclusion evidence", s.name, s.name, "text")));
  }
  const fields = lines.filter(line => typeof line !== "string");
  function render(values: readonly (string | string[])[]) {
    if (values.length !== fields.length) throw new BadInput("Expected one value for each field.");
    let i = 0;
    return lines.map(line => typeof line === "string" ? line :
      `${key(line.name)} = ${JSON.stringify(values[i++])}`).join("\n") + "\n";
  }
  const toml = render(fields.map(() => ""));
  validateDocument(toml);
  const json = {
    schema: "fchem.weighing-form.v1", ok: true, admitted: false, authority: "unadmitted",
    recipe_blake3: input.document_blake3, formulation_id, entry_basis: basis.kind,
    programmed_total_g: total, slot_count: slots.length, toml,
  };
  const answer: Answer = { status: 0, json, line: JSON.stringify(json) };
  return { answer, sheet: { recipe, fields, render, formulation_id, digest: input.document_blake3 } };
}
