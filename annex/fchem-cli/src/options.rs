//! What the arguments and options of a verb mean, for `fchem VERB --help`.
//!
//! Most wrapped commands print a help record of their own. This table holds what those records leave out. The test
//! `every_option_of_a_verb_is_explained` compares it with the usage line and the example of every verb.

const ILLUSTRATIVE: &str = "--illustrative (use a built-in example instead of a recipe. illustrative_help lists the options that go with it)";
const PRODUCT: &str = "--product (ask whether the product is good enough; refused as long as the owner has set no limit)";
const PAIR_UNITS: &str = "For either feed, attach g/mol below 1 g/mol and J/g above 3000 J/g. Check the scale first. For example, 0.1 kg/mol is 100 g/mol and 200000 J/kg is 200 J/g.";
const TWO_RECIPES: &str = "A.toml B.toml (required; two recipe files that state their amounts in the same way, such as both in grams)";
const SHARED: &str = "--shared SLOT or --shared SLOT_A=SLOT_B (repeatable; this ingredient is one lot in both recipes. Without it, every ingredient counts as separate lots)";
const FUNCTIONALITY: &str = "--functionality [A:|B:]SLOT=F (required for every ingredient that reacts, except water; groups per molecule, 1 to 64. A: or B: names one of the recipes)";
const WATER_NETWORK: &str = "--water-network bifunctional-linker (required when a recipe has water; each water molecule joins two groups)";
const PACK_ROOT: &str = "--root DIR (folder that holds data/chemdb; default: the current folder)";
const RIGHTS_ROOT: &str =
    "--root DIR (folder that holds data/chemdb and data/chemreg; default: the current folder)";
const FOAM_MODEL: &str = "The model is one assumed foam with 10 % by mass of phase-change material: docs/delivery/FW-73/scenario.toml";

