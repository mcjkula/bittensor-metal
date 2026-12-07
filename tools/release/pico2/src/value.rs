//! JSON values as Python's `json` module holds them.
//!
//! An object keeps its members in the order they were first defined, a
//! repeated key keeps that place and takes the later value, integers stay
//! apart from floats and from booleans, and a string is UTF-16 code units,
//! which can hold the lone surrogates a Python string can hold.

use crate::cast;

/// UTF-16 code units of a JSON string.
pub(crate) type Units = Vec<u16>;

/// A JSON value.
#[derive(Debug)]
pub(crate) enum Json {
    /// An array, in order.
    Array(Vec<Self>),
    /// `true` or `false`.
    Boolean(bool),
    /// A number with a fraction or an exponent, or `NaN`, `Infinity` or
    /// `-Infinity`.
    Float(f64),
    /// A number without a fraction and without an exponent.
    Integer(i128),
    /// `null`.
    Null,
    /// An object: its members in the order their keys were first defined.
    Object(Vec<Member>),
    /// A string.
    String(Units),
}

impl Json {
    /// Returns a string value holding the ASCII `bytes`.
    pub(crate) fn ascii(bytes: &[u8]) -> Self {
        let mut result = Vec::with_capacity(bytes.len());
        result.extend(bytes.iter().copied().map(u16::from));
        Self::String(result)
    }

    /// Returns the value of the member `key`, or `None` when the value is not
    /// an object or has no such member.
    pub(crate) fn member(&self, key: &str) -> Option<&Self> {
        let Self::Object(members) = self else { return None };
        members.iter().find(|member| units_equal(&member.key, key)).map(|member| &member.value)
    }

    /// Returns the integer, or `None` when the value is not an integer: a
    /// boolean and a float are not, as `type(value) is int` holds in Python.
    pub(crate) const fn integer(&self) -> Option<i128> {
        match *self {
            Self::Integer(number) => Some(number),
            Self::Array(_)
            | Self::Boolean(_)
            | Self::Float(_)
            | Self::Null
            | Self::Object(_)
            | Self::String(_) => None,
        }
    }

    /// Returns whether the value is a string equal to `text`.
    pub(crate) fn is_text(&self, text: &str) -> bool {
        let Self::String(units) = self else { return false };
        units_equal(units, text)
    }

    /// Returns whether the value equals `number` as Python's `==` compares
    /// them: an integer by value, a boolean as 0 or 1, a float exactly.
    pub(crate) fn equals_number(&self, number: i128) -> bool {
        match *self {
            Self::Integer(integer) => integer == number,
            Self::Boolean(fact) => i128::from(fact) == number,
            Self::Float(float) => cast::truncate_f64_to_i128(float) == Some(number),
            Self::Array(_) | Self::Null | Self::Object(_) | Self::String(_) => false,
        }
    }

    /// Returns whether the value is an object whose distinct keys are exactly
    /// `keys`, in any order.
    pub(crate) fn has_keys(&self, keys: &[&str]) -> bool {
        let Self::Object(members) = self else { return false };
        members.len() == keys.len()
            && keys.iter().all(|key| members.iter().any(|member| units_equal(&member.key, key)))
    }

    /// Returns the code units of a string, or `None` when the value is not a
    /// string.
    pub(crate) fn units(&self) -> Option<&[u16]> {
        let Self::String(units) = self else { return None };
        Some(units)
    }

    /// Returns whether the value is a string whose code units are the ASCII
    /// `bytes`.
    pub(crate) fn is_ascii_bytes(&self, bytes: &[u8]) -> bool {
        self.units()
            .is_some_and(|units| units.iter().copied().eq(bytes.iter().copied().map(u16::from)))
    }

