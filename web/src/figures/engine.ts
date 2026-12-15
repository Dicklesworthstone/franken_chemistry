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

interface Exports {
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

export function wrap(instance: WebAssembly.Instance): Engine {
  const x = instance.exports as unknown as Exports;
  const engine: Engine = {
    lastMicros: 0,
    formula: (args) => call(x.fc_formula, args.join(SEP)),
    pu: (args) => call(x.fc_pu, args.join(SEP)),
    recipe: (doc) => call(x.fc_recipe, doc),
    smiles: (text) => call(x.fc_smiles, text),
    mwd: (trace) => call(x.fc_mwd, trace),
    admit: (text) => call(x.fc_admit, text),
    history: (text) => call(x.fc_history, text),
    weighed: (text) => call(x.fc_weighed, text),
  };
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
      json = { ok: false, reason: line };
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
