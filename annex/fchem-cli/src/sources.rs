//! The one place that reads what a verb works on (FW-81.01).
//!
//! Each input is read once, before the verb runs. The digests in the result and the calculation use those bytes. So a
//! file that changes meanwhile cannot give the digest of one version with the result of another.
//!
//! A verb of this crate takes the text from here. The wrapped commands and the pack and journey readers open paths
//! themselves. They get a private copy that holds the captured inputs and nothing else, so an input that a verb does not
//! declare is missing there.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::io::{Error, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use fchem_elements::codec::document_hash;

use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::passport::{Stamp, Which};
use crate::verbs::{FileArg, Verb};

/// The most that one input may hold. Each command's own limit is lower.
const MAX_INPUT_BYTES: u64 = 16 << 20;
/// The most that all file arguments may hold together. Only a verb that takes any number of files can reach it.
const MAX_FILES_BYTES: u64 = 3 * MAX_INPUT_BYTES;
/// No folder of the repository that a verb reads is deeper than 6.
const MAX_DEPTH: usize = 16;

/// The private copies that exist now.
static COPIES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// What one run reads.
#[derive(Default)]
pub(crate) struct Sources {
    /// By path as given. `-` is standard input.
    files: BTreeMap<String, Vec<u8>>,
    /// The positions of the file arguments.
    at: Vec<usize>,
    /// `--root` as given.
    root: PathBuf,
    /// What the verb's stamp `reads` under the root, each folder before its entries.
    entries: Vec<Entry>,
    /// What the stamp's `surroundings` said when the inputs were read.
    surroundings: String,
    copy: OnceCell<Copy>,
}

struct Entry {
    /// The path below the root.
    path: PathBuf,
    /// The path that the stamp names, or the name in its folder.
    name: String,
    kind: Kind,
}

enum Kind {
    /// With the number of entries that count.
    Folder(usize),
    File(Vec<u8>),
    Absent,
    /// A baseline of the journey ledger that cannot be read. Only its own journey needs it.
    Unreadable(Refused),
}

/// A private folder. It goes when the run ends.
struct Copy(PathBuf);

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
        if let Ok(mut copies) = COPIES.lock() {
            copies.retain(|path| *path != self.0);
        }
    }
}

/// Remove the copies of a run that is still going, before the program ends without it.
pub(crate) fn remove_copies() {
    let copies = COPIES.lock().map(|mut copies| std::mem::take(&mut *copies));
    for path in copies.unwrap_or_default() {
        let _ = std::fs::remove_dir_all(path);
    }
}

/// The positions of the verb's file arguments that are present.
pub(crate) fn file_positions(verb: &Verb, args: &[String]) -> Vec<usize> {
    let mut at: Vec<usize> = verb
        .files
        .iter()
        .flat_map(|file| match *file {
            FileArg::At(i) => vec![i],
            FileArg::Receipt(i) => match args.get(i) {
                Some(arg) if arg.ends_with(".json") => vec![i],
                _ => vec![],
            },
            FileArg::After(flag, n) => args
                .iter()
                .enumerate()
                .filter(|(_, arg)| *arg == flag)
                .map(|(i, _)| i + n)
                .collect(),
            FileArg::From(i) => (i..args.len()).collect(),
        })
        .filter(|&i| i < args.len() && !args[i].starts_with("--"))
        .collect();
    at.sort_unstable();
    at.dedup();
    at
}

fn read_some(reader: &mut dyn Read) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(MAX_INPUT_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_INPUT_BYTES {
        return Err(Error::new(
            ErrorKind::FileTooLarge,
            "it is larger than 16 MiB",
        ));
    }
    Ok(bytes)
}

fn read_file(path: &Path) -> std::io::Result<Vec<u8>> {
    // Opening a pipe can wait for ever, so this looks first.
    if !std::fs::metadata(path)?.is_file() {
        return Err(Error::other("it is not a regular file"));
    }
    #[cfg(test)]
    tests::OPENED.set(tests::OPENED.get() + 1);
    read_some(&mut std::fs::File::open(path)?)
}

