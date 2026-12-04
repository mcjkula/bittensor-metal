//! The decoded native payloads in this range of SCALE tags.

/// The fields of the upstream `Raw1` variant.
#[derive(Debug, Clone, Copy)]
pub struct Raw1 {
    /// The `value` field of this event.
    pub value: u8,
}

/// The fields of the upstream `Raw2` variant.
#[derive(Debug, Clone, Copy)]
pub struct Raw2 {
    /// The `value` field of this event.
    pub value: [u8; 2],
}

/// The fields of the upstream `Raw3` variant.
#[derive(Debug, Clone, Copy)]
pub struct Raw3 {
    /// The `value` field of this event.
    pub value: [u8; 3],
}

/// The fields of the upstream `Raw4` variant.
#[derive(Debug, Clone, Copy)]
pub struct Raw4 {
    /// The `value` field of this event.
    pub value: [u8; 4],
}

/// The fields of the upstream `Raw5` variant.
#[derive(Debug, Clone, Copy)]
pub struct Raw5 {
    /// The `value` field of this event.
    pub value: [u8; 5],
}

/// The fields of the upstream `Raw6` variant.
#[derive(Debug, Clone, Copy)]
pub struct Raw6 {
    /// The `value` field of this event.
    pub value: [u8; 6],
}
