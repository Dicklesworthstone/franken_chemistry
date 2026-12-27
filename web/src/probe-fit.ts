/** Match paired observations to the 50 kPa archive. See probe_segments.py.
 * Temperatures use the written decimals, including at a closed error bound. */
import { cmp, minus, plus, text, times, type Fraction } from "./batch-math";
import { exactOf, roundedText } from "./figures/shared";

export type ProbeChannel = { use: number; channel: "probe_center" | "rest_face"; time_s: number };
export type ProbeGrid = { gain_J_m2: number[]; pairs_K: [number, number][][]; front_J_m2: [number, number][] };
export type ProbeModel = {
  archive_sha256: string;
  protocol: { specimen: string; profile: string; pressure_Pa: number; contact_s: number; rest_s: number };
  channels: ProbeChannel[];
  pairs: [number, number][];
  resistance_m2K_W: number[];
  interface_m2K_W: number[];
  uniform_face_m2K_W: number;
  grids: [ProbeGrid, ProbeGrid];
};
export type ProbeEntry = { index: number; layered: string; uniform: string };
type Witness = { gain: Fraction; fit: number; heat: number; i: number; j: number; t: Fraction };
type Range = { min?: Witness; max?: Witness };
type Bounds = { lo: Fraction; hi: Fraction };

const unit = 10n ** 18n;
const error = unit / 100n;
const fixed = 8n * unit / 1000n;

function units(decimal: string) {
  const [n, d] = exactOf(decimal);
  if (n * unit % d) throw Error("Too many decimal places for the temperature comparison.");
  return n * unit / d;
}

function faceLimits(values: readonly [string, string], faces: bigint[]) {
  if (values.length !== 2 || values.some(v => typeof v !== "string" || !/^0?\.[0-9]{1,18}$/.test(v)))
    throw Error("Enter both layered face limits in m² K/W as decimals, such as 0.0329 and 0.0331.");
  const scaled = (v: string) => units(v.startsWith(".") ? "0" + v : v);
  const lo = scaled(values[0]), hi = scaled(values[1]);
  if (lo > hi || !faces.some(x => x <= lo) || !faces.some(x => x >= hi))
    throw Error("Choose a lower and upper limit in order, within 0.030 to 0.040 m² K/W.");
  // This form lets us use the same closed affine cut as for a temperature.
  return { sum: lo + hi, width: hi - lo };
}

function kelvin(input: string, label: string) {
  const value = input.trim();
  if (!/^\d{1,12}(?:\.\d{1,18})?$/.test(value) || Number(value) <= 0)
    throw Error(`Enter a positive temperature in K for ${label}. Use decimal digits without a unit.`);
  // Exported JSON must lead the reference reader to the same decimal.
  const number = Number(value);
  if (units(String(number)) !== units(value))
    throw Error(`Too many significant digits for ${label}. Enter a reading that survives JSON export.`);
  return number;
}

/** Intersect with |a + (b−a)t| ≤ limit. Endpoints and singletons count. */
function clip(bounds: Bounds, a: bigint, b: bigint, limit: bigint) {
  if (b < a) { a = -a; b = -b; }
  if (a > limit || b < -limit) return false;
  if (a < -limit) {
    const t: Fraction = [-limit - a, b - a];
    if (cmp(t, bounds.lo) > 0n) bounds.lo = t;
  }
  if (b > limit) {
    const t: Fraction = [limit - a, b - a];
    if (cmp(t, bounds.hi) < 0n) bounds.hi = t;
  }
  return cmp(bounds.lo, bounds.hi) <= 0n;
}

type Sensor = { index: number; value: bigint; side: number }[];
function feasible(pairs: bigint[][][], i: number, j: number, sensors: Sensor[], bias: bigint) {
  const bounds: Bounds = { lo: [0n, 1n], hi: [1n, 1n] };
  for (const readings of sensors) {
    const previous: [bigint, bigint][] = [];
    for (const { index, value, side } of readings) {
      const column = pairs[index]!;
      const a = value - column[i]![side]!;
      const b = value - column[j]![side]!;
      if (!clip(bounds, a, b, error)) return;
      if (!bias) continue;
      // A single bias must belong to all of this instrument's intervals.
      // On a line their pairwise intersections suffice.
      for (const [x, y] of previous) if (!clip(bounds, a - x, b - y, 2n * (error - bias))) return;
      previous.push([a, b]);
    }
  }
  return bounds;
}

