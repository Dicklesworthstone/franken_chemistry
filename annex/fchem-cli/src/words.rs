//! `--args FILE`: a command line, or a part of one, from a file.
//!
//! The words of the file take the place of the option before anything else reads the command line. So the result holds
//! the full command, its digests are those of the typed command, and `fchem replay` works without the file.
//!
//! White space separates words. A word with spaces stands between single or double quotes, on one line, and is taken as
//! it is. `#` at the start of a word begins a comment. A backslash that ends a line is ignored, and so is a leading
//! `fchem` or `"$fchem_bin"`, so a command can be copied from the documentation. A `?` without quotes is a place that is
//! still open, as `fchem draft` writes it.

use std::path::Path;

use crate::envelope::Refused;
use crate::json::Value;
use crate::sources::{MAX_FILES_BYTES, read_file, unread};

const FLAG: &str = "--args";
const END: &str = "--";

/// The command line with the words of every named file in it. After `--` nothing is an option of `fchem`.
pub(crate) fn expand(args: &[String]) -> Result<Vec<String>, Refused> {
    expand_with(args, MAX_FILES_BYTES, |name| read_file(Path::new(name)))
}

/// When expansion fails we still need the requested output format. Treat an unread
/// `--args FILE` as one opaque word so its file name cannot become a formatting flag.
/// In an expanded command the only remaining `--args` words follow a literal `--`.
pub(crate) fn for_refusal(args: &[String]) -> impl Iterator<Item = &String> {
    let mut args = args.iter();
    let mut options = true;
    std::iter::from_fn(move || {
        let word = args.next()?;
        if options && word == FLAG {
            let _ = args.next();
        }
        options &= word != END;
        Some(word)
    })
}

fn args_too_large() -> Refused {
    Refused::resource(
        "FCHEM-WK-BUDGET",
        format!(
            "the --args files are larger than {} MiB together",
            MAX_FILES_BYTES >> 20
        ),
        "Name fewer or smaller --args files.",
    )
}

fn charge(held: u64, bytes: usize, limit: u64) -> Result<u64, Refused> {
    u64::try_from(bytes)
        .ok()
        .and_then(|size| held.checked_add(size))
        .filter(|&total| total <= limit)
        .ok_or_else(args_too_large)
}

fn expand_with(
    args: &[String],
    limit: u64,
    mut read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
) -> Result<Vec<String>, Refused> {
    let mut out = Vec::with_capacity(args.len());
    let mut args = args.iter();
    let mut options = true;
    let mut held = 0;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            FLAG if options => {
                let name = args.next().ok_or_else(|| {
                    Refused::usage(
                        "--args needs a value",
                        "Name a file that holds the command, such as --args question.args.",
                    )
                })?;
                let bytes = read(name).map_err(|e| {
                    unread(
                        name,
                        &e,
                        "Name a text file that holds the command. Its path starts at the current folder.",
                    )
                })?;
                held = charge(held, bytes.len(), limit)?;
                let words = from_bytes(name, bytes)?;
                options = !words.iter().any(|word| word == END);
                out.extend(words);
            }
            word => {
                options &= word != END;
                out.push(arg.clone());
            }
        }
    }
    Ok(out)
}

