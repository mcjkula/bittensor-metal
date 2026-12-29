//! The path of a type: the segments of its name in the source, such as `sp_core`, `crypto` and
//! `AccountId32`.

use crate::registry::sequence::{Counted, Element};
use crate::registry::wire::{self, ViewError};

/// The segments of a type's path, read in place; each segment is UTF-8.
pub type Path<'bytes> = Counted<'bytes, &'bytes [u8]>;

impl<'bytes> Element<'bytes> for &'bytes [u8] {
    type Context = ();
    type Error = ViewError;
    const MALFORMED: ViewError = ViewError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: ()) -> Result<(Self, &'bytes [u8]), ViewError> {
        let () = context;
        wire::text(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_reads_its_segments_and_rejects_a_trailing_byte() {
        let encoded = [8_u8, 8, b's', b'p', 4, b'X', 0xA5];
        let (path, rest) = Path::decode(&encoded, ()).unwrap();
        assert_eq!(rest, &[0xA5]);
        let segments: [Option<Result<&[u8], ViewError>>; 3] = {
            let mut iter = path.iter();
            [iter.next(), iter.next(), iter.next()]
        };
        assert_eq!(segments, [Some(Ok(&b"sp"[..])), Some(Ok(&b"X"[..])), None]);
        let forged = Path::from_parts(1, &encoded[1..5], ());
        assert_eq!(forged.iter().next(), Some(Err(ViewError::Malformed)));
    }
}
