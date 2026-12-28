//! The public surface of a crate, read from its source text (BD-068.02; plan §44.4).
//!
//! One key for each public item: a function, type, constant, module or re-export, a method with its type, an item of a
//! public trait, and a `#[macro_export]` macro. A `pub use` group gives one key for each name in it. The key of an item
//! under `#[cfg(..)]` carries the condition, so lifting the condition is a new item and adding one is not. What a macro
//! call at item level expands to cannot be read here: the call and the macro's own text are keys, unless this crate
//! defines the macro without a `pub` in it. Modules that exist only under `cfg(test)` are left out.
//!
//! Not seen: a field or variant added to a public type, and an item reachable only because its module became public
//! (the module itself is a new key).

use std::collections::BTreeSet;

use super::PubApiSurface;
use crate::check_licenses::eval::{
    match_char_literal, match_quoted_string, match_raw_string, strip_comments,
};
use crate::journey::b3::digest;

const CONDITION: &str = " [cfg ";
/// Macros of the standard library that make no public item unless their text says `pub`.
const QUIET: [&str; 2] = ["compile_error", "thread_local"];

/// The public items of `files`, given as paths below `src/` with their text.
#[must_use]
pub fn extract_pub_items_from_sources(files: &[(String, String)]) -> PubApiSurface {
    let texts: Vec<(String, String)> = files
        .iter()
        .map(|(rel, raw)| {
            let module = rel.strip_suffix(".rs").unwrap_or(rel);
            let module = module.strip_suffix("/mod").unwrap_or(module);
            (module.replace('/', "::"), strip_comments(raw))
        })
        .collect();
    let (mut private, mut public) = (BTreeSet::new(), BTreeSet::new());
    let mut tests = BTreeSet::new();
    for (module, text) in &texts {
        sort_macros(text, &mut private, &mut public);
        let parent = match module.as_str() {
            "lib" | "main" => String::new(),
            other => format!("{other}::"),
        };
        test_modules(text, &parent, &mut tests);
    }
    let private: BTreeSet<String> = private.difference(&public).cloned().collect();
    let only_tests = |module: &str| {
        tests.iter().any(|t| {
            let below = module.strip_prefix(t.as_str());
            below.is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
        })
    };
    let mut out = BTreeSet::new();
    for (module, text) in texts.iter().filter(|(module, _)| !only_tests(module)) {
        let at = Place {
            module: module.clone(),
            ..Place::default()
        };
        walk(text, &at, &private, &mut out);
    }
    out
}

/// The items of `now` that `base` lacks. An item of `base` that only got a condition is not new.
#[must_use]
pub fn added_items(base: &PubApiSurface, now: &PubApiSurface) -> Vec<String> {
    now.iter()
        .filter(|key| {
            let known = |(item, _): (&str, &str)| base.contains(item);
            !base.contains(*key) && !key.split_once(CONDITION).is_some_and(known)
        })
        .cloned()
        .collect()
}

/// Where a run of items stands.
#[derive(Clone, Default)]
struct Place {
    module: String,
    /// The type of an `impl` or the name of a trait, with a trailing `::`.
    owner: String,
    /// The conditions of the enclosing items.
    cfg: Vec<String>,
    /// Items of a public trait are public without a word of their own.
    all_public: bool,
}

struct Item<'a> {
    attributes: Vec<&'a str>,
    /// The text up to the body or the semicolon.
    head: &'a str,
    body: Option<&'a str>,
}

