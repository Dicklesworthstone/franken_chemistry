/**
 * FrankenChemistry's own Rust, compiled to WebAssembly (web/wasm). The module imports nothing and exports eight calls,
 * each returning the CLI's exit status and its one JSON line:
 *
 *   formula(args)  = cargo run -p fchem-formula --example formula -- <args>
 *   pu(args)       = cargo run -p fchem-formulation --example pu -- <args>
 *   recipe(toml)   = cargo run -p fchem-formulation --example recipe -- -   (document on standard input)
 *   smiles(text)   = fchem_molgraph::read_smiles, canonical SMILES, MoleculeId, formula and the graph to draw
 *   mwd(text)      = fchem_polymer::Mwd from a GPC trace: exact Mn, Mw and dispersity
 *   admit(text)    = fchem_admit K-VER: admit a molar-mass claim as Verified, or the typed denial
 *   history(text)  = fchem_specimen::ExposureHistory: the identity of an ordered list of exposure segments
 *   weighed(text)  = the recipe example's weighed mode: a batch record checked against its recipe
 */

export interface Answer {
  /** 0 when the CLI would exit 0; 2 for a typed refusal. */
  status: number;
  /** The JSON line, parsed. */
  json: Record<string, unknown>;
  /** The JSON line exactly as the CLI prints it. */
  line: string;
}

/** Exact rational strings from the recipe CLI. A null slot is a calibration offset bound. */
export type OffsetLine = { slot: string | null; mass_g: string; reading_g: string };
export type ScaleBound =
  | { source: "calibration"; scale: string }
  | { source: "pair"; scale: string; lower: OffsetLine; upper: OffsetLine };
export type CommandConflict =
  | { kind: "parallel"; slots: string[]; lower: OffsetLine; upper: OffsetLine }
  | { kind: "crossing"; slots: string[]; floor: ScaleBound; ceiling: ScaleBound };

export interface BridgeExports {
  memory: WebAssembly.Memory;
  fc_input(len: number): number;
  fc_formula(): number;
  fc_pu(): number;
  fc_recipe(): number;
  fc_smiles(): number;
  fc_mwd(): number;
  fc_admit(): number;
  fc_history(): number;
  fc_weighed(): number;
  fc_output_ptr(): number;
  fc_output_len(): number;
}

export interface Engine {
  formula(args: string[]): Answer;
  pu(args: string[]): Answer;
  recipe(document: string): Answer;
  smiles(text: string): Answer;
  /** A GPC trace: the basis ("number" or "weight"), the calibration standard, then "molar_mass amount" per line. */
  mwd(trace: string): Answer;
  admit(text: string): Answer;
  history(text: string): Answer;
  weighed(text: string): Answer;
  /** Microseconds the last call took. */
  lastMicros: number;
}

const SEP = "\u001f";
const encoder = new TextEncoder();
const decoder = new TextDecoder();

