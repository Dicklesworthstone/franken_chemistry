# Build-path disposition (BD-003.06, BD-003.08; plan §46.1, §46.6, §53.2)

Dated 2026-11-30. **Disposition: OPEN-OWN-01's cooperative exception**, granted by ADR-120. ADR-120 is the
operator's reading of the owner's written instruction of 2026-11-30 (quoted in BD-002's record); the owner may
revoke or narrow it at any time. No build boundary is qualified, so this is not the `qualified` disposition, and no
receipt under it can satisfy hard-envelope qualification (§46.1).

## The exception

- **Scope.** Builds and tests through rch only: compiler, linker, build scripts and test binaries. Never a science
  run, a worker session or a child-process kernel.
- **Limits, all cooperative.** Cargo `jobs = 8` and `RAYON_NUM_THREADS = 8`, both set in `.cargo/config.toml`.
  `RUST_TEST_THREADS = 8` was added there on 2026-11-30, after the probe below found 16-core workers on which the
  harness default would have exceeded 8. Lead and pane commands run `cargo … -j 1` under a wall timeout of at most
  1200 s. Plan ceiling: 3600 s.
- **Expiry.** BD-003's build-arm PASS, the owner's revocation, or the next phase review unless that review renews it.
- **Label.** Every build or test receipt under it is `build-containment: cooperative-exception`. No §46.1 receipt
  writer exists yet, so today's receipts are rch summaries plus test-harness output in session logs. This record
  applies the label to them.

Without a qualified boundary or this exception, only metadata and bounded-by-construction workloads would run.
OPEN-SUB-100 and OPEN-SUB-170 stay open: no Linux runner is qualified.

## Launchers tried (BD-003.06), in order

Read-only probe on 2026-11-30 of the three workers (A, B, C; names kept out of git) that ran this workspace's builds that day. It ran a shell script
over SSH and wrote nothing on the workers.

| # | Launcher | Result | Host class it could support |
|---|---|---|---|
| 1 | rch's cgroup v2 envelope (`rabs-sandbox/src/cgroup_envelope.rs`, rch 2.1.37) | Not on the build path. It belongs to the RABS sidecar (`rabs-wkr`), not to `rch-wkr`, which runs this workspace's `cargo` builds. Its delegation probe would qualify on worker A, which runs as root with a writable parent cgroup whose `subtree_control` is `cpu memory pids`. It would refuse on workers B and C, which run as uid 1000 with no writable ancestor; the module documents that case. | `linux-cgroup2` on root-session hosts, once a launcher using it is on the build path |
| 2 | rch-wkr worker-execution policy (`systemd_slice`, README "worker-execution.conf") | Not installed: neither `/etc/rch/worker-execution.conf` nor the per-user file exists on any of the three workers. The user `jobs.slice` and `rch.slice` are inactive with `MemoryMax`, `CPUQuotaPerSecUSec` and `TasksMax` all `infinity`. | `linux-cgroup2`, if an operator installs a policy and a slice carrying the RULE 1.1 limits |
| 3 | Other OS launchers already installed on a candidate host | None found; none written here (BD-003.06 default). | none |

All three workers run cgroup v2 with root controllers `cpuset cpu io memory hugetlb pids rdma misc dmem`. They have
10, 8 and 16 cores and 61, 32 and 32 GiB of memory.

**Outcome: no qualified boundary.** The cheapest path to one is an operator action on shared rch infrastructure,
not something this workspace can do. Install `worker-execution.conf` with a `systemd_slice` whose unit carries
`MemoryMax=16G`, an 8-core CPU quota and a task limit. Workers that cannot carry such a slice are excluded from
qualified runs. Alternatively, route builds through RABS on root-session workers.

## Not yet done

- **BD-003.07 build arm.** Its honest arm is `Unavailable` because no launcher qualified (BD-003.07 step 6). Its
  planted allocation, process fan-out and CPU fan-out fixtures would breach RULE 1.1 on a host without a hard
  boundary, so they are not run (PD-250; §46.6). This record therefore cites no BD-003.07 receipt.
- **Missing parts.** BD-003.06's per-attempt JSON lines and this record's checks are not written. They wait on
  BD-018's §56.0 schema and on BD-003.07.
