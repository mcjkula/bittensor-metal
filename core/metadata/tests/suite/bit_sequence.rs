//! Admission of the bit-sequence metadata patch sets that metadata admission or a later encode
//! rejects.

use bittensor_crypto::hash::{self, sha2};
use bittensor_metadata::cursor::{CursorError, Node, ValueCursor};
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::{DecodeError, OpenError, census};
use bittensor_metadata::encoder::EncodeError;
use bittensor_metadata::encoder::cursor::EncoderCursor;
use bittensor_metadata::registry::TypeId;
use bittensor_metadata::value::BitSequenceInput;
use vectors::bit_sequence;
use vectors::table::Cell;

/// A required size the open must leave untouched.
const UNTOUCHED: usize = 0xA5;

fn bytes(cell: Cell) -> Vec<u8> {
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

fn unsigned(cell: Cell) -> usize {
    usize::try_from(cell.parse_unsigned().unwrap()).unwrap()
}

fn sum(left: usize, right: usize) -> usize {
    left.checked_add(right).unwrap()
}

/// Applies the patches of the set `index` to `base`, each replacing the bytes it expects.
fn patched(base: &[u8], index: usize) -> Vec<u8> {
    let mut output = Vec::new();
    let mut cursor = 0;
    for patch in bit_sequence::INVALID_METADATA_PATCHES.rows() {
        if unsigned(patch.get("row").unwrap()) != index {
            continue;
        }
        let expected = bytes(patch.get("expected").unwrap());
        let offset = unsigned(patch.get("offset").unwrap());
        let end = sum(offset, expected.len());
        assert!(offset >= cursor);
        assert_eq!(&base[offset..end], expected.as_slice());
        output.extend_from_slice(&base[cursor..offset]);
        output.extend_from_slice(&bytes(patch.get("replacement").unwrap()));
        cursor = end;
    }
    output.extend_from_slice(&base[cursor..]);
    output
}

#[test]
fn bit_sequence_patch_sets_are_rejected_at_admission_or_admitted_for_a_later_encode() {
    let mut admitted = 0_usize;
    let mut rejected = 0_usize;
    for (index, row) in bit_sequence::INVALID_METADATA.rows().enumerate() {
        let base = match unsigned(row.get("version").unwrap()) {
            15 => vectors::metadata::SUBTENSOR_SPEC452_V15,
            16 => vectors::metadata::SUBTENSOR_SPEC452_V16,
            _ => panic!("unknown metadata version"),
        };
        let mut digest = [0_u8; sha2::SHA256_DIGEST_BYTES];
        hash::sha2_256(base, &mut digest);
        assert_eq!(digest.as_slice(), bytes(row.get("base_sha256").unwrap()).as_slice());
        let source = patched(base, index);
        let mut required = UNTOUCHED;
        match row.get("failure").unwrap().as_str() {
            "admission_malformed" => {
                assert_eq!(
                    Metadata::open(&source, &mut [], &mut required),
                    Err(OpenError::MalformedMetadata(DecodeError::Malformed))
                );
                assert_eq!(required, UNTOUCHED);
                rejected = sum(rejected, 1);
            }
            "malformed" => {
                let mut work = vec![0_u8; census::workspace_len(&source).unwrap()];
                let metadata = Metadata::open(&source, &mut work, &mut required).unwrap().unwrap();
                let type_id =
                    TypeId::new(u32::try_from(unsigned(row.get("type_id").unwrap())).unwrap());
                expect_unpublished(&metadata, type_id);
                admitted = sum(admitted, 1);
            }
            _ => panic!("unknown failure"),
        }
    }
    assert_eq!((admitted, rejected), (12, 4));
}

/// Requires a value cursor and an encoder over `type_id` to reject a one-bit sequence without
/// changing their state or publishing anything.
fn expect_unpublished(metadata: &Metadata<'_>, type_id: TypeId) {
    let mut cursor = ValueCursor::new(metadata, type_id, &[4, 1]);
    let cursor_before = cursor;
    assert_eq!(cursor.next_node(), Err(CursorError::Malformed));
    assert_eq!(cursor, cursor_before);
    let mut nodes: [Option<Node<'_>>; 1] = [None];
    let failure = cursor.next_nodes(|node, slot| *slot = Some(node), &mut nodes);
    assert_eq!(failure, Err(CursorError::Malformed));
    assert_eq!((cursor, nodes), (cursor_before, [None]));
    let mut output = [0xA5_u8; 8];
    let mut encoder = EncoderCursor::init_type(metadata, type_id, output.len());
    let before = encoder;
    let input = BitSequenceInput { bit_len: 1, bytes: &[1] };
    assert_eq!(encoder.push_bit_sequence(&input, &mut output), Err(EncodeError::Malformed));
    assert_eq!(encoder, before);
    assert_eq!(output, [0xA5; 8]);
}
