# §41.7 Source-Admission Record & FrankenSim Authorized Bundle (`BD-004`)

- **Bead:** `BD-004` (`BD-004.01`..`BD-004.08`, WP-23, week 1)
- **Recorded:** `2026-12-09T04:56:31Z`
- **Authorization (`custody: cooperative`):** Authorized under explicit `AGENTS.md` Rule-0 owner delegation (`ADR-124`, `2026-12-09T04:17:14Z`, conversation `80b5bbde-1c69-4409-a3c1-b984e05eb7e0`: `"YOU can sign off FOR ME and act AS THE OWNER, got it??"`). Revocable by owner at any time.
- **Lockfile:** `franken-stack.lock` (`20` §41.4 rows, `12` pinned git revs, `10` `normal_build_inputs_blake3` digests).

## 1. Authorized FrankenSim Git Bundle (`BD-004.01`, gitignored)

- **Path (out-of-git, verified ignored by `.gitignore`):** `cache/upstream/frankensim-cited-revs.bundle`
- **Size:** `292374816` bytes
- **BLAKE3:** `b3:2917e7fa5b332b8e4329c2ef26ad7cadc5dd9010139d79df65d35f8193809922`
- **Unique plan-cited commits verified & restored:** `14` (includes all 10 R7 floor commits + `30e9e625ff`, `b46da54755`, `d505dd70`, and pinned week-1 rev `dca8bbb841e4f1303660983800cd6b8f6343fa16`)
- **Tree-object restoration parity (`dca8bbb841e4`):** `a9a12d07ade1452a9340636526dbd63ca93e97db` (`live .deps/frankensim == unbundled bare verify repo`)
- **Origin disclaimer:** All 14 commits are self-contained inside the authorized bundle (zero dependency on remote GitHub ref advertisement for the 10 R7-missing historical commits).

| Full 40-hex Commit | Plan Citation Token(s) | Restored in Clean Repo |
|---|---|---|
| `08e9195c6faea3363377b7fdfb6d6b07f5b552f3` | `08e9195c` | PASS |
| `30e9e625ff07b603ecde89999a50d1530dd257b7` | `30e9e625ff` | PASS |
| `3e579e7e03823a3a4c242c20b771618d6455a76c` | `3e579e7e03` | PASS |
| `40fe38f418d363fa3687e6505385ee85da150fdc` | `40fe38f418` | PASS |
| `6383b27aa389f21f22eff1c40b6be670f1a8d264` | `6383b27`, `6383b27a` | PASS |
| `819d36bd96a13087f08802f16c4de0148db36554` | `819d36bd96` | PASS |
| `93cb0d8678d2dcfe5db39238bd9127cdaa588a76` | `93cb0d8678` | PASS |
| `b21249bd88ad1b731d44ec0ce71e5e5bdb65692d` | `b21249bd88` | PASS |
| `b46da54755056bb3fb7fa9539b01d81882d29a8c` | `b46da54755` | PASS |
| `d2a44387089500ae334b5d3cae340c60f41d8f08` | `d2a44387` | PASS |
| `d505dd70f0db36648a1aa12a4acb08b7278a0ccc` | `d505dd70`, `d505dd70f0` | PASS |
| `dca8bbb841e4f1303660983800cd6b8f6343fa16` | `dca8bbb841e4f1303660983800cd6b8f6343fa16` | PASS |
| `f3656d0ebd26b53dd218cde2bf2c74ff294810a0` | `f3656d0ebd` | PASS |
| `fc82b4ab2ecdd38a47aab309cd0e8321953a50dc` | `fc82b4a`, `fc82b4ab2e` | PASS |

## 2. Owned Clean Clones Under `.deps/` (`BD-004.02` & `BD-004.03`)

All seven owned clones are clean (`git status --porcelain` empty), gitignored under `.deps/`, and never read from dirty shared developer working trees (`INV-SUB-09`):

| Owned Clone | `HEAD` Commit | Working Tree |
|---|---|---|
| `.deps/asupersync` | `9c64d5d890577de8d5ae414adf8250c14bc196bd` | clean (`dirty=false`) |
| `.deps/franken_networkx` | `ab73033517f47250ac9477148fc055f148e838b0` | clean (`dirty=false`) |
| `.deps/franken_numpy` | `9b6b5828317dbeda36a6a9e53c8fa754527f0d0c` | clean (`dirty=false`) |
| `.deps/frankenscipy` | `44c93c16bd84d52537acf47c56c698d46f344635` | clean (`dirty=false`) |
| `.deps/frankensim` | `dca8bbb841e4f1303660983800cd6b8f6343fa16` | clean (`dirty=false`) |
| `.deps/frankensqlite` | `d5c68ea3ab4a938e4d6b38fdfbba86872c65e82f` | clean (`dirty=false`) |
| `.deps/frankentorch` | `74df606bd5f1440d109deea115a0ab1bdf4cfd1b` | clean (`dirty=false`) |

## 3. G-SUB-01 Restoration & Refusal Controls (`BD-004.07`)

- **Honest control:** `git bundle verify` + full `git fetch` into clean bare repo restores all 14 commits and matches `dca8bbb841e4` tree `a9a12d07ade1452a9340636526dbd63ca93e97db` identically.
- **Planted negative 1 (missing/bogus commit):** `rev-parse --verify deadbeefdeadbeefdeadbeefdeadbeefdeadbeef^{commit}` refused (`rc=128`).
- **Planted negative 2 (corrupt bundle):** `git bundle verify bad_planted.bundle` refused (`rc=1`).
- **Note on remote `xtask check-stack-lock --integrity`:** `franken-stack.lock` integrity is also enforced in the merge lane (`xtask check-stack-lock`, `docs/implementation/SR0.md:152`).
