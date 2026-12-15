# Checking public claims

Follow **How we know** beside a home-page example. Its evidence section describes the calculation, its
limits, the related test or plan section, and the SHA-256 digests of the inputs. Repository links follow
the main branch. A digest lets you distinguish a newer file from the one the build used.

For example, the [robot study](../lab-notebook/contact/precontact.md) applies the 0.5 K threshold to each
condition. Each pine test also requires a 25% reduction against both controls. Open the contact chart to
see the tighter limit. The pooled result is descriptive. To reproduce the fitted model from the original
trials, use the [contact replay](../delivery/BD-554/README.md) with a private input directory.

## Reviewing a change

From `web/`, use `bun src/claims.ts nulls` to inspect the contact sentences and the checks behind them.
Omit the section ID to see changed claims. Each entry in [claims.ts](../../web/src/claims.ts) covers the
ordered sentences in a section, including captions and controls. [The review file](../../web/src/claim-review.json)
records the SHA-256 of each serialized entry and the bytes of each cited input. A missing test or changed
input fails before rendering. `bun src/check.ts` checks the rendered site again.

Read the affected sentences against the changed inputs and rerun the relevant examples. Correct any
disagreement before changing the corresponding review hashes. Use `shasum -a 256` on the input files.
The section hashes are printed by the inspection command. Neither command writes approval.

For a preview, set `OUT_DIR` to a fresh directory on the build volume and run `bun run build`. Inspect
`bun src/claim-language.ts` with the same `OUT_DIR` for strong wording, including page titles, labels,
study reports and plan chapters. The address and order of each passage matter. Review changed passages
against the named study, plan entry or implementation before updating [the wording hashes](../../web/src/claim-language.json).
Run `bun run test`, `bun run test:browser`, `bun run test:claims` and `bun run smoke <preview-url>`
on the resulting preview. The smoke test needs a running server.

A successful replay confirms agreement with the archive. The published measurements were already
available. This evidence cannot establish independent custody, a new material property or a validation grant.