fn walk(text: &str, at: &Place, private: &BTreeSet<String>, out: &mut PubApiSurface) {
    let mut from = 0;
    while let Some(item) = next_item(text, &mut from) {
        let mut cfg = at.cfg.clone();
        cfg.extend(item.attributes.iter().filter_map(|a| condition(a)));
        if cfg.iter().any(|c| needs_test(c)) {
            continue;
        }
        let end = if cfg.is_empty() {
            String::new()
        } else {
            format!("{CONDITION}{}]", cfg.join(" & "))
        };
        let key = |what: &str| format!("{}::{}{what}{end}", at.module, at.owner);
        let (public, kind, rest) = read_head(item.head);
        let public = public || at.all_public;
        let name = first_word(rest).0;
        let inside = |owner: String, all_public: bool| Place {
            module: at.module.clone(),
            owner,
            cfg: cfg.clone(),
            all_public,
        };
        match kind {
            "macro_rules" => {
                let name = first_word(rest.trim_start().trim_start_matches('!')).0;
                let exported = |a: &&str| squeeze(a).starts_with("#[macro_export");
                if item.attributes.iter().any(exported) {
                    out.insert(format!("macro_export::{name}{end}"));
                }
                let text = format!("{} {}", item.head, item.body.unwrap_or(""));
                if says_pub(&text) {
                    out.insert(key(&format!(
                        "macro_rules {name} ({})",
                        short_digest(&text)
                    )));
                }
            }
            "use" if public => {
                out.extend(use_paths(rest).iter().map(|p| key(&format!("use {p}"))));
            }
            "mod" => {
                if public {
                    out.insert(key(&format!("mod {name}")));
                }
                if let Some(body) = item.body {
                    let at = Place {
                        module: format!("{}::{name}", at.module),
                        ..inside(String::new(), false)
                    };
                    walk(body, &at, private, out);
                }
            }
            "impl" => {
                let owner = format!("{}::", impl_type(rest));
                walk(item.body.unwrap_or(""), &inside(owner, false), private, out);
            }
            "trait" if public => {
                out.insert(key(&format!("trait {name}")));
                let owner = format!("{name}::");
                walk(item.body.unwrap_or(""), &inside(owner, true), private, out);
            }
            "fn" | "struct" | "enum" | "union" | "type" | "const" | "static" | "extern"
                if public =>
            {
                let name = match first_word(rest) {
                    ("mut" | "crate", after) => first_word(after).0,
                    (name, _) => name,
                };
                out.insert(key(&format!("{kind} {name}")));
            }
            _ => {
                if let Some((name, arguments)) = macro_call(&item)
                    && !private.contains(name)
                    && !(QUIET.contains(&name) && !says_pub(&arguments))
                {
                    let id = short_digest(&arguments);
                    out.insert(key(&format!("{name}! ({id})")));
                }
            }
        }
    }
}

/// Sort the macros that `text` defines by whether their text says `pub`.
fn sort_macros(text: &str, private: &mut BTreeSet<String>, public: &mut BTreeSet<String>) {
    let mut from = 0;
    while let Some(item) = next_item(text, &mut from) {
        let (_, kind, rest) = read_head(item.head);
        let body = item.body.unwrap_or("");
        if kind == "macro_rules" {
            let name = first_word(rest.trim_start().trim_start_matches('!')).0;
            let set = if says_pub(item.head) || says_pub(body) {
                &mut *public
            } else {
                &mut *private
            };
            set.insert(name.to_owned());
        } else if kind == "mod" {
            sort_macros(body, private, public);
        }
    }
}

/// The modules in files of their own that `text` declares under `cfg(test)`, `parent` being the module of `text`.
fn test_modules(text: &str, parent: &str, out: &mut BTreeSet<String>) {
    let mut from = 0;
    while let Some(item) = next_item(text, &mut from) {
        let (_, kind, rest) = read_head(item.head);
        let for_tests = |a: &&str| condition(a).is_some_and(|c| needs_test(&c));
        if kind == "mod" && item.body.is_none() && item.attributes.iter().any(for_tests) {
            out.insert(format!("{parent}{}", first_word(rest).0));
        }
    }
}

fn needs_test(condition: &str) -> bool {
    condition == "test" || condition.starts_with("all(test,")
}

/// A short name for `text`, the same for any layout of it.
fn short_digest(text: &str) -> String {
    digest(squeeze(text).as_bytes()).chars().take(15).collect()
}

fn says_pub(text: &str) -> bool {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|word| word == "pub" || word == "vis")
}

/// The name and the text of a macro call at item level.
fn macro_call<'a>(item: &Item<'a>) -> Option<(&'a str, String)> {
    let (path, arguments) = item.head.split_once('!')?;
    let path = path.trim();
    let is_path = !path.is_empty()
        && path
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '$'));
    let name = path.rsplit(':').next()?;
    is_path.then(|| {
        let text = format!("{arguments} {}", item.body.unwrap_or(""));
        (name, text)
    })
}

/// The next item of `text` from `from` on, which moves past it.
fn next_item<'a>(text: &'a str, from: &mut usize) -> Option<Item<'a>> {
    let mut attributes = Vec::new();
    let start = loop {
        let rest = text.get(*from..)?;
        *from += rest.len() - rest.trim_start().len();
        let rest = &text[*from..];
        if rest.is_empty() {
            return None;
        }
        let bracket = match (rest.starts_with("#["), rest.starts_with("#![")) {
            (true, _) => *from + 1,
            (_, true) => *from + 2,
            _ => break *from,
        };
        let end = after_closing(text, bracket);
        if bracket == *from + 1 {
            attributes.push(&text[*from..end]);
        }
        *from = end;
    };
    let to_semicolon = matches!(
        read_head(&text[start..]).1,
        "use" | "const" | "static" | "type"
    );
    let mut i = start;
    while i < text.len() {
        match text.as_bytes()[i] {
            b';' | b'}' => {
                *from = i + 1;
                let head = &text[start..i];
                return Some(Item {
                    attributes,
                    head,
                    body: None,
                });
            }
            b'{' if !to_semicolon => {
                *from = after_closing(text, i);
                return Some(Item {
                    attributes,
                    head: &text[start..i],
                    body: text.get(i + 1..*from - 1),
                });
            }
            b'{' | b'(' | b'[' => i = after_closing(text, i),
            _ => i = after_token(text, i),
        }
    }
    *from = text.len();
    Some(Item {
        attributes,
        head: &text[start..],
        body: None,
    })
}

