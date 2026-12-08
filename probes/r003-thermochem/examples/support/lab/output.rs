use super::{
    LabError,
    budget::Budget,
    cli::Request,
    engine::{FRANKENSIM_REV, ResultRecord},
};
use crate::mini_json::json_escape;

pub fn quoted(text: &str) -> String {
    json_escape(text)
}
pub fn number(value: f64) -> String {
    if value.is_finite() {
        value.to_string()
    } else {
        "null".into()
    }
}
pub fn array(values: &[String]) -> String {
    format!("[{}]", values.join(","))
}
pub fn object(fields: &[(&str, String)]) -> String {
    format!(
        "{{{}}}",
        fields
            .iter()
            .map(|(key, value)| format!("{}:{value}", quoted(key)))
            .collect::<Vec<_>>()
            .join(",")
    )
}
pub fn digest(bytes: &[u8]) -> String {
    format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex())
}

pub const SCHEMA: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/delivery/FW-51/fchem_envelope_v1.schema.json"
));
const CATALOGUE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../plan/rendered/sec29_6_refusal_catalogue.md"
));

pub fn envelope(
    request: Option<&Request>,
    args: &[String],
    inputs: &str,
    budget: &Budget,
    result: &Result<ResultRecord, LabError>,
) -> String {
    let command = request
        .map(|r| r.command.as_str())
        .or_else(|| args.first().map(String::as_str))
        .unwrap_or("help");
    let (payload, conservation, refusal, class) = match result {
        Ok(record) => (
            record.payload.clone(),
            record.conservation.clone(),
            "null".into(),
            "Estimated",
        ),
        Err(e) => (
            "null".into(),
            "null".into(),
            object(&[
                ("code", quoted(&e.code)),
                (
                    "proposed",
                    (!CATALOGUE.contains(e.code.as_str())).to_string(),
                ),
                ("what", quoted(&e.what)),
                ("fix", quoted(&e.fix)),
                ("deciding_experiment", "null".into()),
            ]),
            "Refused",
        ),
    };
    let protocol = request.map_or_else(||"input validation".into(), |r| match r.command.as_str() {
        "reactor" => format!("adiabatic {} reactor to {} s; {} uniform intervals; delta-T ignition threshold 200 K",r.mode,r.end_time_s,r.samples),
        "titrate" => "closed acid/NaOH equilibrium at 298.15 K over the caller's declared titrant volumes".into(),
        _ => format!("ideal-gas {} equilibrium over the selected species bank",r.mode),
    });
    let (population, regime, uncertainty, stopping) = if command == "titrate" {
        (
            "one caller-declared closed aqueous acid/NaOH mixture; no demonstrated predictive population",
            "ideal activities at 298.15 K; computed ionic strength at most 0.05 mol/L; additive volumes; no background electrolyte, gas exchange or precipitation",
            "charge and inventory residuals diagnose numerical closure; source-pinned equilibrium constants have no calibrated parameter covariance or confidence interval",
            "all declared volumes must solve within the pH bracket and shared wall/memory budget; any unresolved or out-of-regime point refuses the request",
        )
    } else {
        (
            "one caller-declared ideal-gas mixture; no demonstrated predictive population",
            "homogeneous ideal-gas source-supported thermodynamics; no condensed phases or spatial transport",
            "numerical controls, output sampling and finite-difference diagnostics; no parameter covariance or calibrated confidence interval",
            "fixed horizon or equilibrium solve, finite sample/channel caps and one shared wall/memory budget; solver failure is not no-ignition",
        )
    };
    object(&[
        ("schema", quoted("fchem.cli-envelope.v1")),
        ("provenance", quoted("off-graph-probe:r003-thermochem")),
        ("fchem_version", quoted(env!("CARGO_PKG_VERSION"))),
        ("git_rev", quoted(env!("FCHEM_BUILD_GIT_REV"))),
        ("command", array(&[quoted(command)])),
        (
            "run_id",
            quoted(&format!(
                "r003:{}",
                inputs.strip_prefix("b3:").unwrap_or(inputs)
            )),
        ),
        ("inputs_blake3", quoted(inputs)),
        (
            "replay_handle",
            object(&[
                (
                    "argv",
                    array(
                        &std::iter::once("r003-lab".to_owned())
                            .chain(args.iter().cloned())
                            .map(|s| quoted(&s))
                            .collect::<Vec<_>>(),
                    ),
                ),
                ("seed", "null".into()),
                ("inputs_blake3", quoted(inputs)),
                ("frankensim_rev", quoted(FRANKENSIM_REV)),
                ("toolchain", quoted("nightly-2026-08-31")),
            ]),
        ),
        ("claim_class", quoted(class)),
        ("admitted", "false".into()),
        ("grants", "[]".into()),
        ("writes_to_chemdb", "false".into()),
        (
            "five_explicits",
            object(&[
                ("population", quoted(population)),
                ("protocol", quoted(&protocol)),
                ("regime", quoted(regime)),
                ("uncertainty", quoted(uncertainty)),
                ("stopping_policy", quoted(stopping)),
            ]),
        ),
        ("conservation_residuals", conservation),
        (
            "budget_used",
            object(&[
                ("wall_ms", budget.elapsed_ms().to_string()),
                ("peak_rss_mib", number(budget.peak_mib())),
                ("cores", "1".into()),
                ("limit_wall_s", budget.wall_s().to_string()),
                ("limit_rss_mib", "1024".into()),
                ("limit_cores", "1".into()),
            ]),
        ),
        ("payload", payload),
        ("refusal", refusal),
    ])
}

