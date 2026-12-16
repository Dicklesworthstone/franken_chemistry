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

/** Installed pages support older engines. A candidate must pass on the
 * bridge's own answers, with only the shared argument framing enforced. */
export function wrap(instance: WebAssembly.Instance, mode: "installed" | "candidate" = "installed"): Engine {
  const x = instance.exports as unknown as BridgeExports;
  const engine: Engine = {
    lastMicros: 0,
    formula: (args) => argumentsCall(x.fc_formula, args),
    pu: (args) => argumentsCall(x.fc_pu, args),
    recipe: (doc) => call(x.fc_recipe, doc),
    smiles: (text) => call(x.fc_smiles, text),
    mwd: (trace) => call(x.fc_mwd, trace),
    admit: mode === "installed" ? admission : text => call(x.fc_admit, text),
    history: (text) => call(x.fc_history, text),
    weighed: (text) => call(x.fc_weighed, text),
  };
  function refuse(reason: string, repair: string, code = "FCHEM-IO-BRIDGE"): Answer {
    engine.lastMicros = 0;
    const json = { schema: "fchem.refusal.v1", ok: false, code, reason, next_actions: [repair] };
    return { status: 2, line: JSON.stringify(json), json };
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

let loading: Promise<Engine> | undefined;
/** The engine named by the page's `<meta name="fchem-engine">`, compiled once and shared by every figure. */
export function engine(): Promise<Engine> {
  return (loading ??= (async () => {
    const url = document.querySelector<HTMLMetaElement>('meta[name="fchem-engine"]')?.content;
    if (!url) throw Error("The page names no engine");
    const response = fetch(url);
    const { instance } =
      "instantiateStreaming" in WebAssembly
        ? await WebAssembly.instantiateStreaming(response, {}).catch(async () =>
            WebAssembly.instantiate(await (await fetch(url)).arrayBuffer(), {}),
          )
        : await WebAssembly.instantiate(await (await response).arrayBuffer(), {});
    return wrap(instance);
  })());
}
