//! Bounded, distinct files for nominal and counted selections. Bind the original
//! documents too, since a change of assays need not change the feed identity.
//! The checksum detects corruption. It does not authenticate the observations.

use fchem_elements::codec::{Decoder, Encoder};
use fchem_formulation::{FormulationCode, FormulationRefusal, FormulationResult};
use std::fs::File;
use std::io::{Read, Write};

const LIMIT: usize = 2 * 1024 * 1024;

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Point,
    Counted,
}

impl Kind {
    fn version(self) -> &'static [u8] {
        match self {
            Self::Point => b"fchem.balance-point.v1\0",
            Self::Counted => b"fchem.counted-weighing.v1\0",
        }
    }
}

fn invalid(reason: impl Into<String>) -> FormulationRefusal {
    FormulationRefusal::new(
        FormulationCode::CompositionEnclosure,
        reason,
        "Use --save-point before --balance-point or --save-sample before --empirical with a new file. Replay the matching kind with the original recipe and weighing.",
    )
}

pub(super) fn read(path: &str, stdin: &mut impl Read) -> FormulationResult<Vec<u8>> {
    let mut file;
    let reader: &mut dyn Read = match path {
        "-" => stdin,
        name if name.starts_with('-') => return Err(invalid("expected a replay file or -")),
        name => {
            file = File::open(name).map_err(|e| invalid(format!("cannot open replay: {e}")))?;
            &mut file
        }
    };
    let mut data = Vec::new();
    reader
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut data)
        .map_err(|e| invalid(format!("cannot read replay: {e}")))?;
    if data.len() > LIMIT {
        return Err(invalid("weighing replay exceeds 2 MiB"));
    }
    Ok(data)
}

pub(super) fn encode(
    kind: Kind,
    recipe: &str,
    record: &str,
    feed: &[u8],
    article: &[u8],
) -> Vec<u8> {
    let mut body = Encoder::new();
    body.raw(kind.version());
    body.str_field(recipe);
    body.str_field(record);
    body.raw(&(feed.len() as u64).to_le_bytes());
    body.raw(feed);
    body.raw(article);
    let mut data = body.finish();
    data.extend_from_slice(fs_blake3::hash_bytes(&data).as_bytes());
    data
}

pub(super) fn decode<'a>(
    kind: Kind,
    data: &'a [u8],
    recipe: &str,
    record: &str,
) -> FormulationResult<(&'a [u8], &'a [u8])> {
    let (body, hash) = data.split_at(data.len().saturating_sub(32));
    if hash != fs_blake3::hash_bytes(body).as_bytes() {
        return Err(invalid("incomplete or corrupt weighing replay"));
    }
    let mut input = Decoder::new(
        body.strip_prefix(kind.version())
            .ok_or_else(|| invalid("wrong weighing replay kind or version"))?,
    );
    if input.field::<String>()? != recipe || input.field::<String>()? != record {
        return Err(invalid(
            "replay requires the original recipe and weighing documents",
        ));
    }
    let len = input.count(1)?;
    Ok(input.rest().split_at(len))
}

pub(super) fn save(path: &str, bytes: &[u8]) -> FormulationResult<()> {
    if path.is_empty() || path.starts_with('-') || bytes.len() > LIMIT {
        return Err(invalid(
            "expected a new file path and a replay of at most 2 MiB",
        ));
    }
    let mut file = File::create_new(path)
        .map_err(|e| invalid(format!("cannot create a new replay file: {e}")))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| invalid(format!("replay write failed, file may be incomplete: {e}")))
}
