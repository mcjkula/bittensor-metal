//! The weight carriers that subtensor and timelock share.

#![no_std]
#![forbid(unsafe_code)]

/// The uid of a neuron on a subnet (`BtUid`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct Uid {
    /// The uid.
    pub value: u16,
}

impl Uid {
    /// Wraps a neuron uid.
    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self { value }
    }

    /// Returns the raw `u16` uid.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.value
    }
}

impl From<u16> for Uid {
    fn from(value: u16) -> Self {
        Self { value }
    }
}

impl From<Uid> for u16 {
    fn from(uid: Uid) -> Self {
        uid.value
    }
}

const _: () = assert!(
    size_of::<Uid>() == size_of::<u16>() && align_of::<Uid>() == align_of::<u16>(),
    "BtUid layout"
);

/// The weight one neuron sets on another, before normalization (`BtWeight`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct Weight {
    /// The weight.
    pub value: u16,
}

impl Weight {
    /// Wraps a neuron weight.
    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self { value }
    }

    /// Returns the raw `u16` weight.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.value
    }
}

impl From<u16> for Weight {
    fn from(value: u16) -> Self {
        Self { value }
    }
}

impl From<Weight> for u16 {
    fn from(weight: Weight) -> Self {
        weight.value
    }
}

const _: () = assert!(
    size_of::<Weight>() == size_of::<u16>() && align_of::<Weight>() == align_of::<u16>(),
    "BtWeightValue layout"
);
