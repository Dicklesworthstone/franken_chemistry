import { test } from "bun:test";
import { checkNotebook } from "../src/check-notebook";
import { onSite } from "./site";

test("the published notebook discloses forecast order and recomputes all 41 blends", () => onSite(checkNotebook), 90_000);
