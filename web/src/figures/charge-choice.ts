/** Let the reader choose one spelling. The ordinary form submission checks the edited text. */
import type { Detected } from "./console-kind";

/** Locate the term in the original input, skipping earlier species (even ones ending
 * in the same letters). Preserve all coefficients, whitespace, separators and arrows. */
export function chargeRange(text: string, names: string[], word: string) {
  let cursor = 0;
  for (const name of names) {
    const start = text.indexOf(name, cursor);
    if (start < 0 || !name) return;
    cursor = start + name.length;
    if (name === word) return [start, cursor] as const;
  }
}

export function chargeChoice(out: HTMLElement, terms: Detected, left: HTMLInputElement, right?: HTMLInputElement) {
  const c = terms.charge;
  if (!c) return;
  const onLeft = terms.reactants.includes(c.word);
  const field = !onLeft && right ? right : left;
  const names = !right ? [...terms.reactants, ...terms.products] : onLeft ? terms.reactants : terms.products;
  const range = chargeRange(field.value, names, c.word);
  if (!range || (field.maxLength >= 0 && field.value.length >= field.maxLength)) return;

  const lhs = left.value, rhs = right?.value;
  const scope = c.part ? `each unit of part ${c.part} in ${c.word}` : c.word;
  const unit = c.part ? " per unit" : "";
  out.replaceChildren(choices(`Which charge do you mean for ${scope} on the ${onLeft ? "reactant" : "product"} side?`, [
    [c.ion, `Charge ${c.sign}${c.magnitude}${unit}`],
    [c.literal, `Charge ${c.sign}1${unit} · keep the count`],
  ], button => out.contains(button) && left.value === lhs && right?.value === rhs, field, range));
}

/** Above a refusal: the same chemistry in characters the engine reads. The refusal stays until the reader accepts. */
export function spellingChoice(out: HTMLElement, spelling: string, field: HTMLInputElement) {
  const typed = field.value;
  out.prepend(choices("The engine reads plain digits, a charge with its sign first (SO4-2) and a middle dot before water. Is this what you mean?",
    [[spelling, "Use this spelling"]], button => out.contains(button) && field.value === typed, field, [0, typed.length]));
}

function choices(question: string, options: [spelling: string, label: string][], current: (b: HTMLButtonElement) => boolean,
    field: HTMLInputElement, range: readonly [number, number]) {
  const group = document.createElement("div");
  group.className = "charge-choice";
  group.setAttribute("role", "group");
  group.setAttribute("aria-label", question);
  const prompt = document.createElement("p");
  prompt.textContent = question;
  group.append(prompt);
  for (const [spelling, label] of options) {
    const button = document.createElement("button");
    button.type = "button";
    const formula = document.createElement("code");
    formula.textContent = spelling;
    button.append(formula, label);
    button.addEventListener("click", () => {
      if (!current(button)) return;
      field.setRangeText(spelling, range[0], range[1], "select");
      field.dispatchEvent(new Event("input", { bubbles: true }));
      field.focus({ preventScroll: true });
      field.form!.requestSubmit();
    });
    group.append(button);
  }
  return group;
}