/// The refusal for an input that could not be read.
pub(crate) fn unread(what: &str, why: &Error, fix: &str) -> Refused {
    let why_not = format!("cannot read {what}: {why}");
    if why.kind() == ErrorKind::FileTooLarge {
        return Refused::resource("FCHEM-WK-BUDGET", why_not, "Use a smaller file.");
    }
    Refused::usage(why_not, fix)
}

fn as_text(bytes: &[u8]) -> std::io::Result<&str> {
    std::str::from_utf8(bytes)
        .map_err(|_| Error::new(ErrorKind::InvalidData, "stream did not contain valid UTF-8"))
}

/// The position of an argument, and the bytes that stand for it in a digest.
pub(crate) type Part<'a> = (usize, &'a [u8]);

impl Sources {
    /// Read everything that `verb` works on.
    pub(crate) fn read(
        verb: &Verb,
        args: &[String],
        stdin: &mut dyn Read,
    ) -> Result<Self, Refused> {
        let mut sources = Self {
            at: file_positions(verb, args),
            ..Self::default()
        };
        let mut held = 0;
        for at in sources.at.clone() {
            let path = &args[at];
            let bytes = if path == "-" {
                piped(verb, sources.files.contains_key(path), stdin)?
            } else if sources.files.contains_key(path) {
                continue;
            } else {
                read_file(Path::new(path)).map_err(|why| unread(path, &why, "Check the path."))?
            };
            held += bytes.len() as u64;
            if held > MAX_FILES_BYTES {
                return Err(Refused::resource(
                    "FCHEM-WK-BUDGET",
                    "the files are larger than 48 MiB together",
                    "Name fewer or smaller files.",
                ));
            }
            sources.files.insert(path.clone(), bytes);
        }
        if !verb.stamp.reads.is_empty() {
            let root = args.windows(2).find(|pair| pair[0] == "--root");
            sources.root = PathBuf::from(root.map_or(".", |pair| &pair[1]));
            for (name, which) in verb.stamp.reads {
                sources.take(PathBuf::from(name), (*name).to_owned(), *which, 0)?;
            }
        }
        if let Some(surroundings) = verb.stamp.surroundings {
            sources.surroundings = surroundings();
        }
        Ok(sources)
    }

    /// Read `path` below the root, and what it holds.
    ///
    /// Only a named input that is not there at all counts as absent, and the verb then says what is missing. Everything
    /// else that cannot be read is refused here. A verb that saw it as absent could take a freeze that it cannot read
    /// for no freeze.
    fn take(
        &mut self,
        path: PathBuf,
        name: String,
        which: Which,
        depth: usize,
    ) -> Result<(), Refused> {
        match self.take_entry(path.clone(), name.clone(), which, depth) {
            Err(refused) if which == Which::Baselines && depth > 0 => {
                let kind = Kind::Unreadable(refused);
                self.entries.push(Entry { path, name, kind });
                Ok(())
            }
            other => other,
        }
    }

    /// Why the baseline at `path` below the root could not be read, if it is there and could not.
    pub(crate) fn unreadable(&self, path: &Path) -> Option<&Refused> {
        self.entries.iter().find_map(|entry| match &entry.kind {
            Kind::Unreadable(refused) if path.starts_with(&entry.path) => Some(refused),
            _ => None,
        })
    }