pub fn help_json() -> String {
    object(&[
        ("schema", quoted("r003-lab.discovery.v1")),
        ("provenance", quoted("off-graph-probe:r003-thermochem")),
        (
            "status",
            quoted("partial FW-52.10; Estimated only; Linux sampled resource accounting"),
        ),
        (
            "commands",
            object(&[
                (
                    "titrate",
                    object(&[
                        (
                            "input",
                            quoted("--spec JSON or --spec @PATH; maximum 65536 UTF-8 bytes"),
                        ),
                        ("schema", quoted("r003.titrate.v1")),
                        (
                            "acid",
                            array(&["acetate", "carbonate", "phosphate"].map(quoted)),
                        ),
                        (
                            "required_fields",
                            array(
                                &["schema", "acid", "acid_m", "acid_ml", "base_m", "base_ml"]
                                    .map(quoted),
                            ),
                        ),
                        (
                            "base_ml",
                            quoted(
                                "1..=1001 distinct nonnegative titrant volumes; returned in ascending order",
                            ),
                        ),
                        (
                            "temperature_k",
                            quoted("optional; only 298.15 K is supported"),
                        ),
                    ]),
                ),
                (
                    "equilibrate",
                    object(&[(
                        "modes",
                        array(&[quoted("tp"), quoted("hp"), quoted("uv"), quoted("sv")]),
                    )]),
                ),
                (
                    "reactor",
                    object(&[
                        ("modes", array(&[quoted("uv"), quoted("hp")])),
                        (
                            "analysis",
                            array(&[
                                quoted("--rop"),
                                quoted("--flux-element C|H|O|N|Ar"),
                                quoted("--flux-svg PATH"),
                                quoted("--sensitivity"),
                                quoted("--reactions ID,ID"),
                            ]),
                        ),
                        (
                            "quantities",
                            array(
                                &[
                                    "tau_ign",
                                    "temperature_end",
                                    "temperature_peak",
                                    "x_co_end",
                                    "x_no_end",
                                ]
                                .map(quoted),
                            ),
                        ),
                    ]),
                ),
            ]),
        ),
        (
            "common_flags",
            array(
                &[
                    "--mix SPECIES:MOLES,... (required; positive, unique species)",
                    "--mech ohmech|gri30|PATH.json",
                    "--t-k K",
                    "--p-pa PA",
                    "--mode MODE",
                    "--format json|table",
                    "--budget-wall-s 1..3600",
                ]
                .map(quoted),
            ),
        ),
        (
            "equilibrium_flags",
            array(&[
                quoted("--s-j-k TOTAL_ENTROPY (required only for sv; finite signed J/K)"),
                quoted(
                    "uv/sv volume is n_feed*R*t_k/p_pa; sv t_k/p_pa describe this construction, not endpoint targets",
                ),
            ]),
        ),
        (
            "reactor_flags",
            array(
                &[
                    "--t-end-s SECONDS (default 0.001)",
                    "--samples 1..1000 (default 100)",
                    "--quantity tau_ign|temperature_end|temperature_peak|x_co_end|x_no_end",
                    "--as-confidence-interval (typed refusal)",
                ]
                .map(quoted),
            ),
        ),
        (
            "exit_codes",
            object(&[
                ("success", "0".into()),
                ("usage_or_io", "1".into()),
                ("typed_refusal", "2".into()),
                ("resource_cap", "3".into()),
            ]),
        ),
        (
            "not_yet_supported",
            array(&["peninsula sweep", "flash", "mix", "cure", "bz"].map(quoted)),
        ),
    ])
}
