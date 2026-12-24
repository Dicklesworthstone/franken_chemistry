/** Let the reader choose one spelling. The ordinary form submission checks the edited equation. */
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
  const choices = document.createElement("div");
  choices.className = "charge-choice";
  choices.setAttribute("role", "group");
  const prompt = document.createElement("p");
  prompt.textContent = `Which charge do you mean for ${c.word} on the ${onLeft ? "reactant" : "product"} side?`;
  choices.setAttribute("aria-label", prompt.textContent);
  choices.append(prompt);
  for (const [spelling, label] of [
    [c.ion, `Charge ${c.sign}${c.magnitude}`],
    [c.literal, `Charge ${c.sign}1 · keep the count`],
  ] as const) {
    const button = document.createElement("button");
    button.type = "button";
    const formula = document.createElement("code");
    formula.textContent = spelling;
    button.append(formula, label);
    button.addEventListener("click", () => {
      if (!out.contains(button) || left.value !== lhs || right?.value !== rhs) return;
      field.setRangeText(spelling, range[0], range[1], "select");
      field.dispatchEvent(new Event("input", { bubbles: true }));
      field.focus({ preventScroll: true });
      field.form!.requestSubmit();
    });
    choices.append(button);
  }
  out.replaceChildren(choices);
}
