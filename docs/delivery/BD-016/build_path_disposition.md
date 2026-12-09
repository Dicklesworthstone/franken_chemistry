# Week-1 Build-Path Disposition (`BD-016.02`, plan §46.1, §46.6, §53.2; R7 review)

- **Copied from:** `docs/delivery/BUILD_PATH.md` (`b3:56327c19c80e966dfd5e0b22293a584cc2db1dfdef95fc6c0c6f2de47078f3f1`, commit `c3c49f1644643144c8754dabf8491c4df015ad77`, dated `2026-12-07`)
- **Active disposition:** **`OPEN-OWN-01`'s cooperative exception** (`ADR-120`, revocable by owner at any time; `build-containment: cooperative-exception`).
- **BD-003.06 qualification receipt:** `docs/delivery/BD-003.06/qualification_receipt.toml` (`b3:f4dcb56e11fa05a97fd7a5abde3e1185ae5f50b60d6208dfa331445baacc3b59`) — outcome `no-qualified-boundary`.
- **BD-003.07 `G-SUB-100` build-arm receipt:** `docs/delivery/BD-003.07/g_sub_100_build_arm.toml` (`b3:b3129d7c09464fdbed41a3f23fe2cd5ab36196a5a9430ad69baafae4d39ec389`) — status **`Unavailable`** (never `PASS`; host-safe planted controls pass; uncontained stress fixtures refused before dispatch under `PD-250`).
- **Scope & limits:** Builds and tests through `rch` only (never science runs, worker sessions, or child-process kernels). Cooperative caps: `jobs = 8`, `RAYON_NUM_THREADS = 8`, `RUST_TEST_THREADS = 8`, wall timeout `<= 3600 s` (`RULE 1.1`). `OPEN-SUB-100` and `OPEN-SUB-170` remain open until a Linux runner carries hard OS containment (`linux-cgroup2` / `systemd_slice`).

## Rule under Build Path `Unavailable` (§46.1; R7 review)

Whenever no hard OS execution boundary is qualified **and** `OPEN-OWN-01`'s cooperative exception is absent, revoked, or expired (build path **`Unavailable`**):

1. **Every M0 build bead is blocked, never failed** (status `blocked` / `Unavailable`, never `FAIL` and never falsely `PASS`).
2. The program runs as **`OPEN-OWN-01`'s "No" answer** (only metadata, planning, data surveys, and bounded-by-construction checks run) until either a hard-containment build path qualifies (`BD-003.07` `G-SUB-100` build-arm `PASS`) or the owner grants a written cooperative build exception.
