import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { contacts, FOAMS, lead, PROTOCOL } from "./contact-model";

const record = (name: string) =>
  JSON.parse(readFileSync(join(import.meta.dir, "../../../docs/lab-notebook/cooling-rate", name), "utf8"));

test("the page's contact model reproduces the archived three-contact run", () => {
  const run = record("published.json");
  expect([run.specimen, run.foil, run.colour, run.admitted]).toEqual(["PW05", "P05", "Estimated", false]);
  // The inputs are the study's, so a changed record cannot pass on a coincidence.
  const [layer] = run.layers;
  const wax = FOAMS.wax;
  expect([layer.rho_kg_m3, layer.k_W_mK, layer.cp_J_kgK, layer.melt[1], layer.freeze[1]]).toEqual([
    wax.rho, wax.k, wax.cp, [wax.melts, wax.latent], [wax.freezes, wax.latent],
  ]);
  expect([layer.relaxation.melt_s, layer.relaxation.freeze_s, layer.cells, layer.thickness_m]).toEqual([
    PROTOCOL.melt, 600, PROTOCOL.cells, PROTOCOL.thick,
  ]);
  const foil = run.foil_layer;
  expect([foil.rho_kg_m3, foil.k_W_mK, foil.cp_J_kgK]).toEqual([FOAMS.plain.rho, FOAMS.plain.k, FOAMS.plain.cp]);
  const p = run.protocol;
  expect([p.rest_s, p.rest_step_s, p.cycles, p.contact_resistance, p.rest_front_resistance, p.rest_rear_resistance]).toEqual([
    300, PROTOCOL.restStep, 3, PROTOCOL.touch, PROTOCOL.air, PROTOCOL.air,
  ]);
  expect([p.probe.cells, p.probe.thickness_m, p.probe.k_W_mK, p.probe.rho_kg_m3, p.probe.cp_J_kgK, run.step_s, run.hot_K, p.ambient_K]).toEqual([
    PROTOCOL.probe.cells, PROTOCOL.probe.thick, PROTOCOL.probe.k, PROTOCOL.probe.rho, PROTOCOL.probe.cp, PROTOCOL.step, PROTOCOL.hot, PROTOCOL.room,
  ]);
  const waxed = contacts(FOAMS.wax, { rest: 300, freeze: 600 });
  const plain = contacts(FOAMS.plain, { rest: 300, freeze: 600 });
  expect(run.sessions.length).toBe(3);
  for (const [i, s] of run.sessions.entries()) {
    const end = s.contact.at(-1);
    expect(end.time_s).toBe(PROTOCOL.contact);
    expect(Math.abs(waxed.uses[i]! - end.front_J_m2)).toBeLessThan(1e-4);
    expect(Math.abs(plain.uses[i]! - end.foil_front_J_m2)).toBeLessThan(1e-4);
  }
});

test("a longer rest or a faster freeze keeps the waxed foam ahead, as the archive found", () => {
  const signs = (rest: number, freeze: number) => lead({ rest, freeze }).map((v) => v.toFixed(2));
  expect(signs(300, 600)).toEqual(["2.54", "-0.44", "-1.08"]);
  expect(signs(300, 60)[2]).toBe("2.15");
  expect(signs(1800, 600)[2]).toBe("2.27");
});

test("a ten-minute rest or four-minute freezing is enough to stay ahead on every touch, as the page says", () => {
  for (const [rest, freeze] of [[600, 600], [300, 240]] as const) for (const v of lead({ rest, freeze })) expect(v).toBeGreaterThan(0);
  // The next step of either slider toward the study's setting loses at least one touch.
  for (const [rest, freeze] of [[300, 300], [300, 600]] as const) expect(Math.min(...lead({ rest, freeze }))).toBeLessThan(0);
});

test("the foam's heat balance closes at every recorded moment of the first contact", () => {
  const { moments } = contacts(FOAMS.wax, { rest: 300, freeze: 600, every: 10 });
  const cell = (FOAMS.wax.rho * PROTOCOL.thick) / PROTOCOL.cells;
  const first = moments.filter((x) => x.touching && x.use === 0);
  expect(first.length).toBe(31);
  for (const m of first) {
    const held = m.foam.reduce(
      (a, t, i) => a + cell * (FOAMS.wax.cp * (t + 273.15 - PROTOCOL.room) + 1000 * FOAMS.wax.latent * m.molten[i]!),
      0,
    );
    expect(Math.abs(held - m.heat)).toBeLessThan(1e-2);
  }
});
