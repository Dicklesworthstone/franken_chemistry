/** Keep a separate Rust command check alongside the unmodified weighing used for the heat budget. */
import { weighingText } from "./batch-input";
import { batchView } from "./batch-view";
import type { Answer, Engine } from "./figures/engine";
import { outward } from "./figures/shared";
import { escape } from "./html";
import { checkedCommand, type CommandEvidence } from "./weighing-check";
import { calibration, readings } from "./window-view";

function discrepancy(feed: CommandEvidence) {
  const match = feed.command_match;
  if (match.status === "compatible" || match.all_slots_individually_compatible) return "";
  const missed = match.projections.filter(p => !p.contains_programmed);
  const example = missed.find(p => match.conflict.slots.includes(p.slot)) ?? missed[0]!;
  const { programmed_g } = feed.slots.find(s => s.slot === example.slot)!;
  const format = (lo: string, hi = lo) => outward(lo, hi, 4, { trim: true });
  return `<p>${escape(example.slot)} · Programmed ${format(programmed_g)} g.
    Corrected reading ${format(example.corrected.lo, example.corrected.hi)} g.</p>`;
}

export function padWeighing(engine: Pick<Engine, "weighed">, recipe: string, record: string) {
  const request = weighingText(recipe, record);
  const weighing = engine.weighed(request);
  const view = batchView(weighing);
  if (weighing.status !== 0) return { weighing, html: view, check: "" };

  const result = engine.weighed(request + "--check-command");
  if (result.status === 2)
    return { weighing, html: view + "<h2>Command check unavailable</h2>" + batchView(result), check: "" };
  const { command_match, ...sameFeed } = result.json;
  if (result.status !== 0 || !command_match || JSON.stringify(sameFeed) !== JSON.stringify(weighing.json) ||
      JSON.stringify(JSON.parse(result.line)) !== JSON.stringify(result.json))
    throw Error("The command check changed the original weighing.");
  const evidence = checkedCommand(result.json);
  const fits = evidence.command_match.status === "compatible";
  const html = view + `<section id="pad-check" class="${fits ? "fits" : "conflict"}">
    <h2>${fits ? "The recorded feed can match the recipe" : "The recorded feed differs from the recipe"}</h2>
    ${discrepancy(evidence)}
    <p id="batch-fit">${calibration(evidence)}</p>
    <p>This tests whether one balance setting can reproduce every programmed mass.
      It does not decide batch acceptance.${weighing.json.article ? " Article calculations use the recorded feed." : ""}</p>
    ${readings(evidence)}
  </section>`;
  return { weighing, html, check: result.line };
}
