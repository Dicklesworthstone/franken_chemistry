//! Files that an earlier study froze and this library compiles in. A file that differs by one byte is refused.

use std::collections::BTreeMap;
use std::fmt;

use fchem_elements::codec::document_hash;
use fchem_elements::{Rational, Refusal, RefusalCode, Result};
use fchem_formulation::recipe::toml::{self, Value};

pub(crate) type Table = BTreeMap<String, Value>;

/// One frozen file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frozen {
    /// Where it is, from the repository root.
    pub path: &'static str,
    /// BLAKE3 of its bytes, in lowercase hexadecimal.
    pub blake3: &'static str,
}

impl Frozen {
    pub(crate) fn refuse(&self, reason: impl fmt::Display) -> Refusal {
        Refusal::new(
            RefusalCode::SourceUnresolved,
            format!("{}: {reason}", self.path),
            "Restore the reviewed file. A changed file needs a new review and a new digest.",
        )
    }

    pub(crate) fn missing(&self, key: &str) -> Refusal {
        self.refuse(format!("{key:?} is missing or has another type"))
    }

    /// Require an exact byte match before decoding a frozen study asset.
    ///
    /// # Errors
    /// Returns a source refusal when its BLAKE3 digest differs.
    pub fn check(&self, text: &str) -> Result<()> {
        let digest = document_hash(text).to_hex();
        if digest == self.blake3 {
            Ok(())
        } else {
            Err(self.refuse(format!(
                "the digest is {digest}, not the frozen {}",
                self.blake3
            )))
        }
    }

    pub(crate) fn toml(&self, text: &str) -> Result<Table> {
        toml::parse(text).map_err(|e| self.refuse(e))
    }

    pub(crate) fn table<'a>(&self, parent: &'a Table, key: &str) -> Result<&'a Table> {
        match parent.get(key) {
            Some(Value::Table(table)) => Ok(table),
            _ => Err(self.missing(key)),
        }
    }

    pub(crate) fn text<'a>(&self, parent: &'a Table, key: &str) -> Result<&'a str> {
        match parent.get(key) {
            Some(Value::Str(text)) => Ok(text),
            _ => Err(self.missing(key)),
        }
    }

    pub(crate) fn list<'a>(&self, parent: &'a Table, key: &str) -> Result<&'a [Value]> {
        match parent.get(key) {
            Some(Value::Array(items)) => Ok(items),
            _ => Err(self.missing(key)),
        }
    }

    pub(crate) fn number(&self, value: Option<&Value>, key: &str) -> Result<Rational> {
        match value {
            Some(Value::Num { text, .. }) => text.parse().map_err(|_| self.missing(key)),
            _ => Err(self.missing(key)),
        }
    }

    pub(crate) fn count(&self, value: Option<&Value>, key: &str) -> Result<u8> {
        match value {
            Some(Value::Num { text, float: false }) => text.parse().map_err(|_| self.missing(key)),
            _ => Err(self.missing(key)),
        }
    }
}
