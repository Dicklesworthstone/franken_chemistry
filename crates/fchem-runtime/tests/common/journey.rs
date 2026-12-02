//! The committed `data/journeys/j-b-01-network/` inputs the e2e fixtures read (BD-602.08, BD-030.09): the journey
//! id and per-run budget from `journey.toml`, the scaffold's target index from `recipe.toml`, and the bytes of the
//! three files for `inputs` and the lineage identity. A flat line reader, not a TOML parser.

use std::path::PathBuf;
use std::time::Duration;

use fchem_runtime::{Envelope, LineageId};

use super::{Case, read, workspace_root};

/// What the fixtures read.
pub struct Journey {
    /// The journey id (`J-B-01`).
    pub id: String,
    /// The per-run budget as an envelope.
    pub envelope: Envelope,
    /// The recipe's target index.
    pub target_index: u32,
    /// `(name, bytes)` of the files read.
    pub files: Vec<(&'static str, Vec<u8>)>,
}

impl Journey {
    /// The lineage root: the BLAKE3 of the three files' bytes, concatenated in order.
    pub fn lineage(&self) -> LineageId {
        let all: Vec<u8> = self
            .files
            .iter()
            .flat_map(|(_, b)| b.iter().copied())
            .collect();
        LineageId(fs_blake3::hash_bytes(&all))
    }

    /// `case` with every file's digest in `inputs`.
    pub fn inputs(&self, mut case: Case) -> Case {
        for (name, bytes) in &self.files {
            case = case.input_bytes(name, bytes);
        }
        case
    }
}

fn dir() -> PathBuf {
    workspace_root().join("data/journeys/j-b-01-network")
}

fn scalar(text: &str, section: &str, key: &str) -> Option<String> {
    let mut current = String::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            current = line.trim_matches(|c| c == '[' || c == ']').to_string();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if current == section && k.trim() == key {
            let v = v.trim();
            return Some(match v.strip_prefix('"') {
                Some(rest) => rest.split('"').next().unwrap_or("").to_string(),
                None => v.split_whitespace().next().unwrap_or("").to_string(),
            });
        }
    }
    None
}

/// Loads J-B-01; a missing field fails `case`.
pub fn load(case: &Case) -> Journey {
    let d = dir();
    let journey = read(&d.join("journey.toml"));
    let ingredients = read(&d.join("ingredients.toml"));
    let recipe = read(&d.join("recipe.toml"));
    let id = scalar(&journey, "", "id");
    let wall = scalar(&journey, "budget", "per_run_wall_s").and_then(|v| v.parse::<u64>().ok());
    let rss = scalar(&journey, "budget", "per_run_rss_mib").and_then(|v| v.parse::<u64>().ok());
    let cores = scalar(&journey, "budget", "per_run_cores").and_then(|v| v.parse::<u16>().ok());
    let index = scalar(&recipe, "", "target_index").and_then(|v| v.parse::<u32>().ok());
    let parsed = format!("id {id:?}, wall {wall:?}, rss {rss:?}, cores {cores:?}, index {index:?}");
    let (Some(id), Some(wall), Some(rss), Some(cores), Some(target_index)) =
        (id, wall, rss, cores, index)
    else {
        case.check(
            false,
            "journey id, per-run budget and target index",
            parsed,
            None,
        );
        unreachable!()
    };
    Journey {
        id,
        envelope: Envelope {
            mem_bytes: rss << 20,
            cores,
            wall: Duration::from_secs(wall),
        },
        target_index,
        files: vec![
            ("journey.toml", journey.into_bytes()),
            ("ingredients.toml", ingredients.into_bytes()),
            ("recipe.toml", recipe.into_bytes()),
        ],
    }
}
