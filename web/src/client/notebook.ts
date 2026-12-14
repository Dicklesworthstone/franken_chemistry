/** The lab notebook: filter the gallery by verdict, and open the written report when a link points into it. */

const buttons = [...document.querySelectorAll<HTMLButtonElement>("[data-verdict-filter]")];
const empty = document.querySelector<HTMLElement>(".nb-empty");
function show(verdict: string) {
  for (const b of buttons) b.setAttribute("aria-pressed", String(b.dataset.verdictFilter === verdict));
  let any = false;
  for (const section of document.querySelectorAll<HTMLElement>(".nb-start, .nb-group")) {
    let shown = 0;
    for (const card of section.querySelectorAll<HTMLElement>(".nb-card")) {
      const on = !verdict || card.dataset.verdict === verdict;
      card.hidden = !on;
      if (on) shown++;
    }
    section.hidden = shown === 0;
    any ||= shown > 0;
  }
  if (empty) empty.hidden = any;
  const url = new URL(location.href);
  if (verdict) url.searchParams.set("verdict", verdict);
  else url.searchParams.delete("verdict");
  history.replaceState(null, "", url);
}
for (const b of buttons)
  b.addEventListener("click", () => show(b.getAttribute("aria-pressed") === "true" ? "" : b.dataset.verdictFilter!));
const asked = new URL(location.href).searchParams.get("verdict");
if (asked && buttons.some((b) => b.dataset.verdictFilter === asked && !b.disabled)) show(asked);

// A link to a heading inside the written report opens it first.
const report = document.querySelector<HTMLDetailsElement>(".st-report details");
if (report) {
  const open = () => {
    const id = decodeURIComponent(location.hash.slice(1));
    if (id && report.querySelector(`[id="${CSS.escape(id)}"]`)) report.open = true;
  };
  addEventListener("hashchange", open);
  open();
}
