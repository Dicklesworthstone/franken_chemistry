//! Replay a §31.8 feed against its original batch. This is a record of
//! inputs, outside FormulationId (ADR-090). No serialized fraction, proof,
//! count total or model output is trusted as an observation (INV-DATA-90).

use super::{BalanceSelection, JointSampleReceipt, JointSupport, RealizedComposition, invalid};
use crate::FormulationResult;
use fchem_elements::codec::{Decoder, Encoder};
use std::collections::BTreeMap;

// At most 65 selections of 64 exact readings and two calibration values,
// plus one label per selection and a sample source (each <= 4096 bytes).
// Applies after the support prefix, before decoding any input-sized string.
const MAX_SELECTION_BYTES: usize = 1024 * 1024;

impl<'a> JointSupport<'a> {
    fn header(self) -> Encoder {
        let record = self.feed().record();
        let mut out = Encoder::new();
        out.str_field("org.franken-chemistry.weighed-feed-replay.v1");
        out.field(&record.formulation);
        out.field(&record.programmed_total_g);
        out.str_field(&record.source);
        out.str_field(&record.calibration.source);
        for range in [record.calibration.scale, record.calibration.offset_g] {
            out.field(&range.lo());
            out.field(&range.hi());
        }
        out.field(&(record.indicated_g.len() as u64));
        for (slot, range) in &record.indicated_g {
            out.str_field(slot);
            out.field(&range.lo());
            out.field(&range.hi());
        }
        out
    }

    fn read_selection(self, input: &mut Decoder<'_>) -> FormulationResult<BalanceSelection> {
        let source = input.field()?;
        let scale = input.field()?;
        let offset_g = input.field()?;
        let mut readings_g = BTreeMap::new();
        for name in self.feed().record().indicated_g.keys() {
            readings_g.insert(name.clone(), input.field()?);
        }
        Ok(BalanceSelection {
            source,
            scale,
            offset_g,
            readings_g,
        })
    }

    /// Recheck the complete batch binding, then validate every reading, source
    /// and count using the same constructor as a fresh submission. A replay
    /// conveys no provenance beyond the submitted sources.
    pub fn replay(self, bytes: &[u8]) -> FormulationResult<RealizedComposition<'a>> {
        let header = self.header().finish();
        let body = bytes.strip_prefix(header.as_slice()).ok_or_else(|| {
            invalid(
                "the replay version, recipe or weighing support differs",
                "Supply the original programmed batch, sources, calibration and slot ranges.",
            )
        })?;
        if body.len() > MAX_SELECTION_BYTES {
            return Err(invalid(
                "oversized weighing replay",
                "Supply one nominal and at most 64 complete observations from the original record.",
            ));
        }
        let mut input = Decoder::new(body);
        let nominal = input
            .field::<bool>()?
            .then(|| self.read_selection(&mut input))
            .transpose()?;
        let sample = if input.field::<bool>()? {
            let source = input.field()?;
            let len: u32 = input.field()?;
            if !(1..=64).contains(&len) {
                return Err(invalid(
                    "invalid sample size in replay",
                    "Supply 1 to 64 complete counted selections for a sample.",
                ));
            }
            let mut observations = Vec::new();
            for _ in 0..len {
                observations.push((self.read_selection(&mut input)?, input.field()?));
            }
            Some(JointSampleReceipt {
                weighing: self.feed().record().clone(),
                source,
                observations,
            })
        } else {
            None
        };
        input.finish()?;
        self.realize(nominal, sample)
    }
}

fn write_selection(out: &mut Encoder, row: &BalanceSelection) {
    out.str_field(&row.source);
    out.field(&row.scale);
    out.field(&row.offset_g);
    // The bound slot names and their order are already in the header.
    for mass in row.readings_g.values() {
        out.field(mass);
    }
}

impl RealizedComposition<'_> {
    /// Store the exact dispensed feed for [`JointSupport::replay`]. Nominal
    /// and sample are independently optional. Finished article readings and
    /// their own retention sources remain separate checkpoint inputs.
    pub fn to_replay_bytes(&self) -> Vec<u8> {
        let mut out = self.support().header();
        out.field(&self.nominal().is_some());
        if let Some((row, _)) = self.nominal() {
            write_selection(&mut out, row);
        }
        out.field(&self.law().is_some());
        if let Some(law) = self.law() {
            out.str_field(law.source());
            out.field(&(law.observations().count() as u32));
            for (row, _, count) in law.observations() {
                write_selection(&mut out, row);
                out.field(&count);
            }
        }
        out.finish()
    }
}
