//! Structural and naming invariants of the redesigned Subtensor C header.

use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_runtime_compiler::header::{self, render};
use bittensor_runtime_compiler::model;

#[test]
fn the_pinned_subtensor_header_renders_deterministically_with_redesigned_surface() {
    let mut workspace = vec![0; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
    let model = model::derive(&metadata).unwrap();
    let target = header::lower(&model).unwrap();

    let mut first = String::new();
    render::header(&mut first, &target).unwrap();
    let mut second = String::new();
    render::header(&mut second, &target).unwrap();
    assert_eq!(first, second);

    assert_eq!(target.runtime_name.file_stem, "bittensor_subtensor");
    assert_eq!(target.runtime_name.header_guard, "BITTENSOR_SUBTENSOR_H");
    assert_eq!(target.runtime_name.fn_prefix, "bt_subtensor_");
    assert_eq!(target.runtime_name.type_prefix, "BtSubtensor");
    assert_eq!(target.runtime_name.macro_prefix, "BT_SUBTENSOR_");

    assert!(first.contains("#ifndef BITTENSOR_SUBTENSOR_H\n"));
    assert!(first.contains("#include \"bittensor.h\"\n"));
    assert!(first.contains("typedef struct BtSubtensorAddStakeArgs {\n"));
    assert!(first.contains("  BtAccountId32 hotkey;\n"));
    assert!(first.contains("  BtNetUid netuid;\n"));
    assert!(first.contains("  BtSubtensorTaoBalance amount_staked;\n"));
    assert!(first.contains("typedef struct BtSubtensorWeight {\n  uint64_t ref_time;\n  uint64_t proof_size;\n} BtSubtensorWeight;\n"));
    assert!(first.contains("  BtRuntimeOptionalEra value;\n"));
    assert!(first.contains("  BtBool present;\n"));
    assert!(first.contains("bt_subtensor_call_add_stake_encode(\n"));
    assert!(first.contains("bt_subtensor_api_neuron_info_get_neurons_encode(\n"));
    assert!(first.contains("bt_subtensor_view_proxy_check_permissions_encode(\n"));
    assert!(first.contains("typedef struct BtSubtensorAccountInfo {\n"));
    assert!(first.contains("typedef struct BtSubtensorAccountData {\n"));

    assert!(!first.contains("Group0"));
    assert!(!first.contains("ExitErrorViewOtherView"));
    assert!(!first.contains("SystemRemarkRemarkInput"));
    assert!(!first.contains("_ERA_MORTAL"));
    assert!(!first.contains("uint8_t present;"));
    assert!(!first.contains("BittensorMetalNodeSubtensor"));
}