function lerp(values: Fraction[], i: number, j: number, t: Fraction) {
  if (!t[0]) return values[i]!;
  if (t[0] === t[1]) return values[j]!;
  return plus(values[i]!, times(t, minus(values[j]!, values[i]!)));
}

function include(range: Range, sample: Witness) {
  if (!range.min || cmp(sample.gain, range.min.gain) < 0n) range.min = sample;
  if (!range.max || cmp(sample.gain, range.max.gain) > 0n) range.max = sample;
}

function signed([n, d]: Fraction) {
  return n < 0n ? "-" + text([-n, d]) : text([n, d]);
}

function report(range: Range, counts: number[], faces: Fraction[]) {
  const { min, max } = range;
  if (!min || !max || counts.includes(0))
    return { matches: counts, refusal: "FCHEM-RUNG-OUT-OF-DOMAIN" as const,
      reason: `No shared fit on the ${[24, 48].filter((_, i) => !counts[i]).join(" or ")} cell grid.`,
      repair: "Check temperature drift and contact resistance. Measure both third-contact heats." };
  function witness({ gain, fit, heat, i, j, t }: Witness) {
    return { gain_J_m2: signed(gain), fit_cells: fit ? 48 : 24, heat_cells: heat ? 48 : 24,
      cases: [i, j], fraction: text(t), resistance_m2K_W: text(lerp(faces, i, j, t)) };
  }
  const last_use = min.gain[0] > 0n ? "positive" : max.gain[0] <= 0n ? "nonpositive" : "ambiguous";
  return { matches: counts, last_use, min: witness(min), max: witness(max),
    outward_J_m2: [roundedText(signed(min.gain), 2, false), roundedText(signed(max.gain), 2, true)] };
}

export function channelLabel(k: ProbeChannel) {
  return k.channel === "probe_center" ? `Contact ${k.use} · probe at ${k.time_s} s` : `Rest ${k.use} · face at ${k.time_s} s`;
}

export type ProbeHeats = { layered: string; uniform: string; separate: string; common: string };
type HeatPair = [bigint, bigint];

function heatInput(raw: ProbeHeats) {
  function number(s: string, name: string, error = false) {
    if (typeof s !== "string" || !/^-?[0-9]{1,12}(?:\.[0-9]{1,12})?$/.test(s) || error && s.startsWith("-"))
      throw Error("Enter " + name + " in J/m² as a " + (error ? "nonnegative " : "") + "decimal.");
    return units(s);
  }
  const layered = number(raw.layered, "the layered heat"), uniform = number(raw.uniform, "the uniform heat");
  const separate = number(raw.separate, "the separate error", true);
  const common = number(raw.common, "the common error", true);
  const difference = layered - uniform, width = 2n * separate;
  const lo = difference - width, hi = difference + width;
  return { layered, uniform, separate, common,
    sign: lo > 0n ? "positive" : hi <= 0n ? "nonpositive" : "ambiguous",
    range: [signed([lo, unit]), signed([hi, unit])] };
}

type HeatInput = ReturnType<typeof heatInput>;

// Each heat allows an interval for the shared additive correction. On the
// real line three intervals intersect iff each pair intersects. Use a copy
// of the temperature span so the later heats cannot change the prediction.
function matchHeat(span: Bounds, a: HeatPair, b: HeatPair, q: HeatInput) {
  const t = { ...span }, radius = q.common + q.separate;
  const x = a[0] - q.layered, y = b[0] - q.layered;
  const u = a[1] - q.uniform, v = b[1] - q.uniform;
  if (clip(t, x, y, radius) && clip(t, u, v, radius) && clip(t, x - u, y - v, 2n * q.separate))
    return t.lo;
}

function heatWitness(q: HeatInput, first: Witness, faces: Fraction[], front: HeatPair[]) {
  const { i, j, t: [n, d] } = first;
  const total = (k: 0 | 1) => front[i]![k] * (d - n) + front[j]![k] * n;
  // Use the lowest possible common correction. All the numerators here
  // have the same denominator, d times the fixed decimal scale.
  const x = total(0) - q.layered * d, y = total(1) - q.uniform * d;
  const lower = (x > y ? x : y) - q.separate * d;
  const zero = lower > -q.common * d ? lower : -q.common * d;
  const value = (v: bigint) => signed([v, unit * d]);
  return {
    cases: [i, j], fraction: text(first.t), resistance_m2K_W: text(lerp(faces, i, j, first.t)),
    fit_cells: first.fit ? 48 : 24, heat_cells: first.heat ? 48 : 24,
    front_J_m2: { layered: value(total(0)), uniform: value(total(1)) },
    common_correction_J_m2: value(zero),
    errors_J_m2: { layered: value(x - zero), uniform: value(y - zero) },
  };
}

