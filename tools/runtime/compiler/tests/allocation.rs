//! The model reports the heap's first refusal as an error. The global heap is sealed around
//! one call, so this target runs one test.

use std::alloc::System;

use allocators::SealedGlobal;
use metadata::decode::census;
use metadata::decode::open::Metadata;
use runtime_compiler::growth::GrowError;
use runtime_compiler::model::construction::ConstructionError;
use runtime_compiler::model::{self, DeriveError};

#[global_allocator]
static HEAP: SealedGlobal = SealedGlobal::new(&System);

#[test]
fn model_construction_reports_allocation_failure() {
    let mut workspace = vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
    HEAP.seal();
    let derived = model::derive(&metadata);
    let refused = derived.as_ref().err().copied();
    HEAP.unseal();
    drop(derived);
    assert_eq!(
        refused,
        Some(DeriveError::Construction(ConstructionError::Growth(GrowError::OutOfMemory)))
    );
}
