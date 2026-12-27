/** Call the installed, reviewed website calculators locally. No HTTP, build or candidate module. */
import { closeSync, constants, fstatSync, openSync, readSync } from "node:fs";
import { enginePins, engineProblem } from "./engine-pin";
import { BadInput, decodeDocument, fileLimit, weighingText } from "./batch-input";
import type { Answer } from "./figures/engine";
import { editableEngine } from "./index-scale";
import { detect, formulaReading } from "./figures/console-kind";
import { prepareIndexWindow } from "./index-window";
import { weighingForm } from "./weighing-form";
import { prepareHeatDuty } from "./heat-duty";
import { gpcCutoff, readGpc } from "./gpc-input";
import { admitText, balanceArgs } from "./figures/shared";

const operations = ["formula", "pu", "recipe", "weighed", "smiles", "mwd", "history", "admit"] as const;
const help = `Run the reviewed FrankenChemistry web calculators locally
  bun web/src/calculate.ts OPERATION INPUT...

  formula FORMULA                  Canonical formula and composition
  balance 'H2 + O2 -> H2O'         Balance one equation, or check supplied coefficients
  smiles SMILES                    Parse one molecular structure
  pu ARGS...                       Use the pu example's arguments. --index ≥ 10 (1.05 -> 105), --nco ≥ 1 mass %
  recipe FILE                      Check a recipe TOML document (nco_pct ≥ 1%, density ≤ 25 g/cm³, temps ≥ 100 K)
  weighing-form RECIPE [--pu]      Start a new weighing. Read the blank TOML from .toml
  weighed RECIPE RECORD [FLAGS]    Check the recorded feed against a recipe
                                   Scale and gain 0.5 to 2, scan mass ≥ 0.01 mg, enthalpy ≤ 3000 J/g-core, rest ≥ 100 K
  heat-duty RECIPE RECORD AREA_M2 DEPTH_MM CP K R RISE_K W_M2 SECONDS
            [--flux-step STEP] [--melt-window [PAD_RISE_K LOW_FRACTION HIGH_FRACTION]...] [--check REPORT]
            For DEPTH_MM, CP, K and R give a value or a closed range LOW..HIGH.
            STEP in W/m² checks positive controller settings up to the requested flux.
            Use --melt-window alone for measurement targets or give up to 32 first-heating bounds.
                                   Insulated pad. CP ≥ 50 J/(kg·K), K in W/(m·K), R in m²K/W
  index-window RECIPE LOW HIGH STEP_G ERROR_G [RECORD]
                                   Check an index band and the optional recorded batch
  mwd FILE [--below-g-mol MASS] [--against FILE]
                                   GPC trace, number or weight basis, molar mass ≥ 10 g/mol
                                   Line 1 can give the unit after the basis (g/mol by default, kDa or kg/mol)
                                   Optional chain and mass shares strictly below MASS in g/mol
                                   Compare all cutoffs on one calibration with --against
  history FILE                     Ordered exposure and recovery segments, temperature ≥ 100 K
  admit FORMULA [--submit MODE]    Check a molar mass in g/mol with K-VER
  admit --input FILE               Read the formula, unit and submission fields
  --engine                         Print the reviewed module identity and operations

Use - for one input file on standard input. UTF-8, at most 256 KiB per file.
Weighed flags are --check-command and --check-co2. A conflicting command can be a successful calculation.
Admission modes are honest (default), wide, narrow, shift and model.
One JSON answer on stdout. Exit 0 for a result, 2 for a refusal, 1 for an engine problem.

Examples
  bun web/src/calculate.ts formula 'CuSO4·5H2O'
  bun web/src/calculate.ts balance 'Fe+2 + Ce+4 -> Fe+3 + Ce+3'
  bun web/src/calculate.ts pu --polyol triol 100 54 58 --water 3.5 --nco 48 48.6 --index 105
  bun web/src/calculate.ts admit H2O --submit model

See web/CALCULATOR.md for the input formats and limitations of this web build.`;

const inputHint = "Run bun web/src/calculate.ts --help for input formats.";
const engineHint = "Check the installed engine with cd web && bun src/engine-pin.ts. See web/CALCULATOR.md.";

function check(ok: unknown, problem: string): asserts ok {
  if (!ok) throw new BadInput(problem);
}

function refused(reason: string, status: 1 | 2, code = "FCHEM-IO-BRIDGE",
    next = status === 1 ? engineHint : inputHint): Answer {
  const json = {
    schema: "fchem.refusal.v1", ok: false, code, reason, next_actions: [next],
  };
  return { status, line: JSON.stringify(json), json };
}

