//! The name grammar of the generated interface.
//!
//! Covers identifiers in the three cases of C, the names a runtime's files and declarations take,
//! adjacent-word deduplication, field names, and derived Rust type names.

use core::fmt;

use crate::growth::{self, GrowError};

/// Most bytes one generated identifier holds.
pub const MAX_IDENTIFIER_BYTES: usize = 1 << 12;

/// Most type names one call of [`rust_types`] resolves.
pub const MAX_TYPE_NAMES: usize = 1 << 16;

/// Fewest letters in a numbered acronym that needs Pascal casing.
const MIN_ACRONYM_LETTERS: usize = 3;

/// Hex digits of the lower-case spellings.
const LOWER_HEX_DIGITS: &[u8] = b"0123456789abcdef";

/// Hex digits of the upper-case spelling.
const UPPER_HEX_DIGITS: &[u8] = b"0123456789ABCDEF";

/// Shift that brings a byte's high hex digit down.
const HIGH_NIBBLE_SHIFT: u8 = 4;

/// Mask of a byte's low hex digit.
const LOW_NIBBLE: u8 = 0x0F;

/// Trailing words NAME-8 bans in a type name.
const BANNED_WORDS: [&str; 14] = [
    "Manager", "Helper", "Handler", "Util", "Utils", "Data", "Info", "Wrapper", "Impl", "Base",
    "Object", "Context", "State", "Value",
];

/// Module names that NAME-9 bans, because they file an item under what it is not.
const BANNED_MODULES: [&str; 12] = [
    "base", "common", "core", "helper", "helpers", "misc", "prelude", "shared", "traits", "types",
    "util", "utils",
];

/// Names a field of C may not take bare: keywords of C and C++, and names the C library or
/// common platforms define as macros.
const BARE_IDENTIFIERS: [&str; 114] = [
    "_Alignas",
    "_Alignof",
    "_Atomic",
    "_BitInt",
    "_Bool",
    "_Complex",
    "_Decimal128",
    "_Decimal32",
    "_Decimal64",
    "_Generic",
    "_Imaginary",
    "_Noreturn",
    "alignas",
    "alignof",
    "and",
    "and_eq",
    "asm",
    "assert",
    "auto",
    "bitand",
    "bitor",
    "bool",
    "break",
    "case",
    "catch",
    "char",
    "char8_t",
    "char16_t",
    "char32_t",
    "class",
    "compl",
    "concept",
    "const",
    "consteval",
    "constexpr",
    "constinit",
    "const_cast",
    "continue",
    "co_await",
    "co_return",
    "co_yield",
    "decltype",
    "default",
    "delete",
    "do",
    "double",
    "dynamic_cast",
    "else",
    "enum",
    "errno",
    "explicit",
    "export",
    "extern",
    "false",
    "float",
    "for",
    "friend",
    "goto",
    "if",
    "inline",
    "int",
    "linux",
    "long",
    "mutable",
    "namespace",
    "new",
    "noexcept",
    "not",
    "not_eq",
    "nullptr",
    "operator",
    "or",
    "or_eq",
    "private",
    "protected",
    "public",
    "register",
    "reinterpret_cast",
    "requires",
    "restrict",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "static_assert",
    "static_cast",
    "stderr",
    "stdin",
    "stdout",
    "struct",
    "switch",
    "template",
    "this",
    "thread_local",
    "throw",
    "true",
    "try",
    "typedef",
    "typeid",
    "typename",
    "typeof",
    "typeof_unqual",
    "union",
    "unix",
    "unsigned",
    "using",
    "virtual",
    "void",
    "volatile",
    "wchar_t",
    "while",
    "xor",
    "xor_eq",
];

/// Reasons a name is not derived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameError {
    /// The source holds no letter or digit, so it names nothing.
    Empty,
    /// A collection of names did not grow; the inner error says why.
    Growth(GrowError),
    /// A Cargo crate name does not follow Cargo package identifier syntax.
    InvalidCrateName,
    /// A Cargo crate name (or its derived `-c` / `-link-root` package) collides with a core
    /// dependency crate name.
    ReservedCrateName,
}

/// The letter case of a generated identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// `UpperCamelCase`, words joined.
    Pascal,
    /// `lower_snake_case`.
    Snake,
    /// `UPPER_SNAKE_CASE`.
    Upper,
}

/// The names a runtime's generated files, declarations, and Cargo crates start with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeName {
    /// Short snake-case runtime stem, such as `subtensor` or `forms`.
    pub stem: String,
    /// The stem of the generated header file, such as `bittensor_subtensor`.
    pub file_stem: String,
    /// The C include guard macro, such as `BITTENSOR_SUBTENSOR_H`.
    pub header_guard: String,
    /// The prefix of each C function, such as `bt_subtensor_`.
    pub fn_prefix: String,
    /// The prefix of each C type, such as `BtSubtensor`.
    pub type_prefix: String,
    /// The prefix of each C macro, such as `BT_SUBTENSOR_`.
    pub macro_prefix: String,
    /// The base Cargo package name, such as `bittensor-node-subtensor`.
    pub crate_name: String,
}

