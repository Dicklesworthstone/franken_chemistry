/** Limits for editable recipe and PU inputs. Inspect the parsed Rust JSON quantities, including both bounds. */
import { cmp, quantity, type Quantity } from "./batch-math";
import { exactOf, outward } from "./figures/shared";

type DatasheetInput =
  | { kind: "nco_pct"; input: { quantity: Quantity } }
  | { kind: "density"; input: { quantity: Quantity }; temperature_k: string }
  | { kind: string; input?: { quantity?: Quantity }; temperature_k?: string };

type RouteSegment = { start: string; end: string };
type RouteOperation = {
  kind: string;
  label?: string;
  stream?: string;
  temperature?: { unit: string; segments: RouteSegment[] };
  action?: {
    kind: string;
    label?: string;
    environment?: { knots: { temperature_k: string }[] };
  };
};

function reading(q: Quantity) {
  const shown = outward(q.lo, q.hi, 12, { trim: true });
  return q.lo === q.hi && shown.includes("–") ? q.lo : shown;
}

function scalar(raw: string) {
  const shown = outward(raw, raw, 12, { trim: true });
  return shown.includes("–") ? raw : shown;
}

function ncoProblem(label: string, q: Quantity): string | undefined {
  const [lo] = quantity(q, "mass %");
  if (cmp(lo, [1n, 1n]) < 0n)
    return `${label} (${reading(q)} mass %) is below this calculator’s minimum of 1 mass %. ` +
      "Check the units. Write a mass fraction of 0.218 as 21.8 mass %.";
}

function kelvinProblem(label: string, raw: string): string | undefined {
  const t = exactOf(raw);
  if (cmp(t, [100n, 1n]) < 0n)
    return `${label} (${scalar(raw)} K) is below this calculator’s minimum of 100 K. ` +
      "Check the units. For kelvin, add 273.15 to °C. Enter 25 °C as 298.15 K and 80 °C as 353.15 K.";
}

export function puUnitProblem(report: Record<string, unknown>): string | undefined {
  type Input = { name: string; quantity: Quantity };
  const receipts = report.receipts as { inputs: Input[] }[];
  const nco = receipts.flatMap(r => r.inputs).filter(i => i.name === "nco_content");
  if (!nco.length) throw Error("Cannot identify the NCO content in the dose receipt.");
  for (const input of nco) {
    const problem = ncoProblem("--nco", input.quantity);
    if (problem) return problem;
  }
}

export function recipeUnitProblem(report: Record<string, unknown>): string | undefined {
  const slots = report.slots as { name: string; datasheet_inputs: DatasheetInput[] }[];
  if (!Array.isArray(slots)) throw Error("Cannot identify the slots in the recipe report.");
  for (const slot of slots) {
    for (const item of slot.datasheet_inputs) {
      if (item.kind === "nco_pct") {
        const problem = ncoProblem(`Slot "${slot.name}" nco_pct`, item.input!.quantity!);
        if (problem) return problem;
      } else if (item.kind === "density") {
        const q = item.input!.quantity!;
        const [, hi] = quantity(q, "g/cm^3");
        if (cmp(hi, [25n, 1n]) > 0n)
          return `Slot "${slot.name}" density (${reading(q)} g/cm³) exceeds this calculator’s maximum of 25 g/cm³ ` +
            "(osmium is 22.59 g/cm³). Check the units. Enter 1100 kg/m³ as 1.1 g/cm³.";
        const temp = kelvinProblem(`Slot "${slot.name}" density_temperature_k`, item.temperature_k!);
        if (temp) return temp;
      }
    }
  }
  const route = report.route as { operations?: RouteOperation[] } | null | undefined;
  if (!route?.operations) return;
  for (const op of route.operations) {
    if (op.temperature) {
      if (op.temperature.unit !== "K") throw Error(`Unexpected route temperature unit ${op.temperature.unit}.`);
      const name = op.label || op.kind;
      for (const seg of op.temperature.segments) {
        const problem = kelvinProblem(`Route "${name}" temperature`, seg.start)
          ?? kelvinProblem(`Route "${name}" temperature`, seg.end);
        if (problem) return problem;
      }
    }
    if (op.kind === "on_stream" && op.action?.environment?.knots) {
      const name = op.action.label || op.action.kind;
      for (const knot of op.action.environment.knots) {
        const problem = kelvinProblem(`Route stream "${op.stream}" "${name}" temperature_k`, knot.temperature_k);
        if (problem) return problem;
      }
    }
  }
}