/// The byte after the bracket that closes the one at `open`.
fn after_closing(text: &str, open: usize) -> usize {
    let (mut depth, mut i) = (0_usize, open);
    while i < text.len() {
        match text.as_bytes()[i] {
            b'(' | b'[' | b'{' => {
                depth += 1;
                i += 1;
            }
            b')' | b']' | b'}' => {
                depth = depth.saturating_sub(1);
                i += 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => i = after_token(text, i),
        }
    }
    text.len()
}

/// The byte after the string or character literal at `i`, else after the one character there.
fn after_token(text: &str, i: usize) -> usize {
    match_raw_string(text, i)
        .or_else(|| match_quoted_string(text, i))
        .map(|(end, _)| end)
        .or_else(|| match_char_literal(text, i))
        .unwrap_or_else(|| i + text[i..].chars().next().map_or(1, char::len_utf8))
}

/// Whether an item is public outside the crate, the word that says what it is, and the text after that word.
fn read_head(head: &str) -> (bool, &str, &str) {
    let (mut public, mut rest) = (false, head);
    if let ("pub", after) = first_word(rest) {
        let after = after.trim_start();
        public = !after.starts_with('(');
        rest = if public {
            after
        } else {
            &after[after_closing(after, 0)..]
        };
    }
    loop {
        let (word, after) = first_word(rest);
        rest = match word {
            "async" | "default" | "safe" | "unsafe" => after,
            "const" if matches!(first_word(after).0, "async" | "extern" | "fn" | "unsafe") => after,
            "extern" => {
                let abi = after.trim_start().strip_prefix('"');
                let after = abi
                    .and_then(|a| a.split_once('"'))
                    .map_or(after, |(_, a)| a);
                if first_word(after).0 != "fn" {
                    return (public, "extern", after);
                }
                after
            }
            _ => return (public, word, after),
        };
    }
}

/// The word at the start of `text`, empty when there is none, and the text after it.
fn first_word(text: &str) -> (&str, &str) {
    let text = text.trim_start();
    let end = text
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(text.len());
    text.split_at(end)
}

/// The type of an `impl` header, its own arguments included.
fn impl_type(header: &str) -> String {
    let header = header.trim_start();
    let (mut depth, mut start, mut before) = (0_usize, 0, ' ');
    if header.starts_with('<') {
        for (i, c) in header.char_indices() {
            match c {
                '<' => depth += 1,
                '>' if !matches!(before, '-' | '=') => depth = depth.saturating_sub(1),
                _ => {}
            }
            before = c;
            if depth == 0 {
                start = i + 1;
                break;
            }
        }
    }
    let words: Vec<&str> = header[start..]
        .split_whitespace()
        .take_while(|w| *w != "where")
        .collect();
    words.concat()
}

/// Every path of a `use` tree.
fn use_paths(tree: &str) -> Vec<String> {
    let Some((prefix, rest)) = tree.split_once('{') else {
        let words: Vec<&str> = tree.split_whitespace().collect();
        return vec![words.join(" ")];
    };
    let prefix = squeeze(prefix);
    let inside = rest.trim_end().strip_suffix('}').unwrap_or(rest);
    let (mut paths, mut depth, mut start) = (Vec::new(), 0_usize, 0);
    let mut names = Vec::new();
    for (i, c) in inside.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                names.push(&inside[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    names.push(&inside[start..]);
    for name in names.into_iter().filter(|n| !n.trim().is_empty()) {
        for path in use_paths(name) {
            paths.push(match path.strip_prefix("self") {
                Some(renamed) if renamed.is_empty() || renamed.starts_with(' ') => {
                    format!("{}{renamed}", prefix.trim_end_matches("::"))
                }
                _ => format!("{prefix}{path}"),
            });
        }
    }
    paths
}

/// The condition of a `#[cfg(..)]` attribute.
fn condition(attribute: &str) -> Option<String> {
    let text = squeeze(attribute);
    Some(text.strip_prefix("#[cfg(")?.strip_suffix(")]")?.to_owned())
}

fn squeeze(text: &str) -> String {
    text.split_whitespace().collect()
}
