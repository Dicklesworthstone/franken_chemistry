/** Two simulated boxes of nitrogen at the activity set here. How often each is liquid comes from the archived
 *  distributions, and so does each count of molecules drawn in the scene. */
import { $, $$, reduced } from "./lib";
import { boxScene, liquidShare, reweighted, type Box } from "../scenes/boxes";
import { start, type Live, type Scene } from "../scenes/stage";

export default async function stageBoxes(root: HTMLElement) {
  const boxes = JSON.parse(root.dataset.boxes!) as Box[];
  const input = $<HTMLInputElement>(root, ".scrub input");
  const shares = $$(root, "[data-share]");
  const marks = $$<SVGElement>(root, ".scrub [data-mark]");
  const head = $(root, ".scrub .head");
  const shown = $(root, "[data-activity]");
  const states = $$(root, "[data-state]");
  const { min, max } = input;
  let odds: number[][] = [];
  let live: Live<Scene & Pick<ReturnType<typeof boxScene>, "odds" | "jump">>;
  const set = () => {
    const v = input.valueAsNumber;
    odds = boxes.map((b) => reweighted(b, v / 1e6));
    boxes.forEach((b, i) => {
      const p = liquidShare(b, odds[i]!);
      shares[i]!.textContent = `${Math.round(p * 100)}%`;
      marks[i]!.setAttribute("cy", (92 - p * 84).toFixed(1));
    });
    const at = (v - Number(min)) / (Number(max) - Number(min));
    head.style.left = `${at * 100}%`;
    for (const m of marks) m.setAttribute("cx", (at * 1000).toFixed(1));
    shown.textContent = String(v);
  };
  set();
  const showOdds = () => {
    live?.scene.odds(odds);
    if (reduced) live?.scene.jump();
    live?.view.poke();
  };
  const change = () => {
    root.setAttribute("data-used", "");
    set();
    showOdds();
  };
  input.addEventListener("input", change);
  window.addEventListener("pageshow", () => {
    if (input.value !== shown.textContent) change();
  });
  let since = 1;
  live = await start(
    root,
    (canvas, small, onUse, poke) => {
      const scene = boxScene(canvas, small, boxes, onUse, poke);
      return { ...scene, labels: () => Object.fromEntries(scene.labels().map((p, i) => [String(i), p])) };
    },
    (scene, dt) => {
      const moving = scene.draw(dt, !reduced);
      since += dt;
      // Twice a second is as often as the counts can be read.
      if (since > 0.5 || reduced) {
        since = 0;
        scene.counts().forEach((n, i) => {
          const liquid = n > boxes[i]!.split;
          states[i]!.textContent = `${n} molecules · ${liquid ? "liquid" : "gas"}`;
          states[i]!.dataset.state = liquid ? "liquid" : "gas";
        });
      }
      return moving;
    },
  );
  // A user can change the activity while the renderer is compiling.
  showOdds();
}
