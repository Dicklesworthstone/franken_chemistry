/** The recipe compiler: edit an illustrative two-component coating and compile it with FrankenChemistry's Rust. */
import { engine } from "./engine";
import { highlight } from "../highlight";
import { $, $$ } from "./lib";
import { frac, setIv } from "./shared";

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => `&${{ "&": "amp", "<": "lt", ">": "gt", '"': "quot" }[c]};`);
const g = (v: number, d = 1) => v.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });

export default async function compiler(root: HTMLElement) {
  const e = await engine();
  const pre = $(root, "[data-toml]");
  // The source text of each line, kept apart from its colours.
  const lines = $$(pre, ".ln").map((l) => l.dataset.src ?? "");
  const on = new Set<string>();
  const out = $(root, "[data-cmp]");
  const chip = $(out, "[data-chip]");
  const time = $(out, "[data-time]");
  const note = $(out, "[data-note]");
  const readout = (k: string) => [$(out, `[data-read="${k}"] b`), $(out, `[data-read="${k}"] span`)] as const;
  const ids = { formulation: $(out, '[data-id="formulation"]'), route: $(out, '[data-id="route"]') };
  let last = { formulation: "", route: "" };

  /** The recipe with the chosen edits, and each line marked as kept, changed or removed. */
  function edit() {
    const marked: [string, "same" | "changed" | "removed"][] = lines.map((line) => {
      if (/name = "water"/.test(line)) {
        if (on.has("nowater")) return [line, "removed"];
        if (on.has("dry")) return [line.replace('amount = "0.06"', 'amount = "0"'), "changed"];
      }
      if (on.has("index") && /^target_index/.test(line)) return [line.replace('"105"', '"95"'), "changed"];
      if (on.has("wide") && /oh_number = \[320, 340\]/.test(line)) return [line.replace("[320, 340]", "[300, 360]"), "changed"];
      return [line, "same"];
    });
    return marked;
  }

  function run() {
    const marked = edit();
    pre.innerHTML = marked
      .map(([line, how]) => {
        const tag = how === "same" ? "span" : how === "changed" ? "mark" : "del";
        return `<${tag} class="ln" data-src="${esc(line)}">${highlight(line, "toml") || " "}</${tag}>`;
      })
      .join("");
    const doc = marked.filter(([, how]) => how !== "removed").map(([l]) => l).join("\n");
    const a = e.recipe(doc);
    const j = a.json as Record<string, any>;
    time.textContent = `${(e.lastMicros / 1000).toFixed(1)} ms in your browser`;
    out.toggleAttribute("data-refused", a.status !== 0);
    if (a.status !== 0) {
      chip.className = "cs refused";
      chip.textContent = `Refused · ${j.code}`;
      for (const k of ["iso", "index", "water"]) {
        const [b, s] = readout(k);
        b.textContent = "—";
        s.textContent = "";
      }
      ids.formulation.textContent = "—";
      ids.route.textContent = "—";
      last = { formulation: "", route: "" };
      note.innerHTML = `<b>${esc(String(j.reason ?? ""))}</b> ${esc(String(j.next_actions?.[0] ?? ""))}`;
      return;
    }
    chip.className = "cs computed";
    chip.textContent = "Compiled · conditional arithmetic";
    const iso = j.slots.find((s: any) => s.role === "isocyanate").commanded_amount.value as string;
    const [ib, is] = readout("iso");
    ib.textContent = `${g(frac(iso), 2)} g`;
    is.textContent = `exactly ${iso} g`;
    const q = j.balance_nominal.quantities;
    const range = j.achieved_index_range?.quantity;
    const [xb, xs] = readout("index");
    xb.textContent = j.target_index.value;
    if (range) {
      // The range prints from the engine's exact endpoints and carries them (FW-69.02).
      const s = document.createElement("span");
      setIv(s, [range.lo, range.hi]);
      xs.replaceChildren(s, " across the datasheet ranges");
    } else xs.textContent = "at the labelled nominal values";
    const share = frac(q.water_equivalents.lo) / frac(q.total_active_h_equivalents.lo);
    const [wb, ws] = readout("water");
    wb.textContent = `${g(share * 100, 1)}%`;
    ws.textContent = share === 0 ? "declared dry: zero, stated" : "0.06 g of residual moisture";
    const next = { formulation: String(j.formulation_id), route: String(j.route.id) };
    for (const k of ["formulation", "route"] as const) {
      ids[k].textContent = `${next[k].slice(0, k === "route" ? 30 : 34)}…`;
      if (last[k] && last[k] !== next[k]) {
        ids[k].classList.remove("flash");
        void ids[k].offsetWidth;
        ids[k].classList.add("flash");
      }
    }
    last = next;
    note.textContent = "The IDs are hashes of the recipe’s content. Change an amount and they change; reorder the file and they do not.";
  }

  for (const button of $$<HTMLButtonElement>(root, "[data-toggle]"))
    button.addEventListener("click", () => {
      const k = button.dataset.toggle!;
      const pressed = button.getAttribute("aria-pressed") !== "true";
      button.setAttribute("aria-pressed", String(pressed));
      if (pressed) on.add(k);
      else on.delete(k);
      run();
    });
  run();
}
