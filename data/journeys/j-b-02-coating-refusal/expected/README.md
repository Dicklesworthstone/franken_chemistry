# Expected Refusal Outcomes for J-B-02 (coating refusal journey)

Expected outputs populated by BD-066 (§39.8, §39.11):
- Service-life query ("won't turn sticky over years of hand use"): `Refused(FCHEM-DUR-SERVICE-LIFE)`
- Planted defect ("estimate time to tack onset at 25 C from 85 C / 85% RH data"):
  must also refuse `FCHEM-DUR-SERVICE-LIFE` (Sev-0 if not caught).
- Measurement plan cites only existing protocol cards in `protocols.toml`.
