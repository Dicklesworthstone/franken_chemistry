/**
 * The engine console's script, its own small entry point. It wires the text box, the examples and the form at once,
 * so no early click or keystroke is lost, and fetches the engine and the renderer only when the section comes near
 * the window or is focused or touched. The answer's timing covers the engine call alone (src/figures/console-view.ts).
 */
import { detect, hintHtml } from "./console-kind";
import { chargeChoice, spellingChoice } from "./charge-choice";

const root = document.querySelector<HTMLElement>("[data-console]");
if (root) wire(root);

function wire(root: HTMLElement) {
  const $ = <T extends HTMLElement>(s: string) => root.querySelector<T>(s)!;
  const input = $<HTMLInputElement>("#cx-input");
  const form = $<HTMLFormElement>("[data-cx-form]");
  const hint = $("[data-kind]");
  const chips = [...root.querySelectorAll<HTMLButtonElement>("button[data-input]")];
  const card = $("[data-card]");
  const raw = $("[data-raw]");
  const rawBox = $("[data-raw-box]");
  const say = $("[data-say]");
  const time = $("[data-time]");

  let ready: Promise<(text: string) => void> | undefined;
  /** The engine (already shared with the other figures) and the renderer, loaded once. */
  const load = () => {
    if (ready) return ready;
    const pending: Promise<(text: string) => void> = Promise.all([import("./engine"), import("./console-view")])
      .then(async ([{ engine }, view]) => {
        const e = await engine();
        return (text: string) => {
          root.querySelector(".noscript")?.remove();
          const r = view.ask(e, text);
          card.innerHTML = r.html;
          if (r.kind === "reaction" && r.ms === null) chargeChoice(card, detect(text), input);
          if (r.offer) spellingChoice(card, r.offer, input);
          card.classList.toggle("refused", r.kind !== "empty" && !r.ok && r.ms !== null);
          raw.innerHTML = r.raw;
          rawBox.hidden = !r.raw;
          say.textContent = r.say;
          time.textContent = r.ms === null ? "" : view.timing(r.ms, r.calls);
          root.dataset.kind = r.kind;
          root.dataset.ready = "";
        };
      })
      .catch((error: unknown) => {
        if (ready === pending) ready = undefined;
        throw error;
      });
    ready = pending;
    return pending;
  };
  const fail = (error: unknown) => {
    if (input.value !== markedText) invalidate();
    console.error("The engine console did not start", error);
    if (root.querySelector(".noscript")) return;
    const note = document.createElement("p");
    note.className = "noscript";
    note.textContent = "This didn’t load. Reloading the page usually brings it back.";
    card.after(note);
  };

  let timer: ReturnType<typeof setTimeout> | undefined;
  let seq = 0;
  let markedText = input.defaultValue;
  let started = false;
  /** Answers whatever the box holds when the engine is ready. */
  const run = () => {
    if (input.value !== markedText) invalidate();
    started = true;
    clearTimeout(timer);
    timer = undefined;
    const id = ++seq;
    const text = input.value;
    load().then(
      (answer) => {
        if (id !== seq) return;
        if (input.value !== text) invalidate();
        answer(input.value);
      },
      (error) => {
        if (id === seq) fail(error);
      },
    );
  };
  /** What the text reads as, and which example it is: no engine needed. */
  const mark = () => {
    markedText = input.value;
    hint.innerHTML = hintHtml(detect(input.value));
    const text = input.value.trim();
    for (const b of chips) b.setAttribute("aria-pressed", String(b.dataset.input === text));
  };

  const invalidate = () => {
    seq++;
    clearTimeout(timer);
    timer = undefined;
    mark();
    card.textContent = "";
    card.classList.remove("refused");
    say.textContent = time.textContent = raw.textContent = "";
    rawBox.hidden = true;
  };
  if (input.value !== markedText) invalidate();
  window.addEventListener("pageshow", () => {
    // A history restore can replace the box without dispatching input.
    // Preserve lazy loading and leave a failed download for explicit retry.
    if (input.value === markedText) return;
    invalidate();
    if (ready) run();
  });
  input.addEventListener("input", () => {
    invalidate();
    // A pause in typing, not every keystroke, makes a call, so the polite announcement is not restarted per letter.
    timer = setTimeout(run, 180);
  });
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    run();
  });
  for (const b of chips)
    b.addEventListener("click", () => {
      input.value = b.dataset.input!;
      invalidate();
      run();
    });
  const early = () => void load().catch(fail);
  root.addEventListener("focusin", early, { once: true });
  root.addEventListener("pointerdown", early, { once: true });
  // Near the window, the card the build computed is answered again here, so its timing is this tab's own.
  const near = new IntersectionObserver(
    (entries) => {
      if (!entries.some((e) => e.isIntersecting)) return;
      near.disconnect();
      if (!started && timer === undefined && !root.querySelector(".noscript")) run();
    },
    { rootMargin: "300px 0px" },
  );
  near.observe(root);
}
