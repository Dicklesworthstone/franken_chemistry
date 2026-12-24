//! The verb table: what each verb runs, what it reads and what its results mean.

use crate::commands as c;
use crate::envelope::{ClaimClass, Explicits, Outcome};
use crate::json::Value;
use crate::passport::{self as p, Stamp};
use crate::sources::Sources;
use crate::{
    catalog, compare, decide, durability, duty, explain, journey, pack, replay, score, screen,
    structure, tack,
};

/// Where a verb's file arguments are. Their contents go into `inputs_blake3`.
#[derive(Clone, Copy, Debug)]
pub enum FileArg {
    /// The argument at this position.
    At(usize),
    /// The argument at this position if it names a saved result, `*.json`.
    Receipt(usize),
    /// This many arguments after a flag.
    After(&'static str, usize),
    /// Every argument from this position on. Their order means nothing.
    From(usize),
}

/// The arguments after the verb, and what was read for them.
pub(crate) type Run = fn(&[String], &Sources) -> Outcome;

/// The atom and charge imbalance of a result.
pub(crate) type Imbalance = fn(&[String], &Value) -> Option<[f64; 2]>;

/// One verb.
pub struct Verb {
    pub path: &'static [&'static str],
    pub usage: &'static str,
    pub summary: &'static str,
    /// Arguments that work from the repository root. The tests run every one.
    pub example: &'static [&'static str],
    pub class: ClaimClass,
    pub explicits: Explicits,
    /// What the passport of a result says.
    pub stamp: Stamp,
    /// The JSON Schema of what this verb puts into an envelope: its payload and its refusal codes.
    pub schema: &'static str,
    pub files: &'static [FileArg],
    /// Whether a file argument may be `-`.
    pub stdin: bool,
    /// The payload fields a table leads with. Empty means all of them. `list[a, b.c]` names the columns of a list.
    pub shows: &'static [&'static str],
    pub(crate) run: Run,
    pub(crate) residuals: Option<Imbalance>,
}

impl Verb {
    /// The position from which on the arguments are files whose order means nothing.
    pub(crate) fn set_from(&self) -> Option<usize> {
        self.files.iter().find_map(|file| match file {
            FileArg::From(at) => Some(*at),
            _ => None,
        })
    }

    /// The wall limit in seconds when the caller gives none.
    pub(crate) fn wall_s(&self) -> u64 {
        match self.path {
            // Naming a structure with many equal, symmetric parts could take for ever. Others take milliseconds.
            ["structure", ..] => 60,
            _ => crate::MAX_WALL_S,
        }
    }
}

const ONCE: &str = "one deterministic evaluation";

const FORMULA: Explicits = Explicits {
    population: "the formulas on the command line",
    protocol: "none: no measurement is involved",
    regime: "composition bookkeeping over element symbols, isotope labels and charge",
    uncertainty: "none: exact integer and rational arithmetic",
    stopping_policy: ONCE,
};

const STRUCTURE: Explicits = Explicits {
    population: "the one structure on the command line",
    protocol: "none: no measurement is involved",
    regime: "graph bookkeeping under the aromaticity, hydrogen and pattern conventions of fchem-molgraph, and PU-CONV-1 for the numbers of a recipe",
    uncertainty: "the range of the standard atomic weights, carried through by exact interval arithmetic",
    stopping_policy: ONCE,
};

const RECIPE: Explicits = Explicits {
    population: "the one batch the inputs describe",
    protocol: "the dosing, weighing and datasheet values the inputs declare",
    regime: "equivalent and mass bookkeeping under the conventions the payload names",
    uncertainty: "declared input ranges, carried through by exact interval arithmetic",
    stopping_policy: ONCE,
};

const NETWORK: Explicits = Explicits {
    population: "one declared batch, treated as an infinite ideal network",
    protocol: "a declared conversion, not a measured one",
    regime: "equal reactivity, random A-B bonds, no loops",
    uncertainty: "declared input ranges only; the error of the model is not estimated",
    stopping_policy: ONCE,
};

const COMPARE: Explicits = Explicits {
    population: "the two batches the files describe",
    protocol: "the commanded masses and datasheet ranges in the files",
    regime: "equivalent bookkeeping under the conventions the files name; lots are separate unless declared shared",
    uncertainty: "the stated ranges, with shared lots counted once; bounds are exact. Weighing error is not included",
    stopping_policy: ONCE,
};

const COMPARE_GEL: Explicits = Explicits {
    regime: "equal reactivity, random A-B bonds, no loops; lots are separate unless declared shared",
    uncertainty: "the stated ranges, with shared lots counted once; the error of the model is not estimated",
    ..COMPARE
};

const COMPARE_SOL: Explicits = Explicits {
    protocol: "the commanded masses and assays in the files, and the conversions on the command line",
    regime: "equal reactivity, random A-B bonds, no loops; lots and conversions are separate unless declared shared",
    ..COMPARE_GEL
};

const COMPARE_LATENT: Explicits = Explicits {
    protocol: "the commanded masses and core fractions in the files, and the DSC heats on the command line",
    regime: "every capsule survives and every core melts fully; lots are separate unless declared shared",
    uncertainty: "the stated ranges, with shared lots counted once; heat that stays unused is not estimated",
    ..COMPARE
};

