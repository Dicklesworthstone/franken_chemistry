//! Dev-only OpenFF Sage all-atom force-field fixture loader and `INV-RUNG-15` licence admission
//! gate (`BD-188.03`; §17.1 `ForceFieldRef`; §17.2; `OPEN-OWN-13(a)`).
//!
//! Under §17.2 and `OPEN-OWN-13(a)`, OpenFF Sage (CC-BY-4.0 per B7) is the shippable alternative
//! force-field family, still flagged strictly `dev_only = true` inside the off-graph probe
//! `probes/w7-md-pilot/`. It never packs into `fchem-packs`, never ships, produces `"verification
//! only"` receipts exclusively (`colour = None`, `grants = []`, `feeds_slot = false`), and
//! refuses `FCHEM-RUNG-LICENCE` on any non-dev / shipped path (`INV-RUNG-15`).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::Path;

use crate::b3;
use crate::bonded::{
    AllAtomState, AllAtomSystem, AllAtomTopology, AngleTerm, AtomType, BondTerm, BondedError,
    BoundaryCondition, ExclusionTable, FourierTorsionTerm, ScaleFactors14, SourceScaleFactor,
};
use crate::electrostatics::{ElectrostaticsScheme, unquote_toml_string};
use crate::log::SplitMix64;
use crate::params::{
    ExecutionPath, HarmonicAngleParams, HarmonicBondParams, ParamError, REFUSAL_RUNG_LICENCE,
    RyckaertBellemansParams, VERIFICATION_ONLY_LABEL,
};
use crate::system::{TailConvention, wrap_coord};

/// Expected authoritative OpenFF Sage 2.1.0 1-4 Coulomb scale string (`§17.1`; `PD-169`).
pub const SAGE_COULOMB_14_SOURCE: &str = "0.8333333333";

/// Expected authoritative OpenFF Sage 2.1.0 1-4 LJ scale string (`§17.1`).
pub const SAGE_LJ_14_SOURCE: &str = "0.5";

/// Recorded BLAKE3 digest of `openff-2.1.0.offxml` in `openforcefield/openff-forcefields`
/// (`fc-bd-001-q9yo9`, `FW-67.03`).
pub const SAGE_210_OFFXML_BLAKE3: &str =
    "b3:c2cb071a6be154ebdbae16d2ff8a0856f41fe188460e327c9108af1473d83874";

/// Boltzmann constant in `kcal / (mol * K)` matching the all-atom unit convention.
pub const KB_KCAL_PER_MOL_K: f64 = 0.001_987_204_258_640_83;

/// Analogue of §17.1's `LicenceReceipt` for off-graph all-atom force-field references.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LicenceReceipt {
    /// Dev-only test fixture (`dev_only = true`, never shipped, verification receipts only).
    DevOnlyFixture {
        dev_only: bool,
        shippable: bool,
        licence_posture: String,
        citation: String,
    },
    /// Claimed `fchem-packs` admission (unsupported inside the off-graph probe).
    PackAdmission {
        pack_id: String,
        admission_digest: Option<String>,
    },
    /// No licence admission or dev-fixture posture.
    Unlicensed,
}

impl LicenceReceipt {
    /// Short tag name for refusal messages and §56.0 logs.
    #[must_use]
    pub const fn tag_name(&self) -> &'static str {
        match self {
            Self::DevOnlyFixture { .. } => "DevOnlyFixture",
            Self::PackAdmission { .. } => "PackAdmission",
            Self::Unlicensed => "Unlicensed",
        }
    }
}

/// Probe analogue of §17.1's `ForceFieldRef` carrying explicit `dev_only` flag and
/// [`LicenceReceipt`] (`BD-188.03`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllAtomForceFieldRef {
    pub id: String,
    pub family: String,
    pub dev_only: bool,
    pub licence: LicenceReceipt,
    pub receipt_label: String,
    pub combining_rule: String,
    pub units: String,
    pub source_blake3: String,
}