function heatCheck(q: HeatInput, prediction: ReturnType<typeof report>, matches: Witness[], faces: Fraction[],
  raw: Range, grids: { front: HeatPair[] }[]) {
  if (prediction.refusal)
    return { sign_check: "no_fit", joint_check: "no_fit", reason: prediction.reason } as const;
  // Recheck the sign on the individual recorded decimals. A disagreement
  // with the archive's rounded heat subtraction stays unresolved.
  const fromPair = raw.min!.gain[0] > 0n ? "positive" : raw.max!.gain[0] <= 0n ? "nonpositive" : "ambiguous";
  const sign = prediction.last_use === "ambiguous" || prediction.last_use !== fromPair ? "ambiguous_forecast" :
    q.sign === "ambiguous" ? "unresolved_measurement" : q.sign === fromPair ? "agrees" : "wrong";
  const first = matches[0];
  return { sign_check: sign, joint_check: first ? "compatible" : "incompatible", matching_segments: matches.length,
    witness: first && heatWitness(q, first, faces, grids[first.heat]!.front) } as const;
}

/** Compile the same public columns once for all edits in this tab. */
export function probeReader(model: ProbeModel) {
  const faces = model.resistance_m2K_W.map(n => exactOf(String(n)));
  const contacts = model.resistance_m2K_W.map(n => units(String(n)));
  const joins = [...new Set(model.interface_m2K_W)].sort((a, b) => a - b);
  if (model.grids.some(g => !Array.isArray(g.front_J_m2) || g.front_J_m2.length !== faces.length ||
      g.gain_J_m2.length !== faces.length))
    throw Error("The simulation grids need a pair of third-contact heats and a gain for each case.");
  const grids = model.grids.map(row => ({
    gains: row.gain_J_m2.map(n => exactOf(String(n))),
    front: row.front_J_m2.map((pair, i): HeatPair => {
      if (!Array.isArray(pair) || pair.length !== 2 || !pair.every(Number.isFinite) || pair[0] - pair[1] !== row.gain_J_m2[i])
        throw Error("The third-contact heats disagree with the archived gain.");
      return [units(String(pair[0])), units(String(pair[1]))];
    }),
    pairs: row.pairs_K.map(column => column.map(pair => pair.map(n => units(String(n))))),
  }));
  if (grids.length !== 2 || !faces.length || faces.some(([n]) => n < 0n) ||
      !model.channels.length || new Set(model.channels.map(channelLabel)).size !== model.channels.length ||
      new Set(model.pairs.map(([i, j]) => i + "/" + j)).size !== model.pairs.length ||
      new Set(model.pairs.flat()).size !== faces.length ||
      model.uniform_face_m2K_W !== .005 || model.interface_m2K_W.length !== faces.length ||
      joins.some(x => !Number.isFinite(x) || x < 0) ||
      model.pairs.some(([i, j]) => !faces[i] || !faces[j] || cmp(faces[i], faces[j]) >= 0n ||
        model.interface_m2K_W[i] !== model.interface_m2K_W[j]) ||
      model.channels.some(k => ![1, 2].includes(k.use) || (k.channel === "probe_center"
        ? ![10, 60, 300].includes(k.time_s) : k.channel !== "rest_face" || k.time_s !== 300)) ||
      grids.some(g => g.pairs.length !== model.channels.length ||
        g.pairs.some(c => c.length !== faces.length || c.some(p => p.length !== 2 || p.some(v => v <= 0n)))))
    throw Error("The two simulation grids do not line up. Reload the measurements page.");

  function compare(sensors: Sensor[], bias: bigint, face?: ReturnType<typeof faceLimits>, measured?: HeatInput) {
    const sampled: Range = {}, between: Range = {}, raw: Range = {};
    const matches: Witness[] = [];
    const overall = { range: {} as Range, matches: grids.map(() => 0) };
    const separate = new Map(joins.map(join => [join, { range: {} as Range, matches: grids.map(() => 0) }]));
    const knots = grids.map(() => new Set<number>()), segments = grids.map(() => 0);
    grids.forEach(({ pairs }, fit) => {
      for (const [i, j] of model.pairs) {
        const span = feasible(pairs, i, j, sensors, bias);
        if (!span) continue;
        segments[fit]!++;
        // Linear gains attain their limits at the two ends of the allowed
        // fraction. Keep BOTH heat grids even when only one fits the readings.
        for (const t of [span.lo, span.hi]) {
          const point = !t[0] ? i : t[0] === t[1] ? j : undefined;
          if (point !== undefined) knots[fit]!.add(point);
          grids.forEach(({ gains }, heat) => {
            const sample = { gain: lerp(gains, i, j, t), fit, heat, i, j, t };
            include(between, sample);
            if (point !== undefined) include(sampled, sample);
          });
        }
        if (face && !clip(span, 2n * contacts[i]! - face.sum, 2n * contacts[j]! - face.sum, face.width)) continue;
        if (measured) {
          grids.forEach(({ front }, heat) => {
            const a = front[i]!, b = front[j]!;
            const difference = (t: Fraction) => plus([a[0] - a[1], unit], times(t, [b[0] - b[1] - a[0] + a[1], unit]));
            for (const t of [span.lo, span.hi]) include(raw, { gain: difference(t), fit, heat, i, j, t });
            const t = matchHeat(span, a, b, measured);
            if (t) matches.push({ gain: difference(t), fit, heat, i, j, t });
          });
        }
        if (!face) continue;
        const group = separate.get(model.interface_m2K_W[i]!)!;
        overall.matches[fit]!++;
        group.matches[fit]!++;
        for (const t of [span.lo, span.hi]) {
          grids.forEach(({ gains }, heat) => {
            const point = { gain: lerp(gains, i, j, t), fit, heat, i, j, t };
            include(overall.range, point);
            include(group.range, point);
          });
        }
      }
    });
    const conditioned = face && {
      ...report(overall.range, overall.matches, faces),
      by_interface: overall.matches.includes(0) ? [] : joins.map(join => {
        const group = separate.get(join)!;
        return { interface_m2K_W: join, ...report(group.range, group.matches, faces) };
      }),
    };
    const interpolated = report(between, segments, faces);
    return { fixed_offset_K: Number(bias) / Number(unit), points: report(sampled, knots.map(k => k.size), faces),
      between: interpolated, conditioned,
      heat_check: measured && heatCheck(measured, conditioned ?? interpolated, matches, faces, raw, grids) };
  }

  return function read(rows: ProbeEntry[], source: string, band?: readonly [string, string], heats?: ProbeHeats) {
    if (!rows.length || rows.length > model.channels.length) throw Error("Select at least one pair of readings.");
    if (!source.trim()) throw Error("Name the source or label the readings as a trial.");
    const seen = new Set<number>();
    const instruments = new Map<string, Sensor>();
    const samples = rows.map(({ index, layered, uniform }) => {
      const channel = model.channels[index];
      if (!Number.isInteger(index) || !channel || seen.has(index))
        throw Error("Choose distinct times from the two earlier contacts and rests.");
      seen.add(index);
      const label = channelLabel(channel);
      const candidate_K = kelvin(layered, label + ", layered foam");
      const uniform_K = kelvin(uniform, label + ", uniform foam");
      [candidate_K, uniform_K].forEach((temperature, side) => {
        const key = channel.channel + side;
        if (!instruments.has(key)) instruments.set(key, []);
        instruments.get(key)!.push({ index, value: units(String(temperature)), side });
      });
      return { ...channel, candidate_K, uniform_K };
    });
    const sensors = [...instruments.values()];
    const face = band === undefined ? undefined : faceLimits(band, contacts);
    const measured = heats && heatInput(heats);
    return {
      colour: "Estimated", admitted: false, grants: [], archive_sha256: model.archive_sha256,
      readings: { source: source.trim(), ...model.protocol, samples, layered_face_m2K_W: band && [...band] },
      constraint: band && { layered_face_m2K_W: [...band], uniform_face_m2K_W: model.uniform_face_m2K_W,
        scope: "Only conditioned results use the supplied limits. The same front resistance applies to each " +
          "contact at 50 kPa. The buried joins are separate alternatives. No intermediate join was simulated." },
      free: compare(sensors, 0n, face, measured), stable: compare(sensors, fixed, face, measured),
      third_contact: heats && measured && { front_J_m2: { ...heats }, difference_J_m2: measured.range,
        sign: measured.sign, face_limits_applied: !!face, scope: "Retrospective check of corrected totals. " +
          "Fitted heat = entered total + common correction + separate error for that foam. " +
          "Gain already applied. Inputs unverified. No independent validation." },
      scope: "Layered minus uniform heat on contact three, simulation only. Both 24 and 48 cell grids. " +
        "Each reading allows ±0.010 K including the offset. Linear interpolation error is unknown.",
    };
  };
}

export type ProbeResult = ReturnType<ReturnType<typeof probeReader>>;
