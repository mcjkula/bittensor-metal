//! Bare extrinsics whose SCALE body length passes `u32::MAX`, on a target that can hold one.

use bittensor_runtime::cursor::{Decoder, ExtrinsicCursor, PartKind};
use bittensor_scale::compact;

use crate::fixture;

#[test]
fn the_cursor_walks_a_bare_remark_of_every_scale_body_length_past_four_gib() {
    let mut space = fixture::workspace(vectors::metadata::SUBTENSOR_SPEC432);
    let metadata = fixture::open(vectors::metadata::SUBTENSOR_SPEC432, &mut space);
    let remark = metadata.call_encoding(b"System", b"remark").unwrap().unwrap();
    let decoder = Decoder::Metadata(&metadata);
    let maximum = usize::try_from(u32::MAX).unwrap();
    for length in [maximum, maximum + 1, maximum + 5] {
        let mut encoded = vec![0_u8; length];
        let body = u128::try_from(length - 5).unwrap();
        assert_eq!(compact::encode_into(body, &mut encoded[..5]), Ok(5));
        encoded[5] = 4;
        encoded[6] = remark.pallet_index;
        encoded[7] = remark.call_index;
        let remark_len = u128::try_from(length - 13).unwrap();
        assert_eq!(compact::encode_into(remark_len, &mut encoded[8..13]), Ok(5));
        let mut cursor = ExtrinsicCursor::open(decoder, &encoded).unwrap();
        let call = cursor.next(decoder, &encoded).unwrap().unwrap();
        assert_eq!(call.kind, PartKind::Call);
        assert_eq!(call.encoded.as_ptr_range(), encoded[6..].as_ptr_range());
        assert_eq!(cursor.next(decoder, &encoded), Ok(None));
    }
}