/// Verification-only receipt emitted when an all-atom dev fixture is admitted in the probe
/// (`INV-RUNG-15`; `BD-188.03`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllAtomVerificationReceipt {
    pub force_field_id: String,
    pub force_field_blake3: String,
    pub dev_only: bool,
    pub licence_tag: String,
    pub receipt_text: String,
    pub colour: Option<String>,
    pub grants: Vec<String>,
    pub feeds_slot: bool,
}

/// Stored Fourier torsion template in [`AllAtomForceField`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FourierTorsionParams {
    pub k_kcal_mol: f64,
    pub periodicity: u32,
    pub phase_deg: f64,
}

/// Parsed dev-only OpenFF Sage all-atom force-field fixture (`BD-188.03`, `fc-bd-001-q9yo9`).
#[derive(Clone, Debug, PartialEq)]
pub struct AllAtomForceField {
    pub ff_ref: AllAtomForceFieldRef,
    pub scale_14: ScaleFactors14,
    pub source_file: Option<String>,
    pub source_offxml_blake3: Option<String>,
    pub parameter_ids: BTreeMap<String, String>,
    pub rmin_half_angstrom: BTreeMap<String, f64>,
    pub fourier_source_k_idivf: BTreeMap<String, (f64, f64)>,
    pub test_value_labels: BTreeMap<String, String>,
    pub atom_types: BTreeMap<String, AtomType>,
    pub bonds: BTreeMap<String, HarmonicBondParams>,
    pub angles: BTreeMap<String, HarmonicAngleParams>,
    pub fourier_torsions: BTreeMap<String, FourierTorsionParams>,
    pub rb_torsions: BTreeMap<String, RyckaertBellemansParams>,
}

/// Admit `ff_ref` on `path` enforcing `INV-RUNG-15`.
///
/// - Any `ExecutionPath::ShippedProduction` refuses `FCHEM-RUNG-LICENCE`.
/// - Any non-`DevOnlyFixture`, `dev_only = false`, `shippable = true`, or empty citation refuses
///   `FCHEM-RUNG-LICENCE`.
/// - Only a `DevOnlyFixture` flagged `dev_only = true` and `shippable = false` running on
///   `ExecutionPath::TestVerification` is admitted, emitting a `"verification only"` receipt
///   with `colour = None`, `grants = []`, and `feeds_slot = false`.
pub fn admit_all_atom_ff(
    ff_ref: &AllAtomForceFieldRef,
    path: ExecutionPath,
) -> Result<AllAtomVerificationReceipt, ParamError> {
    match (&ff_ref.licence, ff_ref.dev_only, path) {
        (
            LicenceReceipt::DevOnlyFixture {
                dev_only: true,
                shippable: false,
                citation,
                ..
            },
            true,
            ExecutionPath::TestVerification,
        ) => {
            if citation.trim().is_empty() {
                Err(ParamError::LicenceRefusal {
                    code: REFUSAL_RUNG_LICENCE,
                    parameter_set: ff_ref.id.clone(),
                    provenance_tag: ff_ref.licence.tag_name().to_owned(),
                    path,
                    reason: "all-atom DevOnlyFixture missing source citation (INV-RUNG-15)"
                        .to_owned(),
                })
            } else {
                Ok(AllAtomVerificationReceipt {
                    force_field_id: ff_ref.id.clone(),
                    force_field_blake3: ff_ref.source_blake3.clone(),
                    dev_only: true,
                    licence_tag: ff_ref.licence.tag_name().to_owned(),
                    receipt_text: VERIFICATION_ONLY_LABEL.to_owned(),
                    colour: None,
                    grants: Vec::new(),
                    feeds_slot: false,
                })
            }
        }
        (_, _, ExecutionPath::ShippedProduction) => Err(ParamError::LicenceRefusal {
            code: REFUSAL_RUNG_LICENCE,
            parameter_set: ff_ref.id.clone(),
            provenance_tag: ff_ref.licence.tag_name().to_owned(),
            path,
            reason: "dev-only all-atom force field lacks fchem-packs licence admission on shipped path (INV-RUNG-15; OPEN-OWN-13(a))".to_owned(),
        }),
        _ => Err(ParamError::LicenceRefusal {
            code: REFUSAL_RUNG_LICENCE,
            parameter_set: ff_ref.id.clone(),
            provenance_tag: ff_ref.licence.tag_name().to_owned(),
            path,
            reason: "all-atom force field is not flagged dev_only=true/shippable=false (INV-RUNG-15)".to_owned(),
        }),
    }
}

