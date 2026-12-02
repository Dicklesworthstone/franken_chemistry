//! Generates the closed `GateId` and `PlantedDefectId` enums from the committed registers (BD-058.01 step 3). A
//! malformed or duplicate id, or an undeclarable kind, fails the build with the register line named.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "src/gauntlet/register.rs"]
mod register;

use std::path::PathBuf;

fn read(path: &str) -> String {
    println!("cargo::rerun-if-changed={path}");
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("fchem-vv build: read {path}: {e}"))
}

fn main() {
    let gates_text = read("registers/gates.txt");
    let pds_text = read("registers/planted_defects.txt");
    if std::env::var_os("CARGO_FEATURE_GAUNTLET").is_none() {
        // No gauntlet code is compiled without the feature (ADR-009), so nothing is generated.
        return;
    }
    let gates = register::parse_gate_register(&gates_text)
        .unwrap_or_else(|e| panic!("fchem-vv build: registers/gates.txt: {e}"));
    let pds = register::parse_pd_register(&pds_text)
        .unwrap_or_else(|e| panic!("fchem-vv build: registers/planted_defects.txt: {e}"));
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));
    std::fs::write(out.join("gate_id.rs"), register::render_gate_enum(&gates))
        .expect("write gate_id.rs");
    std::fs::write(
        out.join("planted_defect_id.rs"),
        register::render_pd_enum(&pds),
    )
    .expect("write planted_defect_id.rs");
}