// Installed v1 modules can drop both directional marks on a cumulene. After
// a successful parse, track only explicit double bonds and marked endpoints
// in input order. The returned graph has already lost the mark locations.
function markedCumulene(text: string): boolean {
  if (!/[\\/]/.test(text) || text.indexOf("=") === text.lastIndexOf("=")) return false;
  const doubles: number[][] = [], branches: number[] = [];
  const labels = new Map<number, [number, string]>();
  const markAt = new Map<number, number[]>();
  let marks = 0;
  const connect = (a: number, b: number, bond: string) => {
    if (bond === "=") {
      doubles[a]!.push(b);
      doubles[b]!.push(a);
    } else if (bond === "/" || bond === "\\") {
      for (const v of [a, b]) {
        if (!markAt.has(v)) markAt.set(v, []);
        markAt.get(v)!.push(marks);
      }
      marks++;
    }
  };
  let at = -1, bond = "";
  for (const [token] of text.matchAll(/\[[^\]]+\]|Br|Cl|%\d\d|\S/g)) {
    if (token === "(") { branches.push(at); continue; }
    if (token === ")") { at = branches.pop()!; continue; }
    if (token === ".") { at = -1; continue; }
    if (/^[-=#$:\\/]$/.test(token)) { bond = token; continue; }
    if (/^[%\d]/.test(token)) {
      const n = Number(token.replace("%", ""));
      const open = labels.get(n);
      if (open) {
        connect(open[0], at, open[1] || bond);
        labels.delete(n);
      } else labels.set(n, [at, bond]);
    } else {
      const next = doubles.length;
      doubles.push([]);
      if (at >= 0) connect(at, next, bond);
      at = next;
    }
    bond = "";
  }
  // A single marked edge can touch both ends of a cycle. Require distinct edges too.
  const seen = new Set<number>();
  for (const start of markAt.keys()) {
    if (seen.has(start)) continue;
    const group = new Set([start]);
    const bonds = new Set<number>();
    let ends = 0;
    for (const v of group) {
      seen.add(v);
      if (markAt.has(v)) ends++;
      for (const id of markAt.get(v) ?? []) bonds.add(id);
      for (const neighbor of doubles[v]!) group.add(neighbor);
    }
    if (group.size >= 3 && ends >= 2 && bonds.size >= 2) return true;
  }
  return false;
}

/** Installed pages support older engines. A candidate must pass on the
 * bridge's own answers, with only the shared argument framing enforced. */
export function wrap(instance: WebAssembly.Instance, mode: "installed" | "candidate" = "installed"): Engine {
  const x = instance.exports as unknown as BridgeExports;
  const engine: Engine = {
    lastMicros: 0,
    formula: (args) => argumentsCall(x.fc_formula, args),
    pu: (args) => argumentsCall(x.fc_pu, args),
    recipe: (doc) => call(x.fc_recipe, doc),
    smiles: mode === "installed" ? smiles : text => call(x.fc_smiles, text),
    mwd: (trace) => call(x.fc_mwd, trace),
    admit: mode === "installed" ? admission : text => call(x.fc_admit, text),
    history: (text) => call(x.fc_history, text),
    weighed: (text) => call(x.fc_weighed, text),
  };
  function refuse(reason: string, repair: string, code = "FCHEM-IO-BRIDGE", offset?: number): Answer {
    engine.lastMicros = 0;
    const json = { schema: "fchem.refusal.v1", ok: false, code, reason, next_actions: [repair],
      ...(offset === undefined ? {} : { offset }) };
    return { status: 2, line: JSON.stringify(json), json };
  }
  // Older exports trim Unicode whitespace before the strict single-record
  // reader. Check the same boundary as parse_with_offsets. The prefix through
  // the first non-ASCII character is ASCII, so these positions are byte offsets.
  function smiles(text: string): Answer {
    const syntax = "FCHEM-IO-SMILES-SYNTAX";
    const nonAscii = text.search(/[^\x00-\x7f]/);
    if (nonAscii >= 0) {
      return refuse("SMILES requires ASCII characters.", "Check the record for non-ASCII characters.", syntax, nonAscii);
    }
    const tail = text.search(/[ \t\n\f\r]/);
    if (tail >= 0) {
      const extra = text.slice(tail).search(/[^ \t\n\f\r]/);
      if (extra >= 0) {
        return refuse("Text follows the SMILES terminator.", "Supply one record without a leading blank or title.",
          syntax, tail + extra);
      }
    }
    const vertical = text.indexOf("\v");
    if (vertical >= 0) return refuse("Invalid vertical tab in SMILES.", "Check the record separator.", syntax, vertical);
    const a = call(x.fc_smiles, text);
    if (a.status !== 0 || a.json.input === text) return a;
    if (tail < 0 || a.json.input !== text.slice(0, tail)) {
      return refuse("The engine read a different record.", "Check the original SMILES and the installed engine.");
    }
    const json = { ...a.json, input: text };
    return { status: a.status, json, line: JSON.stringify(json) };
  }
  // FW-58.03. The earlier parser silently turns C02 into C2, even when
  // producing a verified mass or conservation certificate. Check atom and
  // group counts and hydrate-part multipliers, which the native parser and
  // fchem-xcheck both refuse when zero-padded. Isotopes and charges use
  // separate grammar rules. Leave native refusals with the requested call.
  function legacyCount(text: string): Answer | undefined {
    // A zero that opens a count, or a hydrate part's multiplier after the dot (CuSO4·05H2O).
    const start = text.search(/[A-Za-z)\]·]0[0-9]/);
    if (start < 0 || call(x.fc_formula, text).status !== 0) return;
    const offset = encoder.encode(text.slice(0, start + 1)).length;
    return refuse("formula byte " + offset + ": atom and group counts must not start with a zero",
      "Check the count. If you meant oxygen, use the letter O.", "FCHEM-ID-FORMULA-SYNTAX");
  }
  function argumentsCall(fn: () => number, args: string[]): Answer {
    if (args.some(arg => arg.includes(SEP))) {
      return refuse("An argument contains the reserved field separator.", "Supply each argument separately.");
    }
    if (mode === "installed" && fn === x.fc_formula) {
      const pairs = args[0] === "--reaction";
      for (let i = pairs ? 2 : 0; i < args.length; i += pairs ? 2 : 1) {
        const problem = legacyCount(args[i]!);
        if (problem) return problem;
      }
    }
    return call(fn, args.join(SEP));
  }
  // Older installed modules accept repeated fields and silently use the last
  // value. Never present a receipt for only part of the request.
  function admission(text: string): Answer {
    const seen = new Set<string>();
    let formula: string | undefined;
    for (const line of text.split(/\r?\n/)) {
      if (!line.trim()) continue;
      const space = line.indexOf(" ");
      const key = line.slice(0, space);
      if (space < 1 || !["formula", "unit", "submit"].includes(key) || seen.has(key)) {
        return refuse("Unknown or repeated admission field.", "Supply one formula and at most one unit and submission mode.");
      }
      seen.add(key);
      const value = line.slice(space + 1);
      if (key === "formula") formula = value;
      if (!value || /[\s\u0085]/u.test(value)) {
        return refuse("Empty or whitespace-containing admission value.", "Use a single value after each field name.",
          key === "formula" ? "FCHEM-ID-FORMULA-SYNTAX" : "FCHEM-IO-BRIDGE");
      }
    }
    if (formula === undefined) return refuse("Missing formula.", "Supply one formula line.");
    return legacyCount(formula) ?? call(x.fc_admit, text);
  }
  function call(fn: () => number, text: string): Answer {
    const bytes = encoder.encode(text);
    const ptr = x.fc_input(bytes.length);
    new Uint8Array(x.memory.buffer, ptr, bytes.length).set(bytes);
    const t0 = performance.now();
    const status = fn();
    engine.lastMicros = Math.round((performance.now() - t0) * 1000);
    // Copied out at once: a later call may grow memory and detach this view.
    const line = decoder.decode(new Uint8Array(x.memory.buffer, x.fc_output_ptr(), x.fc_output_len()).slice());
    let json: Record<string, unknown>;
    try {
      json = JSON.parse(line);
    } catch {
      if (mode === "candidate") throw Error("Candidate returned invalid JSON");
      return refuse("The engine returned an unreadable response.", "Check the installed engine and repeat the request.");
    }
    if (mode === "installed" && fn === x.fc_smiles && (status === 0 || json.code === "FCHEM-IO-SMILES-VALENCE") &&
        /\[\d{0,3}H(?:@(?:@|TH[12])?)?H/.test(text)) {
      return refuse("A hydrogen atom cannot carry a hydrogen count.",
        "Write both atoms explicitly, as in [H][H].", "FCHEM-IO-SMILES-SYNTAX");
    }
    if (mode === "installed" && fn === x.fc_smiles && status === 0 && markedCumulene(text)) {
      return refuse("This engine cannot encode directional stereo across consecutive double bonds.",
        "Keep the original stereo record. Use a representation that supports cumulene stereochemistry.",
        "FCHEM-IO-SMILES-STEREO-AMBIG");
    }
    // Earlier modules returned a null code on writer errors. Keep the
    // specific size refusal and use the current bridge fallback otherwise.
    if (mode === "installed" && fn === x.fc_smiles && status === 2 && json.code === null && typeof json.reason === "string" &&
        json.reason.startsWith("the graph was read but has no canonical SMILES: ")) {
      const cap = json.reason.startsWith("the graph was read but has no canonical SMILES: FCHEM-IO-GRAPH-SIZE-CAP:");
      json.code = cap ? "FCHEM-IO-GRAPH-SIZE-CAP" : "FCHEM-IO-BRIDGE";
      json.next_actions = [cap ? "Split the graph into smaller fragments or repeat units."
        : "Check the graph and stereochemistry against the supported SMILES subset."];
      return { status, json, line: JSON.stringify(json) };
    }
    return { status, json, line };
  }
  return engine;
}