fn from_bytes(name: &str, bytes: Vec<u8>) -> Result<Vec<String>, Refused> {
    let text = String::from_utf8(bytes)
        .map_err(|_| Refused::usage(format!("{name} is not UTF-8 text"), "Save it as UTF-8."))?;
    // `fchem draft ... > FILE` leaves its refusal in the file, and the screen stays empty.
    let refusal = Value::parse(text.trim()).ok();
    let refusal = refusal.as_ref().and_then(|answer| answer.get("refusal"));
    let said = |field: &str| refusal.and_then(|one| one.get(field)?.as_str());
    if let (Some(what), Some(fix)) = (said("what"), said("fix")) {
        return Err(Refused::usage(
            format!("{name} holds no command but a refusal: {what}"),
            fix,
        ));
    }
    let wrong =
        |(line, what, fix): Fault| Refused::usage(format!("{name}, line {line}: {what}"), fix);
    let mut words = words(&text).map_err(wrong)?;
    if words.first().is_some_and(|first| {
        Path::new(&first.text)
            .file_name()
            .is_some_and(|file| file == "fchem" || file == "$fchem_bin")
    }) {
        words.remove(0);
    }
    let mut options = words.iter().take_while(|word| word.text != END);
    if let Some(word) = options.find(|word| word.text == FLAG) {
        return Err(wrong((
            word.line,
            "a file for --args cannot name another one".to_owned(),
            "Write the words of the other file here, or give --args twice on the command line.",
        )));
    }
    if words.is_empty() {
        return Err(Refused::usage(
            format!("{name} holds no command"),
            "Write a command into it as you would type it. Lines that start with # are comments.",
        ));
    }
    let open = open_places(&words);
    if !open.is_empty() {
        let count: usize = open.iter().map(|(.., count)| count).sum();
        let places: Vec<_> = open
            .iter()
            .map(|(line, option, count)| match count {
                1 => format!("line {line} {option}"),
                _ => format!("line {line} {option} ({count})"),
            })
            .collect();
        return Err(Refused::usage(
            format!(
                "{name} still has {count} open place{}: {}",
                if count == 1 { "" } else { "s" },
                places.join(", ")
            ),
            "Write what you know in the place of each ?. The lines above it say what is meant. A question mark that belongs to the command stands between quotes.",
        ));
    }
    Ok(words.into_iter().map(|word| word.text).collect())
}

/// Each line with a bare `?`: its number, the option before the `?`, and how many there are.
fn open_places(words: &[Word]) -> Vec<(usize, &str, usize)> {
    let mut found: Vec<(usize, &str, usize)> = Vec::new();
    let mut option = "";
    for word in words {
        if word.bare && word.text.starts_with("--") {
            option = &word.text;
        }
        if word.bare && word.text == "?" {
            match found.last_mut() {
                Some((line, last, count)) if *line == word.line && *last == option => *count += 1,
                _ => found.push((word.line, option, 1)),
            }
        }
    }
    found
}