/** Don't rely on stat size. A file may grow after it is opened and a pipe has no known size. */
function readBytes(path: string, limit: number): Uint8Array {
  const fromPipe = path === "-";
  const fd = fromPipe ? 0 : openSync(path, constants.O_RDONLY | constants.O_NONBLOCK);
  try {
    if (!fromPipe && !fstatSync(fd).isFile()) throw Error("Expected a regular file or - for standard input.");
    if (fromPipe && process.stdin.isTTY) throw Error("Pipe one document into standard input.");
    const bytes = new Uint8Array(limit + 1);
    let used = 0;
    while (used <= limit) {
      const count = readSync(fd, bytes, used, bytes.length - used, null);
      if (!count) return bytes.subarray(0, used);
      used += count;
    }
    throw Error(`Input exceeds ${limit} bytes.`);
  } finally {
    if (!fromPipe) closeSync(fd);
  }
}

function documentText(path: string): string {
  try {
    return decodeDocument(readBytes(path, fileLimit));
  } catch (e) {
    throw new BadInput(`Cannot read ${path} as a UTF-8 document. ${message(e)}`);
  }
}

// Resolve each fixed input once before reading a live channel. The order of
// arguments still determines which trace, recipe or record it represents.
function documentReader(...paths: (string | undefined)[]) {
  const files = new Map<string, string>();
  for (const path of paths) {
    if (path && path !== "-" && !files.has(path)) files.set(path, documentText(path));
  }
  return (path: string) => path === "-" ? documentText(path) : files.get(path)!;
}

function message(e: unknown) {
  return e instanceof Error ? e.message : String(e);
}

/** The digest, embedded manifest and computation must all refer to the same bytes. */
export function reviewedEngine(bytes: Uint8Array | null, pins: ReturnType<typeof enginePins>) {
  const problem = engineProblem(bytes, pins.reviewed, pins.manifest);
  if (problem || !bytes) throw Error(problem ?? "Missing reviewed engine");
  const module = new WebAssembly.Module(new Uint8Array(bytes));
  const instance = new WebAssembly.Instance(module, {});
  for (const name of operations) {
    if (typeof instance.exports[`fc_${name}`] !== "function") throw Error(`Missing calculator ${name}`);
  }
  return editableEngine(instance);
}

function load() {
  const pins = enginePins();
  let bytes: Uint8Array | null = null;
  try {
    bytes = readBytes(pins.path, 16 * 1024 * 1024);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
  }
  return { engine: reviewedEngine(bytes, pins), manifest: pins.manifest };
}