impl RuntimeName {
    /// Returns the names of the runtime whose `spec_name` is `spec_name`.
    pub fn derive(spec_name: &[u8]) -> Result<Self, NameError> {
        Self::derive_with_options(spec_name, None, None)
    }

    /// Returns the names of the runtime whose `spec_name` is `spec_name`, with optional overrides
    /// for the short identifier stem and base Cargo crate name.
    pub fn derive_with_options(
        spec_name: &[u8],
        prefix_override: Option<&[u8]>,
        crate_name_override: Option<&str>,
    ) -> Result<Self, NameError> {
        let full_separated = replace_hyphens(spec_name)?;
        let full_snake = identifier(&full_separated, Case::Snake)?;
        let stem_source = match prefix_override {
            Some(custom) => replace_hyphens(custom)?,
            None => strip_node_prefix(&full_separated),
        };
        let stem = match identifier(&stem_source, Case::Snake) {
            Ok(derived) => derived,
            Err(NameError::Empty) if prefix_override.is_none() => full_snake.clone(),
            Err(failure) => return Err(failure),
        };
        let pascal = identifier(stem.as_bytes(), Case::Pascal)?;
        let upper = identifier(stem.as_bytes(), Case::Upper)?;
        let stem_copy = stem.clone();
        let crate_name = match crate_name_override {
            Some(custom) => {
                if custom.is_empty() {
                    return Err(NameError::Empty);
                }
                if custom.len() > MAX_IDENTIFIER_BYTES {
                    return Err(NameError::Growth(GrowError::LimitReached));
                }
                validate_crate_name(custom)?;
                String::from(custom)
            }
            None => {
                let candidate = format!("bittensor-{}", full_snake.replace('_', "-"));
                if is_reserved_crate_name(&candidate) {
                    format!("{candidate}-runtime")
                } else {
                    candidate
                }
            }
        };
        Ok(Self {
            stem,
            file_stem: format!("bittensor_{stem_copy}"),
            header_guard: format!("BITTENSOR_{upper}_H"),
            fn_prefix: format!("bt_{stem_copy}_"),
            type_prefix: format!("Bt{pascal}"),
            macro_prefix: format!("BT_{upper}_"),
            crate_name,
        })
    }
}

/// Core and external dependency names (normalized with `_`) that generated package names and
/// their `-c` / `-link-root` siblings must not collide with.
const RESERVED_CRATE_IDENTS: [&str; 8] = [
    "bittensor_c",
    "bittensor_crypto",
    "bittensor_metadata",
    "bittensor_runtime",
    "bittensor_scale",
    "bittensor_subtensor",
    "bittensor_weights",
    "zeroize",
];

/// Returns whether `name`, `<name>-c`, or `<name>-link-root` collides with a core dependency.
fn is_reserved_crate_name(name: &str) -> bool {
    let normalized = name.replace('-', "_");
    let c_normalized = format!("{normalized}_c");
    let root_normalized = format!("{normalized}_link_root");
    RESERVED_CRATE_IDENTS.iter().any(|reserved| {
        normalized.eq_ignore_ascii_case(reserved)
            || c_normalized.eq_ignore_ascii_case(reserved)
            || root_normalized.eq_ignore_ascii_case(reserved)
    })
}

/// Validates that `name` is a legal Cargo package name and that neither `name`, `<name>-c`, nor
/// `<name>-link-root` collides with any dependency declared in generated manifests.
fn validate_crate_name(name: &str) -> Result<(), NameError> {
    let Some((&first, rest)) = name.as_bytes().split_first() else {
        return Err(NameError::Empty);
    };
    if !first.is_ascii_alphabetic()
        || !rest.iter().all(|&byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err(NameError::InvalidCrateName);
    }
    if is_reserved_crate_name(name) {
        return Err(NameError::ReservedCrateName);
    }
    Ok(())
}

/// Replaces ASCII `-` bytes with `_` within [`MAX_IDENTIFIER_BYTES`].
fn replace_hyphens(source: &[u8]) -> Result<Vec<u8>, NameError> {
    if source.len() > MAX_IDENTIFIER_BYTES {
        return Err(NameError::Growth(GrowError::LimitReached));
    }
    let mut separated =
        growth::with_room(source.len(), MAX_IDENTIFIER_BYTES).map_err(NameError::Growth)?;
    for &byte in source {
        let mapped = if byte == b'-' { b'_' } else { byte };
        growth::push(&mut separated, mapped, MAX_IDENTIFIER_BYTES).map_err(NameError::Growth)?;
    }
    Ok(separated)
}

/// Strips a leading `node_` prefix from `separated` when non-empty bytes remain.
fn strip_node_prefix(separated: &[u8]) -> Vec<u8> {
    if let Some(rest) = separated.strip_prefix(b"node_")
        && rest.iter().any(|&byte| byte != b'_')
    {
        return Vec::from(rest);
    }
    Vec::from(separated)
}

/// The name of a field: its source name, or a name from its position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldName<'source> {
    /// The scale-info name of the field.
    Source(&'source [u8]),
    /// The position of an unnamed field among several, written `field_<position>`.
    Position(usize),
}

