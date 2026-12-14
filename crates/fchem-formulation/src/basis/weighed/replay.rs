//! Replay a §31.8 feed against its original batch. This is a record of
//! inputs, outside FormulationId (ADR-090). No serialized fraction, proof,
//! count total or model output is trusted as an observation (INV-DATA-90).

use super::{
    BalanceSelection, FinishedLaw, JointLaw, JointSampleReceipt, JointSupport, RealizedComposition,
    WeighedArticle, invalid,
};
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
            law.write_sample(&mut out);
        }
        out.finish()
    }
}

impl JointLaw<'_> {
    fn write_sample(&self, out: &mut Encoder) {
        out.str_field(self.source());
        out.field(&(self.observations().count() as u32));
        for (row, _, count) in self.observations() {
            write_selection(out, row);
            out.field(&count);
        }
    }

    // Bind the ordered selections, including counts, before using positional
    // readings. The optional nominal is independent of the finite sample.
    fn article_header(&self, article: &WeighedArticle<'_>) -> Encoder {
        let mut binding = self.support().header();
        self.write_sample(&mut binding);
        let record = article.record();
        binding.str_field(&record.source);
        binding.field(&record.indicated_g.lo());
        binding.field(&record.indicated_g.hi());
        binding.field(&(record.retained_slots.len() as u32));
        for (slot, source) in &record.retained_slots {
            binding.str_field(slot);
            binding.str_field(source);
        }
        // Keep the legacy full-retention binding byte-identical. A partial
        // declaration adds its own versioned preimage, including every source.
        if !article.partial_retention().is_empty() {
            binding.str_field("org.franken-chemistry.partial-retention.v1");
            binding.field(&(article.partial_retention().len() as u32));
            for (slot, declaration) in article.partial_retention() {
                binding.str_field(slot);
                binding.field(&declaration.fraction);
                binding.str_field(&declaration.source);
            }
        }
        let digest = fs_blake3::hash_domain("fchem.finished-sample.v1", &binding.finish());
        let mut out = Encoder::new();
        out.str_field("org.franken-chemistry.finished-sample-replay.v1");
        out.str_field(&digest.to_hex());
        out
    }

    /// Reattach raw whole-article readings from [`FinishedLaw::to_replay_bytes`].
    /// The binding checks compatibility, not authorship. Validate every value
    /// and recompute losses and shares against the supplied checkpoint.
    pub fn replay_article<'s>(
        &'s self,
        article: &'s WeighedArticle<'s>,
        bytes: &[u8],
    ) -> FormulationResult<FinishedLaw<'s>> {
        let header = self.article_header(article).finish();
        let body = bytes.strip_prefix(header.as_slice()).ok_or_else(|| {
            invalid(
                "the finished sample, article checkpoint or retention sources differ",
                "Supply the original counted feed, whole-article record and retention declarations.",
            )
        })?;
        let mut input = Decoder::new(body);
        let mut readings = BTreeMap::new();
        for (row, _, _) in self.observations() {
            readings.insert(row.source.clone(), input.field()?);
        }
        input.finish()?;
        self.finish_article(article, &readings)
    }
}

impl FinishedLaw<'_> {
    /// Save the final indications separately from the feed and its commanded
    /// recipe. Keep the original article record for [`JointLaw::replay_article`].
    pub fn to_replay_bytes(&self) -> Vec<u8> {
        let mut out = self.feed_law().article_header(self.article());
        for row in self.observations() {
            out.field(&row.indicated_g);
        }
        out.finish()
    }
}
