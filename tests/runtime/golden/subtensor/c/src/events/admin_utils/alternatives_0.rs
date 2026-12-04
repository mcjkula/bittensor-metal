//! The C alternatives of `Event`.

use runtime_interface::registry::pallet_admin_utils::pallet::precompile_enum::PrecompileEnum;
use runtime_interface::registry::substrate_fixed::fixed_u128::FixedU128;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fixed C fields of the `PrecompileUpdated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct PrecompileUpdated {
    /// The `precompile_id` field of this event.
    pub precompile_id: PrecompileEnum,
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 38],
}

const _: () = assert!(
    size_of::<PrecompileUpdated>() == 40 && align_of::<PrecompileUpdated>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Yuma3EnableToggled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Yuma3EnableToggled {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 37],
}

const _: () = assert!(
    size_of::<Yuma3EnableToggled>() == 40 && align_of::<Yuma3EnableToggled>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `BondsResetToggled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BondsResetToggled {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 37],
}

const _: () = assert!(
    size_of::<BondsResetToggled>() == 40 && align_of::<BondsResetToggled>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `BurnHalfLifeSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BurnHalfLifeSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `burn_half_life` field of this event.
    pub burn_half_life: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 36],
}

const _: () = assert!(
    size_of::<BurnHalfLifeSet>() == 40 && align_of::<BurnHalfLifeSet>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `BurnIncreaseMultSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BurnIncreaseMultSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `burn_increase_mult` field of this event.
    pub burn_increase_mult: FixedU128,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 22],
}

const _: () = assert!(
    size_of::<BurnIncreaseMultSet>() == 40 && align_of::<BurnIncreaseMultSet>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `SubnetEmissionEnabledSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetEmissionEnabledSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 37],
}

const _: () = assert!(
    size_of::<SubnetEmissionEnabledSet>() == 40 && align_of::<SubnetEmissionEnabledSet>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `CollateralLockShareSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct CollateralLockShareSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `lock_share` field of this event.
    pub lock_share: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 36],
}

const _: () = assert!(
    size_of::<CollateralLockShareSet>() == 40 && align_of::<CollateralLockShareSet>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `CollateralDrainRatioSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct CollateralDrainRatioSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `drain_ratio` field of this event.
    pub drain_ratio: FixedU128,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 22],
}

const _: () = assert!(
    size_of::<CollateralDrainRatioSet>() == 40 && align_of::<CollateralDrainRatioSet>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `BasketConcentrationCapSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketConcentrationCapSet {
    /// The `cap` field of this event.
    pub cap: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 38],
}

const _: () = assert!(
    size_of::<BasketConcentrationCapSet>() == 40 && align_of::<BasketConcentrationCapSet>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `BasketTradingToggled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketTradingToggled {
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 39],
}

const _: () = assert!(
    size_of::<BasketTradingToggled>() == 40 && align_of::<BasketTradingToggled>() == 1,
    "the initialized payload"
);
