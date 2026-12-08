//! One synthetic whole-article balance record shared by both recharge command paths.
pub fn record(recipe: &str) -> String {
    use fchem_formulation::{IngredientRef, RecipeDecl};
    let spec = RecipeDecl::from_toml(recipe).unwrap().compile().unwrap().spec;
    let IngredientRef::PcmSubassembly { core, .. } = spec.slots()["mpcm"].ingredient() else {
        panic!("expected a capsule in the foam control");
    };
    format!(r#"schema = "fchem.weighing.v1"
origin = "illustrative"
formulation_id = "{}"
programmed_total_g = "80"
source = "synthetic feed record"
calibration_source = "synthetic balance"
scale = ["1", "2"]
offset_g = "0"
[indicated_g]
polyol_a = "10"
polyol_b = "10"
water = "10"
deoa = "10"
surfactant = "10"
catalysts = "10"
mpcm = "10"
pmdi = "10"
[article]
feed_source = "synthetic feed record"
calibration_source = "synthetic balance"
source = "whole pad after conditioning"
indicated_g = "50"
[article.retained]
mpcm = "synthetic complete capsule retention"
[article.latent]
capsule_slot = "mpcm"
branch = "melting"
core_retention_source = "synthetic conserved core loading"
enthalpy_transfer_source = "synthetic complete melting scan"
[article.latent.dsc]
core_ingredient_id = "{}"
document_blake3 = "blake3:{}"
revision = "synthetic r1"
tier = "T-OPEN"
basis = "J/g-core"
source = "synthetic measurement-format control"
enthalpy = ["180", "200"]
branch = "melting"
scan_rate_k_per_min = "5"
cycle_index = "2"
thermal_history = "second heating after full crystallization"
"#, spec.id().display(), core.id().display(), "aa".repeat(32))
}
