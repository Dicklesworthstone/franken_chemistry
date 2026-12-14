/** An agent session: each command runs in FrankenChemistry's Rust in the page and prints the CLI's own JSON line. */
import { engine } from "./engine";
import { $, reduced, seen } from "./lib";
import { AGENT_SCRIPT } from "./shared";

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => `&${{ "&": "amp", "<": "lt", ">": "gt", '"': "quot" }[c]};`);
/** A JSON line with its keys, strings and the refusal code told apart. */
const paint = (line: string) =>
  esc(line)
    .replace(/&quot;([a-z_]+)&quot;:/g, '<i class="k">"$1"</i>:')
    .replace(/:&quot;(FCHEM-[A-Z0-9-]+)&quot;/g, ':<b class="rc">"$1"</b>')
    .replace(/:(true|false)/g, ':<i class="b$1">$1</i>');
const wait = (ms: number) => new Promise((r) => setTimeout(r, reduced ? 0 : ms));

export default async function agent(root: HTMLElement) {
  const e = await engine();
  const term = $(root, "[data-term]");
  const button = $<HTMLButtonElement>(root, "[data-run]");
  let running = false;

  async function type(el: HTMLElement, text: string) {
    if (reduced) {
      el.textContent = text;
      return;
    }
    for (let i = 1; i <= text.length; i += 2) {
      el.textContent = text.slice(0, i);
      await wait(12);
    }
    el.textContent = text;
  }
  const line = (cls: string, html = "") => {
    const p = document.createElement("p");
    p.className = cls;
    p.innerHTML = html;
    term.append(p);
    term.scrollTop = term.scrollHeight;
    return p;
  };

  async function run() {
    if (running) return;
    running = true;
    button.disabled = true;
    term.innerHTML = "";
    for (const [verb, args, say] of AGENT_SCRIPT) {
      line("t-dim", `# ${esc(say)}`);
      const cmd = line("t-cmd");
      await type(cmd, `$ ${verb} ${args.map((a) => (/[\s>]/.test(a) ? `'${a}'` : a)).join(" ")}`);
      await wait(180);
      const a = verb === "smiles" ? e.smiles(args[0]!) : verb === "pu" ? e.pu(args) : e.formula(args);
      const shown = a.line.length > 520 ? `${a.line.slice(0, 520)}…` : a.line;
      line(a.status === 0 ? "t-out" : "t-out refused", paint(shown));
      line("t-exit", `exit ${a.status} · ${(e.lastMicros / 1000).toFixed(1)} ms${a.status ? " · typed refusal: read code and next_actions" : ""}`);
      await wait(520);
    }
    line("t-cmd t-cursor", "$ ");
    running = false;
    button.disabled = false;
  }
  button.addEventListener("click", run);
  // The session plays once by itself the first time it scrolls into view; Run replays it.
  seen(root, run);
}
