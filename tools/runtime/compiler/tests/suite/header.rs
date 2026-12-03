//! The C header of the pinned metadata, compared byte for byte with the tracked golden.

use std::fs::File;
use std::io::Read as _;

use metadata::decode::census;
use metadata::decode::open::Metadata;
use runtime_compiler::header::{self, render};
use runtime_compiler::model;

/// The tracked generated header of the pinned metadata, from this package's directory, where
/// cargo runs its tests.
const GOLDEN: &str = "../../../tests/runtime/golden/subtensor/bittensor_metal_node_subtensor.h";

/// The bytes of the golden header.
const GOLDEN_LEN: u64 = 1_401_904;

#[test]
fn the_pinned_header_equals_the_golden() {
    let mut golden = Vec::new();
    let read = File::open(GOLDEN).unwrap().take(GOLDEN_LEN + 1).read_to_end(&mut golden).unwrap();
    assert_eq!(read, 1_401_904);
    let mut workspace = vec![0; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
    let model = model::derive(&metadata).unwrap();
    let target = header::lower(&model).unwrap();
    let mut rendered = String::new();
    render::header(&mut rendered, &target).unwrap();
    let rendered = rendered.as_bytes();
    // reason: a shorter side ends the comparison; the lengths are compared after it.
    let first_difference = rendered.iter().zip(&golden).position(|(left, right)| left != right);
    assert_eq!(first_difference, None);
    assert_eq!(rendered.len(), golden.len());
}
