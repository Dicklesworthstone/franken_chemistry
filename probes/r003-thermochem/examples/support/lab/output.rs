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

/// The frozen envelope accepts only dimensional scalar residual records here.
/// An inapplicable residual is omitted by the caller, never replaced with zero.
pub fn residual(value: f64, unit: &str, tolerance: Option<f64>) -> String {
    object(&[
        ("value", number(value)),
        ("unit", quoted(unit)),
        ("tolerance", tolerance.map_or("null".into(), number)),
    ])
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
        "mix" => "non-electrolyte liquid properties at the caller's temperature and composition; optional binary NRTL/UNIQUAC liquid coexistence or isothermal modified-Raoult bubble/dew and azeotrope analysis".into(),
        "flash" => "Peng–Robinson stability-screened flash at fixed temperature and feed; one pressure state or an optional monotone pressure path with phase-transition brackets and liquid-dropout witnesses".into(),
        "cure" => "caller-declared Kamal–Sourour / DiBenedetto lumped cure with a fixed-temperature mold; one retained BDF or Radau trajectory, gel and thermal-peak events".into(),
        "bz" => "dimensionless three-variable Oregonator over a declared finite horizon; BDF, Radau or their independent numerical comparison".into(),
        _ => format!("ideal-gas {} equilibrium over the selected species bank",r.mode),
    });
    let (population, regime, uncertainty, stopping) = match command {
        "cure" => (
            "one caller-declared uniform specimen and parameter set; no demonstrated predictive material population",
            "closed incompressible constant-pressure 0-D cure; constant density, heat capacity and nonnegative exothermic enthalpy; fixed mold temperature; n at least 1; optional declared reciprocal-rate diffusion policy; no spatial gradients or phase change",
            "independent dense-history heat-loss quadrature and refinement diagnostic; event localization and sampled peaks do not certify trajectory accuracy or a global maximum; no calibrated parameter covariance, safety or scorch limit",
            "one solver history to the declared horizon with bounded samples, events, accepted steps and actual RHS calls plus shared wall/memory caps; invalid states and incomplete trajectories refuse the request",
        ),
        "bz" => (
            "one caller-declared dimensionless reduced oscillator; no calibrated chemical concentrations or demonstrated predictive population",
            "three-variable Oregonator with explicit epsilon, epsilon_prime, q and f; nonnegative scaled state variables; dimensionless tau; no declared closed mass or energy inventory",
            "at least five consistent observed cycles are required for the sustained-oscillation label; local linear stability and cross-solver agreement do not establish a Hopf bifurcation or a global limit cycle",
            "fixed observation horizon with finite state/history/event caps and cumulative work limits for comparisons; failed or short unresolved trajectories are never relabeled steady or oscillatory",
        ),
        "titrate" => (
            "one caller-declared closed aqueous acid/NaOH mixture; no demonstrated predictive population",
            "ideal activities at 298.15 K; computed ionic strength at most 0.05 mol/L; additive volumes; no background electrolyte, gas exchange or precipitation",
            "charge and inventory residuals diagnose numerical closure; source-pinned equilibrium constants have no calibrated parameter covariance or confidence interval",
            "all declared volumes must solve within the pH bracket and shared wall/memory budget; any unresolved or out-of-regime point refuses the request",
        ),
        "mix" => (
            "one caller-declared liquid parameter set and requested composition queries; no demonstrated predictive population",
            "NRTL/UNIQUAC or symmetric binary regular solution within caller-declared temperature support; optional ideal-vapor modified-Raoult analysis with explicit SI Antoine laws and pressure support; no electrolyte, polymer-network, real-gas vapor or Poynting correction",
            "thermodynamic identity and finite-difference diagnostics; local curvature and finite common-tangent or root screens do not certify global stability or exhaustive root discovery; no calibrated parameter covariance or confidence interval",
            "bounded model evaluations, phase searches and shared wall/memory budget; unresolved phase closure refuses and excluded vapor/liquid branches remain explicit",
        ),
        "flash" => (
            "one caller-declared fluid mixture and Peng–Robinson parameter set; no demonstrated predictive population",
            "caller-declared temperature and pressure support; explicit critical constants and binary interactions; no solids, reaction, electrolyte treatment or empirical validity grant",
            "finite deterministic stability seeds, independent material/fugacity audits and near-critical resolution guards; sampled pressure transitions do not locate a mixture critical locus or certify a complete phase envelope; no calibrated confidence interval",
            "bounded stability and flash iterations under the kernel cap and one shared wall/memory budget; unresolved path states remain explicit and interrupt phase inference; a failed screen or trivial split is never accepted as a resolved phase equilibrium",
        ),
        _ => (
            "one caller-declared ideal-gas mixture; no demonstrated predictive population",
            "homogeneous ideal-gas source-supported thermodynamics; no condensed phases or spatial transport",
            "numerical controls, output sampling and finite-difference diagnostics; no parameter covariance or calibrated confidence interval",
            "fixed horizon or equilibrium solve, finite sample/channel caps and one shared wall/memory budget; solver failure is not no-ignition",
        ),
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
                    "cure",
                    object(&[
                        (
                            "input",
                            quoted("--spec JSON or --spec @PATH; maximum 65536 UTF-8 bytes"),
                        ),
                        ("schema", quoted("r003.cure.v1")),
                        (
                            "required_fields",
                            array(
                                &[
                                    "schema",
                                    "parameter_source",
                                    "temperature_range_k",
                                    "initial_conversion",
                                    "initial_temperature_k",
                                    "gel_conversion",
                                    "kinetics",
                                    "thermal",
                                    "glass_transition",
                                    "diffusion",
                                    "solver",
                                ]
                                .map(quoted),
                            ),
                        ),
                        (
                            "kinetics",
                            quoted(
                                "primary and autocatalytic Arrhenius channels with pre_exponential_per_s and activation_energy_j_per_mol; m >= 0, n >= 1",
                            ),
                        ),
                        (
                            "thermal",
                            quoted(
                                "density_kg_per_m3, heat_capacity_j_per_kg_k, reaction_enthalpy_j_per_kg (positive full-conversion heat per total kg), heat_transfer_w_per_m3_k (UA/V), mold_temperature_k",
                            ),
                        ),
                        (
                            "glass_transition",
                            quoted("uncured_tg_k, fully_cured_tg_k, lambda in (0,1]"),
                        ),
                        (
                            "diffusion",
                            quoted(
                                "kind disabled, or rabinowitch-exponential-mobility with rate_at_tg_per_s and transition_width_k",
                            ),
                        ),
                        (
                            "solver",
                            quoted(
                                "method bdf|radau, end_time_s, samples 3..5001, rtol, atol [hazard, thermal_coordinate_K], max_step_s, max_accepted_steps, max_rhs_evaluations, max_wall_seconds",
                            ),
                        ),
                        ("example", quoted("specs/cure-exotherm.json")),
                    ]),
                ),
                (
                    "bz",
                    object(&[
                        (
                            "input",
                            quoted(
                                "--f F or --spec JSON/@PATH; the two forms are mutually exclusive",
                            ),
                        ),
                        ("schema", quoted("r003.bz.v1")),
                        (
                            "required_fields",
                            array(
                                &[
                                    "schema",
                                    "method",
                                    "f",
                                    "epsilon",
                                    "epsilon_prime",
                                    "q",
                                    "end_tau",
                                    "samples",
                                    "rtol",
                                    "atol",
                                    "max_step_tau",
                                ]
                                .map(quoted),
                            ),
                        ),
                        ("methods", array(&["bdf", "radau", "compare"].map(quoted))),
                        (
                            "initial",
                            quoted(
                                "optional null for deterministic positive fixed-point x*1.01 perturbation, or explicit [x,y,z]",
                            ),
                        ),
                        ("time_unit", quoted("dimensionless tau; never seconds")),
                        ("default_specification", super::bz_spec::default_spec(1.0)),
                        ("example", quoted("specs/bz-oscillation.json")),
                    ]),
                ),
                (
                    "flash",
                    object(&[
                        (
                            "input",
                            quoted("--spec JSON or --spec @PATH; maximum 65536 UTF-8 bytes"),
                        ),
                        ("schema", quoted("r003.flash.v1")),
                        (
                            "required_fields",
                            array(
                                &[
                                    "schema",
                                    "components",
                                    "temperature_k",
                                    "pressure_pa",
                                    "temperature_range_k",
                                    "pressure_range_pa",
                                    "binary_interaction",
                                    "parameter_source",
                                ]
                                .map(quoted),
                            ),
                        ),
                        (
                            "component_fields",
                            array(
                                &[
                                    "id",
                                    "mole_fraction",
                                    "critical_temperature_k",
                                    "critical_pressure_pa",
                                    "acentric_factor",
                                    "molar_mass_kg_mol",
                                ]
                                .map(quoted),
                            ),
                        ),
                        (
                            "binary_interaction",
                            quoted(
                                "explicit symmetric NxN matrix in component order; zero diagonal",
                            ),
                        ),
                        ("example", quoted("specs/flash-methane-ethane.json")),
                        (
                            "pressure_path",
                            object(&[
                                (
                                    "scope",
                                    quoted(
                                        "optional isothermal queries at unchanged feed; pressure_pa equals the first requested pressure",
                                    ),
                                ),
                                (
                                    "pressures_pa",
                                    quoted(
                                        "3..128 finite positive strictly monotone pressures inside pressure_range_pa; order is preserved",
                                    ),
                                ),
                                (
                                    "controls",
                                    quoted(
                                        "optional max_evaluations (1..512, default256), boundary_refinements (0..32, default8), max_wall_seconds (positive, at most15, default15)",
                                    ),
                                ),
                                (
                                    "interpretation",
                                    quoted(
                                        "finite phase-transition brackets and liquid-dropout turns; homogeneous fractions remain unassigned; unresolved states interrupt inference",
                                    ),
                                ),
                                ("example", quoted("specs/flash-retrograde-path.json")),
                            ]),
                        ),
                    ]),
                ),
                (
                    "mix",
                    object(&[
                        (
                            "input",
                            quoted("--spec JSON or --spec @PATH; maximum 65536 UTF-8 bytes"),
                        ),
                        ("schema", quoted("r003.mix.v1")),
                        (
                            "required_fields",
                            array(
                                &[
                                    "schema",
                                    "components",
                                    "temperature_k",
                                    "temperature_range_k",
                                    "model",
                                    "parameter_source",
                                ]
                                .map(quoted),
                            ),
                        ),
                        (
                            "component_fields",
                            array(&["id", "mole_fraction"].map(quoted)),
                        ),
                        (
                            "models",
                            object(&[
                                (
                                    "nrtl",
                                    quoted(
                                        "a, b_k, alpha: explicit NxN matrices; tau_ij=a_ij+b_ij/T",
                                    ),
                                ),
                                (
                                    "uniquac",
                                    quoted(
                                        "a,b_k: NxN matrices; r,q: component vectors; optional q_prime; tau_ij=exp(a_ij+b_ij/T)",
                                    ),
                                ),
                                (
                                    "regular",
                                    quoted(
                                        "two components; chi_constant, chi_inverse_k; chi(T)=A+B/T; full binary coexistence",
                                    ),
                                ),
                            ]),
                        ),
                        (
                            "phase_analysis",
                            object(&[
                                (
                                    "scope",
                                    quoted(
                                        "optional; binary NRTL/UNIQUAC only; existing property queries retain their behavior and input identity",
                                    ),
                                ),
                                (
                                    "lle",
                                    quoted(
                                        "kind=lle; optional controls with screen_intervals (64..4096), max_root_iterations (16..256), max_evaluations (1..1000000), max_wall_seconds (positive, at most 15)",
                                    ),
                                ),
                                (
                                    "vle",
                                    quoted(
                                        "kind=vle; vapor_pressures (two species-bound SI Antoine records), pressure_range_pa [min,max], samples (3..1001); isothermal bubble/dew pairs and liquid-stability-screened azeotropes",
                                    ),
                                ),
                                (
                                    "vapor_pressure_record",
                                    quoted(
                                        "species, source, a, b_k, c_k, temperature_range_k; ln(Psat/Pa)=a-b_k/(T+c_k); no hidden unit conversion or parameter lookup",
                                    ),
                                ),
                            ]),
                        ),
                        (
                            "examples",
                            array(
                                &[
                                    "specs/mix-nrtl.json",
                                    "specs/mix-uniquac.json",
                                    "specs/mix-regular.json",
                                    "specs/mix-nrtl-lle.json",
                                    "specs/mix-uniquac-lle.json",
                                    "specs/mix-nrtl-azeotrope.json",
                                ]
                                .map(quoted),
                            ),
                        ),
                    ]),
                ),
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
        ("not_yet_supported", array(&["peninsula sweep"].map(quoted))),
    ])
}