/** Compile the engine from a resolved URL once, clearing the cache on failure so later callers can retry. */
export function createEngineLoader(resolveUrl: () => string | undefined): () => Promise<Engine> {
  let loading: Promise<Engine> | undefined;
  return () => {
    if (loading) return loading;
    const pending: Promise<Engine> = (async () => {
      const url = resolveUrl();
      if (!url) throw Error("The page names no engine");
      const response = await fetch(url);
      if (!response.ok) {
        void response.body?.cancel().catch(() => {});
        throw Error(`Failed to fetch engine (${response.status})`);
      }
      let instance: WebAssembly.Instance;
      if ("instantiateStreaming" in WebAssembly && typeof response.clone === "function") {
        try {
          ({ instance } = await WebAssembly.instantiateStreaming(response.clone(), {}));
          void response.body?.cancel().catch(() => {});
        } catch {
          ({ instance } = await WebAssembly.instantiate(await response.arrayBuffer(), {}));
        }
      } else {
        ({ instance } = await WebAssembly.instantiate(await response.arrayBuffer(), {}));
      }
      return wrap(instance);
    })().catch((error: unknown) => {
      if (loading === pending) loading = undefined;
      throw error;
    });
    loading = pending;
    return pending;
  };
}

const loadDefault = createEngineLoader(
  () => document.querySelector<HTMLMetaElement>('meta[name="fchem-engine"]')?.content,
);
/** The engine named by the page's `<meta name="fchem-engine">`, compiled once and shared by every figure. */
export function engine(): Promise<Engine> {
  return loadDefault();
}