impl<'source> FieldName<'source> {
    /// Returns the name of the field at `index` of `field_count` fields whose scale-info name is
    /// `source`: the source name, `value` for the only field, or its position.
    pub const fn new(source: Option<&'source [u8]>, field_count: usize, index: usize) -> Self {
        match source {
            Some(name) => Self::Source(name),
            None if field_count == 1 => Self::Source(b"value"),
            None => Self::Position(index),
        }
    }
}

impl fmt::Display for FieldName<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Source(name) => {
                for &byte in name {
                    fmt::Write::write_char(f, char::from(byte))?;
                }
                Ok(())
            }
            Self::Position(index) => write!(f, "field_{index}"),
        }
    }
}

/// The kind of a scale-info definition, which names what replaces a banned word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefinitionKind {
    /// A struct, whose noun is `Fields`.
    Composite,
    /// An enum, whose noun is `Kind`.
    Variant,
    /// Any other definition, which has no noun.
    Plain,
}

/// One scale-info type that takes a Rust name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeName<'source> {
    /// The scale-info path, its last segment the type's name.
    pub path: &'source [&'source [u8]],
    /// The kind of its definition.
    pub kind: DefinitionKind,
}

/// Reasons a Rust type name cannot be derived.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RustNameError {
    /// The names did not grow; the inner error says why.
    Growth(GrowError),
    /// A type has an empty path.
    Pathless,
    /// Two types of one module take the same Rust name; the paths of both.
    UnresolvableCollision {
        /// The scale-info path of the first type.
        first: String,
        /// The scale-info path of the second type.
        second: String,
    },
}

/// An identifier being spelled directly into a caller-owned string.
#[derive(Debug)]
struct Spelling<'output> {
    /// The ASCII text written so far.
    output: &'output mut String,
    /// The case being written.
    case: Case,
    /// Whether the next letter starts a word.
    word_start: bool,
}

impl Spelling<'_> {
    /// Spells `byte`, whose neighbours in the source are `previous` and `next`.
    fn byte(&mut self, byte: u8, previous: Option<u8>, next: Option<u8>) -> Result<(), NameError> {
        if byte == b'_' {
            if next.is_some() {
                self.separate()?;
            }
            self.word_start = true;
            return Ok(());
        }
        if !byte.is_ascii_alphanumeric() {
            self.separate()?;
            let digits = match self.case {
                Case::Upper => UPPER_HEX_DIGITS,
                Case::Pascal | Case::Snake => LOWER_HEX_DIGITS,
            };
            let mark = if self.case == Case::Upper { b'X' } else { b'x' };
            let high = digits.get(usize::from(byte >> HIGH_NIBBLE_SHIFT)).copied().unwrap_or(b'0');
            let low = digits.get(usize::from(byte & LOW_NIBBLE)).copied().unwrap_or(b'0');
            for spelled in [mark, high, low] {
                self.push(spelled)?;
            }
            self.word_start = true;
            return Ok(());
        }
        let previous_lower = previous.is_some_and(|before| before.is_ascii_lowercase());
        let previous_upper = previous.is_some_and(|before| before.is_ascii_uppercase());
        let previous_digit = previous.is_some_and(|before| before.is_ascii_digit());
        let next_lower = next.is_some_and(|after| after.is_ascii_lowercase());
        let upper = byte.is_ascii_uppercase();
        let capital_step = previous_lower || (previous_upper && next_lower);
        let after_digit = previous_digit && byte.is_ascii_alphabetic();
        let new_word = (upper && capital_step) || after_digit;
        let boundary = !self.output.is_empty() && new_word;
        if boundary {
            self.separate()?;
        }
        let capital = match self.case {
            Case::Upper => true,
            Case::Pascal => self.word_start || boundary,
            Case::Snake => false,
        };
        let spelled = if capital { byte.to_ascii_uppercase() } else { byte.to_ascii_lowercase() };
        self.push(spelled)?;
        self.word_start = false;
        Ok(())
    }

    /// Writes one underscore between words, except in Pascal case, at the start, or after one.
    fn separate(&mut self) -> Result<(), NameError> {
        match self.output.as_bytes().last() {
            Some(&last) if last != b'_' && self.case != Case::Pascal => self.push(b'_'),
            Some(_) | None => Ok(()),
        }
    }

    /// Appends one ASCII byte.
    fn push(&mut self, byte: u8) -> Result<(), NameError> {
        if self.output.len() >= MAX_IDENTIFIER_BYTES {
            return Err(NameError::Growth(GrowError::LimitReached));
        }
        let Ok(()) = self.output.try_reserve(1) else {
            return Err(NameError::Growth(GrowError::OutOfMemory));
        };
        if self.output.len() < self.output.capacity() {
            self.output.push(char::from(byte));
        }
        Ok(())
    }
}

