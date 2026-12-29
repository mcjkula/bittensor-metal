//! The declaration-order walk over pallets and the runtime items, against the lookups by name
//! and index that read the same metadata through the directory.

use bittensor_metadata::decode::ItemError;
use bittensor_metadata::decode::open::Metadata;

use crate::builder;

/// Fixtures with the number of pallets each declares.
const PALLET_COUNTS: [(&[u8], usize); 3] = [
    (vectors::metadata::ROCOCO_V15, 67),
    (vectors::metadata::POLKADOT_ASSET_HUB_V16, 70),
    (vectors::metadata::SUBTENSOR_SPEC432, 28),
];

/// Walks every pallet of `metadata` in declaration order against the index lookups, and returns
/// how many there are.
fn walk_pallets(metadata: &Metadata<'_>) -> usize {
    let mut position = 0;
    while let Some(pallet) = metadata.pallet_at(position).unwrap() {
        assert_eq!(metadata.pallet_name(pallet.index), Ok(Some(pallet.name)));
        assert_eq!(metadata.pallet_event_type(pallet.name), Ok(pallet.event_ty));
        assert_eq!(metadata.pallet_error_type(pallet.name), Ok(pallet.error_ty));
        position = position.checked_add(1).unwrap();
    }
    assert_eq!(metadata.pallet_at(usize::MAX), Ok(None));
    position
}

#[test]
fn pallet_at_walks_every_pallet_the_directory_indexes() {
    let mut counts = [0; PALLET_COUNTS.len()];
    // reason: `counts` has one slot per fixture.
    for ((bytes, _), slot) in PALLET_COUNTS.into_iter().zip(&mut counts) {
        let mut work = builder::workspace(bytes);
        let metadata = Metadata::init(bytes, &mut work).unwrap();
        let count = walk_pallets(&metadata);
        *slot = count;
        let named =
            (0..=u8::MAX).filter(|&index| metadata.pallet_name(index).unwrap().is_some()).count();
        assert_eq!(count, named);
    }
    assert_eq!(counts, PALLET_COUNTS.map(|(_, expected)| expected));
}

#[test]
fn runtime_items_agree_with_the_lookups_by_name() {
    for (bytes, _) in PALLET_COUNTS {
        let mut work = builder::workspace(bytes);
        let metadata = Metadata::init(bytes, &mut work).unwrap();
        let items = metadata.runtime_items().unwrap();
        assert_eq!(items.outer.call, metadata.call_ty());
        let mut methods = 0_usize;
        for runtime_api in &items.apis {
            let runtime_api = runtime_api.unwrap();
            for method in &runtime_api.methods {
                let method = method.unwrap();
                let found = metadata.runtime_api_method_by_name(runtime_api.name, method.name);
                assert_eq!(
                    found.map(|found| found.map(|found| found.output_ty)),
                    Ok(Some(method.output_ty))
                );
                methods = methods.checked_add(1).unwrap();
            }
        }
        assert!(methods > 0);
        assert_eq!(
            metadata.api_result_type(b"NoSuchApi", b"no_such_method"),
            Err(ItemError::UnknownApiMethod)
        );
        for custom in &items.custom {
            let custom = custom.unwrap();
            assert_ne!(custom.key.len(), 0);
        }
    }
}