const MESO: Explicits = Explicits {
    population: "the one specimen or capsule population the inputs describe",
    protocol: "declared properties and histories, with their sources in the payload",
    regime: "the applicability ranges the inputs declare; the command refuses outside them",
    uncertainty: "declared input ranges only; the error of the model is not estimated",
    stopping_policy: ONCE,
};

const MIGRATE: Explicits = Explicits {
    population: "the one declared inventory",
    protocol: "declared extents and transport properties, not measured ones",
    regime: "molar bookkeeping of declared transitions; no rate is predicted from chemistry",
    uncertainty: "exact balances for the ledger, numerical bounds for film transport; the error of the model is not estimated",
    stopping_policy: ONCE,
};

const CORPUS: Explicits = Explicits {
    population: "the sealed packs and rights records under the given root",
    protocol: "read-only comparison with the committed seals and records",
    regime: "file integrity and recorded rights",
    uncertainty: "none: digests and records either agree or do not",
    stopping_policy: "one pass over the named partitions",
};

const CATALOG: Explicits = Explicits {
    population: "the measurements in the sealed packs of data/chemdb under the given root",
    protocol: "the method that each article names, printed beside its values",
    regime: "values from tables in published articles, converted to SI units",
    uncertainty: "the spread each article states; many values have none",
    stopping_policy: "one pass over the named packs",
};

const SCORE: Explicits = Explicits {
    population: "the observations in the file, with one vote for each group of related ones",
    protocol: "the method key that the forecast registered",
    regime: "the entry that the forecast registered; the observations file states no conditions, so none are compared",
    uncertainty: "none given: a mean over few groups can differ much from the expected score",
    stopping_policy: "none: a sequential test of the forecasts is FW-78.07",
};

const JOURNEY: Explicits = Explicits {
    population: "one journey listed in data/journeys/INDEX.toml, with its own recipe and tasks",
    protocol: "the M0 journey runner of fchem-vv, with the registered invalidation events and the last clean receipt",
    regime: "the stages whose crates exist at M0; the others are reported as absent",
    uncertainty: "stated by each stage in its own passport; the run itself estimates nothing",
    stopping_policy: "at most two attempts per stage, inside the journey's own budget",
};

const TACK_TRACE: Explicits = Explicits {
    population: "the one pull-off in the document",
    protocol: "PROT-TACK-01 with the eleven method values that the document states; nothing checks that it was followed",
    regime: "the recorded curve, taken as straight between two samples",
    uncertainty: "the calibration bounds in the document, if any; noise, the give of the instrument and whatever happened between two samples are not included",
    stopping_policy: ONCE,
};

const TACK_PANEL: Explicits = Explicits {
    population: "the specimens that the schedule names, those with missing visits included",
    protocol: "PROT-TACK-01 with one set of method values for all traces; the schedule states that each visit used a fresh site",
    regime: "the named inspections up to the horizon, and nothing between or after them",
    uncertainty: "the calibration bounds and the missing visits, as a lowest and a highest count; no probability is given",
    stopping_policy: ONCE,
};

const TOUCH_SHOWS: &[&str] = &[
    "requirement",
    "verdict",
    "at_center",
    "difference",
    "flipping",
    "distance_to_change",
];

const CATALOGUE: Explicits = Explicits {
    population: "the refusal codes in plan section 29.6",
    protocol: "lookup in the rendered catalogue compiled into this binary",
    regime: "documentation",
    uncertainty: "none: the text is quoted",
    stopping_policy: "one lookup",
};

const REPLAY: Explicits = Explicits {
    population: "the one saved answer",
    protocol: "the command line in the answer, run again by this build on the files as they are now",
    regime: "an equal answer shows that this build gives it too, not that it is right",
    uncertainty: "none: the answers are compared field by field, as printed",
    stopping_policy: "one run",
};

const MELTING: Explicits = Explicits {
    population: "one straight-chain structure",
    protocol: "reference melting temperatures from the command line; their source is not checked",
    regime: "even acids and even primary alcohols from C6 to C24; alkanes and odd alcohols are exploratory",
    uncertainty: "past errors of the rule and the effect of a 0.5 K reference error; neither bounds this estimate",
    stopping_policy: ONCE,
};

const TOUCH: Explicits = Explicits {
    population: "foams of the one construction in the study, by the melting point and fusion heat of their PCM",
    protocol: "a table for one assumed scenario, computed by a Python slab model",
    regime: "the study's grid: 18 to 38 °C and 50 to 250 J/g for contact, freezing at 20 to 28 °C for recharge",
    uncertainty: "the error ranges on the command line; the error of the slab model is not included",
    stopping_policy: ONCE,
};

const TOUCH_JOINT: Explicits = Explicits {
    population: "the lots in the record, in foams of the one construction in the study",
    protocol: "a table for one assumed scenario, computed by a Python slab model. Contact and recharge each start from a prescribed state",
    uncertainty: "the error ranges in the record, with shared errors counted once; the error of the slab model is not included",
    stopping_policy: "one deterministic search, which stops at a verdict or after 4000 boxes",
    ..TOUCH
};

const DUTY_FILE: &str = "annex/fchem-cli/examples/inputs/duty/assumed-lots.toml";

const SCREEN: Explicits = Explicits {
    population: "the one requirement in the file",
    protocol: "the MR47 screen on the requirement's typed clauses, not on its wording",
    regime: "whether the question can be answered at all; no durability is predicted",
    uncertainty: "a requirement written with the wrong horizon is screened as written",
    stopping_policy: ONCE,
};

