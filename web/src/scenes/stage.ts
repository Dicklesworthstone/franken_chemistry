/** What the three research scenes share: starting without holding the page up, labels that follow the model, and a
 *  timeline that plays. The numbers beside a scene never wait for it, and stay when there is no WebGL. */
import { $, $$, clamp, fit, loop, pause, reduced, type Loop } from "../figures/lib";
import type { Studio } from "./kit";

export interface Scene {
  studio: Studio;
  size(w: number, h: number, ratio: number): void;
  labels(): Record<string, { x: number; y: number }>;
}

/** A started scene, or nothing yet: a slider can move while the scene is still being built. */
export type Live<S extends Scene> = { scene: S; view: Loop } | undefined;

/** Starts a scene. `draw` paints one frame and returns whether something is still moving. */
export async function start<S extends Scene>(
  root: HTMLElement,
  make: (canvas: HTMLCanvasElement, small: boolean, onUse: () => void, poke: () => void) => S,
  draw: (scene: S, dt: number) => boolean,
): Promise<Live<S>> {
  const canvas = $<HTMLCanvasElement>(root, ".scene canvas");
  let view: Loop | undefined;
  const poke = () => view?.poke();
  await pause();
  let scene: S;
  try {
    scene = make(canvas, matchMedia("(max-width: 699px)").matches, () => root.setAttribute("data-used", ""), poke);
    // WebGL can also fail while preparing the shaders. The controls and
    // numerical results are already live and do not need a renderer.
    await pause();
    await scene.studio.renderer.compileAsync(scene.studio.scene, scene.studio.camera);
  } catch (error) {
    console.warn("This scene needs WebGL", error);
    root.setAttribute("data-flat", "");
    return;
  }
  await pause();
  // A label sits centred on its point, or to the right of it with `data-beside`, and never runs off the picture.
  const labels = $$(root, "[data-label]").map((el) => ({ el, name: el.dataset.label!, beside: "beside" in el.dataset, from: 0, to: 0 }));
  const measureLabels = (w: number) => {
    for (const l of labels) {
      const own = l.el.offsetWidth + 8;
      l.from = l.beside ? 0 : own / 2;
      l.to = Math.max(l.from, w - (l.beside ? own + 12 : own / 2));
    }
    poke();
  };
  // Counts and phase names arrive after the first draw. Their width can
  // change again when a font loads, even if the canvas stays the same size.
  const resizeLabels = new ResizeObserver(() => measureLabels(canvas.clientWidth));
  for (const { el } of labels) resizeLabels.observe(el);
  fit(canvas, (w, h, ratio) => {
    scene.size(w, h, ratio);
    measureLabels(w);
  });
  view = loop(canvas, (dt) => {
    const moving = draw(scene, dt);
    const at = scene.labels();
    for (const l of labels) {
      const p = at[l.name];
      if (p) l.el.style.transform = `translate3d(${clamp(p.x, l.from, l.to).toFixed(1)}px, ${p.y.toFixed(1)}px, 0)`;
    }
    root.setAttribute("data-live", "");
    if (reduced && moving) view!.poke();
  });
  view.poke();
  return { scene, view };
}

/** The play button and the slider over a track. `set` puts the slider somewhere without counting as a touch. */
export function track(root: HTMLElement, onMove: (v: number) => void) {
  const button = $<HTMLButtonElement>(root, ".play");
  const input = $<HTMLInputElement>(root, ".scrub input");
  let playing = !reduced;
  let shown = Number(input.defaultValue);
  const show = () => {
    button.dataset.on = String(playing);
    button.setAttribute("aria-label", playing ? "Pause" : "Play");
  };
  button.addEventListener("click", () => {
    playing = !playing;
    show();
    onMove(input.valueAsNumber);
  });
  const seek = () => {
    playing = false;
    show();
    onMove(input.valueAsNumber);
  };
  input.addEventListener("input", seek);
  // History traversal may restore a range without sending an input event.
  // A seek pauses playback, but an unchanged pageshow must not pause it.
  const restore = () => {
    if (input.valueAsNumber !== shown) seek();
  };
  window.addEventListener("pageshow", restore);
  show();
  return {
    restore,
    get playing() {
      return playing;
    },
    input,
    set(v: number, text: string) {
      input.value = String(v);
      // Range controls round the animation's fractional positions to a step.
      shown = input.valueAsNumber;
      input.setAttribute("aria-valuetext", text);
    },
  };
}