/// Writes `source` as an identifier in `case` into `writer`, replacing its previous contents.
pub fn identifier_into(source: &[u8], case: Case, writer: &mut String) -> Result<(), NameError> {
    writer.clear();
    let Some(end) = source.iter().rposition(|&byte| byte != b'_') else {
        return Err(NameError::Empty);
    };
    let source = source.get(..=end).ok_or(NameError::Empty)?;
    let first_non_underscore = source.iter().copied().find(|&byte| byte != b'_');
    let Some(first) = first_non_underscore else { return Err(NameError::Empty) };
    let mut spelling = Spelling { output: writer, case, word_start: true };
    if first.is_ascii_digit() {
        let prefix: &[u8] = match case {
            Case::Pascal => b"X",
            Case::Snake => b"x_",
            Case::Upper => b"X_",
        };
        for &byte in prefix {
            spelling.push(byte)?;
        }
    }
    for (index, &byte) in source.iter().enumerate() {
        let previous = index.checked_sub(1).and_then(|before| source.get(before)).copied();
        let next = index.checked_add(1).and_then(|after| source.get(after)).copied();
        spelling.byte(byte, previous, next)?;
    }
    if spelling.output.is_empty() {
        return Err(NameError::Empty);
    }
    Ok(())
}

/// Returns `source` as an identifier in `case`.
///
/// Words split at an underscore, at a lower-to-upper step, before the last capital of a capital
/// run that a lower letter follows, and at a digit-to-letter step. A byte that is neither a
/// letter, a digit nor an underscore becomes `x` and its two hex digits. A leading digit takes a
/// prefix, so the result is an identifier.
pub fn identifier(source: &[u8], case: Case) -> Result<String, NameError> {
    let mut output = String::new();
    let estimate = source.len().min(MAX_IDENTIFIER_BYTES);
    let Ok(()) = output.try_reserve(estimate) else {
        return Err(NameError::Growth(GrowError::OutOfMemory));
    };
    identifier_into(source, case, &mut output)?;
    Ok(output)
}

/// Returns `source` as a C field name: snake case, with an underscore after a name C, C++ or
/// the platform reserves.
pub fn c_field_identifier(source: &[u8]) -> Result<String, NameError> {
    let mut normalized = identifier(source, Case::Snake)?;
    if BARE_IDENTIFIERS.contains(&normalized.as_str()) {
        normalized.push('_');
    }
    Ok(normalized)
}

/// Removes adjacent duplicate words and concatenated-word stutters from a `PascalCase` identifier.
///
/// Collapses repeats such as `DigestDigestItem` -> `DigestItem`,
/// `CheckMortalityCheckMortality` -> `CheckMortality`, and
/// `MultiaddressMultiAddress` -> `MultiAddress`.
pub fn dedup_pascal(text: &str) -> String {
    let words = split_pascal_words(text);
    let reduced = collapse_adjacent_words(words);
    let mut output = String::with_capacity(text.len());
    for word in reduced {
        output.push_str(word);
    }
    output
}

/// Removes adjacent duplicate words and concatenated-word stutters from a `snake_case` identifier.
pub fn dedup_snake(text: &str) -> String {
    let words: Vec<&str> = text.split('_').filter(|word| !word.is_empty()).collect();
    let reduced = collapse_adjacent_words(words);
    reduced.join("_")
}

/// Removes adjacent duplicate words and concatenated-word stutters from an `UPPER_SNAKE_CASE`
/// identifier.
pub fn dedup_upper(text: &str) -> String {
    let words: Vec<&str> = text.split('_').filter(|word| !word.is_empty()).collect();
    let reduced = collapse_adjacent_words(words);
    reduced.join("_")
}

/// Splits a `PascalCase` ASCII string into word slices.
fn split_pascal_words(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut words = Vec::new();
    let mut start: usize = 0;
    for index in 1..bytes.len() {
        let current = bytes.get(index).copied().unwrap_or(0);
        let previous = bytes.get(index.saturating_sub(1)).copied().unwrap_or(0);
        let next = bytes.get(index.saturating_add(1)).copied();
        let acronym_end =
            previous.is_ascii_uppercase() && next.is_some_and(|after| after.is_ascii_lowercase());
        let upper_step =
            current.is_ascii_uppercase() && (previous.is_ascii_lowercase() || acronym_end);
        let digit_step = previous.is_ascii_digit() && current.is_ascii_alphabetic();
        if upper_step || digit_step {
            if let Some(word) = text.get(start..index) {
                words.push(word);
            }
            start = index;
        }
    }
    if let Some(tail) = text.get(start..)
        && !tail.is_empty()
    {
        words.push(tail);
    }
    words
}

/// Collapses adjacent repeated word runs and single-vs-multi-word concatenations.
fn collapse_adjacent_words(mut words: Vec<&str>) -> Vec<&str> {
    let mut changed = true;
    // Bound: every iteration that sets `changed` strictly decreases `words.len()`.
    while changed && words.len() > 1 {
        changed = false;
        if let Some(next) = collapse_one_pass(&words) {
            words = next;
            changed = true;
        }
    }
    words
}

