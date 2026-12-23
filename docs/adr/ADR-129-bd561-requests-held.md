# ADR-129 — The three BD-561 data requests are held by the owner

BD-561.05 · 2026-12-23 · §34.1 months 1–2 · §34.8 · **Owner ruling: the requests are not sent**

**FACT.** On 2026-12-23 the owner decided not to send the three data-availability requests to the corresponding
authors of Palle 2023, Serrano 2021 and Vevere 2025: "I think for now I don't feel comfortable sending those (I may
change my mind), so proceed without them for now (I don't think we need them tbh)". The letters stay drafted in
[REQUEST_DRAFTS.md](../delivery/BD-561/REQUEST_DRAFTS.md). The log, `data/chemreg/leads/requests.toml`, keeps all
three `QUEUED` with an empty `sent_on`. No agent sends them.

## Decision

1. BD-561's clause "data-availability requests sent and logged" becomes "data-availability requests drafted and
   logged, each sent or held under an owner disposition". A held request carries `owner_disposition = "ADR-129"` in
   `requests.toml`. `xtask check-leads --verify-sent` accepts that row and still refuses a `QUEUED` row without an
   owner `ADR-*` disposition (BD-561.09).
2. BD-561.05 now delivers the amended clause: it closes once each of its three rows is logged as sent or held, and it
   still blocks BD-561.08, whose close-out covers every child. If the owner sends a letter, its row becomes `SENT`
   with the date and the disposition is removed.
3. Nothing else changes. G-DATA-95 (§50.1) never needed the requests: it checks the three sealed reports, the census
   rule and the dependence group. Each lead stays uncounted for every use its report does not pass. The raw data the
   letters ask for stay missing, and the gaps stay in the OPEN-OWN-06 lab packet (BD-561.06). No report, verdict,
   grant or gate threshold changes.

## Consequences

- Uses that need the authors' raw data stay refused, as they already are. A held request is not evidence about any
  lead.
- The expected loss is small. FW-78.06's [VOI.md](../delivery/FW-78/VOI.md) (Estimated, under assumed priors and
  measurement errors) puts the expected value of the requested data at 3.5% of the J-A cooling-foam stake for
  Serrano, 0.33% for Vevere, and 5.2% of the J-B network-gate stake for Palle.
- FW-78.07 and FW-78.10, which score author replies as they arrive, are deferred: no reply can arrive.
- M0 does not wait on replies that might not come in the months 1–2 window.
- Revocable by the owner at any time. Sending a letter needs no new ADR, only the log entry.

## Sequencing

The `owner_disposition` rows and the G-DATA-95 evidence note in `docs/delivery/BD-561/gate_evidence.json` land after
the M0-candidate refresh, because `data/` and gate inputs are held until it lands. `data/chemreg/SEAL` covers
`requests.toml`, so that edit re-seals it. BD-561.08 then runs its close-out with `--verify-sent`. Today that check
accepts any identifier shaped like an ADR, so fc-bd-001-f7i4b makes it require the recorded one.