/// Specification for constructing an all-atom neutral ethanol system via
/// [`AllAtomForceField::build_ethanol_system`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EthanolBuildSpec {
    pub n_molecules: usize,
    pub boundary: BoundaryCondition,
    pub lj_cutoff: f64,
    pub tail_convention: TailConvention,
    pub electrostatics: Option<ElectrostaticsScheme>,
    pub temp_k: f64,
    pub seed: u64,
}

impl AllAtomForceField {
    /// Load and parse a dev-only all-atom force-field TOML fixture from disk.
    pub fn load_from_file(path: &Path) -> Result<Self, ParamError> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| ParamError::Io(format!("{}: {e}", path.display())))?;
        Self::parse_toml(&raw)
    }

    /// Parse the dev-only OpenFF Sage TOML fixture verbatim (preserving 1-4 decimal source strings).
    pub fn parse_toml(raw: &str) -> Result<Self, ParamError> {
        let source_blake3 = b3::digest(raw.as_bytes());
        let mut sections: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        let mut current_section = String::new();

        for (idx, raw_line) in raw.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                current_section = line[1..line.len() - 1].trim().to_owned();
                sections.entry(current_section.clone()).or_default();
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err(ParamError::Parse(format!(
                    "line {}: expected `key = value`",
                    idx + 1
                )));
            };
            sections
                .entry(current_section.clone())
                .or_default()
                .insert(k.trim().to_owned(), v.trim().to_owned());
        }

        let meta = sections
            .get("meta")
            .ok_or_else(|| ParamError::Parse("missing [meta] section".to_owned()))?;
        let id = req_str(meta, "id")?;
        let family = req_str(meta, "family")?;
        let provenance = req_str(meta, "provenance")?;
        let dev_only = req_bool(meta, "dev_only")?;
        let shippable = req_bool(meta, "shippable")?;
        let receipt_label = req_str(meta, "receipt_label")?;
        let licence_posture = req_str(meta, "licence_posture")?;
        let citation = req_str(meta, "citation")?;
        let combining_rule = req_str(meta, "combining_rule")?;
        let units = req_str(meta, "units")?;
        let coulomb_14_str = req_str(meta, "coulomb_14")?;
        let lj_14_str = req_str(meta, "lj_14")?;
        let source_file = opt_str(meta, "source_file")?;
        let source_offxml_blake3 = opt_str(meta, "source_blake3")?;

        let licence = match provenance.as_str() {
            "DevFixture" => LicenceReceipt::DevOnlyFixture {
                dev_only,
                shippable,
                licence_posture,
                citation,
            },
            "Unlicensed" => LicenceReceipt::Unlicensed,
            other => {
                return Err(ParamError::Parse(format!(
                    "unsupported provenance `{other}` in [meta]"
                )));
            }
        };

        let lj_14 = SourceScaleFactor::from_source_string("lj_14", lj_14_str)
            .map_err(|e| ParamError::Parse(e.to_string()))?;
        let coulomb_14 = SourceScaleFactor::from_source_string("coulomb_14", coulomb_14_str)
            .map_err(|e| ParamError::Parse(e.to_string()))?;

        let mut parameter_ids = BTreeMap::new();
        let mut rmin_half_angstrom = BTreeMap::new();
        let mut fourier_source_k_idivf = BTreeMap::new();
        let mut test_value_labels = BTreeMap::new();
        let mut atom_types = BTreeMap::new();
        let mut bonds = BTreeMap::new();
        let mut angles = BTreeMap::new();
        let mut fourier_torsions = BTreeMap::new();
        let mut rb_torsions = BTreeMap::new();

        for (sec_name, kv) in &sections {
            if let Some(pid) = opt_str(kv, "parameter_id")? {
                parameter_ids.insert(sec_name.clone(), pid);
            }
            if let Some(name) = sec_name.strip_prefix("atom_type.") {
                if let Some(rmin) = opt_f64(kv, "rmin_half_angstrom")? {
                    rmin_half_angstrom.insert(name.to_owned(), rmin);
                }
                if let Some(lbl) = opt_str(kv, "charge_source")? {
                    test_value_labels.insert(format!("{sec_name}.charge_e"), lbl);
                }
                atom_types.insert(
                    name.to_owned(),
                    AtomType {
                        name: name.to_owned(),
                        element: req_str(kv, "element")?,
                        mass_amu: req_f64(kv, "mass_amu")?,
                        sigma_angstrom: req_f64(kv, "sigma_angstrom")?,
                        epsilon: req_f64(kv, "epsilon_kcal_mol")?,
                        charge_e: req_f64(kv, "charge_e")?,
                    },
                );
            } else if let Some(name) = sec_name.strip_prefix("bond.") {
                bonds.insert(
                    name.to_owned(),
                    HarmonicBondParams {
                        r0_angstrom: req_f64(kv, "r0_angstrom")?,
                        k_b_k_per_a2: req_f64(kv, "k_kcal_per_mol_a2")?,
                    },
                );
            } else if let Some(name) = sec_name.strip_prefix("angle.") {
                angles.insert(
                    name.to_owned(),
                    HarmonicAngleParams {
                        theta0_deg: req_f64(kv, "theta0_deg")?,
                        k_theta_k_per_rad2: req_f64(kv, "k_kcal_per_mol_rad2")?,
                    },
                );
            } else if let Some(name) = sec_name.strip_prefix("fourier_torsion.") {
                let per_raw = kv.get("periodicity").ok_or_else(|| {
                    ParamError::Parse(format!("missing `periodicity` in [{sec_name}]"))
                })?;
                let periodicity = per_raw.parse::<u32>().map_err(|e| {
                    ParamError::Parse(format!("invalid periodicity `{per_raw}`: {e}"))
                })?;
                if let (Some(k_src), Some(idivf)) =
                    (opt_f64(kv, "k_source_kcal_mol")?, opt_f64(kv, "idivf")?)
                {
                    fourier_source_k_idivf.insert(name.to_owned(), (k_src, idivf));
                }
                fourier_torsions.insert(
                    name.to_owned(),
                    FourierTorsionParams {
                        k_kcal_mol: req_f64(kv, "k_kcal_mol")?,
                        periodicity,
                        phase_deg: req_f64(kv, "phase_deg")?,
                    },
                );
            } else if let Some(name) = sec_name.strip_prefix("rb_torsion.") {
                if let Some(lbl) = opt_str(kv, "source")? {
                    test_value_labels.insert(sec_name.clone(), lbl);
                }
                rb_torsions.insert(
                    name.to_owned(),
                    RyckaertBellemansParams {
                        c_k: [
                            req_f64(kv, "c0_kcal_mol")?,
                            req_f64(kv, "c1_kcal_mol")?,
                            req_f64(kv, "c2_kcal_mol")?,
                            req_f64(kv, "c3_kcal_mol")?,
                            req_f64(kv, "c4_kcal_mol")?,
                            req_f64(kv, "c5_kcal_mol")?,
                        ],
                    },
                );
            }
        }

        let ff_ref = AllAtomForceFieldRef {
            id,
            family,
            dev_only,
            licence,
            receipt_label,
            combining_rule,
            units,
            source_blake3,
        };

        Ok(Self {
            ff_ref,
            scale_14: ScaleFactors14 { lj_14, coulomb_14 },
            source_file,
            source_offxml_blake3,
            parameter_ids,
            rmin_half_angstrom,
            fourier_source_k_idivf,
            test_value_labels,
            atom_types,
            bonds,
            angles,
            fourier_torsions,
            rb_torsions,
        })
    }

    /// Build a neutral all-atom ethanol (`CH3-CH2-OH`, 9 atoms per molecule) periodic box or
    /// isolated cluster using this OpenFF Sage force field, with deterministic Maxwell-Boltzmann
    /// initial velocities (zero net momentum) drawn from `seed` at temperature `temp_k`.
    ///
    /// Atom ordering per molecule `m` (base index `b = 9 * m`):
    /// `0: C1(CH3), 1: C2(CH2), 2: O, 3: H1(C1), 4: H2(C1), 5: H3(C1), 6: H4(C2), 7: H5(C2), 8: H_O`.
    pub fn build_ethanol_system(
        &self,
        spec: EthanolBuildSpec,
    ) -> Result<(AllAtomSystem, AllAtomState), BondedError> {
        let EthanolBuildSpec {
            n_molecules,
            boundary,
            lj_cutoff,
            tail_convention,
            electrostatics,
            temp_k,
            seed,
        } = spec;
        if n_molecules == 0 {
            return Err(BondedError::InvalidTopology(
                "n_molecules must be >= 1".to_owned(),
            ));
        }
        if !temp_k.is_finite() || temp_k < 0.0 {
            return Err(BondedError::InvalidTopology(format!(
                "temp_k={temp_k} must be finite and non-negative"
            )));
        }
        let t_c1 = self.get_atom("c_sp3_me")?;
        let t_c2 = self.get_atom("c_sp3_ch2o")?;
        let t_o = self.get_atom("o_oh")?;
        let t_hc = self.get_atom("h_c")?;
        let t_hco = self.get_atom("h_c_oh")?;
        let t_ho = self.get_atom("h_o")?;

        let b_cc = self.get_bond("C-C")?;
        let b_co = self.get_bond("C-O")?;
        let b_ch = self.get_bond("C-H")?;
        let b_oh = self.get_bond("O-H")?;

        let a_cch = self.get_angle("C-C-H")?;
        let a_hch = self.get_angle("H-C-H")?;
        let a_cco = self.get_angle("C-C-O")?;
        let a_hco = self.get_angle("H-C-O")?;
        let a_coh = self.get_angle("C-O-H")?;

        let ft_hcch = self.get_fourier("H-C-C-H")?;
        let ft_hcco = self.get_fourier("H-C-C-O")?;
        let ft_hcco1 = self.fourier_torsions.get("H-C-C-O_1").copied();
        let ft_ccoh1 = self.get_fourier("C-C-O-H_1")?;
        let ft_ccoh3 = self.get_fourier("C-C-O-H_3")?;
        let ft_hcoh = self.get_fourier("H-C-O-H")?;

        // Near-equilibrium 3D template coordinates for ethanol (Angstrom, staggered trans).
        let template: [[f64; 3]; 9] = [
            [0.000, 0.000, 0.000],     // 0: C1
            [1.526, 0.000, 0.000],     // 1: C2
            [2.001, 1.344, 0.000],     // 2: O
            [-0.374, -1.026, 0.000],   // 3: H1 on C1
            [-0.374, 0.513, 0.889],    // 4: H2 on C1
            [-0.374, 0.513, -0.889],   // 5: H3 on C1
            [1.900, -0.513, 0.889],    // 6: H4 on C2
            [1.900, -0.513, -0.889],   // 7: H5 on C2
            [2.960, 1.390, 0.050],     // 8: H_O (slight out-of-plane angle for nonzero torsion)
        ];

        let mut atom_types = Vec::with_capacity(n_molecules * 9);
        let mut bonds = Vec::with_capacity(n_molecules * 8);
        let mut angles = Vec::with_capacity(n_molecules * 13);
        let mut fourier_torsions = Vec::with_capacity(n_molecules * 13);
        let mut positions = Vec::with_capacity(n_molecules * 9);

        let mut rng = SplitMix64::new(seed);
        let grid = ((n_molecules as f64).cbrt().ceil() as usize).max(1);

        for m in 0..n_molecules {
            let b = m * 9;
            atom_types.extend([
                t_c1.clone(),
                t_c2.clone(),
                t_o.clone(),
                t_hc.clone(),
                t_hc.clone(),
                t_hc.clone(),
                t_hco.clone(),
                t_hco.clone(),
                t_ho.clone(),
            ]);

            // 8 covalent bonds.
            for (i, j, p) in [
                (0, 1, b_cc),
                (1, 2, b_co),
                (0, 3, b_ch),
                (0, 4, b_ch),
                (0, 5, b_ch),
                (1, 6, b_ch),
                (1, 7, b_ch),
                (2, 8, b_oh),
            ] {
                bonds.push(BondTerm {
                    i: b + i,
                    j: b + j,
                    params: p,
                });
            }

            // 13 harmonic angles.
            for (i, j, k, p) in [
                (1, 0, 3, a_cch),
                (1, 0, 4, a_cch),
                (1, 0, 5, a_cch),
                (3, 0, 4, a_hch),
                (3, 0, 5, a_hch),
                (4, 0, 5, a_hch),
                (0, 1, 2, a_cco),
                (0, 1, 6, a_cch),
                (0, 1, 7, a_cch),
                (6, 1, 7, a_hch),
                (2, 1, 6, a_hco),
                (2, 1, 7, a_hco),
                (1, 2, 8, a_coh),
            ] {
                angles.push(AngleTerm {
                    i: b + i,
                    j: b + j,
                    k: b + k,
                    params: p,
                });
            }

            // Proper Fourier torsions across C1-C2 and C2-O bonds.
            let mut push_ft = |i: usize, j: usize, k: usize, l: usize, p: FourierTorsionParams| {
                fourier_torsions.push(FourierTorsionTerm {
                    i: b + i,
                    j: b + j,
                    k: b + k,
                    l: b + l,
                    k_barrier: p.k_kcal_mol,
                    periodicity: p.periodicity,
                    phase_rad: p.phase_deg.to_radians(),
                });
            };
            for h_c1 in [3, 4, 5] {
                for h_c2 in [6, 7] {
                    push_ft(h_c1, 0, 1, h_c2, ft_hcch);
                }
                push_ft(h_c1, 0, 1, 2, ft_hcco);
                if let Some(p1) = ft_hcco1 {
                    push_ft(h_c1, 0, 1, 2, p1);
                }
            }
            push_ft(0, 1, 2, 8, ft_ccoh1);
            push_ft(0, 1, 2, 8, ft_ccoh3);
            push_ft(6, 1, 2, 8, ft_hcoh);
            push_ft(7, 1, 2, 8, ft_hcoh);

            let gx = m % grid;
            let gy = (m / grid) % grid;
            let gz = m / (grid * grid);
            let origin = match boundary {
                BoundaryCondition::Periodic(box_dims) => [
                    (gx as f64 + 0.5) * (box_dims[0] / grid as f64) + rng.range_f64(-0.15, 0.15),
                    (gy as f64 + 0.5) * (box_dims[1] / grid as f64) + rng.range_f64(-0.15, 0.15),
                    (gz as f64 + 0.5) * (box_dims[2] / grid as f64) + rng.range_f64(-0.15, 0.15),
                ],
                BoundaryCondition::Isolated => [
                    (gx as f64) * 6.0 + rng.range_f64(-0.15, 0.15),
                    (gy as f64) * 6.0 + rng.range_f64(-0.15, 0.15),
                    (gz as f64) * 6.0 + rng.range_f64(-0.15, 0.15),
                ],
            };
            for coord in template {
                let mut p = [
                    origin[0] + coord[0] + rng.range_f64(-0.015, 0.015),
                    origin[1] + coord[1] + rng.range_f64(-0.015, 0.015),
                    origin[2] + coord[2] + rng.range_f64(-0.015, 0.015),
                ];
                if let BoundaryCondition::Periodic(box_dims) = boundary {
                    for a in 0..3 {
                        p[a] = wrap_coord(p[a], box_dims[a]);
                    }
                }
                positions.push(p);
            }
        }

        let n = atom_types.len();
        let exclusions = ExclusionTable::from_bonds(n, &bonds);
        let topology = AllAtomTopology::try_new(
            atom_types,
            bonds,
            angles,
            fourier_torsions,
            Vec::new(),
            exclusions,
            self.scale_14.clone(),
        )?;

        // Seeded zero-momentum thermal velocities at `temp_k` in AKMA units.
        let mut velocities = vec![[0.0; 3]; n];
        if temp_k > 0.0 {
            let mut p_tot = [0.0; 3];
            let mut m_tot = 0.0;
            for i in 0..n {
                let m = topology.atom_types[i].mass_amu;
                let sigma_v = (KB_KCAL_PER_MOL_K * temp_k / m).sqrt();
                for a in 0..3 {
                    // Box-Muller normal sample from SplitMix64.
                    let u1 = rng.next_f64().max(1e-15);
                    let u2 = rng.next_f64();
                    let z = (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos();
                    velocities[i][a] = sigma_v * z;
                    p_tot[a] += m * velocities[i][a];
                }
                m_tot += m;
            }
            if m_tot > 0.0 {
                for v in &mut velocities {
                    for a in 0..3 {
                        v[a] -= p_tot[a] / m_tot;
                    }
                }
            }
        }

        let sys = AllAtomSystem::try_new(topology, lj_cutoff, tail_convention, electrostatics)?;
        let state = AllAtomState::try_new(positions, velocities, boundary)?;
        Ok((sys, state))
    }

    fn get_atom(&self, name: &str) -> Result<&AtomType, BondedError> {
        self.atom_types
            .get(name)
            .ok_or_else(|| BondedError::InvalidTopology(format!("missing atom_type `{name}`")))
    }

    fn get_bond(&self, name: &str) -> Result<HarmonicBondParams, BondedError> {
        self.bonds
            .get(name)
            .copied()
            .ok_or_else(|| BondedError::InvalidTopology(format!("missing bond `{name}`")))
    }

    fn get_angle(&self, name: &str) -> Result<HarmonicAngleParams, BondedError> {
        self.angles
            .get(name)
            .copied()
            .ok_or_else(|| BondedError::InvalidTopology(format!("missing angle `{name}`")))
    }

    fn get_fourier(&self, name: &str) -> Result<FourierTorsionParams, BondedError> {
        self.fourier_torsions
            .get(name)
            .copied()
            .ok_or_else(|| BondedError::InvalidTopology(format!("missing fourier_torsion `{name}`")))
    }
}

