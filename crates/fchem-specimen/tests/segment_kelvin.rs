//! A segment temperature written in degrees Celsius (fc-bd-001-jccl2). 32 °C typed as 32 used to become a segment at
//! 32 K, with a history id of its own.

use fchem_elements::Rational;
use fchem_specimen::{Error, ExposureSegment, SegmentKind, SegmentSpec};

fn at(kind: SegmentKind, temperature_k: &str) -> Result<ExposureSegment, Error> {
    ExposureSegment::new(SegmentSpec {
        kind,
        duration_s: Rational::integer(86_400),
        temperature_k: temperature_k.parse().unwrap(),
        ambient_rh: "0.5".parse().unwrap(),
        medium: "artificial-sebum".to_owned(),
        strain: Rational::integer(0),
        irradiance_w_m2: Rational::integer(0),
    })
}

#[test]
fn celsius_is_not_the_kelvin_of_a_segment() {
    let kinds = [
        SegmentKind::Exposure,
        SegmentKind::Recovery,
        SegmentKind::Cycling { cycles: 3 },
    ];
    for kind in kinds {
        for typed in ["23", "32", "85", "99.99", "0", "-20"] {
            let error = at(kind, typed).expect_err(typed);
            let value = typed.parse::<Rational>().unwrap().to_string();
            assert_eq!(
                error,
                Error::OutOfDomain {
                    field: "temperature_k",
                    value
                }
            );
            assert!(error.repair().contains("32 °C is 305.15 K"), "{error:?}");
        }
        // The limit itself, a freezer, skin and an oven.
        for kelvin in ["100", "233.15", "305.15", "358.15"] {
            let segment = at(kind, kelvin).expect(kelvin);
            assert_eq!(segment.temperature_k(), kelvin.parse().unwrap());
        }
    }
}