/** Render one bounded load-failure notice with an explicit keyboard-accessible retry button. */
export function renderLoadError(out: HTMLElement, message: string): HTMLButtonElement {
  const note = document.createElement("p");
  note.textContent = message;
  const retry = document.createElement("button");
  retry.type = "button";
  retry.className = "btn sm";
  retry.dataset.retry = "";
  retry.textContent = "Try again";
  out.replaceChildren(note, retry);
  return retry;
}

/** Keep the figure pending across failures. Only activating the current button starts a new attempt. */
export async function loadEngineWithRetry(options: {
  onLoading: (retrying: boolean) => void;
  onError: () => HTMLButtonElement;
}): Promise<{ engine: Engine; recovered: boolean; restoreFocus: boolean }> {
  let recovered = false;
  let restoreFocus = false;
  for (;;) {
    options.onLoading(recovered);
    try {
      return { engine: await engine(), recovered, restoreFocus };
    } catch (error) {
      console.error("Engine load failed", error);
      const retry = options.onError();
      if (restoreFocus && (!document.activeElement || document.activeElement === document.body)) {
        retry.focus({ preventScroll: true });
      }
      restoreFocus = await new Promise<boolean>((resolve) => {
        retry.addEventListener("click", () => {
          const focused = document.activeElement === retry;
          retry.disabled = true;
          resolve(focused);
        }, { once: true });
      });
      recovered = true;
    }
  }
}