    /// Returns whether the value is a string of at least one code unit, each
    /// of them an ASCII byte that `allowed` accepts.
    pub(crate) fn is_ascii_where(&self, allowed: fn(u8) -> bool) -> bool {
        let Some(units) = self.units() else { return false };
        if units.is_empty() {
            return false;
        }
        for &unit in units {
            let Ok(byte) = u8::try_from(unit) else { return false };
            if !byte.is_ascii() || !allowed(byte) {
                return false;
            }
        }
        true
    }

    /// Returns the value of the member `key` for change, or `None` when the
    /// value is not an object or has no such member.
    pub(crate) fn member_mut(&mut self, key: &str) -> Option<&mut Self> {
        let Self::Object(members) = self else { return None };
        members
            .iter_mut()
            .find(|member| units_equal(&member.key, key))
            .map(|member| &mut member.value)
    }

    /// Appends the member `key` with `value` to an object. A value that is not
    /// an object is left as it is.
    pub(crate) fn push_member(&mut self, key: &str, value: Self) {
        let Self::Object(members) = self else { return };
        members.push(Member { key: units(key), value });
    }
}

/// One member of an object.
#[derive(Debug)]
pub(crate) struct Member {
    /// The key.
    pub key: Units,
    /// The value.
    pub value: Json,
}

/// Returns whether `units` hold exactly `text`.
pub(crate) fn units_equal(units: &[u16], text: &str) -> bool {
    units.iter().copied().eq(text.encode_utf16())
}

/// Returns the UTF-16 code units of `text`.
pub(crate) fn units(text: &str) -> Units {
    let mut result = Vec::with_capacity(text.len());
    result.extend(text.encode_utf16());
    result
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::parser;

    /// Parses the JSON `text`.
    fn parsed(text: &str) -> Json {
        parser::parse(text.as_bytes()).unwrap()
    }

    #[test]
    fn equals_number_compares_as_python_does() {
        for text in ["1", "1.0", "true", "1e0"] {
            assert!(parsed(text).equals_number(1), "{text}");
        }
        for text in ["1.5", "\"1\"", "null", "[1]", "{}", "NaN", "2"] {
            assert!(!parsed(text).equals_number(1), "{text}");
        }
    }

    #[test]
    fn has_keys_requires_exactly_the_keys() {
        let value = parsed(r#"{"b": 1, "a": 2, "b": 3}"#);
        assert!(value.has_keys(&["a", "b"]));
        assert!(!value.has_keys(&["a"]));
        assert!(!value.has_keys(&["a", "b", "c"]));
        assert!(!parsed("[]").has_keys(&[]));
    }

    #[test]
    fn member_finds_a_key_of_an_object_only() {
        let value = parsed("{\"a\": 1, \"\u{e9}\": 2}");
        assert_eq!(value.member("\u{e9}").and_then(Json::integer), Some(2));
        assert!(value.member("b").is_none());
        assert!(parsed("[1]").member("0").is_none());
    }

    #[test]
    fn is_text_and_is_ascii_bytes_compare_the_whole_string() {
        let value = parsed(r#""abc""#);
        assert!(value.is_text("abc"));
        assert!(!value.is_text("ab"));
        assert!(value.is_ascii_bytes(b"abc"));
        assert!(!value.is_ascii_bytes(b"abcd"));
        assert!(!parsed("1").is_text("1"));
    }

    #[test]
    fn is_ascii_where_tests_every_unit() {
        assert!(parsed(r#""ab12""#).is_ascii_where(|byte| byte.is_ascii_alphanumeric()));
        assert!(!parsed(r#""ab-""#).is_ascii_where(|byte| byte.is_ascii_alphanumeric()));
        assert!(!parsed("\"\u{e9}\"").is_ascii_where(|_| true));
    }

    #[test]
    fn push_member_appends_to_an_object_only() {
        let mut object = parsed("{}");
        object.push_member("a", Json::Null);
        assert!(object.has_keys(&["a"]));
        let mut array = parsed("[]");
        array.push_member("a", Json::Null);
        assert!(matches!(array, Json::Array(items) if items.is_empty()));
    }
}