/// Finds and removes the first adjacent duplicate run or compound stutter in `words`.
fn collapse_one_pass<'text>(words: &[&'text str]) -> Option<Vec<&'text str>> {
    let count = words.len();
    for span in (1..=count / 2).rev() {
        for start in 0..=count.saturating_sub(span.saturating_mul(2)) {
            let left = words.get(start..start.saturating_add(span))?;
            let right = words
                .get(start.saturating_add(span)..start.saturating_add(span.saturating_mul(2)))?;
            if words_eq_ascii(left, right) {
                return Some(skip_range(words, start, start.saturating_add(span)));
            }
        }
    }
    for index in 0..count {
        let single = *words.get(index)?;
        for span in 2..=count.saturating_sub(index.saturating_add(1)) {
            let following =
                words.get(index.saturating_add(1)..index.saturating_add(1).saturating_add(span))?;
            if matches_concat_ascii(single, following) {
                return Some(skip_range(words, index, index.saturating_add(1)));
            }
        }
    }
    None
}

/// Returns whether two word slices match ASCII case-insensitively element by element.
fn words_eq_ascii(left: &[&str], right: &[&str]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    // reason: both slices have the exact same length, checked above.
    left.iter().zip(right).all(|(first, second)| first.eq_ignore_ascii_case(second))
}

/// Returns whether `single` equals the concatenation of `parts` ASCII case-insensitively.
fn matches_concat_ascii(single: &str, parts: &[&str]) -> bool {
    let total: usize = parts.iter().map(|part| part.len()).sum();
    if single.len() != total {
        return false;
    }
    let mut offset: usize = 0;
    for part in parts {
        let end = offset.saturating_add(part.len());
        let Some(slice) = single.get(offset..end) else { return false };
        if !slice.eq_ignore_ascii_case(part) {
            return false;
        }
        offset = end;
    }
    true
}

/// Returns a copy of `words` omitting `[start..end)`.
fn skip_range<'text>(words: &[&'text str], start: usize, end: usize) -> Vec<&'text str> {
    let mut output = Vec::with_capacity(words.len().saturating_sub(end.saturating_sub(start)));
    if let Some(prefix) = words.get(..start) {
        output.extend_from_slice(prefix);
    }
    if let Some(suffix) = words.get(end..) {
        output.extend_from_slice(suffix);
    }
    output
}

