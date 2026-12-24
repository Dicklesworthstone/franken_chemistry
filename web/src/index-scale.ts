/** A target is on the 100-based scale. A ratio in this field commands a hundredth of the intended dose. */
import { BadInput } from "./batch-input";
import type { Fraction, Quantity } from "./batch-math";
import { wrap, type Answer, type Engine } from "./figures/engine";
import { exactOf } from "./figures/shared";
import { puUnitProblem, recipeUnitProblem } from "./recipe-units";
import { weighingUnitProblem } from "./weighing-units";

function outOfDomain(reason: string, action: string): Answer {
  const json = { schema: "fchem.refusal.v1", ok: false, code: "FCHEM-RUNG-OUT-OF-DOMAIN", reason,
    next_actions: [action] };
  return { status: 2, json, line: JSON.stringify(json) };
}

export function indexProblem(field: string, [n, d]: Fraction): Answer | undefined {
  if (n >= 10n * d) return;
  const reason = `${field} must be at least 10. ${n === 0n ? "Zero requests no isocyanate. " : ""}` +
    "Write a ratio of 1.05 as index 105. The index is 100 × NCO:OH for hydroxyls alone. " +
    "Include all participating active hydrogen equivalents in the denominator.";
  return outOfDomain(reason, "Check the convention in your source and enter the intended index.");
}

// Keep this check on editable inputs. Candidate tests and historical replays need the module's own replies.
// Read the exact number Rust parsed, never a second TOML interpretation or the achieved index.
export function editableEngine(instance: WebAssembly.Instance): Engine {
  const raw = wrap(instance, "installed");
  let checkedRecipe: string | undefined;
  function recipe(doc: string): Answer {
    const answer = raw.recipe(doc);
    if (answer.status !== 0) return answer;
    const target = answer.json.target_index as { value: string } | null;
    if (target != null) {
      const problem = indexProblem("target_index", exactOf(target.value));
      if (problem) return problem;
    }
    const unitProblem = recipeUnitProblem(answer.json);
    if (unitProblem) return outOfDomain(unitProblem, "Check the units against the original datasheet or process record.");
    checkedRecipe = doc;
    return answer;
  }
  return {
    ...raw, get lastMicros() { return raw.lastMicros; },
    recipe,
    pu(args) {
      const answer = raw.pu(args);
      if (answer.status !== 0) return answer;
      type Input = { name: string; origin: string; quantity: Quantity };
      const receipts = answer.json.receipts as { inputs: Input[] }[];
      const targets = receipts.flatMap(r => r.inputs).filter(i => i.name === "target_index");
      const input = targets[0];
      if (targets.length !== 1 || input?.origin !== "command" || input.quantity.unit !== "index" ||
          input.quantity.lo !== input.quantity.hi) throw Error("Cannot identify the commanded index in the dose receipt.");
      const indexRefusal = indexProblem("--index", exactOf(input.quantity.lo));
      if (indexRefusal) return indexRefusal;
      const nco = puUnitProblem(answer.json);
      return nco ? outOfDomain(nco, "Check the %NCO convention on the isocyanate datasheet.") : answer;
    },
    weighed(request) {
      // The weighing response omits the target. Check the exact recipe once across the related calls.
      const end = request.indexOf("\n%%RECORD%%\n");
      if (end < 0) throw new BadInput("Supply the recipe and weighing as separate documents.");
      const doc = request.slice(0, end);
      if (doc !== checkedRecipe) {
        const compiled = recipe(doc);
        if (compiled.status !== 0) return compiled;
      }
      const answer = raw.weighed(request);
      if (answer.status !== 0) return answer;
      const problem = weighingUnitProblem(answer.json);
      return problem ? outOfDomain(problem, "Check the units against the original calibration or scan record.") : answer;
    },
  };
}