    fn take_entry(
        &mut self,
        path: PathBuf,
        name: String,
        which: Which,
        depth: usize,
    ) -> Result<(), Refused> {
        let place = self.root.join(&path);
        let fix = "Repair it, or pass --root with an intact copy of the repository.";
        let unreadable = |why: &dyn std::fmt::Display| {
            Refused::usage(format!("cannot read {}: {why}", place.display()), fix)
        };
        let meta = match std::fs::symlink_metadata(&place) {
            Err(why)
                if depth == 0
                    && matches!(why.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) =>
            {
                self.entries.push(Entry {
                    path,
                    name,
                    kind: Kind::Absent,
                });
                return Ok(());
            }
            // The journey reader refuses links, and a copy would hide them from it.
            Ok(meta) if meta.is_symlink() && depth > 0 => {
                return Err(unreadable(&"it is a symbolic link"));
            }
            Ok(meta) if meta.is_symlink() => std::fs::metadata(&place),
            other => other,
        };
        let meta = meta.map_err(|why| unreadable(&why))?;
        if !meta.is_dir() {
            let bytes =
                read_file(&place).map_err(|why| unread(&place.display().to_string(), &why, fix))?;
            self.entries.push(Entry {
                path,
                name,
                kind: Kind::File(bytes),
            });
            return Ok(());
        }
        if depth == MAX_DEPTH {
            return Err(unreadable(&"it is too deep"));
        }
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&place).map_err(|why| unreadable(&why))? {
            let entry = entry.map_err(|why| unreadable(&why))?;
            let name = entry.file_name().into_string();
            let name = name.map_err(|_| unreadable(&"it holds a name that is not UTF-8"))?;
            // A link that leads nowhere may stand for a folder.
            let folder = entry.path().is_dir() || entry.path().is_symlink();
            if which.takes(&name, folder) {
                names.push(name);
            }
        }
        names.sort();
        self.entries.push(Entry {
            path: path.clone(),
            name,
            kind: Kind::Folder(names.len()),
        });
        for name in names {
            self.take(path.join(&name), name, which, depth + 1)?;
        }
        Ok(())
    }

    /// The contents of the file arguments, by position.
    pub(crate) fn parts<'a>(&'a self, args: &[String]) -> Vec<Part<'a>> {
        self.at
            .iter()
            .filter_map(|&at| Some((at, self.files.get(&args[at])?.as_slice())))
            .collect()
    }

    /// A digest of `inputs`, of what the stamp `reads`, and of the verb's surroundings.
    pub(crate) fn with_corpus(&self, inputs: &str, stamp: &Stamp) -> String {
        if stamp.reads.is_empty() {
            return inputs.to_owned();
        }
        let mut whole = inputs.as_bytes().to_vec();
        let mut part = |kind: u8, bytes: &[u8]| {
            whole.push(kind);
            whole.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            whole.extend_from_slice(bytes);
        };
        for entry in &self.entries {
            part(b'n', entry.name.as_bytes());
            match &entry.kind {
                Kind::Folder(entries) => part(b'd', &(*entries as u64).to_le_bytes()),
                Kind::File(bytes) => part(b'f', bytes),
                Kind::Absent => part(b'x', &[]),
                Kind::Unreadable(_) => part(b'u', &[]),
            }
        }
        whole.extend_from_slice(self.surroundings.as_bytes());
        format!("b3:{}", document_hash(&whole).to_hex())
    }

    /// What the stamp's `surroundings` said when the inputs were read.
    pub(crate) fn surroundings(&self) -> &str {
        &self.surroundings
    }

    /// The text of a file argument, or of standard input for `-`.
    pub(crate) fn text(&self, path: &str) -> std::io::Result<&str> {
        let bytes = self.files.get(path);
        as_text(bytes.ok_or_else(|| Error::other("it is not one of the files of this command"))?)
    }

    /// The text of a file that a captured input names together with its digest. `None` if the file has another digest.
    pub(crate) fn text_with_digest(path: &Path, blake3: &str) -> std::io::Result<Option<String>> {
        let bytes = read_file(path)?;
        if format!("b3:{}", document_hash(&bytes).to_hex()) != blake3 {
            return Ok(None);
        }
        as_text(&bytes).map(|text| Some(text.to_owned()))
    }

    /// Standard input, for a command that reads it itself. Empty if the verb did not ask for it.
    pub(crate) fn piped(&self) -> &[u8] {
        self.files.get("-").map_or(&[], Vec::as_slice)
    }

    /// `args` with each file replaced by its private copy.
    pub(crate) fn private(&self, args: &[String]) -> Result<Vec<String>, Refused> {
        let mut args = args.to_vec();
        for &at in &self.at {
            if let Some(place) = self.files.keys().position(|path| *path == args[at])
                && args[at] != "-"
            {
                args[at] = self.folder()?.join(file_name(place)).display().to_string();
            }
        }
        Ok(args)
    }

    /// The private copy of the root. `given` is the root as the verb reads its arguments.
    pub(crate) fn private_root(&self, given: &Path) -> Result<PathBuf, Refused> {
        if given != self.root {
            return Err(Refused::usage(
                "--root stands where another option needs its value",
                "Give every option its value.",
            ));
        }
        Ok(self.folder()?.join(ROOT))
    }

    fn folder(&self) -> Result<&Path, Refused> {
        if let Some(copy) = self.copy.get() {
            return Ok(&copy.0);
        }
        let copy = self.write().map_err(|why| {
            Refused::usage(
                format!(
                    "cannot copy the inputs to {}: {why}",
                    std::env::temp_dir().display()
                ),
                "Set TMPDIR to a folder that you can write to, with a few megabytes free.",
            )
        })?;
        Ok(&self.copy.get_or_init(|| copy).0)
    }

    fn write(&self) -> std::io::Result<Copy> {
        let copy = Copy(new_folder()?);
        for (i, (path, bytes)) in self.files.iter().enumerate() {
            if path != "-" {
                std::fs::write(copy.0.join(file_name(i)), bytes)?;
            }
        }
        let root = copy.0.join(ROOT);
        std::fs::create_dir(&root)?;
        for entry in &self.entries {
            let place = root.join(&entry.path);
            // A named input can lie some folders deep.
            if let Some(folder) = place.parent()
                && !matches!(entry.kind, Kind::Absent)
            {
                std::fs::create_dir_all(folder)?;
            }
            match &entry.kind {
                Kind::Folder(_) => std::fs::create_dir(place)?,
                Kind::File(bytes) => std::fs::write(place, bytes)?,
                // `unreadable` says so before anything looks for it in the copy.
                Kind::Absent | Kind::Unreadable(_) => {}
            }
        }
        Ok(copy)
    }

    /// `outcome` with the paths that the caller gave in place of those of the private copy.
    pub(crate) fn as_given(&self, outcome: Outcome) -> Outcome {
        let Some(Copy(folder)) = self.copy.get() else {
            return outcome;
        };
        let root = self.root.display().to_string();
        let mut names = vec![(folder.join(ROOT), root.trim_end_matches('/').to_owned())];
        for (i, path) in self.files.keys().enumerate() {
            names.push((folder.join(file_name(i)), path.clone()));
        }
        let plain = |text: String| {
            names.iter().fold(text, |text, (copy, given)| {
                text.replace(&*copy.to_string_lossy(), given)
            })
        };
        let quoted = |text: String| {
            names.iter().fold(text, |text, (copy, given)| {
                let copy = json::string(&copy.to_string_lossy());
                let given = json::string(given);
                text.replace(&copy[1..copy.len() - 1], &given[1..given.len() - 1])
            })
        };
        match outcome {
            Ok(payload) => Ok(quoted(payload)),
            Err(refused) => Err(Refused {
                what: plain(refused.what),
                fix: plain(refused.fix),
                payload: refused.payload.map(quoted),
                ..refused
            }),
        }
    }
}