fn req_str(kv: &BTreeMap<String, String>, key: &str) -> Result<String, ParamError> {
    let raw = kv
        .get(key)
        .ok_or_else(|| ParamError::Parse(format!("missing required key `{key}`")))?;
    unquote_toml_string(raw)
        .map_err(|msg| ParamError::Parse(format!("key `{key}`: {msg}")))
}

fn opt_str(kv: &BTreeMap<String, String>, key: &str) -> Result<Option<String>, ParamError> {
    match kv.get(key) {
        Some(raw) => unquote_toml_string(raw)
            .map(Some)
            .map_err(|msg| ParamError::Parse(format!("key `{key}`: {msg}"))),
        None => Ok(None),
    }
}

fn opt_f64(kv: &BTreeMap<String, String>, key: &str) -> Result<Option<f64>, ParamError> {
    match kv.get(key) {
        Some(raw) => {
            let val = raw
                .parse::<f64>()
                .map_err(|e| ParamError::Parse(format!("key `{key}` invalid f64 `{raw}`: {e}")))?;
            if !val.is_finite() {
                return Err(ParamError::Parse(format!("key `{key}` must be finite")));
            }
            Ok(Some(val))
        }
        None => Ok(None),
    }
}

fn req_bool(kv: &BTreeMap<String, String>, key: &str) -> Result<bool, ParamError> {
    let raw = kv
        .get(key)
        .ok_or_else(|| ParamError::Parse(format!("missing required key `{key}`")))?;
    raw.parse::<bool>()
        .map_err(|e| ParamError::Parse(format!("key `{key}` invalid bool `{raw}`: {e}")))
}

fn req_f64(kv: &BTreeMap<String, String>, key: &str) -> Result<f64, ParamError> {
    let raw = kv
        .get(key)
        .ok_or_else(|| ParamError::Parse(format!("missing required key `{key}`")))?;
    let val = raw
        .parse::<f64>()
        .map_err(|e| ParamError::Parse(format!("key `{key}` invalid f64 `{raw}`: {e}")))?;
    if !val.is_finite() {
        return Err(ParamError::Parse(format!("key `{key}` must be finite")));
    }
    Ok(val)
}
