/** All values, attributions and method details are already in the page. Filtering never requests data. */
const filters = document.querySelector<HTMLFormElement>("#cat-filters")!;
const query = filters.querySelector<HTMLInputElement>("[name=q]")!;
const paper = filters.querySelector<HTMLSelectElement>("[name=paper]")!;
const spread = filters.querySelector<HTMLSelectElement>("[name=spread]")!;
const model = filters.querySelector<HTMLInputElement>("[name=model]")!;
const reset = document.querySelector<HTMLButtonElement>("[form=cat-filters]")!;
const total = document.getElementById("cat-total")!;
const empty = document.getElementById("cat-empty")!;
const entries = Array.from(document.querySelectorAll<HTMLDetailsElement>(".cat-entry"), row => ({
  row, sample: row.dataset.sample!.toLowerCase(), text: row.textContent!.toLowerCase(),
}));
const samples = new Set(entries.map(entry => entry.sample));

function filter(write = true) {
  const terms = query.value.toLowerCase().trim().split(/\s+/).filter(Boolean);
  let count = 0;
  for (const { row, text, sample } of entries) {
    // An exact specimen term such as SUPUR-1 must never pull in SUPUR-10.
    row.hidden = !!((paper.value && row.dataset.study !== paper.value)
      || (spread.value && row.dataset.spread !== spread.value)
      || (model.checked && row.dataset.model !== "true")
      || !terms.every(term => samples.has(term) ? term === sample : text.includes(term)));
    if (!row.hidden) count++;
  }
  total.textContent = `${count} of ${entries.length} values`;
  empty.hidden = count !== 0;
  reset.hidden = !(query.value || paper.value || spread.value || model.checked);
  if (write) {
    const url = new URL(location.href);
    for (const field of [query, paper, spread, model]) {
      if (!field.value || (field === model && !model.checked)) url.searchParams.delete(field.name);
      else url.searchParams.set(field.name, field.value);
    }
    url.hash = "";
    if (url.href !== location.href) history.replaceState(history.state, "", url);
  }
}

function restore() {
  const params = new URLSearchParams(location.search);
  query.value = (params.get("q") ?? "").slice(0, query.maxLength);
  for (const select of [paper, spread]) {
    const value = params.get(select.name);
    select.value = [...select.options].some(option => option.value === value) ? value! : "";
  }
  model.checked = params.get("model") === "1";
  filter(false);
}

filters.addEventListener("input", () => filter());
filters.addEventListener("submit", event => {
  event.preventDefault();
  filter();
});
function choose(text: string) {
  query.value = text;
  paper.value = spread.value = "";
  model.checked = false;
  filter();
}

filters.addEventListener("reset", event => {
  // The native reset changes values only after dispatch. Reset the fields
  // and the results together, including when the form has no current hits.
  event.preventDefault();
  choose("");
  query.focus();
});
for (const button of filters.querySelectorAll<HTMLButtonElement>("[data-example]")) {
  button.addEventListener("click", () => choose(button.dataset.example!));
}
window.addEventListener("popstate", restore);
restore();
filters.hidden = false;

export {};