/// The number of a line, what is wrong there, and what to do.
type Fault = (usize, String, &'static str);

struct Word {
    line: usize,
    text: String,
    /// No part of it stands between quotes.
    bare: bool,
}

/// The words of `text`.
fn words(text: &str) -> Result<Vec<Word>, Fault> {
    let mut found = Vec::new();
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (line, at) in text.lines().zip(1..) {
        let line = line.trim_end();
        let line = line
            .strip_suffix('\\')
            .filter(|before| before.is_empty() || before.ends_with(char::is_whitespace))
            .unwrap_or(line);
        let mut chars = line.chars();
        let mut word: Option<String> = None;
        let mut bare = true;
        while let Some(c) = chars.next() {
            match c {
                '#' if word.is_none() => break,
                '\'' | '"' => {
                    bare = false;
                    let word = word.get_or_insert_default();
                    loop {
                        match chars.next() {
                            Some(end) if end == c => break,
                            Some(inside) => word.push(inside),
                            None => {
                                return Err((
                                    at,
                                    format!("the quote {c} is not closed"),
                                    "Close it on the same line.",
                                ));
                            }
                        }
                    }
                }
                '\u{2018}'..='\u{201f}' | '\u{2013}' | '\u{2014}' if word.is_none() => {
                    return Err((
                        at,
                        format!(
                            "a word starts with {c}, which a word processor writes for a quote or two hyphens"
                        ),
                        "Type straight quotes and two hyphens, and save the file as plain text.",
                    ));
                }
                _ if c.is_whitespace() => {
                    found.extend(word.take().map(|text| Word {
                        line: at,
                        text,
                        bare,
                    }));
                    bare = true;
                }
                _ => word.get_or_insert_default().push(c),
            }
        }
        found.extend(word.map(|text| Word {
            line: at,
            text,
            bare,
        }));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::{charge, expand_with, open_places, words};

    fn list(items: &[&str]) -> Vec<String> {
        items.iter().map(|&word| word.to_owned()).collect()
    }

    fn plain(text: &str) -> Vec<String> {
        let Ok(found) = words(text) else {
            panic!("{text:?}");
        };
        found.into_iter().map(|word| word.text).collect()
    }

    #[test]
    fn a_leading_equals_sign_survives_shell_and_response_file_quoting() {
        let args = ["--recipe", "=sh", "--source", "=recipe.toml", "slot=one"];
        let printed = crate::robot::command_line(&args);
        assert_eq!(printed, "--recipe '=sh' --source '=recipe.toml' slot=one");
        assert_eq!(plain(&printed), list(&args));
    }

    #[test]
    fn a_file_is_split_as_a_shell_would_split_the_command() {
        for (text, expected) in [
            (
                "meso foam\n  --batch-g 100\n",
                &["meso", "foam", "--batch-g", "100"][..],
            ),
            (
                "--source 'made up: a pad' x",
                &["--source", "made up: a pad", "x"],
            ),
            ("--source \"it's dry\"", &["--source", "it's dry"]),
            ("a \\\n  b\\\n c \\  \n", &["a", "b\\", "c"]),
            ("# a comment\n--chi 0.3 # another 'one\n", &["--chi", "0.3"]),
            ("'' x", &["", "x"]),
            (
                "N'-methyl'amine 'two 'words",
                &["N-methylamine", "two words"],
            ),
            // Structures hold # and backslashes.
            ("CC#N C/C=C\\C '#6'", &["CC#N", "C/C=C\\C", "#6"]),
            (
                "\u{feff}formula\tparse\r\nH2O\r\n",
                &["formula", "parse", "H2O"],
            ),
            ("\n \n# nothing\n", &[]),
        ] {
            assert_eq!(plain(text), expected, "{text:?}");
        }
    }

    #[test]
    fn a_question_mark_without_quotes_is_an_open_place() {
        let text = "formula parse\n--a ? x ?\n# ? --b ?\n--c '?' \"?\" 1? ''? ?x\n\n?\n--d '--e' ? --f ?\n";
        let Ok(found) = words(text) else {
            panic!("no fault");
        };
        let open = open_places(&found);
        let expected = [(2, "--a", 2), (6, "--c", 1), (7, "--d", 1), (7, "--f", 1)];
        assert_eq!(open, expected);
    }

    #[test]
    fn a_fault_names_its_line() {
        for (text, line, about) in [
            ("a\nb 'c d\ne' f", 2, "the quote ' is not closed"),
            ("a\n\n\"b", 3, "the quote \" is not closed"),
            ("\u{2014}batch-g 100", 1, "a word starts with \u{2014}"),
            (
                "a\n--source \u{201c}made up\u{201d}",
                2,
                "a word starts with \u{201c}",
            ),
        ] {
            let Err((at, what, _)) = words(text) else {
                panic!("{text:?}");
            };
            assert!(
                at == line && what.starts_with(about),
                "{text:?}: line {at}, {what}"
            );
        }
    }

    #[test]
    fn aggregate_args_budget_counts_raw_bytes_and_repeated_names_before_parsing() {
        let read = |name: &str| match name {
            "part" => Ok(b"# test\nH2O\n".to_vec()), // 11 raw bytes, including the comment
            "bad" => Ok(vec![0xff]),
            "end" => Ok(b"--".to_vec()),
            other => panic!("unexpected read of {other}"),
        };
        let repeated = list(&["formula", "parse", "--args", "part", "--args", "part"]);
        assert_eq!(
            expand_with(&repeated, 22, read).unwrap(),
            list(&["formula", "parse", "H2O", "H2O"])
        );
        let malformed = list(&["--args", "part", "--args", "bad"]);
        for refusal in [
            charge(u64::MAX, 1, u64::MAX).unwrap_err(),
            expand_with(&repeated, 21, read).unwrap_err(),
            expand_with(&malformed, 11, read).unwrap_err(),
        ] {
            assert_eq!(refusal.exit, 3);
            assert_eq!(refusal.code, "FCHEM-WK-BUDGET");
            assert!(refusal.what.contains("48 MiB"));
        }
        let malformed = expand_with(&malformed, 12, read).unwrap_err();
        assert_eq!(malformed.exit, 1);
        assert!(malformed.what.contains("is not UTF-8 text"));

        // Both a literal and an expanded delimiter stop further file reads.
        let literal = list(&["--", "--args", "unreached"]);
        let expanded = list(&["--args", "end", "--args", "unreached"]);
        for args in [&literal, &expanded] {
            assert_eq!(expand_with(args, 2, read).unwrap(), literal);
        }
    }
}
