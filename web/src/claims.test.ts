import { expect, test } from "bun:test";
import { checkCalculators, checkJourneys } from "./claim-checks";
import { checkClaims, checkEvidence, landingPage, read } from "./claims";
import { weighingPath } from "./facts";

test("the shipping module reproduces the chemistry and refusal examples", checkCalculators);
test("the recorded journeys retain the failed and absent stages", checkJourneys);

const landing = "<main>" + landingPage() + "</main>";

test("a missing sentence or a broken evidence link cannot pass on the generated home page", () => {
  checkClaims(landing);
  expect(() => checkClaims(landing.replace("Try the Rust calculators in your browser.", ""))).toThrow("/#fig-hero");
  expect(() => checkClaims(landing.replace("/evidence/#history", "/evidence/#balance"))).toThrow("history");
});

test("an edited weighing record names the claims it affects before rendering", () => {
  checkEvidence();
  expect(() => checkEvidence(path => path === weighingPath
    ? Buffer.from(read(path).toString().replace('water = "0.06"', 'water = "0.061"')) : read(path)))
    .toThrow(/weigh, .*changed evidence .*weighings/);
});

test("links to missing test names and missing evidence fail even when the page copy survives", () => {
  expect(() => checkEvidence(path => path.endsWith("contact.test.ts")
    ? Buffer.from(read(path).toString().replace("the contact study displays", "renamed")) : read(path)))
    .toThrow("nulls: missing test");
  expect(() => checkEvidence(path => {
    if (path.endsWith("/fit.json")) throw Error("absent");
    return read(path);
  })).toThrow("nulls: missing evidence");
});

test("extra promises outside and inside a reviewed passage or in the README fail", () => {
  expect(() => checkClaims(landing.replace("</main>", "<p>Proven.</p></main>"))).toThrow("Unregistered");
  expect(() => checkClaims(landing.replace("Try the Rust", "Try the proven Rust"))).toThrow("/#fig-hero");
  expect(() => checkClaims(landing, read("README.md").toString() + "\nGuaranteed.")).toThrow("README.md");
});