/// Returns the derived Rust name of each type of `types`, in order.
///
/// A name that ends in a word NAME-8 bans loses that word. Where that leaves nothing, or a name
/// another type of the same module holds, the word becomes the noun of the definition kind:
/// `Fields` for a composite, `Kind` for a variant. Types live in the module of their path, so
/// only names within one module collide. An initial run of three or more capitals followed
/// by a digit takes Pascal case before collision checks.
pub fn rust_types(types: &[TypeName<'_>]) -> Result<Vec<String>, RustNameError> {
    let mut full_names =
        growth::with_room(types.len(), MAX_TYPE_NAMES).map_err(RustNameError::Growth)?;
    let mut stems =
        growth::with_room(types.len(), MAX_TYPE_NAMES).map_err(RustNameError::Growth)?;
    for ty in types {
        let (name, module) = ty.path.split_last().ok_or(RustNameError::Pathless)?;
        growth::push(&mut full_names, (module, spell(name)), MAX_TYPE_NAMES)
            .map_err(RustNameError::Growth)?;
        let stem = banned_stem(name).map(spell);
        growth::push(&mut stems, stem.map(|stem| (module, stem)), MAX_TYPE_NAMES)
            .map_err(RustNameError::Growth)?;
    }
    full_names.sort_unstable();
    let mut sorted_stems: Vec<(&[&[u8]], &str)> =
        stems.iter().flatten().map(|(module, stem)| (*module, stem.as_str())).collect();
    sorted_stems.sort_unstable();
    let mut chosen =
        growth::with_room(types.len(), MAX_TYPE_NAMES).map_err(RustNameError::Growth)?;
    // reason: `stems` holds one entry per type.
    for (index, (ty, stem)) in types.iter().zip(&stems).enumerate() {
        let (name, module) = ty.path.split_last().ok_or(RustNameError::Pathless)?;
        let spelled = match stem {
            None => spell(name),
            Some((_, stem)) => {
                let key = (module, stem.as_str());
                let shared = sorted_stems.partition_point(|&entry| entry < key);
                let once = sorted_stems.partition_point(|&entry| entry <= key);
                let free = !stem.is_empty()
                    && full_names
                        .binary_search_by(|(path, untrimmed)| (*path, untrimmed.as_str()).cmp(&key))
                        .is_err()
                    && once.checked_sub(shared) == Some(1);
                match (free, ty.kind) {
                    (false, DefinitionKind::Plain) if stem.is_empty() => String::from("Item"),
                    (true, _) | (false, DefinitionKind::Plain) => stem.clone(),
                    (false, DefinitionKind::Composite) => format!("{stem}Fields"),
                    (false, DefinitionKind::Variant) => format!("{stem}Kind"),
                }
            }
        };
        growth::push(&mut chosen, (module, spelled, index), MAX_TYPE_NAMES)
            .map_err(RustNameError::Growth)?;
    }
    let mut order: Vec<&(&[&[u8]], String, usize)> = chosen.iter().collect();
    order.sort_unstable();
    let mut previous: Option<&(&[&[u8]], String, usize)> = None;
    for entry in order {
        match previous {
            Some(earlier) if earlier.0 == entry.0 && earlier.1 == entry.1 => {
                return Err(collision(types, earlier.2, entry.2));
            }
            Some(_) | None => previous = Some(entry),
        }
    }
    Ok(chosen.into_iter().map(|(_, spelled, _)| spelled).collect())
}

/// Returns the collision of the types at `first` and `second`, by their paths.
fn collision(types: &[TypeName<'_>], first: usize, second: usize) -> RustNameError {
    RustNameError::UnresolvableCollision {
        first: indexed_path(types, first),
        second: indexed_path(types, second),
    }
}

/// Returns the scale-info path of the type at `index`, or nothing when there is none.
fn indexed_path(types: &[TypeName<'_>], index: usize) -> String {
    match types.get(index) {
        Some(ty) => path_text(ty),
        None => String::new(),
    }
}

/// Spells a native type, casing a leading numbered acronym as one Pascal word.
fn spell(bytes: &[u8]) -> String {
    let capitals = bytes.iter().take_while(|byte| byte.is_ascii_uppercase()).count();
    let numbered =
        capitals >= MIN_ACRONYM_LETTERS && bytes.get(capitals).is_some_and(u8::is_ascii_digit);
    let mut spelled = String::with_capacity(bytes.len());
    for (index, &byte) in bytes.iter().enumerate() {
        let letter = if numbered && (1..capitals).contains(&index) {
            byte.to_ascii_lowercase()
        } else {
            byte
        };
        spelled.push(char::from(letter));
    }
    spelled
}

/// Returns whether NAME-9 bans `module` as a module name.
pub fn is_banned_module(module: &str) -> bool {
    BANNED_MODULES.contains(&module)
}

/// Returns `name` without its banned trailing word, or `None` when it ends in none.
pub fn banned_stem(name: &[u8]) -> Option<&[u8]> {
    BANNED_WORDS.iter().filter_map(|word| name.strip_suffix(word.as_bytes())).next()
}

/// Returns the scale-info path of `ty`, its segments joined with `::`.
fn path_text(ty: &TypeName<'_>) -> String {
    let segments: Vec<String> = ty
        .path
        .iter()
        .map(|segment| segment.iter().map(|&byte| char::from(byte)).collect())
        .collect();
    segments.join("::")
}

#[cfg(test)]
mod tests {
    use allocators::{AllocationCounts, CountingSystem};

    use super::*;

    #[test]
    fn spelling_identifiers_into_a_warmed_buffer_makes_zero_allocations() {
        let mut output = String::new();
        identifier_into(b"EIP1559Transaction", Case::Snake, &mut output).unwrap();
        let before = CountingSystem::counts();
        identifier_into(b"12345678Value", Case::Snake, &mut output).unwrap();
        let after = CountingSystem::counts();
        assert_eq!(output, "x_12345678_value");
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    /// One field naming test case.
    struct FieldCase {
        /// The scale-info name.
        source: Option<&'static [u8]>,
        /// The number of fields.
        count: usize,
        /// The position of the field.
        index: usize,
        /// The name written.
        expected: String,
    }

    #[test]
    fn c_field_names_avoid_preprocessor_names() {
        for source in ["unix", "class", "restrict"] {
            assert_eq!(c_field_identifier(source.as_bytes()), Ok(format!("{source}_")));
        }
        for (source, expected) in [("NULL", "null"), ("EOF", "eof"), ("BUFSIZ", "bufsiz")] {
            assert_eq!(c_field_identifier(source.as_bytes()).as_deref(), Ok(expected));
        }
    }

    #[test]
    fn c_identifiers_separate_digit_to_letter_runs_and_own_digit_prefixes() {
        let eip = b"EIP1559Transaction";
        assert_eq!(identifier(eip, Case::Pascal).as_deref(), Ok("Eip1559Transaction"));
        assert_eq!(identifier(b"12345678Value", Case::Snake).as_deref(), Ok("x_12345678_value"));
        assert_eq!(identifier(eip, Case::Snake).as_deref(), Ok("eip1559_transaction"));
    }

    #[test]
    fn identifiers_spell_other_bytes_in_hex_and_reject_an_empty_source() {
        assert_eq!(identifier(b"a-b", Case::Snake).as_deref(), Ok("a_x2db"));
        assert_eq!(identifier(b"a-b", Case::Upper).as_deref(), Ok("A_X2DB"));
        assert_eq!(identifier(b"", Case::Snake), Err(NameError::Empty));
        assert_eq!(identifier(b"___", Case::Pascal), Err(NameError::Empty));
        let long = vec![b'a'; MAX_IDENTIFIER_BYTES];
        assert_eq!(identifier(&long, Case::Snake).map(|name| name.len()), Ok(MAX_IDENTIFIER_BYTES));
        let longer = vec![b'a'; MAX_IDENTIFIER_BYTES + 1];
        assert_eq!(
            identifier(&longer, Case::Snake),
            Err(NameError::Growth(GrowError::LimitReached))
        );
    }

    #[test]
    fn runtime_names_derive_from_the_spec_name() {
        let names = RuntimeName::derive(b"node-subtensor").unwrap();
        assert_eq!(names.stem, "subtensor");
        assert_eq!(names.file_stem, "bittensor_subtensor");
        assert_eq!(names.header_guard, "BITTENSOR_SUBTENSOR_H");
        assert_eq!(names.fn_prefix, "bt_subtensor_");
        assert_eq!(names.type_prefix, "BtSubtensor");
        assert_eq!(names.macro_prefix, "BT_SUBTENSOR_");
        assert_eq!(names.crate_name, "bittensor-node-subtensor");

        let forms = RuntimeName::derive(b"forms").unwrap();
        assert_eq!(forms.stem, "forms");
        assert_eq!(forms.file_stem, "bittensor_forms");
        assert_eq!(forms.header_guard, "BITTENSOR_FORMS_H");
        assert_eq!(forms.fn_prefix, "bt_forms_");
        assert_eq!(forms.type_prefix, "BtForms");
        assert_eq!(forms.macro_prefix, "BT_FORMS_");
        assert_eq!(forms.crate_name, "bittensor-forms");

        let bare_node = RuntimeName::derive(b"node-").unwrap();
        assert_eq!(bare_node.stem, "node");
        assert_eq!(bare_node.file_stem, "bittensor_node");

        let overridden = RuntimeName::derive_with_options(
            b"node-subtensor",
            Some(b"finney"),
            Some("custom-crate"),
        )
        .unwrap();
        assert_eq!(overridden.stem, "finney");
        assert_eq!(overridden.file_stem, "bittensor_finney");
        assert_eq!(overridden.header_guard, "BITTENSOR_FINNEY_H");
        assert_eq!(overridden.fn_prefix, "bt_finney_");
        assert_eq!(overridden.type_prefix, "BtFinney");
        assert_eq!(overridden.macro_prefix, "BT_FINNEY_");
        assert_eq!(overridden.crate_name, "custom-crate");
    }

    #[test]
    fn adjacent_word_deduplication_collapses_stutters_in_all_cases() {
        assert_eq!(dedup_pascal("MultiaddressMultiAddress"), "MultiAddress");
        assert_eq!(dedup_pascal("DigestDigestItem"), "DigestItem");
        assert_eq!(dedup_pascal("CheckMortalityCheckMortality"), "CheckMortality");
        assert_eq!(
            dedup_pascal("NodeSubtensorNodeSubtensorRuntimeRuntimeCall"),
            "NodeSubtensorRuntimeCall"
        );
        assert_eq!(dedup_snake("digest_digest_item"), "digest_item");
        assert_eq!(dedup_snake("multiaddress_multi_address"), "multi_address");
        assert_eq!(dedup_snake("check_mortality_check_mortality"), "check_mortality");
        assert_eq!(dedup_upper("DIGEST_DIGEST_ITEM"), "DIGEST_ITEM");
    }

    #[test]
    fn static_field_names_preserve_source_provenance_and_generated_spellings() {
        let cases = [
            FieldCase { source: None, count: 1, index: 0, expected: String::from("value") },
            FieldCase {
                source: Some(b"value"),
                count: 1,
                index: 0,
                expected: String::from("value"),
            },
            FieldCase { source: Some(b""), count: 1, index: 0, expected: String::new() },
            FieldCase {
                source: Some(b"named"),
                count: 3,
                index: 2,
                expected: String::from("named"),
            },
            FieldCase { source: None, count: 0, index: 0, expected: String::from("field_0") },
            FieldCase { source: None, count: 2, index: 0, expected: String::from("field_0") },
            FieldCase { source: None, count: 2, index: 1, expected: String::from("field_1") },
            FieldCase { source: None, count: 100, index: 42, expected: String::from("field_42") },
            FieldCase { source: None, count: 2, index: 9, expected: String::from("field_9") },
            FieldCase { source: None, count: 2, index: 10, expected: String::from("field_10") },
            FieldCase { source: None, count: 2, index: 99, expected: String::from("field_99") },
            FieldCase { source: None, count: 2, index: 100, expected: String::from("field_100") },
            FieldCase {
                source: None,
                count: 2,
                index: usize::MAX,
                expected: format!("field_{}", usize::MAX),
            },
        ];
        for case in cases {
            let name = FieldName::new(case.source, case.count, case.index);
            assert_eq!(format!("{name}"), case.expected);
        }
    }

    const fn named<'source>(
        path: &'source [&'source [u8]],
        kind: DefinitionKind,
    ) -> TypeName<'source> {
        TypeName { path, kind }
    }

    #[test]
    fn rust_names_drop_a_banned_trailing_word() {
        let types = [
            named(&[b"frame_system", b"AccountInfo"], DefinitionKind::Composite),
            named(&[b"pallet_balances", b"types", b"AccountData"], DefinitionKind::Composite),
            named(&[b"pallet", b"LockState"], DefinitionKind::Variant),
            named(&[b"frame_support", b"DispatchInfo"], DefinitionKind::Composite),
            named(&[b"pallet", b"Weight"], DefinitionKind::Composite),
            named(&[b"pallet", b"MANAGER"], DefinitionKind::Composite),
        ];
        let names = rust_types(&types).unwrap();
        assert_eq!(names, ["Account", "Account", "Lock", "Dispatch", "Weight", "MANAGER"]);
    }

    #[test]
    fn rust_names_take_the_kind_noun_where_dropping_leaves_nothing() {
        let types = [
            named(&[b"pallet_commitments", b"types", b"Data"], DefinitionKind::Variant),
            named(&[b"pallet_other", b"Info"], DefinitionKind::Composite),
        ];
        assert_eq!(rust_types(&types).unwrap(), ["Kind", "Fields"]);
    }

    #[test]
    fn rust_names_take_the_kind_noun_on_a_same_module_collision() {
        let types = [
            named(&[b"proxy", b"ProxyType"], DefinitionKind::Variant),
            named(&[b"proxy", b"ProxyTypeInfo"], DefinitionKind::Composite),
            named(&[b"other", b"ProxyTypeInfo"], DefinitionKind::Composite),
        ];
        assert_eq!(rust_types(&types).unwrap(), ["ProxyType", "ProxyTypeFields", "ProxyType"]);
    }

    #[test]
    fn numbered_acronyms_take_pascal_case_before_resolving_collisions() {
        let types = [
            named(&[b"receipt", b"EIP658ReceiptData"], DefinitionKind::Composite),
            named(&[b"receipt", b"Eip658Receipt"], DefinitionKind::Composite),
            named(&[b"other", b"EIP658ReceiptData"], DefinitionKind::Composite),
            named(&[b"receipt", b"AB12Receipt"], DefinitionKind::Composite),
        ];
        assert_eq!(
            rust_types(&types).unwrap(),
            ["Eip658ReceiptFields", "Eip658Receipt", "Eip658Receipt", "AB12Receipt"]
        );
    }

    #[test]
    fn rust_names_fail_generation_on_an_unresolvable_collision() {
        let types = [
            named(&[b"proxy", b"ProxyType"], DefinitionKind::Variant),
            named(&[b"proxy", b"ProxyTypeFields"], DefinitionKind::Composite),
            named(&[b"proxy", b"ProxyTypeInfo"], DefinitionKind::Composite),
        ];
        assert_eq!(
            rust_types(&types),
            Err(RustNameError::UnresolvableCollision {
                first: String::from("proxy::ProxyTypeFields"),
                second: String::from("proxy::ProxyTypeInfo"),
            })
        );
        let plain = [
            named(&[b"m", b"Account"], DefinitionKind::Plain),
            named(&[b"m", b"AccountInfo"], DefinitionKind::Plain),
        ];
        assert!(matches!(
            rust_types(&plain),
            Err(RustNameError::UnresolvableCollision { first: _, second: _ })
        ));
    }

    #[test]
    fn rust_names_fill_to_their_limit_and_refuse_one_more() {
        let spelled: Vec<String> = (0..=MAX_TYPE_NAMES).map(|index| format!("T{index}")).collect();
        let paths: Vec<[&[u8]; 2]> =
            spelled.iter().map(|name| [b"m".as_slice(), name.as_bytes()]).collect();
        let types: Vec<TypeName<'_>> =
            paths.iter().map(|path| named(path, DefinitionKind::Composite)).collect();
        let mut full = types.clone();
        let _: Option<TypeName<'_>> = full.pop();
        assert_eq!(rust_types(&full).map(|names| names.len()), Ok(MAX_TYPE_NAMES));
        assert_eq!(rust_types(&types), Err(RustNameError::Growth(GrowError::LimitReached)));
    }

    #[test]
    fn runtime_name_rejects_oversized_spec_name() {
        let oversized = [b'a'; MAX_IDENTIFIER_BYTES + 1];
        assert_eq!(
            RuntimeName::derive(&oversized),
            Err(NameError::Growth(GrowError::LimitReached))
        );
    }

    #[test]
    fn runtime_name_rejects_invalid_and_colliding_crate_names() {
        for bad in ["123bad", "-leading", "bad/name", "has space"] {
            assert_eq!(
                RuntimeName::derive_with_options(b"node-subtensor", None, Some(bad)),
                Err(NameError::InvalidCrateName),
                "crate name `{bad}` must be rejected"
            );
        }
        for colliding in ["bittensor", "bittensor-c", "bittensor_c", "bittensor-scale", "zeroize"] {
            assert_eq!(
                RuntimeName::derive_with_options(b"node-subtensor", None, Some(colliding)),
                Err(NameError::ReservedCrateName),
                "colliding crate name `{colliding}` must be rejected"
            );
        }
    }

    #[test]
    fn identifier_trims_trailing_underscores_and_bare_plain_banned_word_uses_item() {
        assert_eq!(identifier(b"alpha__", Case::Snake), Ok(String::from("alpha")));
        let types = [named(&[b"m", b"Value"], DefinitionKind::Plain)];
        assert_eq!(rust_types(&types), Ok(vec![String::from("Item")]));
    }
}
