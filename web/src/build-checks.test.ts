import { expect, test } from "bun:test";
import { existsSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { checkClaims, landingPage } from "./claims";

// Give each independent decision its own failure and share only the immutable page.
const html = "<main>" + landingPage() + "</main>";
const preview = html.replace('"requireCertificate":true', '"requireCertificate":false');
const release = preview.replace('"requireCertificate":false', '"requireCertificate":true');

test("preview checks the weighing record with its reviewed setting", () => {
  expect(preview).not.toBe(release);
  checkClaims(preview, undefined, false);
});

test("publication accepts the complete weighing record with the certificate required", () => {
  checkClaims(release, undefined, true);
});

test("a preview setting cannot be published", () => {
  expect(() => checkClaims(preview, undefined, true)).toThrow("/#weigh");
});

test("publication requires a boolean certificate setting", () => {
  expect(() => checkClaims(release.replace('"requireCertificate":true', '"requireCertificate":1'), undefined, true))
    .toThrow("/#weigh");
});

test("smoke.ts figure count matches the home page's [data-fig] elements (fc-bd-001-jhdgk)", () => {
  const rendered = (html.match(/\bdata-fig=/g) ?? []).length;
  const smoke = readFileSync(join(import.meta.dir, "smoke.ts"), "utf8");
  const m = smoke.match(/assert\.equal\(ids\.length,\s*(\d+)\)/);
  expect(m).not.toBeNull();
  expect(rendered).toBeGreaterThanOrEqual(16);
  expect(Number(m![1])).toBe(rendered);
});

// Each edit runs in a separate process. It must fail before writing even one page.
for (const gate of ["checkEvidence", "checkClaims", "checkUses"]) {
  test("publication stops when the build skips " + gate, () => {
    const source = readFileSync(join(import.meta.dir, "build.ts"), "utf8");
    const target = "checked(" + gate + ",";
    expect(source.split(target)).toHaveLength(2);
    const skipped = source.replace(target, "if (false) " + target);
    const scratch = process.env.BUILD_SSD ? join(process.env.BUILD_SSD, "scratch") : tmpdir();
    const out = join(mkdtempSync(join(scratch, "fchem-gate-")), "site");
    const result = Bun.spawnSync([process.execPath, "-e", skipped], {
      cwd: import.meta.dir, env: { ...process.env, OUT_DIR: out, FCHEM_PUBLICATION: "1" }, timeout: 20000,
    });
    expect(result.exitCode).toBe(1);
    expect(result.stderr.toString().split("\n")).toContain("error: Skipped build check: " + gate);
    expect(existsSync(out)).toBe(false);
  }, 25000);
}
