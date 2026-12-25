//! `--args FILE`: a command line, or a part of one, from a file.
//!
//! The words of the file take the place of the option before anything else reads the command line. So the result holds
//! the full command, its digests are those of the typed command, and `fchem replay` works without the file.
//!
//! White space separates words. A word with spaces stands between single or double quotes, on one line, and is taken as
//! it is. `#` at the start of a word begins a comment. A backslash that ends a line is ignored, and so is a leading
//! `fchem` or `"$fchem_bin"`, so a command can be copied from the documentation.

use std::path::Path;

use crate::envelope::Refused;
use crate::sources::{read_file, unread};

const FLAG: &str = "--args";
const END: &str = "--";

/// The command line with the words of every named file in it. After `--` nothing is an option of `fchem`.
pub(crate) fn expand(args: &[String]) -> Result<Vec<String>, Refused> {
    let mut out = Vec::with_capacity(args.len());
    let mut args = args.iter();
    let mut options = true;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            FLAG if options => {
                let name = args.next().ok_or_else(|| {
                    Refused::usage(
                        "--args needs a value",
                        "Name a file that holds the command, such as --args question.args.",
                    )
                })?;
                let words = from_file(name)?;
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

fn from_file(name: &str) -> Result<Vec<String>, Refused> {
    let bytes = read_file(Path::new(name)).map_err(|e| {
        unread(
            name,
            &e,
            "Name a text file that holds the command. Its path starts at the current folder.",
        )
    })?;
    let text = String::from_utf8(bytes)
        .map_err(|_| Refused::usage(format!("{name} is not UTF-8 text"), "Save it as UTF-8."))?;
    let wrong =
        |(line, what, fix): Fault| Refused::usage(format!("{name}, line {line}: {what}"), fix);
    let mut words = words(&text).map_err(wrong)?;
    if words.first().is_some_and(|(_, word)| {
        Path::new(word)
            .file_name()
            .is_some_and(|file| file == "fchem" || file == "$fchem_bin")
    }) {
        words.remove(0);
    }
    let mut options = words.iter().take_while(|(_, word)| word != END);
    if let Some((line, _)) = options.find(|(_, word)| word == FLAG) {
        return Err(wrong((
            *line,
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
    Ok(words.into_iter().map(|(_, word)| word).collect())
}

/// The number of a line, what is wrong there, and what to do.
type Fault = (usize, String, &'static str);

/// The words of `text`, each with the number of its line.
fn words(text: &str) -> Result<Vec<(usize, String)>, Fault> {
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
        while let Some(c) = chars.next() {
            match c {
                '#' if word.is_none() => break,
                '\'' | '"' => {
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
                _ if c.is_whitespace() => found.extend(word.take().map(|word| (at, word))),
                _ => word.get_or_insert_default().push(c),
            }
        }
        found.extend(word.map(|word| (at, word)));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::words;

    fn plain(text: &str) -> Vec<String> {
        let found = words(text).expect("no fault");
        found.into_iter().map(|(_, word)| word).collect()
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
            let (at, what, _) = words(text).expect_err(text);
            assert!(
                at == line && what.starts_with(about),
                "{text:?}: line {at}, {what}"
            );
        }
    }
}
