//! Link-only compile smoke for Tier A, V0+V1, FD-05, FD-20, and dev-only FD-15 (BD-005.01).
//! Holds no logic and is never a dependency.

#![forbid(unsafe_code)]

#[allow(unused_imports)]
use {
    fnx_algorithms as _, fs_blake3 as _, fs_evidence as _, fs_ivl as _, fs_matdb as _,
    fs_math as _, fs_obs as _, fs_qty as _, fs_thermochem as _, fs_vvreg as _,
};

#[cfg(test)]
mod dev_links {
    #[allow(unused_imports)]
    use {fs_casebook as _, fs_detaudit as _, fs_mms as _};
}