/// What prints when no verb ran.
pub const NO_VERB: Explicits = Explicits {
    population: "none: no verb ran",
    protocol: "none: no verb ran",
    regime: "command-line parsing",
    uncertainty: "none: no verb ran",
    stopping_policy: "stopped at the first error",
};

const RECIPE_FILE: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
const WEIGHING_FILE: &str =
    "crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml";
const OTHER_RECIPE_FILE: &str = "annex/fchem-cli/examples/inputs/illustrative-2k-pu-index-108.toml";
const SAVED_RESULT: &str = "annex/fchem-cli/examples/results/propane-combustion.json";
const FOAM_FILE: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";
const PAD_FILE: &str = "data/journeys/j-a-01-touch/recipes/known-answer.toml";
const TWO_FILES: &[FileArg] = &[FileArg::At(0), FileArg::At(1)];
const COMPARE_SHOWS: &[&str] = &[
    "answer",
    "advice",
    "ranges",
    "ratio_means",
    "ratio",
    "difference.bounds",
    "assays",
    "witnesses",
];
/// A difference of two square roots has no exact form, so `compare gel` gives none.
const GEL_SHOWS: &[&str] = &[
    "answer",
    "advice",
    "ranges",
    "ratio_means",
    "ratio",
    "assays",
    "witnesses",
];
/// The sol fraction is compared by its difference. There is no exact ratio.
const SOL_SHOWS: &[&str] = &[
    "answer",
    "advice",
    "ranges",
    "difference.bounds",
    "assays",
    "witnesses",
];
const LEDGER_FILE: &str = "annex/fchem-durability/examples/inputs/hydrolysis.ledger";
const TRANSPORT_FILE: &str = "annex/fchem-durability/examples/inputs/hydrolysis-film.transport";
const REQUIREMENT_FILE: &str = "data/journeys/j-b-02-coating-refusal/tasks/TASK-J-B-02-01.req";
const TACK_FILE: &str = "annex/fchem-durability/examples/inputs/withdrawal.tack";
const TACK_PLAN: &str = "annex/fchem-durability/examples/inputs/tack-panel/panel.exposure";
const TACK_A_WET: &str = "annex/fchem-durability/examples/inputs/tack-panel/a-wet.tack";
const TACK_A_DRY: &str = "annex/fchem-durability/examples/inputs/tack-panel/a-dry.tack";
const TACK_B_WET: &str = "annex/fchem-durability/examples/inputs/tack-panel/b-wet.tack";

const RECIPE_FLAG: &[FileArg] = &[FileArg::After("--recipe", 1)];

