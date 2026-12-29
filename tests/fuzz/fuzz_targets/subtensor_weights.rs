//! Subtensor mechanism storage index round-trips and weight normalization over arbitrary rows.

#![no_main]

use fuzz::Input;
use bittensor_subtensor::weights::{
    self, Constraint, DERIVE_SCRATCH_BYTES, MAX_MECHANISMS_PER_SUBNET, MAX_SUBNETS, NetUid,
};
use bittensor_weights::{Uid, Weight};

/// Maximum row length drawn per fuzz input.
const MAX_LENGTH: usize = 8;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let mut input = Input::new(data);
    let netuid = u16::try_from(input.value_in(0, u64::from(MAX_SUBNETS - 1))).unwrap();
    let mecid = u8::try_from(input.value_in(0, u64::from(MAX_MECHANISMS_PER_SUBNET - 1))).unwrap();
    let index = weights::mechanism_storage_index(NetUid::new(netuid), mecid).unwrap();
    let (split_netuid, split_mecid) = weights::split_mechanism_storage_index(index);
    assert_eq!(split_netuid.get(), netuid);
    assert_eq!(split_mecid, mecid);

    let length = usize::try_from(input.value_in(1, MAX_LENGTH as u64)).unwrap();
    let mut uids = [Uid { value: 0 }; MAX_LENGTH];
    let mut values = [Weight { value: 0 }; MAX_LENGTH];
    let mut out_uids = [Uid { value: 0 }; MAX_LENGTH];
    let mut out_values = [Weight { value: 0 }; MAX_LENGTH];
    let mut maximum = 0_u16;
    for i in 0..length {
        uids[i] = Uid { value: u16::try_from(i).unwrap() };
        let value = u16::try_from(input.value_in(1, 255)).unwrap();
        values[i] = Weight { value };
        maximum = maximum.max(value);
    }

    let mut scratch = [0_u8; DERIVE_SCRATCH_BYTES];
    let constraint = Constraint { max_weight_limit: u16::MAX, min_allowed_weights: 1 };
    weights::derive(
        &uids[..length],
        &values[..length],
        constraint,
        &mut scratch,
        &mut out_uids[..length],
        &mut out_values[..length],
    )
    .unwrap();
    assert_eq!(&out_uids[..length], &uids[..length]);
    for (&value, &actual) in values[..length].iter().zip(&out_values[..length]) {
        let expected = u16::try_from(
            (u64::from(value.value) * u64::from(u16::MAX) + u64::from(maximum) - 1)
                / u64::from(maximum),
        )
        .unwrap();
        assert_eq!(actual.value, expected);
    }
});
