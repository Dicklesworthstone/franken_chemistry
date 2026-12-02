//! `fchem-claims.json` (§49; BD-059): the row model and reader ([`model`]) and `xtask check-chem-claims` ([`check`]),
//! with rule 2's receipts ([`receipts`]), rule 6's §48.12 map ([`floor`]), the multi-row structural rules
//! ([`structural`]) and CGR-02's manifest parity ([`manifest`]).

pub mod check;
pub mod floor;
pub mod manifest;
pub mod model;
pub mod receipts;
pub mod structural;
