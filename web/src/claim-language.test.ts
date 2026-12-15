import { expect, test } from "bun:test";
import { strongPassages } from "./claim-language";

test("public vocabulary survives markup, case, entities and accessibility attributes", () => {
  const html = `<title>Exact</title><meta content="Certified" name="description">
    <img alt="Validated" aria-label="Independent" title="Guaranteed">
    <p>Our <em>pr&#111;</em>ven result</p><p>NOVEL</p><p>ver\u200bified</p>`;
  expect(strongPassages(html)).toEqual(["Exact", "content · Certified", "aria-label · Independent",
    "alt · Validated", "title · Guaranteed", "Our proven result", "NOVEL", "verified"]);
});

test("only claim type names in code style are exempt and repeats stay visible", () => {
  const html = "<code>Verified</code> <code>Validated(regime)</code><script>proven</script>" +
    "<p><code>proven</code></p><p>proven</p><p>unverified</p>";
  expect(strongPassages(html)).toEqual(["proven", "proven"]);
});
