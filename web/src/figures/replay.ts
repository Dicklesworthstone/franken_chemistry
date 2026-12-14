/** Journey J-B-02 replayed: each recorded stage lights in turn, then the measurement plan appears step by step. */
import { $, $$, reduced, seen } from "./lib";

export default function replay(root: HTMLElement) {
  const stages = $$(root, "[data-stage]");
  const steps = $$(root, "[data-step]");
  const button = $<HTMLButtonElement>(root, "[data-replay]");
  let timers: number[] = [];
  const reset = () => {
    timers.forEach(clearTimeout);
    timers = [];
    for (const el of [...stages, ...steps]) el.classList.remove("lit");
  };
  function play() {
    reset();
    root.dataset.playing = "";
    if (reduced) {
      for (const el of [...stages, ...steps]) el.classList.add("lit");
      delete root.dataset.playing;
      return;
    }
    let t = 120;
    for (const s of stages) {
      timers.push(window.setTimeout(() => s.classList.add("lit"), t));
      t += s.classList.contains("refused") ? 900 : 420;
    }
    t += 200;
    for (const s of steps) {
      timers.push(window.setTimeout(() => s.classList.add("lit"), t));
      t += 260;
    }
    timers.push(window.setTimeout(() => delete root.dataset.playing, t));
  }
  root.dataset.armed = "";
  button.addEventListener("click", play);
  seen(root, play);
}
