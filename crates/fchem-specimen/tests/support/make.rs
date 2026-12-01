//! Seeded builders shared by the specimen tests: segments, histories, specimens. Every value goes through the public
//! constructors, so a generated value is one the crate accepts.

use super::Rng;
use fchem_elements::Rational;
use fchem_registry::{FormulationId, ProcessRouteId};
use fchem_specimen::{
    CandidateDesign, ExposureHistory, ExposureSegment, SegmentKind, SegmentSpec, SpecimenRef,
};
use fs_blake3::ContentHash;

pub fn rat(n: i128, d: i128) -> Rational {
    Rational::new(n, d).expect("rational")
}

/// A segment from its commanded values; panics on a value the crate refuses (callers pass valid ones).
pub fn segment(
    kind: SegmentKind,
    duration_s: i128,
    temperature_k: i128,
    ambient_rh: Rational,
    medium: &str,
) -> ExposureSegment {
    ExposureSegment::new(SegmentSpec {
        kind,
        duration_s: Rational::integer(duration_s),
        temperature_k: Rational::integer(temperature_k),
        ambient_rh,
        medium: medium.to_owned(),
        strain: Rational::integer(0),
        irradiance_w_m2: Rational::integer(0),
    })
    .expect("valid segment")
}

/// B4's `wet`: water immersion at room temperature (§24.2).
pub fn wet() -> ExposureSegment {
    segment(SegmentKind::Exposure, 86_400, 296, rat(1, 1), "water")
}

/// B4's `hot`: dry air at 343 K for the same duration (§24.2).
pub fn hot() -> ExposureSegment {
    segment(SegmentKind::Exposure, 86_400, 343, rat(1, 10), "air")
}

/// A standard conditioning stage: 23 °C / 50 % RH air for 24 h.
pub fn conditioning() -> Vec<ExposureSegment> {
    vec![segment(
        SegmentKind::Exposure,
        86_400,
        296,
        rat(1, 2),
        "air",
    )]
}

const MEDIA: [&str; 4] = ["air", "water", "artificial-sebum", "nitrogen"];

pub fn random_segment(rng: &mut Rng) -> ExposureSegment {
    let kind = match rng.below(3) {
        0 => SegmentKind::Exposure,
        1 => SegmentKind::Recovery,
        _ => SegmentKind::Cycling {
            cycles: 1 + rng.below(50) as u32,
        },
    };
    ExposureSegment::new(SegmentSpec {
        kind,
        duration_s: rat(1 + rng.below(1_000_000) as i128, 1 + rng.below(4) as i128),
        temperature_k: rat(200 + rng.below(250) as i128, 1),
        ambient_rh: rat(rng.below(101) as i128, 100),
        medium: MEDIA[rng.below(MEDIA.len() as u64) as usize].to_owned(),
        strain: rat(rng.below(50) as i128, 100),
        irradiance_w_m2: rat(rng.below(3) as i128 * 50, 1),
    })
    .expect("generated segment is valid")
}

pub fn random_history(rng: &mut Rng, min: u64, max: u64) -> ExposureHistory {
    let n = min + rng.below(max - min + 1);
    ExposureHistory::new((0..n).map(|_| random_segment(rng)).collect())
}

pub fn random_design(rng: &mut Rng) -> CandidateDesign {
    CandidateDesign {
        formulation: FormulationId::from_full_bytes(rng.bytes32()),
        route: ProcessRouteId::from_full_bytes(rng.bytes32()),
    }
}

/// A virtual specimen with a random design, solver version, seed and conditioning stage.
pub fn random_virtual(rng: &mut Rng) -> SpecimenRef {
    let design = random_design(rng);
    let geometry = rng.ident(12);
    let seed = rng.next_u64();
    let conditioning = random_history(rng, 1, 3).segments().to_vec();
    SpecimenRef::virtual_specimen(design, &geometry)
        .recipe_revision(rng.below(5) as u32)
        .solver(
            &rng.ident(8),
            &format!("{}.{}", rng.below(9), rng.below(20)),
        )
        .seed(seed)
        .conditioning(conditioning)
        .build()
        .expect("generated virtual specimen is valid")
}

/// A measured specimen with a random design, lot, route receipt and geometry.
pub fn random_measured(rng: &mut Rng) -> SpecimenRef {
    let design = random_design(rng);
    SpecimenRef::measured(
        design,
        rng.below(5) as u32,
        &rng.ident(10),
        ContentHash(rng.bytes32()),
        &rng.ident(12),
    )
    .expect("generated measured specimen is valid")
}