/// Every verb this binary can run.
#[rustfmt::skip]
pub const VERBS: &[Verb] = &[
    Verb {
        path: &["formula", "parse"],
        usage: "fchem formula parse FORMULA",
        summary: "Read a formula and list its atoms and charge",
        example: &["CuSO4·5H2O"],
        class: ClaimClass::NoClaim,
        explicits: FORMULA,
        stamp: p::RECORD,
        schema: include_str!("../schemas/formula-parse.schema.json"),
        files: &[],
        stdin: false,
        shows: &[],
        run: c::formula_parse,
        residuals: None,
    },
    Verb {
        path: &["formula", "reaction"],
        usage: "fchem formula reaction COEFFICIENT FORMULA [COEFFICIENT FORMULA ...]",
        summary: "Check that signed coefficients conserve atoms and charge",
        example: &["-2", "H2", "-1", "O2", "2", "H2O"],
        class: ClaimClass::NoClaim,
        explicits: FORMULA,
        stamp: p::RECORD,
        schema: include_str!("../schemas/formula-reaction.schema.json"),
        files: &[],
        stdin: false,
        shows: &[],
        run: c::formula_reaction,
        residuals: Some(c::reaction_residuals),
    },
    Verb {
        path: &["formula", "balance"],
        usage: "fchem formula balance REACTANT ... --to PRODUCT ...",
        summary: "Find the unique whole-number coefficients of a reaction",
        example: &["C3H8", "O2", "--to", "CO2", "H2O"],
        class: ClaimClass::NoClaim,
        explicits: FORMULA,
        stamp: p::RECORD,
        schema: include_str!("../schemas/formula-balance.schema.json"),
        files: &[],
        stdin: false,
        shows: &[],
        run: c::formula_balance,
        residuals: Some(c::balance_residuals),
    },
    Verb {
        path: &["structure", "inspect"],
        usage: structure::USAGE,
        summary: "Formula, molar mass and reactive groups of a SMILES, with the numbers of the pure compound for a recipe",
        example: &["O=C=NCCCCCCN=C=O"],
        class: ClaimClass::NoClaim,
        explicits: STRUCTURE,
        stamp: p::RECIPE,
        schema: include_str!("../schemas/structure-inspect.schema.json"),
        files: &[],
        stdin: false,
        shows: &[
            "canonical_smiles",
            "formula",
            "charge",
            "molar_mass",
            "mass_basis",
            "groups[group, count, equivalent_mass, recipe_field, recipe_value, pattern]",
            "heavy_atoms",
            "separate_parts",
            "ring_sizes",
            "stereo_stated",
            "stereo_open",
        ],
        run: structure::inspect,
        residuals: None,
    },
    Verb {
        path: &["formulate", "pu"],
        usage: "fchem formulate pu --polyol NAME GRAMS OH_LO OH_HI ... --water GRAMS --nco LO HI --index INDEX",
        summary: "Isocyanate dose for a polyurethane recipe given on the command line",
        example: &[
            "--polyol", "diol", "70", "108", "116", "--polyol", "triol", "10", "320", "340",
            "--water", "0.06", "--nco", "21.5", "22.1", "--index", "105",
        ],
        class: ClaimClass::NoClaim,
        explicits: RECIPE,
        stamp: p::RECIPE,
        schema: include_str!("../schemas/formulate-pu.schema.json"),
        files: &[],
        stdin: false,
        shows: &[],
        run: c::formulate_pu,
        residuals: None,
    },
    Verb {
        path: &["formulate", "recipe"],
        usage: "fchem formulate recipe FILE|-",
        summary: "Compile a recipe file: how much of each ingredient, the balances and the index range it can reach",
        example: &[RECIPE_FILE],
        class: ClaimClass::NoClaim,
        explicits: RECIPE,
        stamp: p::RECIPE,
        schema: include_str!("../schemas/formulate-recipe.schema.json"),
        files: &[FileArg::At(0)],
        stdin: true,
        shows: &[
            "slots[name, commanded_amount.value, commanded_amount.unit, package, role, commanded_amount.mode]",
            "target_index",
            "achieved_index_nominal",
            "achieved_index_range",
            "balance_range.acid_convention",
            "balance_range.quantities",
            "bases",
        ],
        run: c::formulate_recipe,
        residuals: None,
    },
    Verb {
        path: &["formulate", "weighed"],
        usage: "fchem formulate weighed RECIPE RECORD [--check-command] [--check-co2] [options]",
        summary: "Check one weighed batch against its recipe",
        example: &[RECIPE_FILE, WEIGHING_FILE, "--check-command", "--check-co2"],
        class: ClaimClass::NoClaim,
        explicits: RECIPE,
        stamp: p::RECIPE,
        schema: include_str!("../schemas/formulate-weighed.schema.json"),
        files: &[
            FileArg::At(0),
            FileArg::At(1),
            FileArg::After("--replay-sample", 1),
            FileArg::After("--replay-point", 1),
        ],
        stdin: true,
        shows: &[],
        run: c::formulate_weighed,
        residuals: None,
    },
    Verb {
        path: &["compare", "index"],
        usage: compare::INDEX_USAGE,
        summary: "Whether one recipe always has the higher index, or which assay could tell",
        example: &[RECIPE_FILE, OTHER_RECIPE_FILE],
        class: ClaimClass::NoClaim,
        explicits: COMPARE,
        stamp: p::COMPARE_INDEX,
        schema: include_str!("../schemas/compare-index.schema.json"),
        files: TWO_FILES,
        stdin: false,
        shows: COMPARE_SHOWS,
        run: compare::index,
        residuals: None,
    },
    Verb {
        path: &["compare", "gel"],
        usage: compare::GEL_USAGE,
        summary: "Whether one recipe always gels at the higher conversion, or which assay could tell",
        example: &[
            RECIPE_FILE, OTHER_RECIPE_FILE, "--functionality", "polyester_diol=2", "--functionality", "triol=3",
            "--functionality", "hdi_trimer=3", "--water-network", "bifunctional-linker",
        ],
        class: ClaimClass::Estimated,
        explicits: COMPARE_GEL,
        stamp: p::COMPARE_GEL,
        schema: include_str!("../schemas/compare-gel.schema.json"),
        files: TWO_FILES,
        stdin: false,
        shows: GEL_SHOWS,
        run: compare::gel,
        residuals: None,
    },
    Verb {
        path: &["compare", "sol"],
        usage: compare::SOL_USAGE,
        summary: "Whether one recipe always leaves more uncured material, or which measurement could tell",
        example: &[
            RECIPE_FILE, OTHER_RECIPE_FILE, "--functionality", "polyester_diol=2", "--functionality", "triol=3",
            "--functionality", "hdi_trimer=3", "--conversion", "0.95,0.99", "--same-conversion",
            "--water-network", "bifunctional-linker",
        ],
        class: ClaimClass::Estimated,
        explicits: COMPARE_SOL,
        stamp: p::COMPARE_SOL,
        schema: include_str!("../schemas/compare-sol.schema.json"),
        files: TWO_FILES,
        stdin: false,
        shows: SOL_SHOWS,
        run: compare::sol,
        residuals: None,
    },
    Verb {
        path: &["compare", "latent"],
        usage: compare::LATENT_USAGE,
        summary: "Whether one capsule recipe always stores more heat per gram, or which input could tell",
        example: &[FOAM_FILE, PAD_FILE, "--core-heat", "mpcm=215,245", "--capsule-heat", "pcm=190,210"],
        class: ClaimClass::Estimated,
        explicits: COMPARE_LATENT,
        stamp: p::COMPARE_LATENT,
        schema: include_str!("../schemas/compare-latent.schema.json"),
        files: TWO_FILES,
        stdin: false,
        shows: COMPARE_SHOWS,
        run: compare::latent,
        residuals: None,
    },
    Verb {
        path: &["network"],
        usage: "fchem network --illustrative | fchem network [options] --bound-pu --recipe FILE ...",
        summary: "Gel point, sol fraction and strand statistics of an ideal network",
        example: &["--illustrative"],
        class: ClaimClass::Estimated,
        explicits: NETWORK,
        stamp: p::NETWORK,
        schema: include_str!("../schemas/network.schema.json"),
        files: RECIPE_FLAG,
        stdin: false,
        shows: &[
            "binding.conversion_a",
            "gel_point",
            "network.sol_fraction",
            "network.dangling_fraction",
            "network.effective_junction_mol",
            "network.effective_strand_mol",
            "network.phantom_effective_strand_mol",
            "densities",
            "plateau",
            "scission",
            "binding.populations",
            "network.species_sol",
        ],
        run: c::network,
        residuals: None,
    },
    Verb {
        path: &["network", "cure-tg"],
        usage: "fchem network cure-tg --uncured-tg-k ... --fully-cured-tg-k ... --lambda ... --validity ... --conversion ...",
        summary: "Glass transition at a declared conversion (DiBenedetto)",
        example: &[
            "--uncured-tg-k", "250", "250", "illustrative", "synthetic uncured value",
            "DSC midpoint", "synthetic phase",
            "--fully-cured-tg-k", "350", "350", "illustrative", "synthetic cured value",
            "DSC midpoint", "synthetic phase",
            "--lambda", "1/2", "1/2", "illustrative", "synthetic family parameter",
            "--validity", "single-phase-thermoset", "0", "1", "declared synthetic applicability",
            "--conversion", "1/2", "1/2", "illustrative", "declared conversion",
        ],
        class: ClaimClass::Estimated,
        explicits: NETWORK,
        stamp: p::CURE_TG,
        schema: include_str!("../schemas/network-cure-tg.schema.json"),
        files: &[],
        stdin: false,
        shows: &[],
        run: c::network_cure_tg,
        residuals: None,
    },
    Verb {
        path: &["meso", "thermal"],
        usage: "fchem meso thermal conductivity|properties|contact|cellular [options]",
        summary: "Composite conductivity bounds, effusivity and ideal contact temperature",
        example: &[
            "conductivity",
            "--phase1-k", "0.2", "0.2", "illustrative", "synthetic phase 1",
            "--phase2-k", "0.5", "0.5", "illustrative", "synthetic phase 2",
            "--phase2-volume-fraction", "0.3", "0.3", "illustrative", "synthetic volume fraction",
        ],
        class: ClaimClass::Estimated,
        explicits: MESO,
        stamp: p::THERMAL,
        schema: include_str!("../schemas/meso-thermal.schema.json"),
        files: &[],
        stdin: false,
        shows: &[],
        run: c::meso_thermal,
        residuals: None,
    },
    Verb {
        path: &["meso", "foam-thermal"],
        usage: "fchem meso foam-thermal --illustrative | fchem meso foam-thermal [options] --foam ...",
        summary: "Thermal properties and first contact of a foam bound to its recipe",
        example: &["--illustrative"],
        class: ClaimClass::Estimated,
        explicits: MESO,
        stamp: p::THERMAL,
        schema: include_str!("../schemas/meso-foam-thermal.schema.json"),
        files: RECIPE_FLAG,
        stdin: false,
        shows: &[
            "ideal_contact.diagnostic.contact",
            "ideal_contact.diagnostic.properties",
            // Only a refused ideal contact has these, and it has no diagnostic.
            "ideal_contact.code",
            "ideal_contact.reason",
            "ideal_contact.next_actions",
            "observed_contact",
            "selected_article",
            "implied_bulk_volume.quantity",
        ],
        run: c::meso_foam_thermal,
        residuals: None,
    },
    Verb {
        path: &["meso", "recharge"],
        usage: "fchem meso recharge --class ... --volume-rate ... --time-s ... [options]",
        summary: "How much of a capsule population refreezes at one temperature",
        example: &[
            "--class", "large", "1/2", "0.000005", "0.000005", "illustrative",
            "synthetic large class", "synthetic capsule state", "0",
            "--class", "small", "1/2", "0.000001", "0.000001", "illustrative",
            "synthetic small class", "synthetic capsule state", "0",
            "--reference-radius-m", "0.000005",
            "--rate-temperature-domain", "290", "300",
            "--rate-radius-domain", "0.000001", "0.000005",
            "--growth", "instantaneous",
            "--driving-temperature", "core",
            "--thermal-temperature-domain", "290", "300",
            "--thermal-hold-domain", "0", "30000",
            "--thermal-limits", "0.01", "0.01", "illustrative thermal regime",
            "--volume-rate", "1/60", "1/60", "illustrative", "synthetic rate",
            "--surface-rate", "0", "0", "illustrative", "synthetic zero",
            "--nucleant-rate", "0", "0", "illustrative", "synthetic zero",
            "--feedback-ratio", "0", "0.01", "illustrative", "synthetic ratio",
            "--relaxation-ratio", "0", "0.01", "illustrative", "synthetic ratio",
            "--temperature-k", "295", "295", "illustrative", "synthetic hold",
            "--time-s", "600", "600", "illustrative", "synthetic hold",
        ],
        class: ClaimClass::Estimated,
        explicits: MESO,
        stamp: p::RECHARGE,
        schema: include_str!("../schemas/meso-recharge.schema.json"),
        files: &[],
        stdin: false,
        shows: &[
            "recovered_latent_fraction",
            "uncrystallized_latent_fraction",
            "never_nucleated_latent_fraction",
            "inputs.temperature",
            "inputs.hold",
            "heterogeneity",
            "physical_recharge_claim",
        ],
        run: c::meso_recharge,
        residuals: None,
    },
    Verb {
        path: &["meso", "recharge-history"],
        usage: "fchem meso recharge-history [--stage ...] [options]",
        summary: "Refreezing of a synthetic two-size population through a temperature history",
        example: &[],
        class: ClaimClass::Estimated,
        explicits: MESO,
        stamp: p::RECHARGE,
        schema: include_str!("../schemas/meso-recharge-history.schema.json"),
        files: &[],
        stdin: false,
        shows: &[
            "final",
            "initial_latent_capacity",
            "heterogeneity",
            "physical_recharge_claim",
        ],
        run: c::meso_recharge_history,
        residuals: None,
    },
    Verb {
        path: &["meso", "foam-recharge"],
        usage: "fchem meso foam-recharge --illustrative | fchem meso foam-recharge [options] --foam ... | ... --weighed-article RECIPE RECORD",
        summary: "Melting capacity a foam recovers between uses, from its recipe",
        example: &["--illustrative", "--time", "600"],
        class: ClaimClass::Estimated,
        explicits: MESO,
        stamp: p::RECHARGE,
        schema: include_str!("../schemas/meso-foam-recharge.schema.json"),
        files: &[
            FileArg::After("--recipe", 1),
            FileArg::After("--weighed-article", 1),
            FileArg::After("--weighed-article", 2),
        ],
        stdin: false,
        shows: &[
            "available_melting_per_final_g",
            "available_melting_total",
            "unrecharged_melting_per_final_g",
            "unrecharged_melting_total",
            "recovered_latent_fraction",
            "inventory",
            "temperature",
            "hold",
            "physical_recharge_claim",
        ],
        run: c::meso_foam_recharge,
        residuals: None,
    },
    Verb {
        path: &["meso", "phase-stability"],
        usage: "fchem meso phase-stability --segments N1 N2 [N3] --chi CHI12 [CHI13 CHI23] --feed PHI1 PHI2 [PHI3] --source TEXT [--max-boxes COUNT]",
        summary: "Whether a blend stays one phase, or which phases two components form (Flory-Huggins)",
        example: &[
            "--segments", "100", "100", "--chi", "0.05", "--feed", "1/2", "1/2",
            "--source", "synthetic symmetric blend",
        ],
        class: ClaimClass::Estimated,
        explicits: MESO,
        stamp: p::PHASE,
        schema: include_str!("../schemas/meso-phase-stability.schema.json"),
        files: &[],
        stdin: false,
        shows: &[],
        run: c::meso_phase_stability,
        residuals: None,
    },
    Verb {
        path: &["migrate", "ledger"],
        usage: "fchem migrate ledger --input FILE|-",
        summary: "Book declared reactions and transfers of migrants, with exact balances",
        example: &["--input", LEDGER_FILE],
        class: ClaimClass::Estimated,
        explicits: MIGRATE,
        stamp: p::MIGRATE_LEDGER,
        schema: include_str!("../schemas/migrate-ledger.schema.json"),
        files: &[FileArg::After("--input", 1)],
        stdin: true,
        shows: &[
            "records.last.payload.balances",
            "records.last.payload.species_balance_closed",
            "records.last.payload.element_and_charge_closed",
            "records.last.payload.reaction_structure",
        ],
        run: c::migrate_ledger,
        residuals: None,
    },
    Verb {
        path: &["migrate", "film"],
        usage: "fchem migrate film --ledger FILE --transport FILE",
        summary: "Carry a booked inventory through a film into its surroundings",
        example: &["--ledger", LEDGER_FILE, "--transport", TRANSPORT_FILE],
        class: ClaimClass::Estimated,
        explicits: MIGRATE,
        stamp: p::MIGRATE,
        schema: include_str!("../schemas/migrate-film.schema.json"),
        files: &[FileArg::After("--ledger", 1), FileArg::After("--transport", 1)],
        stdin: false,
        shows: &[
            // One exposure ends with a film record. A history ends with a history record, and the film record comes before it.
            "records.last.payload.duration_s",
            "records.last.payload.elapsed_s",
            "records.last.payload.species[id, selected_d_m2_s, top.kind, top.reservoir, active_top.kind, bulk_mol, substrate_mol, top_mol, wiped_by_face_mol, retired_by_face_mol]",
            "records.last.payload.retained",
            "records.last-1.payload.retained",
            "records.last.payload.numerical_species_balance",
        ],
        run: c::migrate_film,
        residuals: None,
    },
    Verb {
        path: &["screen", "melting"],
        usage: screen::USAGE,
        summary: "Melting temperature of a straight chain from one or two measured neighbours",
        // Round illustrative temperatures, not cited measurements.
        example: &["acid:14", "--reference", "acid:12=317", "--reference", "acid:16=336"],
        class: ClaimClass::Estimated,
        explicits: MELTING,
        stamp: p::MELTING,
        schema: include_str!("../schemas/screen-melting.schema.json"),
        files: &[],
        stdin: false,
        shows: &[
            "tm_K",
            "if_references_are_off",
            "method",
            "exploratory",
            "references",
            "worst_past_error_K",
            "past_errors",
        ],
        run: screen::melting,
        residuals: None,
    },
    Verb {
        path: &["decide", "touch", "contact"],
        usage: decide::CONTACT_USAGE,
        summary: "Whether a rival foam takes up more heat on touch than the reference foam",
        example: &["26.19", "113.4", "--errors", "0.20", "2"],
        class: ClaimClass::Estimated,
        explicits: TOUCH,
        stamp: p::TOUCH_CONTACT,
        schema: include_str!("../schemas/decide-touch-contact.schema.json"),
        files: &[],
        stdin: false,
        shows: TOUCH_SHOWS,
        run: decide::contact,
        residuals: None,
    },
    Verb {
        path: &["decide", "touch", "recharge"],
        usage: decide::RECHARGE_USAGE,
        summary: "Whether a foam gives back enough of its fusion heat overnight",
        example: &["27.10", "100", "--errors", "0", "0", "--supercooling", "4", "--supercooling-error", "0.10"],
        class: ClaimClass::Estimated,
        explicits: TOUCH,
        stamp: p::TOUCH_RECHARGE,
        schema: include_str!("../schemas/decide-touch-recharge.schema.json"),
        files: &[],
        stdin: false,
        shows: TOUCH_SHOWS,
        run: decide::recharge,
        residuals: None,
    },
    Verb {
        path: &["decide", "touch", "joint"],
        usage: duty::USAGE,
        summary: "Whether one foam meets contact and recharge together, or what to measure first",
        example: &[DUTY_FILE],
        class: ClaimClass::Estimated,
        explicits: TOUCH_JOINT,
        stamp: p::TOUCH_JOINT,
        schema: include_str!("../schemas/decide-touch-joint.schema.json"),
        files: &[FileArg::At(0), FileArg::After("--screen", 1)],
        stdin: true,
        shows: &[
            "requirement",
            "verdict",
            "product_verdict",
            "product_verdict_because",
            "next",
            "needs[what, about, why, measure]",
            "margins[alternative, duty, verdict, at_center, center, lo, hi, units]",
            "duties[duty, asks, seconds, starts, counts, target, target_source]",
            "alternatives[alternative, verdict, source]",
            "settled_by[alternative, by, together]",
            "not_told_apart",
            "inputs[alternative, role, lot, property, basis, value, half_width, unit, from]",
            "lots[role, lot, material, structure, label]",
        ],
        run: duty::joint,
        residuals: None,
    },
    Verb {
        path: &["durability", "screen"],
        usage: "fchem durability screen REQUIREMENT|- [--plan PLAN]",
        summary: "Whether a durability question can be answered, and what to measure if not",
        example: &[REQUIREMENT_FILE],
        class: ClaimClass::NoClaim,
        explicits: SCREEN,
        stamp: p::RECORD,
        schema: include_str!("../schemas/durability-screen.schema.json"),
        files: &[FileArg::At(0), FileArg::After("--plan", 1)],
        stdin: true,
        shows: &[],
        run: durability::screen,
        residuals: None,
    },
    Verb {
        path: &["tack", "trace"],
        usage: tack::TRACE_USAGE,
        summary: "Peak stress and work of one probe-tack pull-off, from its force curve",
        example: &[TACK_FILE],
        class: ClaimClass::NoClaim,
        explicits: TACK_TRACE,
        stamp: p::TACK,
        schema: include_str!("../schemas/tack-trace.schema.json"),
        files: &[FileArg::At(0)],
        stdin: true,
        shows: &[
            "observable",
            "max_stress",
            "work",
            "with_calibration.max_stress",
            "with_calibration.work",
            "with_calibration.source",
            "origin",
            "specimen",
            "checkpoint",
            "failure_mode",
            "residue",
            "product_verdict",
            "product_verdict_because",
        ],
        run: tack::trace,
        residuals: None,
    },
    Verb {
        path: &["tack", "panel"],
        usage: tack::PANEL_USAGE,
        summary: "How many inspected specimens were above a tack limit, and which visit leaves it open",
        example: &[TACK_PLAN, TACK_A_WET, TACK_A_DRY, TACK_B_WET],
        class: ClaimClass::NoClaim,
        explicits: TACK_PANEL,
        stamp: p::TACK,
        schema: include_str!("../schemas/tack-panel.schema.json"),
        files: &[FileArg::At(0), FileArg::From(1)],
        stdin: true,
        shows: &[
            "question",
            "event_means",
            "above",
            "planned_specimens",
            "share",
            "next",
            "limit.value",
            "limit.rule",
            "limit.source",
            "horizon_s",
            "specimens[specimen, event]",
            "visits[specimen, checkpoint, time_s, counts, state, lo, hi, unit, missing_because]",
            "open[specimen, checkpoint, state, if_clear, if_above]",
            "origin",
            "product_verdict",
            "product_verdict_because",
        ],
        run: tack::panel,
        residuals: None,
    },
    Verb {
        path: &["pack", "inspect"],
        usage: "fchem pack inspect PACK_ID [--root DIR]",
        summary: "One data pack: licence, sources and digests",
        example: &["fchem-pcm-ma11101896"],
        class: ClaimClass::NoClaim,
        explicits: CORPUS,
        stamp: p::PACK,
        schema: include_str!("../schemas/pack-inspect.schema.json"),
        files: &[],
        stdin: false,
        shows: &[],
        run: pack::inspect,
        residuals: None,
    },
    Verb {
        path: &["pack", "verify"],
        usage: "fchem pack verify [--root DIR]",
        summary: "Check every data pack against its seal and the no-laundering rules",
        example: &[],
        class: ClaimClass::NoClaim,
        explicits: CORPUS,
        stamp: p::PACK,
        schema: include_str!("../schemas/pack-verify.schema.json"),
        files: &[],
        stdin: false,
        shows: &[],
        run: pack::verify,
        residuals: None,
    },
    Verb {
        path: &["pack", "rights"],
        usage: "fchem pack rights ARTEFACT [--date YYYY-MM-DD] [--root DIR]",
        summary: "What an artefact may be used for",
        example: &["fchem-pcm-ma11101896"],
        class: ClaimClass::NoClaim,
        explicits: CORPUS,
        stamp: p::PACK,
        schema: include_str!("../schemas/pack-rights.schema.json"),
        files: &[],
        stdin: false,
        shows: &[],
        run: pack::rights,
        residuals: None,
    },
    Verb {
        path: &["catalog", "query"],
        usage: catalog::USAGE,
        summary: "Measured values from the sealed packs, with sample, spread, method and article",
        example: &["--property", "thermal_conductivity"],
        class: ClaimClass::NoClaim,
        explicits: CATALOG,
        stamp: p::PACK,
        schema: include_str!("../schemas/catalog-query.schema.json"),
        files: &[],
        stdin: false,
        shows: &["values", "properties", "measurements", "sources"],
        run: catalog::query,
        residuals: None,
    },
    Verb {
        path: &["score"],
        usage: score::USAGE,
        summary: "How well a sealed forecast and its null forecasts fit observations that arrived later",
        example: &[
            "annex/fchem-cli/examples/inputs/score/forecasts/synthetic__bulk-density__model.json",
            "annex/fchem-cli/examples/inputs/score/observations.toml",
            "annex/fchem-cli/examples/inputs/score/SEAL.toml",
        ],
        class: ClaimClass::Estimated,
        explicits: SCORE,
        stamp: p::SCORE,
        schema: include_str!("../schemas/score.schema.json"),
        files: &[FileArg::At(0), FileArg::At(1), FileArg::At(2)],
        stdin: false,
        shows: &[
            "label",
            "entry_id",
            "scores[arm, interval_90.mean, interval_90.inside, rule, mean]",
            "lowest_interval_90",
            "unit",
            "observations",
            "exposure",
            "horizon",
            "seal",
        ],
        run: score::score,
        residuals: None,
    },
    Verb {
        path: &["journey", "run"],
        usage: journey::USAGE,
        summary: "Run one maintained journey from recipe to refusal, and say how each stage ended",
        example: &["J0-touch", "--profile", "known-answer"],
        class: ClaimClass::NoClaim,
        explicits: JOURNEY,
        stamp: p::JOURNEY,
        schema: include_str!("../schemas/journey-run.schema.json"),
        files: &[],
        stdin: false,
        shows: &["journey", "profile", "verdict", "summary", "receipt.properties"],
        run: journey::run,
        residuals: None,
    },
    Verb {
        path: &["explain"],
        usage: "fchem explain CODE|RECEIPT.json",
        summary: "What a refusal code means, or why a saved result was refused",
        example: &["FCHEM-DUR-SERVICE-LIFE"],
        class: ClaimClass::NoClaim,
        explicits: CATALOGUE,
        stamp: p::RECORD,
        schema: include_str!("../schemas/explain.schema.json"),
        files: &[FileArg::Receipt(0)],
        stdin: false,
        shows: &[],
        run: explain::explain,
        residuals: None,
    },
    Verb {
        path: &["replay"],
        usage: replay::USAGE,
        summary: "Run the command of a saved result again, and say whether the answer is the same",
        example: &[SAVED_RESULT],
        class: ClaimClass::NoClaim,
        explicits: REPLAY,
        stamp: p::RECORD,
        schema: include_str!("../schemas/replay.schema.json"),
        files: &[FileArg::At(0)],
        stdin: false,
        shows: &[],
        run: replay::replay,
        residuals: None,
    },
];

/// A verb the v1 contract lists that nothing staged can serve.
pub struct NotStaged {
    pub name: &'static str,
    /// The work item that delivers it.
    pub bead: &'static str,
    pub instead: &'static str,
}

const fn later(name: &'static str, bead: &'static str, instead: &'static str) -> NotStaged {
    NotStaged {
        name,
        bead,
        instead,
    }
}

const THERMOCHEM: &str = "Until then, run the r003-lab binary in probes/r003-thermochem.";

pub const NOT_STAGED: &[NotStaged] = &[
    later("sim", "FW-51.05", "It needs the FrankenSim worker."),
    later("optimize", "FW-51.05", "It needs the FrankenSim worker."),
    later("equilibrate", "FW-52.08", THERMOCHEM),
    later("reactor", "FW-52.08", THERMOCHEM),
    later("flash", "FW-52.08", THERMOCHEM),
    later("mix", "FW-52.08", THERMOCHEM),
    later("cure", "FW-52.08", THERMOCHEM),
    later(
        "abinitio",
        "BD-108",
        "Until then, run the r004-abinitio binary in probes/r004-abinitio.",
    ),
    later(
        "design-experiment",
        "FW-53",
        "`fchem durability screen` gives the measurement plan for a refused durability question.",
    ),
];
