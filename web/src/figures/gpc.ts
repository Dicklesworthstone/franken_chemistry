/**
 * Moments from a GPC trace: the page shapes a synthetic trace, and FrankenChemistry's polymer crate (fchem-polymer),
 * compiled to WebAssembly, computes Mn, Mw and Đ as exact fractions on the basis the trace states. The same trace is
 * read on the other basis too, to show how far apart the two answers are.
 */
import { decodeDocument, fileLimit } from "../batch-input";
import { cmp, text, type Fraction } from "../batch-math";
import { compareGpc, cutoffText, gpcInputUnit, inspectGpc, type GpcLead, type GpcOrder, type GpcStep } from "../gpc-input";
import { escape } from "../html";
import { loadEngineWithRetry, renderLoadError, type Engine } from "./engine";
import { $, clamp, fit, loop, range, seg } from "./lib";
import { GPC, exactOf, gpcAnswers, gpcHtml, gpcText, gpcTrace, frac } from "./shared";

const fmt = (v: number) => Math.round(v).toLocaleString("en-US");

export default async function gpc(root: HTMLElement) {
  const out = $(root, "[data-out]");
  const peakInput = $<HTMLInputElement>(root, '[data-range="peak"] input');
  const breadthInput = $<HTMLInputElement>(root, '[data-range="breadth"] input');
  const shoulderInput = $<HTMLInputElement>(root, '[data-range="shoulder"] input');
  const state = { peak: GPC.peak, breadth: GPC.breadth, shoulder: GPC.shoulder, basis: "number" as "number" | "weight", calibration: GPC.calibrations[0]![0] };
  /** Runs once the engine and plot loop are ready; pre-load clicks and drags update `state` immediately. */
  let recompute: (() => void) | undefined;
  let loadPhase: "loading" | "error" | "ready" = "loading";
  const onControlChange = () => {
    if (recompute) recompute();
    else if (loadPhase === "loading") {
      root.removeAttribute("data-refused");
      out.textContent = "Loading the molar-mass calculator…";
    }
  };
  const peak = range(root, "peak", (v) => `${fmt(10 ** v)} g/mol`, (v) => {
    state.peak = v;
    onControlChange();
  });
  const breadth = range(root, "breadth", (v) => `${v.toFixed(2)} decades`, (v) => {
    state.breadth = v;
    onControlChange();
  });
  const shoulder = range(root, "shoulder", (v) => `${Math.round(v * 100)}%`, (v) => {
    state.shoulder = v;
    onControlChange();
  });
  const basis = seg(root, "basis", (v) => {
    state.basis = v as "number" | "weight";
    onControlChange();
  });
  const calibration = seg(root, "calibration", (v) => {
    state.calibration = v;
    onControlChange();
  });
  // Read live DOM state before each attempt so silent browser restoration is never lost on retry.
  const syncFromDom = () => {
    for (const [key, input, slider] of [
      ["peak", peakInput, peak],
      ["breadth", breadthInput, breadth],
      ["shoulder", shoulderInput, shoulder],
    ] as const) {
      const v = Number(input.value);
      if (!Number.isFinite(v)) continue;
      if (v !== slider.value) slider.set(v);
      state[key] = v;
    }
    const pressedBasis = root.querySelector<HTMLButtonElement>('[data-seg="basis"] button[aria-pressed="true"]')?.dataset.v;
    if (pressedBasis === "number" || pressedBasis === "weight") {
      if (pressedBasis !== basis.value) basis.set(pressedBasis);
      state.basis = pressedBasis;
    }
    const pressedCal = root.querySelector<HTMLButtonElement>('[data-seg="calibration"] button[aria-pressed="true"]');
    if (pressedCal) {
      const v = pressedCal.dataset.v ?? "";
      if (v !== calibration.value) calibration.set(v);
      state.calibration = v;
    }
  };
  const changedFromInitial = () =>
    state.peak !== GPC.peak ||
    state.breadth !== GPC.breadth ||
    state.shoulder !== GPC.shoulder ||
    state.basis !== "number" ||
    state.calibration !== GPC.calibrations[0]![0];

  // A page can be restored while the first download is still pending.
  // The static moments belong only to the original controls.
  window.addEventListener("pageshow", () => {
    syncFromDom();
    if (recompute || changedFromInitial()) onControlChange();
  });

  const { engine: e, restoreFocus } = await loadEngineWithRetry({
    onLoading(retrying) {
      loadPhase = "loading";
      syncFromDom();
      root.dataset.state = "loading";
      root.removeAttribute("data-refused");
      out.setAttribute("aria-busy", "true");
      if (retrying || changedFromInitial()) out.textContent = "Loading the molar-mass calculator…";
    },
    onError() {
      loadPhase = "error";
      syncFromDom();
      root.dataset.state = "error";
      root.removeAttribute("data-refused");
      out.removeAttribute("aria-busy");
      return renderLoadError(out, "The molar-mass calculator could not load. Check your connection and try again.");
    },
  });
  loadPhase = "ready";
  out.removeAttribute("aria-busy");
  delete root.dataset.state;
  syncFromDom();

  const canvas = $<HTMLCanvasElement>(root, ".gpc-plot canvas");
  const ctx = canvas.getContext("2d")!;
  const sans = getComputedStyle(document.body).fontFamily;
  const mono = getComputedStyle(document.documentElement).getPropertyValue("--mono") || "ui-monospace, monospace";
  let trace = gpcTrace(state);
  let answers: ReturnType<typeof gpcAnswers> | undefined;

  function compute() {
    trace = gpcTrace(state);
    const t0 = performance.now();
    try {
      answers = gpcAnswers(e, trace, state.calibration);
      const micros = Math.round(((performance.now() - t0) * 1000) / 2);
      out.innerHTML = gpcHtml(answers.number, answers.weight, state.basis, micros);
      root.toggleAttribute("data-refused", !answers[state.basis].ok);
    } catch {
      answers = undefined;
      root.setAttribute("data-refused", "");
      out.textContent = "The calculator did not return usable molar masses. Try again.";
    }
    view.poke();
  }

  let W = 0;
  let H = 0;
  let ratio = 1;
  const view = loop(
    root,
    () => {
      ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
      ctx.clearRect(0, 0, W, H);
      if (!W || !H) return;
      const pad = { l: 14, r: 14, t: 38, b: 34 };
      const x = (logM: number) => pad.l + ((logM - GPC.lo + 0.05) / (GPC.hi - GPC.lo + 0.1)) * (W - pad.l - pad.r);
      const max = Math.max(...trace.map(([, a]) => a), 1);
      const y = (a: number) => H - pad.b - (a / max) * (H - pad.t - pad.b);
      const refused = !answers?.[state.basis].ok;
      const tone = state.basis === "number" ? "#bef264" : "#5cc8ff";

      // Decades along the bottom.
      ctx.font = `500 11px ${mono}`;
      ctx.textAlign = "center";
      for (let d = 3; d <= 6; d++) {
        const px = x(d);
        ctx.strokeStyle = "rgba(206,214,255,0.08)";
        ctx.beginPath();
        ctx.moveTo(px, pad.t - 6);
        ctx.lineTo(px, H - pad.b);
        ctx.stroke();
        ctx.fillStyle = "#7d84a3";
        ctx.fillText(`10${["³", "⁴", "⁵", "⁶"][d - 3]} g/mol`, px, H - 12);
      }
      ctx.strokeStyle = "rgba(206,214,255,0.22)";
      ctx.beginPath();
      ctx.moveTo(pad.l, H - pad.b + 0.5);
      ctx.lineTo(W - pad.r, H - pad.b + 0.5);
      ctx.stroke();

      // The trace as a filled area through the slices, with a tick at each slice.
      const pts = trace.map(([m, a]) => [x(Math.log10(m)), y(a)] as const);
      const grad = ctx.createLinearGradient(0, pad.t, 0, H - pad.b);
      grad.addColorStop(0, refused ? "rgba(255,143,112,0.5)" : state.basis === "number" ? "rgba(190,242,100,0.55)" : "rgba(92,200,255,0.55)");
      grad.addColorStop(1, "rgba(92,200,255,0.02)");
      ctx.beginPath();
      ctx.moveTo(pts[0]![0], H - pad.b);
      for (const [px, py] of pts) ctx.lineTo(px, py);
      ctx.lineTo(pts[pts.length - 1]![0], H - pad.b);
      ctx.closePath();
      ctx.fillStyle = grad;
      ctx.fill();
      ctx.beginPath();
      pts.forEach(([px, py], i) => (i ? ctx.lineTo(px, py) : ctx.moveTo(px, py)));
      ctx.strokeStyle = refused ? "#ff8f70" : tone;
      ctx.lineWidth = 2;
      ctx.stroke();
      ctx.fillStyle = refused ? "#ff8f70" : tone;
      for (const [px, py] of pts) {
        if (py >= H - pad.b - 0.5) continue;
        ctx.beginPath();
        ctx.arc(px, py, 2, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.globalAlpha = 1;
      if (refused || !answers) return;

      // Mn and Mw on both bases: the chosen one solid, the other faint.
      const mark = (j: Record<string, any>, k: "mn" | "mw", strong: boolean, colour: string) => {
        const v = frac(j[k].lo);
        const px = x(Math.log10(v));
        ctx.strokeStyle = colour;
        ctx.globalAlpha = strong ? 1 : 0.4;
        ctx.setLineDash(k === "mn" ? [5, 4] : []);
        ctx.lineWidth = strong ? 2 : 1.2;
        ctx.beginPath();
        ctx.moveTo(px, 26);
        ctx.lineTo(px, H - pad.b);
        ctx.stroke();
        ctx.setLineDash([]);
        if (strong) {
          ctx.font = `600 11px ${sans}`;
          ctx.textAlign = "left";
          ctx.fillStyle = colour;
          // Mn reads to the left of its line and Mw to the right, kept inside the plot, in a band above the trace.
          const text = `${k === "mn" ? "Mn" : "Mw"} ${fmt(v)}`;
          const tw = ctx.measureText(text).width;
          const at = k === "mn" ? px - 6 - tw : px + 6;
          ctx.fillText(text, clamp(at, 4, W - 4 - tw), 18);
        }
        ctx.globalAlpha = 1;
      };
      const mine = state.basis === "number" ? answers.number : answers.weight;
      const other = state.basis === "number" ? answers.weight : answers.number;
      const otherTone = "#9ba1be";
      if (other.ok) {
        mark(other, "mn", false, otherTone);
        mark(other, "mw", false, otherTone);
      }
      mark(mine, "mn", true, "#ffffff");
      mark(mine, "mw", true, "#ffffff");
    },
    false,
  );
  fit(canvas, (w, h, r) => {
    W = w;
    H = h;
    ratio = r;
    view.poke();
  });
  recompute = compute;
  compute();
  editTraces(root, e, () => gpcText(state.basis, state.calibration, trace));
  if (restoreFocus && (document.activeElement === document.body || document.activeElement === null)) {
    peakInput.focus({ preventScroll: true });
  }
}

type Cut = {
  basis: "number" | "weight";
  slices: number;
  calibration: string;
  mn: { lo: string };
  mw: { lo: string };
  dispersity: { lo: string };
  below: { number_fraction: string; mass_fraction: string };
};

function gpcReadout(j: Cut, source: string) {
  const bar = (name: string, ratio: string, kind: string) => {
    const [n, d] = exactOf(ratio);
    const scaled = (n * 10000n + d / 2n) / d; // hundredths of one percent
    const rounded = Number(scaled) / 100;
    const label = n && !scaled ? "&lt;0.01" : n < d && scaled === 10000n ? "&gt;99.99" : String(rounded);
    return `<div class="gpc-share" data-share="${kind}"><span>${name}</span>
      <b>${label}%</b><code>${escape(ratio)}</code><span class="gpc-bar" aria-hidden="true"><i style="width:${rounded}%"></i></span></div>`;
  };
  return `<p class="gpc-calibration">${escape(j.calibration)} · ${j.basis} basis · ${j.slices} ${j.slices === 1 ? "slice" : "slices"} · input in ${escape(gpcInputUnit(source))}</p>
    ${bar("Chains", j.below.number_fraction, "chains")}${bar("Mass", j.below.mass_fraction, "mass")}
    <dl class="gpc-moments"><dt>Mn</dt><dd>${escape(j.mn.lo)} g/mol</dd><dt>Mw</dt><dd>${escape(j.mw.lo)} g/mol</dd>
      <dt>Đ</dt><dd>${escape(j.dispersity.lo)}</dd></dl>`;
}

function compare(a: Cut, b: Cut) {
  const lead = (first: string, second: string) => {
    const delta = cmp(exactOf(first), exactOf(second));
    return delta > 0n ? "higher in A" : delta < 0n ? "higher in B" : "equal";
  };
  const chains = lead(a.below.number_fraction, b.below.number_fraction);
  const mass = lead(a.below.mass_fraction, b.below.mass_fraction);
  const same = a.mn.lo === b.mn.lo && a.mw.lo === b.mw.lo;
  return (same ? "Equal Mn and Mw. " : "") + (chains === mass ? `Both shares are ${mass}.`
    : `The chain share is ${chains}. The mass share is ${mass}.`);
}

function showOrder(title: string, result: GpcOrder) {
  const heading = { equal: "Always equal", first_never_lower: "A never lower", second_never_lower: "B never lower",
    crosses: "Lead changes" }[result.order];
  function lead(label: string, item?: GpcLead) {
    if (!item) return "";
    const limit = cutoffText(item.cutoff_g_mol);
    return `<button type="button" data-cut="${limit}" aria-label="${title}, ${label} leads by ${item.gap} below ${limit} g/mol">
      ${label} +${item.gap} at ${limit} g/mol</button>`;
  }
  return `<div class="gpc-choices"><b>${title}</b> ${heading}
    ${lead("A", result.first_leads)}${lead("B", result.second_leads)}</div>`;
}

function difference([n, d]: Fraction) {
  if (!n) return "Equal";
  return n > 0n ? "A +" + text([n, d]) : "B +" + text([-n, d]);
}

function download(name: string, contents: string, input = false) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([contents], { type: input ? "text/plain" : "application/json" }));
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
}

