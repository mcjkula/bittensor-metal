//! Text as Python's `str` treats it: the whitespace of `str.isspace`, the line boundaries of
//! `str.splitlines`, and the newline translation of a text-mode read.

/// The lines of a text, without their boundaries: Python's `str.splitlines()`.
#[derive(Debug, Clone)]
pub(crate) struct Lines<'text> {
    /// The text not yet split.
    rest: &'text str,
}

impl<'text> Lines<'text> {
    /// The lines of `text`.
    pub(crate) const fn new(text: &'text str) -> Self {
        Self { rest: text }
    }
}

impl<'text> Iterator for Lines<'text> {
    type Item = &'text str;

    fn next(&mut self) -> Option<&'text str> {
        if self.rest.is_empty() {
            return None;
        }
        let Some(boundary) = self.rest.find(is_line_boundary) else {
            let line = self.rest;
            self.rest = "";
            return Some(line);
        };
        let (line, tail) = self.rest.split_at_checked(boundary)?;
        self.rest = match tail.strip_prefix("\r\n") {
            Some(after) => after,
            None => {
                let mut symbols = tail.chars();
                let _: Option<char> = symbols.next();
                symbols.as_str()
            }
        };
        Some(line)
    }
}

/// Whether `symbol` ends a line for Python's `str.splitlines`.
const fn is_line_boundary(symbol: char) -> bool {
    matches!(
        symbol,
        '\n' | '\r'
            | '\u{0B}'
            | '\u{0C}'
            | '\u{1C}'
            | '\u{1D}'
            | '\u{1E}'
            | '\u{85}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

/// Whether `symbol` is whitespace for Python's `str.isspace` and the `\s` of its `re` module.
///
/// The set is spelled out rather than taken from `char::is_whitespace`, which leaves out the four
/// ASCII separators from U+001C to U+001F that Python counts.
pub(crate) const fn is_space(symbol: char) -> bool {
    matches!(
        symbol,
        '\t' | '\n'
            | '\u{0B}'
            | '\u{0C}'
            | '\r'
            | '\u{1C}'..='\u{1F}'
            | ' '
            | '\u{85}'
            | '\u{A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
    )
}

/// `text` without leading and trailing whitespace: Python's `str.strip()`.
pub(crate) fn strip(text: &str) -> &str {
    text.trim_matches(is_space)
}

/// `text` without leading whitespace: what the `\s*` or `\s+` at the start of a Python pattern
/// consumes.
pub(crate) fn strip_space(text: &str) -> &str {
    text.trim_start_matches(is_space)
}

/// The first line of `text`, or `None` for a text without lines: Python's
/// `text.splitlines()[0]`.
pub(crate) fn first_line(text: &str) -> Option<&str> {
    Lines::new(text).next()
}

/// `text` with each `\r\n` and each lone `\r` replaced by `\n`, as Python reads text in universal
/// newline mode.
pub(crate) fn translate_newlines(text: String) -> String {
    if !text.contains('\r') {
        return text;
    }
    text.replace("\r\n", "\n").replace('\r', "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines of `text` as Python's `str.splitlines()` returns them.
    fn lines(text: &str) -> Vec<&str> {
        Lines::new(text).collect()
    }

    #[test]
    fn lines_match_python_splitlines() {
        assert_eq!(lines(""), Vec::<&str>::new());
        assert_eq!(lines("\n"), [""]);
        assert_eq!(lines("a\n\nb"), ["a", "", "b"]);
        assert_eq!(lines("a\r\nb\rc\n"), ["a", "b", "c"]);
        assert_eq!(lines("a\u{0B}b\u{0C}c\u{1C}d\u{85}e\u{2028}f"), ["a", "b", "c", "d", "e", "f"]);
        assert_eq!(lines("a\r\r\nb"), ["a", "", "b"]);
        assert_eq!(lines("a\t b\u{1F}c"), ["a\t b\u{1F}c"]);
    }

    #[test]
    fn strip_matches_python_strip() {
        assert_eq!(strip(" \t\u{1F}x y\u{A0}\u{3000}"), "x y");
        assert_eq!(strip("\u{200B}x"), "\u{200B}x");
        assert_eq!(strip_space("  .text  "), ".text  ");
    }

    #[test]
    fn first_line_is_absent_from_an_empty_text() {
        assert_eq!(first_line(""), None);
        assert_eq!(first_line("GNU ld 2.43\nCopyright"), Some("GNU ld 2.43"));
    }

    #[test]
    fn translate_newlines_matches_universal_newline_mode() {
        assert_eq!(translate_newlines(String::from("a\r\nb\rc\n")), "a\nb\nc\n");
        assert_eq!(translate_newlines(String::from("a\n")), "a\n");
    }
}