function invoke(op: string, args: string[]): Answer {
  const [first, second, ...flags] = args;
  check(first && args.every(a => a.length > 0 && !/[\x00\x1f]/.test(a)), "Supply nonempty, separate arguments.");
  check(args.length <= 256 && Buffer.byteLength(args.join("\x1f")) <= fileLimit,
    "At most 256 arguments and 256 KiB of argument text.");
  // A bad numeric request must not wait for (or consume) a document on stdin.
  if (op === "heat-duty") {
    const replay = args.length >= 12 && args.at(-2) === "--check";
    check(second && (args.length === (replay ? 12 : 10) || args[10] === "--melt-window" || args[10] === "--flux-step"),
      "Supply RECIPE RECORD AREA_M2 DEPTH_MM CP K R RISE_K W_M2 SECONDS [--flux-step STEP] [--melt-window ...] [--check REPORT].");
    const saved = replay ? args.at(-1) : undefined;
    check([first, second, saved].filter(s => s === "-").length <= 1, "Read only one document from standard input.");
    const run = prepareHeatDuty(args.slice(2, replay ? -2 : undefined));
    const { engine } = load();
    const read = documentReader(first, second, saved);
    const recipe = read(first);
    const feed = engine.weighed(weighingText(recipe, read(second)));
    if (feed.status === 2) return feed;
    return run(feed, engine.recipe(recipe), saved && read(saved));
  }
  if (op === "index-window") {
    const record = args[5];
    check(args.length === 5 || args.length === 6, "Supply RECIPE LOW HIGH STEP_G ERROR_G [RECORD].");
    check(!(first === "-" && record === "-"), "Read only one document from standard input.");
    const run = prepareIndexWindow(args.slice(1, 5));
    if (typeof run !== "function") return run;
    const read = documentReader(first, record);
    return run(load().engine, read(first), record && read(record));
  }
  if (op === "weighing-form") {
    check(args.length === 1 || (args.length === 2 && second === "--pu"), "Supply RECIPE and optionally --pu.");
    return weighingForm(load().engine, documentText(first), second === "--pu");
  }
  const { engine } = load();
  switch (op) {
    case "formula":
    case "smiles":
      check(args.length === 1, `${op} requires one input.`);
      return op === "formula" ? engine.formula([first]) : engine.smiles(first);
    case "balance": {
      check(args.length === 1 && !/[\r\n]/.test(first), "Quote one reaction with -> between the two sides.");
      const parsed = detect(first);
      const { reactants, products, coefficients } = parsed;
      if (parsed.charge && parsed.note)
        return refused(parsed.note, 2, "FCHEM-ID-FORMULA-SYNTAX",
          "Choose each spelling explicitly. Write +1 or -1 to keep the preceding number as an atom or group count.");
      check(parsed.kind === "reaction" && !parsed.note &&
        [...reactants, ...products].every(term => term && !term.startsWith("--")),
        parsed.note ?? "Supply both sides of one arrow, with no empty terms.");
      if (!coefficients) return engine.formula(balanceArgs(reactants, products));
      // The same signed coefficients as the web console. Unmarked terms now mean one.
      return engine.formula(["--reaction",
        ...reactants.flatMap((f, i) => ["-" + coefficients.left[i], f]),
        ...products.flatMap((f, i) => [coefficients.right[i]!, f]),
      ]);
    }
    case "pu":
      return engine.pu(args);
    case "history": {
      check(args.length === 1, "history takes one file or -.");
      const text = documentText(first);
      return engine.history(text);
    }
    case "mwd": {
      let cutoff: string | undefined, against: string | undefined;
      for (let i = 1; i < args.length; i += 2) {
        const value = args[i + 1];
        check(value && !value.startsWith("--"), "Supply a value for each GPC option.");
        if (args[i] === "--below-g-mol" && cutoff === undefined) cutoff = value;
        else if (args[i] === "--against" && against === undefined) against = value;
        else throw new BadInput("Use --below-g-mol MASS and --against FILE at most once each.");
      }
      check(first !== "-" || against !== "-", "Read only one GPC trace from standard input.");
      if (cutoff !== undefined) {
        const checked = gpcCutoff(cutoff);
        if (typeof checked !== "bigint") return checked;
      }
      const read = documentReader(first, against);
      return readGpc(engine, read(first), cutoff, against && read(against));
    }
    case "recipe":
      check(args.length === 1, "recipe takes one file or -.");
      return engine.recipe(documentText(first));
    case "admit":
      if (first === "--input") {
        check(second && args.length === 2, "Give one admission file or -.");
        return engine.admit(documentText(second));
      }
      check(!/\s/.test(first) && (args.length === 1 ||
        (second === "--submit" && flags.length === 1 && !/\s/.test(flags[0]!))),
        "Use one formula and at most one --submit mode.");
      return engine.admit(admitText(first, flags[0] ?? "honest"));
    case "weighed": {
      check(second && !(first === "-" && second === "-"), "Supply a recipe and a record. At most one can be -.");
      check(flags.every(flag => flag === "--check-command" || flag === "--check-co2") &&
        new Set(flags).size === flags.length, "Expected --check-command or --check-co2, at most once each.");
      const read = documentReader(first, second);
      return engine.weighed(weighingText(read(first), read(second)) + flags.join("\n"));
    }
    default:
      throw new BadInput(`Unknown calculator ${op}.`);
  }
}

export function calculate(argv: string[]): Answer {
  const [op, ...args] = argv;
  if (!argv.length || (argv.length === 1 && (op === "--help" || op === "-h")))
    return { status: 0, line: help, json: {} };
  try {
    check(op && (["balance", "heat-duty", "index-window", "weighing-form", "--engine"].includes(op) || operations.some(name => name === op)),
      `Unknown calculator ${op ?? ""}.`);
    if (op === "--engine") {
      check(!args.length, "--engine takes no arguments.");
      const { manifest } = load();
      const json = { engine: "reviewed-web", operations, manifest };
      return { status: 0, line: JSON.stringify(json), json };
    }
    const answer = invoke(op, args);
    if (![0, 2].includes(answer.status) || /[\r\n]/.test(answer.line.trimEnd()))
      throw Error("Unexpected calculator response. Check the reviewed module.");
    return answer;
  } catch (e) {
    return refused(message(e), e instanceof BadInput ? 2 : 1);
  }
}

if (import.meta.main) {
  const args = Bun.argv.slice(2);
  const result = calculate(args);
  if (result.status === 0 && args[0] === "formula") {
    const reading = formulaReading(args[1]!);
    if (reading) process.stderr.write(reading + "\n");
  }
  process.stdout.write(result.line.endsWith("\n") ? result.line : result.line + "\n");
  process.exitCode = result.status;
}