const ROOT: &str = "root";

/// All names are equally long, so that none is the start of another.
fn file_name(i: usize) -> String {
    format!("input-{i:04}")
}

fn piped(verb: &Verb, again: bool, stdin: &mut dyn Read) -> Result<Vec<u8>, Refused> {
    if !verb.stdin {
        return Err(Refused::usage(
            format!(
                "`fchem {}` does not read standard input",
                verb.path.join(" ")
            ),
            "Save the input to a file and pass its path, so the result can record what it read.",
        ));
    }
    if again {
        return Err(Refused::usage(
            "only one input can be standard input",
            "Pass the other as a file.",
        ));
    }
    let bytes =
        read_some(stdin).map_err(|why| unread("standard input", &why, "Pipe a file in."))?;
    if as_text(&bytes).is_err() {
        return Err(Refused::usage(
            "standard input is not valid UTF-8",
            "Pipe in a UTF-8 file.",
        ));
    }
    Ok(bytes)
}

/// A new folder that only this user can open.
fn new_folder() -> std::io::Result<PathBuf> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    let mut tries = 0;
    loop {
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("fchem-{}-{next}", std::process::id()));
        // It fails if anything has this name, a link included.
        match builder.create(&path) {
            Ok(()) => {
                if let Ok(mut copies) = COPIES.lock() {
                    copies.push(path.clone());
                }
                return Ok(path);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists && tries < 100 => tries += 1,
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests;
