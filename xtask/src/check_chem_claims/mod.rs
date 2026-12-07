//! `fchem-claims.json` (§49; BD-059): the row model and reader ([`model`]) and `xtask check-chem-claims` ([`check`]),
//! with rule 2's receipts ([`receipts`]), rule 6's §48.12 map ([`floor`]), the multi-row structural rules
//! ([`structural`]) and CGR-02's manifest parity ([`manifest`]).

pub mod check;
pub mod floor;
pub mod manifest;
pub mod model;
// BD-450.07: INV-CLM-70's lint arm (no ordering over `UsePermission`), run beside INV-CLM-08's grep.
pub mod permission_lint;
pub mod receipts;
pub mod structural;
pub mod wedge_manifest;