function editTraces(root: HTMLElement, e: Engine, plotted: () => string) {
  const panel = $<HTMLDetailsElement>(root, ".gpc-edit");
  const cutoff = $<HTMLInputElement>(panel, "#trace-cutoff");
  const pair = $<HTMLInputElement>(panel, "#trace-pair");
  const message = $(panel, "[data-trace-comparison]");

  function editor(side: string) {
    const card = $(panel, `[data-trace="${side}"]`);
    const area = $<HTMLTextAreaElement>(card, "textarea");
    const file = $<HTMLInputElement>(card, "input[type=file]");
    const out = $(card, "[data-trace-output]");
    const links = $(card, "[data-trace-save]");
    let raw = area.value, result = "", notice = "", revision = 0;
    function change(text: string, problem = "") {
      revision++;
      raw = area.value = text;
      notice = problem;
      update();
    }
    // Browser form restoration need not dispatch input. Preserve original
    // file bytes when the textarea has only normalized line endings.
    function restored() {
      if (area.value === raw.replace(/\r\n?/g, "\n")) return false;
      revision++;
      raw = area.value;
      notice = "";
      return true;
    }
    area.addEventListener("input", () => change(area.value));
    $(card, "[data-use-plot]").addEventListener("click", () => change(plotted()));
    $(card, "[data-load-trace]").addEventListener("click", () => file.click());
    file.addEventListener("change", async () => {
      const chosen = file.files?.[0];
      if (!chosen) return;
      file.value = "";
      restored(); // A new selection takes precedence over an earlier restore.
      const request = ++revision;
      notice = "Reading file…";
      update();
      let text = "", problem = "";
      try {
        if (chosen.size > fileLimit) throw Error("Input exceeds 256 KiB.");
        text = decodeDocument(new Uint8Array(await chosen.arrayBuffer()));
      } catch {
        problem = "FCHEM-IO-MWD-INVALID · Open nonempty UTF-8 text up to 256 KiB without NUL or field separators.";
      }
      if (request !== revision) return;
      if (restored()) update();
      else change(text, problem);
    });

    function save(input: boolean) {
      refresh();
      if (!result || card.hidden) return;
      download("trace-" + side + (input ? ".gpc" : ".json"), input ? raw : result + "\n", input);
    }
    $(card, "[data-save-input]").addEventListener("click", () => save(true));
    $(card, "[data-save-result]").addEventListener("click", () => save(false));
    function render() {
      links.hidden = true;
      result = "";
      out.replaceChildren();
      card.hidden = side === "B" && !pair.checked;
      if (card.hidden) return;
      out.classList.add("gpc-problem");
      restored();
      if (notice) { out.textContent = notice; return; }
      try {
        const trace = inspectGpc(e, raw, cutoff.value);
        const answer = trace.answer;
        if (answer.status !== 0) {
          const { code, reason, next_actions } = answer.json;
          out.textContent = [code, reason, ...(Array.isArray(next_actions) ? next_actions : [])].join(" · ");
          return;
        }
        const j = answer.json as Cut;
        out.innerHTML = gpcReadout(j, raw);
        out.classList.remove("gpc-problem");
        result = answer.line;
        links.hidden = false;
        return trace;
      } catch {
        out.textContent = "FCHEM-IO-BRIDGE · Could not read the trace result. Check the input and reload the calculator.";
      }
    }
    return { render, restored, reset: () => change(area.defaultValue) };
  }
  const a = editor("A"), b = editor("B");
  const sweep = $(panel, "[data-sweep]");
  const jump = $(panel, "[data-jump-sweep]");
  jump.addEventListener("click", () => {
    sweep.focus({ preventScroll: true });
    sweep.scrollIntoView({ block: "start" });
  });
  $(sweep, "[data-edit-cut]").addEventListener("click", () => cutoff.focus());
  const ranks = $(sweep, "[data-ranks]");
  const table = $(sweep, "table");
  const body = $(table, "tbody");
  const pages = $(sweep, "[data-pages]");
  const prev = $<HTMLButtonElement>(pages, "[data-prev]"), next = $<HTMLButtonElement>(pages, "[data-next]");
  const size = 6;
  let steps: GpcStep[] = [], page = 0, selected = -1;

  function showPage() {
    const count = steps.length - 1, start = page * size, end = Math.min(start + size, count);
    pages.hidden = count <= size;
    prev.disabled = !page;
    next.disabled = end === count;
    $(pages, "span").textContent = pages.hidden ? "" : start + 1 === end
      ? `Row ${end} of ${count}` : `Rows ${start + 1} to ${end} of ${count}`;
    table.hidden = !count;
    body.innerHTML = steps.slice(start + 1, end + 1).map((step, i) => {
      const j = start + i;
      return `<tr${selected === j ? ' aria-current="true"' : ""}>
        <th scope="row"><button type="button" data-cut="${step.cutoff}" aria-label="Use ${step.cutoff} g/mol">
          ${steps[j]!.cutoff} &lt; T ≤ ${step.cutoff}</button></th>
        <td>${difference(step.number)}</td><td>${difference(step.mass)}</td></tr>`;
    }).join("");
  }
  function turnPage(direction: -1 | 1) {
    const button = direction > 0 ? next : prev;
    const focused = document.activeElement === button;
    page += direction;
    showPage();
    // At either end the button just used becomes disabled and loses focus.
    if (focused && button.disabled) (direction > 0 ? prev : next).focus({ preventScroll: true });
  }
  prev.addEventListener("click", () => turnPage(-1));
  next.addEventListener("click", () => turnPage(1));
  sweep.addEventListener("click", ev => {
    const button = ev.target instanceof Element && ev.target.closest<HTMLButtonElement>("button[data-cut]");
    if (!button || !button.dataset.cut) return;
    const label = button.getAttribute("aria-label");
    cutoff.value = button.dataset.cut;
    update();
    // The row may have moved to a different page, or a refused cutoff
    // may have removed the whole sweep. Keep the next edit within reach.
    for (const el of sweep.querySelectorAll<HTMLButtonElement>("button[data-cut]")) {
      if (el.getAttribute("aria-label") === label) {
        el.focus({ preventScroll: true });
        return;
      }
    }
    cutoff.focus();
  });
  $(sweep, "[data-save-pair]").addEventListener("click", () => {
    refresh();
    if (pairResult) download("traces-A-B.json", pairResult + "\n");
  });

  let renderedCutoff: string | undefined;
  let renderedPair = pair.checked;
  let pairResult: string | undefined;
  function update() {
    pairResult = undefined;
    renderedCutoff = cutoff.value;
    renderedPair = pair.checked;
    const first = a.render(), second = b.render();
    message.hidden = true;
    message.textContent = "";
    sweep.hidden = true;
    jump.hidden = true;
    steps = [];
    body.replaceChildren();
    ranks.replaceChildren();
    if (!first || !second) return;
    message.hidden = false;
    try {
      const { answer, sweep: scan } = compareGpc(first, second);
      if (!scan) {
        message.textContent = [answer.json.code, answer.json.reason].join(" · ");
        return;
      }
      message.textContent = compare(first.answer.json as Cut, second.answer.json as Cut);
      const n = scan.number.order === "crosses", w = scan.mass.order === "crosses";
      const change = n && w ? "Both rankings can reverse" : n ? "Chain ranking can reverse" : w ? "Mass ranking can reverse" : "";
      jump.textContent = change ? change + " · See all cutoffs" : "See all cutoffs";
      jump.hidden = false;
      $(sweep, "[data-cut-note]").hidden = scan.number.order === "equal" && scan.mass.order === "equal";
      $(sweep, "[data-row-note]").hidden = scan.steps.length === 1;
      ranks.innerHTML = showOrder("Chains", scan.number) + showOrder("Mass", scan.mass);
      steps = scan.steps;
      const chosen = exactOf((answer.json.below as { cutoff_g_mol: string }).cutoff_g_mol);
      selected = steps.findIndex(row => cmp(exactOf(row.cutoff), chosen) >= 0n) - 1;
      page = Math.max(0, Math.floor(selected / size));
      showPage();
      sweep.hidden = false;
      pairResult = answer.line;
    } catch {
      message.textContent = "FCHEM-IO-BRIDGE · Cannot compare these records. Check both traces and reload.";
    }
  }
  $(panel, "[data-trace-reset]").addEventListener("click", () => {
    cutoff.value = cutoff.defaultValue;
    a.reset();
    b.reset();
  });
  cutoff.addEventListener("input", update);
  pair.addEventListener("change", update);
  panel.addEventListener("toggle", update);
  // Saving or restoring unchanged values must leave the current page and
  // focus intact. Check both textareas even when the first one has changed.
  function refresh() {
    const first = a.restored(), second = b.restored();
    if (first || second || renderedCutoff !== cutoff.value || renderedPair !== pair.checked) update();
  }
  window.addEventListener("pageshow", () => {
    if (panel.open) refresh();
  });
  panel.hidden = false;
}