/// The arguments and options of the verb at `path` that its own help leaves out.
pub(crate) fn explained(path: &[&str]) -> &'static [&'static str] {
    match path {
        ["formula", "parse"] => &[
            "FORMULA (required; one chemical formula, such as 'CuSO4·5H2O'. In a shell it needs quotes when it has brackets)",
        ],
        ["formula", "reaction"] => &[
            "COEFFICIENT FORMULA (required, once for every substance; the coefficient is negative for what is used up and positive for what forms)",
        ],
        ["formula", "balance"] => &[
            "REACTANT (required, one or more; formulas of what is used up)",
            "--to PRODUCT (required, then one or more; formulas of what forms)",
        ],
        ["structure", "inspect"] => &[
            "SMILES (required; one structure, in quotes)",
            "--count SMARTS (repeatable; also count the places that match this pattern)",
        ],
        ["polymer", "inspect"] => &[
            "bigsmiles (one object with both terminals, as in '{[][$]CC[$][]}'. Use single quotes to protect $ and brackets)",
            "psmiles (one repeat unit such as '*CCO*'. The two * sites are read head to tail)",
            "TEXT (required after the notation, one quoted string up to 256 KiB. Use polymer mwd for a GPC trace)",
        ],
        ["polymer", "uptake"] => &[
            "FILE (required first. A water-vapour-step v1 film record with time in s and corrected mass ranges in mg. Use - for standard input)",
            "Give temperature_k in kelvin. For 25 °C enter 298.15. Below 200 K, attach K to confirm, for example 25K.",
            "--fit (optional. Bound a constant mutual diffusivity over the whole record. State the film model and an independent equilibrium mass range in FILE)",
            "Without --fit, report the mass changes and check the rate limit in every late interval. See docs/implementation/FILM_UPTAKE.md.",
        ],
        ["polymer", "solution"] => &[
            "FILE (required first. Use the polymer mwd format. Line 1 gives number or weight and an optional slice unit (g/mol by default, kDa or kg/mol). Name the calibration on line 2. Use - for standard input)",
            "--segment-g-mol MASS (required. Grams per mole of polymer sites at the reference volume used for chi)",
            "--solvent-segments N (required. Solvent molecular volume in the same reference sites)",
            "--polymer-volume PHI (required. Polymer fraction by volume, greater than zero and less than one)",
            "--chi LOW[..HIGH] (required. One common dimensionless solvent interaction or a closed range such as 0.5..0.7)",
            "--locate-limit WIDTH (optional with LOW < HIGH. Bracket the first global loss of stability to this positive absolute chi width. The lower end must be stable and the upper end must split)",
            "--phases (optional with one chi. On a split, find the equilibrium volumes and where each chain length goes)",
            "--source TEXT (required. State the conditions and where the segment sizes and chi come from)",
            "Compare verdict with fixed_shape to see whether the chains have to redistribute. The trial shows one way to lower the energy. Use --phases for final amounts.",
        ],
        ["formulate", "weighed"] => &[
            "RECIPE RECORD (required; the recipe, then the record of what was weighed. One of them can be -, for standard input)",
        ],
        ["compare", "index"] => &[TWO_RECIPES, SHARED],
        ["compare", "gel"] => &[TWO_RECIPES, FUNCTIONALITY, WATER_NETWORK, SHARED],
        ["compare", "sol"] => &[
            TWO_RECIPES,
            FUNCTIONALITY,
            "--conversion [A:|B:]LO,HI (required for both recipes; how much of the groups that run out first has reacted, as fractions. A: or B: names one of the recipes)",
            "--same-conversion (both batches have reacted to the same extent; give --conversion once, without A: or B:)",
            WATER_NETWORK,
            SHARED,
        ],
        ["compare", "latent"] => &[
            "A.toml B.toml (required; two recipe files, each with a capsule ingredient. The heat is per gram of everything dosed)",
            "--capsule-heat [A:|B:]SLOT=LO,HI (heat of melting in J per gram of capsules, from a DSC scan. Every capsule ingredient needs this or --core-heat)",
            "--core-heat [A:|B:]SLOT=LO,HI (heat of melting in J per gram of core; the recipe then has to state core_mass_fraction)",
            SHARED,
        ],
        ["network"] | ["meso", "foam-thermal" | "foam-recharge"] => &[ILLUSTRATIVE],
        ["network", "formed"] => &[
            "RECIPE (required first. One PU recipe in TOML or - for standard input. Uses the commanded dose)",
            "--functionality SLOT=F (required once per reacting grade. Give 1 to 64 groups per molecule)",
            WATER_NETWORK,
            "--conversion LO,HI (required. Fraction of the limiting groups that reacted, above 0 and at most 1. Repeat a known exact value)",
            "--sol-max FRACTION (optional. Maximum soluble mass divided by reactive precursor mass, from 0 to 1. Omit for bounds only)",
            "--locate-conversion (optional with --sol-max. Find parts of LO,HI where all batches fail or all meet both conditions)",
        ],
        ["meso", "melt-window"] => &[
            "--first NAME G_MOL MELT_K J_G (required, one name, molar mass in g/mol, pure melting temperature in K and heat of fusion in J/g)",
            "--second NAME G_MOL MELT_K J_G (required, the same four values for a second pure component with a different name)",
            "--first-share LOW HIGH (required, mass fraction of the first in the sum of both feeds, between 0 and 1. Repeat one value for a fixed recipe)",
            "--kelvin COLD HOT (required, increasing heating endpoints in K, away from coexistence)",
            "--source TEXT (required, where the pure properties came from. Say so if they are invented)",
            "For any melting point or endpoint below 200 K, attach K to each number, for example 20K. Convert °C by adding 273.15.",
            PAIR_UNITS,
            "Gain is pooled minus separate per gram of both feeds. A positive value favors mixing for this heating window alone. Cooling and recharge need separate evidence.",
        ],
        ["meso", "melt-recipes"] => &[
            "--first NAME G_MOL MELT_K J_G (required, one name, molar mass in g/mol, pure melting temperature in K and heat of fusion in J/g)",
            "--second NAME G_MOL MELT_K J_G (required, the same four values for a second pure component with a different name)",
            "--batch-g G (required. Nominal combined mass in grams)",
            "--step-g G (required. One scale step in grams. The batch must be exactly 1 to 1000000000 steps)",
            "--error-g G (required. Each weighing may independently miss by this many grams in either direction. Use zero for a point scenario)",
            "--window COLD_K HOT_K MIN_J_G (required 1 to 8 times. Each heating starts in equilibrium. Meet at least this many J/g of actual combined feeds in every window. Attach J/g to each minimum above 3000 J/g)",
            "--source TEXT (required. Identify the pure properties, scale assumptions and targets. Say so if invented)",
            "For any melting point or window endpoint below 200 K, attach K to each number, for example 20K. Convert °C by adding 273.15.",
            PAIR_UNITS,
            "Low and high are inclusive step counts for the first feed. Weigh the second at the remaining steps. Use meso melt-window to check one example. No contact or recharge prediction.",
        ],
        ["meso", "phase-stability"] => &[
            "--segments N1 N2 [N3] (required; chain segments of every component. A range is LO..HI, such as 90..110, and the verdict then holds for all of it)",
            "--chi CHI12 [CHI13 CHI23] (required; interaction parameter of every pair, also as LO..HI)",
            "--feed PHI1 PHI2 [PHI3] (required; volume fractions of the blend, which add up to exactly 1, such as 1/3 2/3)",
            "--source TEXT (required; where the segments and interaction parameters come from)",
            "--max-boxes COUNT (when to give up the search; 1 to 8192, default 8192)",
        ],
        ["meso", "touch"] => &[
            "--thickness-mm MM (required; thickness of the foam under the weight on it, 0.5 to 1000)",
            "--conductivity W_MK (required; thermal conductivity under that weight in W/(m K), 0.001 to 10. Most foams have 0.03 to 0.06)",
            "--density KG_M3 (required; density of the whole foam with its phase-change material under that weight, in kg/m3, 5 to 25000. A foam pressed to half its thickness is twice as dense)",
            "--heat-capacity J_GK (required; heat capacity of the whole foam in J/(g K), without the heat of fusion, 0.05 to 15)",
            "--pcm-share SHARE (mass of the phase-change material per mass of foam, up to 1. Count whole capsules if the heat of fusion is per gram of capsules. With --ideal-pair count active core alone. Omit for a bare foam or a whole-foam scan)",
            "--melting ONSET_C END_C (where the material starts and ends to melt on heating, in degC, -100 to 100. Its heat of fusion is spread evenly between the two)",
            "--fusion-heat J_G (heat of fusion in J per gram of phase-change material, not of foam, up to 3000)",
            "--ideal-pair FIRST_SHARE (compare one ideal liquid with separate pure cores at fixed first mass fraction in the core, 0 to 1. Use --pcm-share, --first and --second in place of --melting and --fusion-heat)",
            "--first NAME G_MOL MELT_K J_G (first core material, molar mass in g/mol, pure melting point in kelvin and heat per gram of this material)",
            "--second NAME G_MOL MELT_K J_G (second core material in the same units. Use different names. Keep --start and --skin in degC)",
            "With --ideal-pair, attach K to each pure melting point below 200 K, for example 20K. Only the melting points take this suffix.",
            PAIR_UNITS,
            "--instantaneous-scan FILE|- (use one complete heating scan from a durability retention record in place of the three melting options. The excess heat follows the programmed curve without delay. Use - for standard input)",
            "--cycle N (required with a scan. Use the index N from [scans.N]. The reference has index 0)",
            "--scan-gain G (required with a scan. Select one correction_gain in the recorded range, true power divided by indicated power)",
            "--scan-mass-mg MG (required with a scan. Net mass in mg at this visit, at least 0.01. Use original_mass_mg at cycle zero and remaining_mass_mg when recorded. An unweighed return uses your mass as an assumption)",
            "--start START_C (required; temperature of the whole foam before the touch, in degC, from -100 to just below the skin)",
            "--skin SKIN_C (required; temperature of the skin during the contact, in degC, up to 50)",
            "--resistance M2K_W (required; thermal resistance between skin and foam in m2 K/W, such as that of a cover, 0 to 2. 0 is perfect contact, 1 tog is 0.1)",
            "--source TEXT (required; where the values come from)",
            "--seconds SECONDS... (up to 12 lengths of the contact, each 0.1 to 604800; default 60 1800 28800)",
        ],
        ["screen", "liquidus"] => &[
            "FILE (a liquidus JSON request. Use - for standard input. For mole portions, limits and target in K see annex/fchem-cli/examples/inputs/four-solids.json or level-mixture.json for cell spectra. For two molecules only, liquid_interaction_J_mol adds a constant W range for excess Gibbs energy W x(1-x), as in regular-liquid.json)",
            "--origin computed|measured|calibrated|synthetic (required. Declare where the phase functions came from)",
            "--source TEXT (required. Identify the data and any shared assumptions or calibration)",
            "--fractions (also bound the liquid mole fraction and each ingredient's liquid and solid amounts in the chosen recipe at the target)",
            "--heat-from START_K (compare the enthalpy rise of this charge pooled or kept separate, in J per mol of feed, up to target_K. Include the K suffix, for example --heat-from 210K)",
            "--batch-g GRAMS (weigh the selected mole recipe using the formula of each molecule. With --heat-from, also report heat per gram of feed)",
            "--solidus (also find the first melting temperature, composition of the first liquid, maximum fraction liquid at that temperature and span to last melt for the chosen recipe. Requires a cold endpoint below first melt)",
        ],
        ["screen", "fusion"] => &[
            "FILE (a melting JSON request. Use - for standard input. See annex/fchem-cli/examples/inputs/two-solids.json for molar energies in J/mol or levels.json for cell energies in eV, volumes in Å³ and degeneracies. Give pressure in Pa and temperatures in K)",
            "--origin computed|measured|calibrated|synthetic (required. How the phase functions were obtained. Synthetic means invented)",
            "--source TEXT (required. Identify the common reference and the source of the phase data)",
        ],
        ["screen", "virial"] => &[
            "SMILES (required. Neutral unlabelled N#N or [H][H] with a computed pair surface)",
            "--kelvin T (required. Plain decimal from 20 for nitrogen or 8 for hydrogen, up to 5000. These are numerical limits only)",
        ],
        ["screen", "melting"] => &[
            "STRUCTURE (required; acid, alcohol or alkane with its number of carbons, such as acid:14, or its SMILES)",
            "--reference STRUCTURE=KELVIN (required, repeatable; measured melting point of a neighbour. One or two are used as given, from more the rule picks two)",
            "--exploratory (also estimate alkanes, and alcohols with an odd number of carbons. Both are refused otherwise)",
        ],
        ["decide", "touch", "contact"] => &[
            "MELTING_C FUSION_J_G (required; the middle of the melting range of the rival foam in degC, and its heat of fusion in J per gram of phase-change material, not of foam)",
            "--errors K J_G (required; error of that temperature in K, then of that heat of fusion in J/g, each as a half-width. 0 asks what would hold if the value were exact)",
            "--reference-errors K J_G (the same two errors for the reference foam. Without it, the values of the reference count as exact)",
            "--seconds 60|1800|28800 (how long the contact lasts; default 1800)",
            FOAM_MODEL,
            "`fchem meso touch` calculates the heat that a foam of your own takes up in one contact",
        ],
        ["decide", "touch", "recharge"] => &[
            "MELTING_C FUSION_J_G (required; the middle of the melting range of the foam in degC, and its heat of fusion in J per gram of phase-change material, not of foam)",
            "--errors K J_G (required; error of that temperature in K, then of that heat of fusion in J/g, each as a half-width. 0 asks what would hold if the value were exact)",
            "--supercooling K (required; how far below its melting point the foam freezes)",
            "--supercooling-error K (required; the error of that supercooling)",
            "--threshold 0.8|0.9|0.95 (share of the heat of fusion that has to come back in 28800 s at rest; default 0.9)",
            FOAM_MODEL,
        ],
        ["decide", "touch", "joint"] => &[
            "RECORD.toml (the lots, the evidence and the duties; - reads it from standard input. Without a record, --screen alone lists what is still to be measured)",
            "--screen RESULT.json (a saved answer of fchem screen melting)",
            PRODUCT,
        ],
        ["durability", "screen"] => &[
            "REQUIREMENT (required; file with the property, its limit and what it asks about time. This help shows the layout; - reads it from standard input)",
            "--plan PLAN (your own measurement plan. Only probe tack defaults to the built-in data/journeys/j-b-02-coating-refusal/protocols.toml)",
            "--kelvin (confirms that tests below 200 K were that cold. Without it, a question that only they clear is refused, since they could be in °C)",
        ],
        ["durability", "crossing"] => &[
            "FILE (required; the parts, their inspections and the share that had failed. This help shows the layout; - reads it from standard input)",
        ],
        ["durability", "retention"] => &[
            "FILE (required. One whole composite coupon with a reference melting scan and later scans. Use - for standard input. Every heat per gram uses the original mass)",
            "--through-k TEMPERATURE (also integrate each heating signal up to this programmed temperature in K within window_k. The fraction of each scan and the fraction of the initial full heat have different denominators)",
            "--between-k LOW HIGH (integrate between two increasing temperatures in K. Both omitted tails are outside the band. Choose this or --through-k)",
            "--offset-k MIN MAX (after --between-k, add one unknown correction in K to all programmed temperatures. Subtract that correction from LOW and HIGH to locate both on every scan inside window_k. Report heat and signed change with the offsets giving their extrema)",
        ],
        ["tack", "trace"] => &[
            "TRACE (required; force and position of one pull-off. This help shows the layout; - reads it from standard input)",
            PRODUCT,
        ],
        ["tack", "panel"] => &[
            "SCHEDULE (required, first; the specimens, the inspections and the limit. This help shows the layout)",
            "TRACE (required, one file for every pull-off in the schedule)",
            "--shared-force-gain (use one common force calibration across two inspections)",
            PRODUCT,
        ],
        ["pack", "inspect"] => &[
            "PACK_ID (required; fchem pack verify lists them)",
            PACK_ROOT,
        ],
        ["pack", "verify"] => &[RIGHTS_ROOT],
        ["pack", "rights"] => &[
            "ARTEFACT (required; the files in data/chemreg/rights have the names of the artefacts)",
            "--date YYYY-MM-DD (the day to judge the rights on. Without it, permissions that can expire count as denied)",
            RIGHTS_ROOT,
        ],
        ["catalog", "query"] => &[
            "--pack ID (only the measurements of this pack; fchem pack verify lists them)",
            "--property TEXT (only properties with this text in their name, in small or capital letters. The answer then lists the single measurements too)",
            RIGHTS_ROOT,
        ],
        ["score"] => &[
            "FORECAST.json (required; the sealed forecast)",
            "OBSERVATIONS.toml (required; what was measured after the seal)",
            "SEAL.toml (required; the seal that covers the forecast)",
        ],
        ["journey", "run"] => &[
            "ID (required; a name from data/journeys/INDEX.toml, such as J0-touch)",
            "--profile NAME (required for a journey that has profiles; the refusal without it names them)",
            "--root DIR (a copy of this repository; default: the current folder)",
        ],
        ["explain"] => &[
            "CODE (a refusal code, such as FCHEM-DUR-SERVICE-LIFE)",
            "RECEIPT.json (instead of a code: a saved answer or refusal of fchem)",
        ],
        ["replay"] => &[
            "RESULT.json (required; a saved answer of fchem. Its command runs again, and the two answers are compared)",
        ],
        _ => &[],
    }
}
