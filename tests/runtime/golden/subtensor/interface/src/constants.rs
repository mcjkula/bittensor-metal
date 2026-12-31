//! Typed pallet constants decoded from metadata-embedded SCALE bytes.

/// Constants of pallet `System`.
pub mod system {
    /// Raw SCALE bytes of `BlockWeights`.
    pub const BLOCK_WEIGHTS_BYTES: &[u8] = &[
        0xC2, 0xA0, 0xE7, 0x66, 0x00, 0x0B, 0x00, 0x40, 0x94, 0x52, 0xA3, 0x03, 0x13, 0xFF, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x22, 0x61, 0xC9, 0x19, 0x00, 0x01, 0x0B, 0xB8, 0x37,
        0xA1, 0x55, 0x5D, 0x02, 0x13, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0xA6, 0x01, 0x0B,
        0x00, 0x30, 0xEF, 0x7D, 0xBA, 0x02, 0x13, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xBF,
        0x01, 0x00, 0x00, 0x22, 0x61, 0xC9, 0x19, 0x00, 0x01, 0x0B, 0xB8, 0x47, 0x46, 0x2A, 0x46,
        0x03, 0x13, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0xE6, 0x01, 0x0B, 0x00, 0x40, 0x94,
        0x52, 0xA3, 0x03, 0x13, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01, 0x07, 0x00,
        0x10, 0xA5, 0xD4, 0xE8, 0x13, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x22, 0x61,
        0xC9, 0x19, 0x00, 0x00, 0x00, 0x00,
    ];
    /// Decodes `BlockWeights`.
    pub fn block_weights() -> Result<crate::types::BlockWeights, crate::error::DecodeError> {
        crate::codec::decode_complete(BLOCK_WEIGHTS_BYTES, crate::codec::decode::decode_type_149)
    }

    /// Raw SCALE bytes of `BlockLength`.
    pub const BLOCK_LENGTH_BYTES: &[u8] =
        &[0x00, 0x00, 0x78, 0x00, 0x00, 0x00, 0xA0, 0x00, 0x00, 0x00, 0xA0, 0x00];
    /// Decodes `BlockLength`.
    pub fn block_length() -> Result<crate::types::BlockLength, crate::error::DecodeError> {
        crate::codec::decode_complete(BLOCK_LENGTH_BYTES, crate::codec::decode::decode_type_153)
    }

    /// Raw SCALE bytes of `BlockHashCount`.
    pub const BLOCK_HASH_COUNT_BYTES: &[u8] = &[0x60, 0x09, 0x00, 0x00];
    /// Decodes `BlockHashCount`.
    pub fn block_hash_count() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(BLOCK_HASH_COUNT_BYTES, crate::codec::decode::decode_type_4)
    }

    /// Raw SCALE bytes of `DbWeight`.
    pub const DB_WEIGHT_BYTES: &[u8] = &[
        0x40, 0x78, 0x7D, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xE1, 0xF5, 0x05, 0x00, 0x00, 0x00,
        0x00,
    ];
    /// Decodes `DbWeight`.
    pub fn db_weight() -> Result<crate::types::RuntimeDbWeight, crate::error::DecodeError> {
        crate::codec::decode_complete(DB_WEIGHT_BYTES, crate::codec::decode::decode_type_155)
    }

    /// Raw SCALE bytes of `Version`.
    pub const VERSION_BYTES: &[u8] = &[
        0x38, 0x6E, 0x6F, 0x64, 0x65, 0x2D, 0x73, 0x75, 0x62, 0x74, 0x65, 0x6E, 0x73, 0x6F, 0x72,
        0x38, 0x6E, 0x6F, 0x64, 0x65, 0x2D, 0x73, 0x75, 0x62, 0x74, 0x65, 0x6E, 0x73, 0x6F, 0x72,
        0x01, 0x00, 0x00, 0x00, 0x5F, 0x02, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x78, 0xDF, 0x6A,
        0xCB, 0x68, 0x99, 0x07, 0x60, 0x9B, 0x05, 0x00, 0x00, 0x00, 0x37, 0xE3, 0x97, 0xFC, 0x7C,
        0x91, 0xF5, 0xE4, 0x02, 0x00, 0x00, 0x00, 0x40, 0xFE, 0x3A, 0xD4, 0x01, 0xF8, 0x95, 0x9A,
        0x06, 0x00, 0x00, 0x00, 0xFB, 0xC5, 0x77, 0xB9, 0xD7, 0x47, 0xEF, 0xD6, 0x01, 0x00, 0x00,
        0x00, 0xD2, 0xBC, 0x98, 0x97, 0xEE, 0xD0, 0x8F, 0x15, 0x03, 0x00, 0x00, 0x00, 0xF7, 0x8B,
        0x27, 0x8B, 0xE5, 0x3F, 0x45, 0x4C, 0x02, 0x00, 0x00, 0x00, 0xDD, 0x71, 0x8D, 0x5C, 0xC5,
        0x32, 0x62, 0xD4, 0x01, 0x00, 0x00, 0x00, 0x2E, 0xE4, 0x1C, 0x83, 0x36, 0x78, 0x5A, 0x43,
        0x03, 0x00, 0x00, 0x00, 0x2E, 0x4E, 0xAB, 0x44, 0xC4, 0xB4, 0xCA, 0xAE, 0x03, 0x00, 0x00,
        0x00, 0xAB, 0x3C, 0x05, 0x72, 0x29, 0x1F, 0xEB, 0x8B, 0x01, 0x00, 0x00, 0x00, 0xED, 0x99,
        0xC5, 0xAC, 0xB2, 0x5E, 0xED, 0xF5, 0x03, 0x00, 0x00, 0x00, 0xBC, 0x9D, 0x89, 0x90, 0x4F,
        0x5B, 0x92, 0x3F, 0x01, 0x00, 0x00, 0x00, 0x37, 0xC8, 0xBB, 0x13, 0x50, 0xA9, 0xA2, 0xA8,
        0x04, 0x00, 0x00, 0x00, 0xF3, 0xFF, 0x14, 0xD5, 0xAB, 0x52, 0x70, 0x59, 0x03, 0x00, 0x00,
        0x00, 0x58, 0x22, 0x11, 0xF6, 0x5B, 0xB1, 0x4B, 0x89, 0x06, 0x00, 0x00, 0x00, 0xE6, 0x5B,
        0x00, 0xE4, 0x6C, 0xED, 0xD0, 0xAA, 0x02, 0x00, 0x00, 0x00, 0x68, 0xB6, 0x6B, 0xA1, 0x22,
        0xC9, 0x3F, 0xA7, 0x02, 0x00, 0x00, 0x00, 0x42, 0xE6, 0x2B, 0xE4, 0xA3, 0x9E, 0x5B, 0x60,
        0x01, 0x00, 0x00, 0x00, 0x80, 0x6D, 0xF4, 0xCC, 0xAA, 0x9E, 0xD4, 0x85, 0x01, 0x00, 0x00,
        0x00, 0x83, 0x75, 0x10, 0x4B, 0x29, 0x9B, 0x74, 0xC5, 0x05, 0x00, 0x00, 0x00, 0x5D, 0x1F,
        0xBF, 0xBE, 0x85, 0x2F, 0x28, 0x07, 0x01, 0x00, 0x00, 0x00, 0xC6, 0x88, 0x6E, 0x2F, 0x8E,
        0x59, 0x8B, 0x0A, 0x02, 0x00, 0x00, 0x00, 0x43, 0x58, 0x0A, 0xBF, 0xF6, 0xBA, 0xAB, 0x45,
        0x06, 0x00, 0x00, 0x00, 0x29, 0x28, 0x08, 0xEC, 0x5D, 0x0C, 0x89, 0x0B, 0x03, 0x00, 0x00,
        0x00, 0xC0, 0xDE, 0x49, 0x84, 0xD1, 0x12, 0xF3, 0xB4, 0x01, 0x00, 0x00, 0x00, 0x35, 0xCD,
        0x62, 0x3A, 0x4E, 0x02, 0xBB, 0x0D, 0x01, 0x00, 0x00, 0x00, 0xCB, 0xCA, 0x25, 0xE3, 0x9F,
        0x14, 0x23, 0x87, 0x02, 0x00, 0x00, 0x00, 0x4F, 0xD0, 0x44, 0xC5, 0xAC, 0xF6, 0xFD, 0x0B,
        0x02, 0x00, 0x00, 0x00, 0xA8, 0xB0, 0x93, 0xE6, 0x50, 0x8D, 0x9E, 0x9C, 0x01, 0x00, 0x00,
        0x00, 0x1C, 0x45, 0x85, 0xBD, 0x5C, 0x70, 0x72, 0x02, 0x02, 0x00, 0x00, 0x00, 0x03, 0x00,
        0x00, 0x00, 0x01,
    ];
    /// Decodes `Version`.
    pub fn version() -> Result<crate::types::RuntimeVersion<'static>, crate::error::DecodeError> {
        crate::codec::decode_complete(VERSION_BYTES, crate::codec::decode::decode_type_156)
    }

    /// Raw SCALE bytes of `SS58Prefix`.
    pub const SS58_PREFIX_BYTES: &[u8] = &[0x2A, 0x00];
    /// Decodes `SS58Prefix`.
    pub fn ss58_prefix() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(SS58_PREFIX_BYTES, crate::codec::decode::decode_type_43)
    }
}

/// Constants of pallet `Timestamp`.
pub mod timestamp {
    /// Raw SCALE bytes of `MinimumPeriod`.
    pub const MINIMUM_PERIOD_BYTES: &[u8] = &[0x70, 0x17, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `MinimumPeriod`.
    pub fn minimum_period() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(MINIMUM_PERIOD_BYTES, crate::codec::decode::decode_type_7)
    }
}

/// Constants of pallet `Aura`.
pub mod aura {
    /// Raw SCALE bytes of `SlotDuration`.
    pub const SLOT_DURATION_BYTES: &[u8] = &[0xE0, 0x2E, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `SlotDuration`.
    pub fn slot_duration() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(SLOT_DURATION_BYTES, crate::codec::decode::decode_type_7)
    }
}

/// Constants of pallet `Grandpa`.
pub mod grandpa {
    /// Raw SCALE bytes of `MaxAuthorities`.
    pub const MAX_AUTHORITIES_BYTES: &[u8] = &[0x20, 0x00, 0x00, 0x00];
    /// Decodes `MaxAuthorities`.
    pub fn max_authorities() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_AUTHORITIES_BYTES, crate::codec::decode::decode_type_4)
    }

    /// Raw SCALE bytes of `MaxNominators`.
    pub const MAX_NOMINATORS_BYTES: &[u8] = &[0x14, 0x00, 0x00, 0x00];
    /// Decodes `MaxNominators`.
    pub fn max_nominators() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_NOMINATORS_BYTES, crate::codec::decode::decode_type_4)
    }

    /// Raw SCALE bytes of `MaxSetIdSessionEntries`.
    pub const MAX_SET_ID_SESSION_ENTRIES_BYTES: &[u8] =
        &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `MaxSetIdSessionEntries`.
    pub fn max_set_id_session_entries() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_SET_ID_SESSION_ENTRIES_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }
}

/// Constants of pallet `Balances`.
pub mod balances {
    /// Raw SCALE bytes of `ExistentialDeposit`.
    pub const EXISTENTIAL_DEPOSIT_BYTES: &[u8] = &[0xF4, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `ExistentialDeposit`.
    pub fn existential_deposit() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            EXISTENTIAL_DEPOSIT_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `MaxLocks`.
    pub const MAX_LOCKS_BYTES: &[u8] = &[0x32, 0x00, 0x00, 0x00];
    /// Decodes `MaxLocks`.
    pub fn max_locks() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_LOCKS_BYTES, crate::codec::decode::decode_type_4)
    }

    /// Raw SCALE bytes of `MaxReserves`.
    pub const MAX_RESERVES_BYTES: &[u8] = &[0x32, 0x00, 0x00, 0x00];
    /// Decodes `MaxReserves`.
    pub fn max_reserves() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_RESERVES_BYTES, crate::codec::decode::decode_type_4)
    }

    /// Raw SCALE bytes of `MaxFreezes`.
    pub const MAX_FREEZES_BYTES: &[u8] = &[0x32, 0x00, 0x00, 0x00];
    /// Decodes `MaxFreezes`.
    pub fn max_freezes() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_FREEZES_BYTES, crate::codec::decode::decode_type_4)
    }
}

/// Constants of pallet `TransactionPayment`.
pub mod transaction_payment {
    /// Raw SCALE bytes of `OperationalFeeMultiplier`.
    pub const OPERATIONAL_FEE_MULTIPLIER_BYTES: &[u8] = &[0x05];
    /// Decodes `OperationalFeeMultiplier`.
    pub fn operational_fee_multiplier() -> Result<u8, crate::error::DecodeError> {
        crate::codec::decode_complete(
            OPERATIONAL_FEE_MULTIPLIER_BYTES,
            crate::codec::decode::decode_type_2,
        )
    }
}

/// Constants of pallet `SubtensorModule`.
pub mod subtensor_module {
    /// Raw SCALE bytes of `InitialIssuance`.
    pub const INITIAL_ISSUANCE_BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialIssuance`.
    pub fn initial_issuance() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(INITIAL_ISSUANCE_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `InitialMinAllowedWeights`.
    pub const INITIAL_MIN_ALLOWED_WEIGHTS_BYTES: &[u8] = &[0x00, 0x04];
    /// Decodes `InitialMinAllowedWeights`.
    pub fn initial_min_allowed_weights() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MIN_ALLOWED_WEIGHTS_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialEmissionValue`.
    pub const INITIAL_EMISSION_VALUE_BYTES: &[u8] = &[0x00, 0x00];
    /// Decodes `InitialEmissionValue`.
    pub fn initial_emission_value() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_EMISSION_VALUE_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialTempo`.
    pub const INITIAL_TEMPO_BYTES: &[u8] = &[0x68, 0x01];
    /// Decodes `InitialTempo`.
    pub fn initial_tempo() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(INITIAL_TEMPO_BYTES, crate::codec::decode::decode_type_43)
    }

    /// Raw SCALE bytes of `InitialDifficulty`.
    pub const INITIAL_DIFFICULTY_BYTES: &[u8] = &[0x80, 0x96, 0x98, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialDifficulty`.
    pub fn initial_difficulty() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(INITIAL_DIFFICULTY_BYTES, crate::codec::decode::decode_type_7)
    }

    /// Raw SCALE bytes of `InitialMaxDifficulty`.
    pub const INITIAL_MAX_DIFFICULTY_BYTES: &[u8] =
        &[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x3F];
    /// Decodes `InitialMaxDifficulty`.
    pub fn initial_max_difficulty() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MAX_DIFFICULTY_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialMinDifficulty`.
    pub const INITIAL_MIN_DIFFICULTY_BYTES: &[u8] =
        &[0x80, 0x96, 0x98, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialMinDifficulty`.
    pub fn initial_min_difficulty() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MIN_DIFFICULTY_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialRAORecycledForRegistration`.
    pub const INITIAL_RAO_RECYCLED_FOR_REGISTRATION_BYTES: &[u8] =
        &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialRAORecycledForRegistration`.
    pub fn initial_rao_recycled_for_registration()
    -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_RAO_RECYCLED_FOR_REGISTRATION_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `InitialBurn`.
    pub const INITIAL_BURN_BYTES: &[u8] = &[0x00, 0xE1, 0xF5, 0x05, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialBurn`.
    pub fn initial_burn() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(INITIAL_BURN_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `InitialMaxBurn`.
    pub const INITIAL_MAX_BURN_BYTES: &[u8] = &[0x00, 0xE8, 0x76, 0x48, 0x17, 0x00, 0x00, 0x00];
    /// Decodes `InitialMaxBurn`.
    pub fn initial_max_burn() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(INITIAL_MAX_BURN_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `InitialMinBurn`.
    pub const INITIAL_MIN_BURN_BYTES: &[u8] = &[0x20, 0xA1, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialMinBurn`.
    pub fn initial_min_burn() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(INITIAL_MIN_BURN_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `InitialMinStake`.
    pub const INITIAL_MIN_STAKE_BYTES: &[u8] = &[0x80, 0x84, 0x1E, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialMinStake`.
    pub fn initial_min_stake() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(INITIAL_MIN_STAKE_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `InitialMinTransfer`.
    pub const INITIAL_MIN_TRANSFER_BYTES: &[u8] = &[0xA0, 0x86, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialMinTransfer`.
    pub fn initial_min_transfer() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MIN_TRANSFER_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `MinBurnUpperBound`.
    pub const MIN_BURN_UPPER_BOUND_BYTES: &[u8] = &[0x00, 0xCA, 0x9A, 0x3B, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `MinBurnUpperBound`.
    pub fn min_burn_upper_bound() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MIN_BURN_UPPER_BOUND_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `MaxBurnLowerBound`.
    pub const MAX_BURN_LOWER_BOUND_BYTES: &[u8] = &[0x00, 0xE1, 0xF5, 0x05, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `MaxBurnLowerBound`.
    pub fn max_burn_lower_bound() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_BURN_LOWER_BOUND_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `MinTempo`.
    pub const MIN_TEMPO_BYTES: &[u8] = &[0x68, 0x01];
    /// Decodes `MinTempo`.
    pub fn min_tempo() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(MIN_TEMPO_BYTES, crate::codec::decode::decode_type_43)
    }

    /// Raw SCALE bytes of `MaxTempo`.
    pub const MAX_TEMPO_BYTES: &[u8] = &[0xE0, 0xC4];
    /// Decodes `MaxTempo`.
    pub fn max_tempo() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_TEMPO_BYTES, crate::codec::decode::decode_type_43)
    }

    /// Raw SCALE bytes of `MinActivityCutoffFactorMilli`.
    pub const MIN_ACTIVITY_CUTOFF_FACTOR_MILLI_BYTES: &[u8] = &[0xE8, 0x03, 0x00, 0x00];
    /// Decodes `MinActivityCutoffFactorMilli`.
    pub fn min_activity_cutoff_factor_milli() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MIN_ACTIVITY_CUTOFF_FACTOR_MILLI_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `MaxActivityCutoffFactorMilli`.
    pub const MAX_ACTIVITY_CUTOFF_FACTOR_MILLI_BYTES: &[u8] = &[0x50, 0xC3, 0x00, 0x00];
    /// Decodes `MaxActivityCutoffFactorMilli`.
    pub fn max_activity_cutoff_factor_milli() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_ACTIVITY_CUTOFF_FACTOR_MILLI_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `InitialAdjustmentInterval`.
    pub const INITIAL_ADJUSTMENT_INTERVAL_BYTES: &[u8] = &[0x64, 0x00];
    /// Decodes `InitialAdjustmentInterval`.
    pub fn initial_adjustment_interval() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_ADJUSTMENT_INTERVAL_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialBondsMovingAverage`.
    pub const INITIAL_BONDS_MOVING_AVERAGE_BYTES: &[u8] =
        &[0xA0, 0xBB, 0x0D, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialBondsMovingAverage`.
    pub fn initial_bonds_moving_average() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_BONDS_MOVING_AVERAGE_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialBondsPenalty`.
    pub const INITIAL_BONDS_PENALTY_BYTES: &[u8] = &[0xFF, 0xFF];
    /// Decodes `InitialBondsPenalty`.
    pub fn initial_bonds_penalty() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_BONDS_PENALTY_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialBondsResetOn`.
    pub const INITIAL_BONDS_RESET_ON_BYTES: &[u8] = &[0x00];
    /// Decodes `InitialBondsResetOn`.
    pub fn initial_bonds_reset_on() -> Result<bool, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_BONDS_RESET_ON_BYTES,
            crate::codec::decode::decode_type_10,
        )
    }

    /// Raw SCALE bytes of `InitialTargetRegistrationsPerInterval`.
    pub const INITIAL_TARGET_REGISTRATIONS_PER_INTERVAL_BYTES: &[u8] = &[0x02, 0x00];
    /// Decodes `InitialTargetRegistrationsPerInterval`.
    pub fn initial_target_registrations_per_interval() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_TARGET_REGISTRATIONS_PER_INTERVAL_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialRho`.
    pub const INITIAL_RHO_BYTES: &[u8] = &[0x0A, 0x00];
    /// Decodes `InitialRho`.
    pub fn initial_rho() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(INITIAL_RHO_BYTES, crate::codec::decode::decode_type_43)
    }

    /// Raw SCALE bytes of `InitialAlphaSigmoidSteepness`.
    pub const INITIAL_ALPHA_SIGMOID_STEEPNESS_BYTES: &[u8] = &[0xE8, 0x03];
    /// Decodes `InitialAlphaSigmoidSteepness`.
    pub fn initial_alpha_sigmoid_steepness() -> Result<i16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_ALPHA_SIGMOID_STEEPNESS_BYTES,
            crate::codec::decode::decode_type_46,
        )
    }

    /// Raw SCALE bytes of `InitialKappa`.
    pub const INITIAL_KAPPA_BYTES: &[u8] = &[0xFF, 0x7F];
    /// Decodes `InitialKappa`.
    pub fn initial_kappa() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(INITIAL_KAPPA_BYTES, crate::codec::decode::decode_type_43)
    }

    /// Raw SCALE bytes of `InitialMinAllowedUids`.
    pub const INITIAL_MIN_ALLOWED_UIDS_BYTES: &[u8] = &[0x40, 0x00];
    /// Decodes `InitialMinAllowedUids`.
    pub fn initial_min_allowed_uids() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MIN_ALLOWED_UIDS_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialMaxAllowedUids`.
    pub const INITIAL_MAX_ALLOWED_UIDS_BYTES: &[u8] = &[0x00, 0x01];
    /// Decodes `InitialMaxAllowedUids`.
    pub fn initial_max_allowed_uids() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MAX_ALLOWED_UIDS_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialValidatorPruneLen`.
    pub const INITIAL_VALIDATOR_PRUNE_LEN_BYTES: &[u8] =
        &[0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialValidatorPruneLen`.
    pub fn initial_validator_prune_len() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_VALIDATOR_PRUNE_LEN_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialScalingLawPower`.
    pub const INITIAL_SCALING_LAW_POWER_BYTES: &[u8] = &[0x32, 0x00];
    /// Decodes `InitialScalingLawPower`.
    pub fn initial_scaling_law_power() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_SCALING_LAW_POWER_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialImmunityPeriod`.
    pub const INITIAL_IMMUNITY_PERIOD_BYTES: &[u8] = &[0x00, 0x10];
    /// Decodes `InitialImmunityPeriod`.
    pub fn initial_immunity_period() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_IMMUNITY_PERIOD_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialActivityCutoff`.
    pub const INITIAL_ACTIVITY_CUTOFF_BYTES: &[u8] = &[0x88, 0x13];
    /// Decodes `InitialActivityCutoff`.
    pub fn initial_activity_cutoff() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_ACTIVITY_CUTOFF_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialMaxRegistrationsPerBlock`.
    pub const INITIAL_MAX_REGISTRATIONS_PER_BLOCK_BYTES: &[u8] = &[0x01, 0x00];
    /// Decodes `InitialMaxRegistrationsPerBlock`.
    pub fn initial_max_registrations_per_block() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MAX_REGISTRATIONS_PER_BLOCK_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialPruningScore`.
    pub const INITIAL_PRUNING_SCORE_BYTES: &[u8] = &[0xFF, 0xFF];
    /// Decodes `InitialPruningScore`.
    pub fn initial_pruning_score() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_PRUNING_SCORE_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialMaxAllowedValidators`.
    pub const INITIAL_MAX_ALLOWED_VALIDATORS_BYTES: &[u8] = &[0x80, 0x00];
    /// Decodes `InitialMaxAllowedValidators`.
    pub fn initial_max_allowed_validators() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MAX_ALLOWED_VALIDATORS_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialDefaultDelegateTake`.
    pub const INITIAL_DEFAULT_DELEGATE_TAKE_BYTES: &[u8] = &[0x14, 0x2E];
    /// Decodes `InitialDefaultDelegateTake`.
    pub fn initial_default_delegate_take() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_DEFAULT_DELEGATE_TAKE_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialMinDelegateTake`.
    pub const INITIAL_MIN_DELEGATE_TAKE_BYTES: &[u8] = &[0x00, 0x00];
    /// Decodes `InitialMinDelegateTake`.
    pub fn initial_min_delegate_take() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MIN_DELEGATE_TAKE_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialDefaultChildKeyTake`.
    pub const INITIAL_DEFAULT_CHILD_KEY_TAKE_BYTES: &[u8] = &[0x00, 0x00];
    /// Decodes `InitialDefaultChildKeyTake`.
    pub fn initial_default_child_key_take() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_DEFAULT_CHILD_KEY_TAKE_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialMinChildKeyTake`.
    pub const INITIAL_MIN_CHILD_KEY_TAKE_BYTES: &[u8] = &[0x00, 0x00];
    /// Decodes `InitialMinChildKeyTake`.
    pub fn initial_min_child_key_take() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MIN_CHILD_KEY_TAKE_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialMaxChildKeyTake`.
    pub const INITIAL_MAX_CHILD_KEY_TAKE_BYTES: &[u8] = &[0x14, 0x2E];
    /// Decodes `InitialMaxChildKeyTake`.
    pub fn initial_max_child_key_take() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MAX_CHILD_KEY_TAKE_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialWeightsVersionKey`.
    pub const INITIAL_WEIGHTS_VERSION_KEY_BYTES: &[u8] =
        &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialWeightsVersionKey`.
    pub fn initial_weights_version_key() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_WEIGHTS_VERSION_KEY_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialServingRateLimit`.
    pub const INITIAL_SERVING_RATE_LIMIT_BYTES: &[u8] =
        &[0x32, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialServingRateLimit`.
    pub fn initial_serving_rate_limit() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_SERVING_RATE_LIMIT_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialTxRateLimit`.
    pub const INITIAL_TX_RATE_LIMIT_BYTES: &[u8] =
        &[0xE8, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialTxRateLimit`.
    pub fn initial_tx_rate_limit() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_TX_RATE_LIMIT_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialTxDelegateTakeRateLimit`.
    pub const INITIAL_TX_DELEGATE_TAKE_RATE_LIMIT_BYTES: &[u8] =
        &[0xC0, 0x4B, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialTxDelegateTakeRateLimit`.
    pub fn initial_tx_delegate_take_rate_limit() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_TX_DELEGATE_TAKE_RATE_LIMIT_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialTxChildKeyTakeRateLimit`.
    pub const INITIAL_TX_CHILD_KEY_TAKE_RATE_LIMIT_BYTES: &[u8] =
        &[0xC0, 0x4B, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialTxChildKeyTakeRateLimit`.
    pub fn initial_tx_child_key_take_rate_limit() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_TX_CHILD_KEY_TAKE_RATE_LIMIT_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialAdjustmentAlpha`.
    pub const INITIAL_ADJUSTMENT_ALPHA_BYTES: &[u8] =
        &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialAdjustmentAlpha`.
    pub fn initial_adjustment_alpha() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_ADJUSTMENT_ALPHA_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialNetworkImmunityPeriod`.
    pub const INITIAL_NETWORK_IMMUNITY_PERIOD_BYTES: &[u8] =
        &[0x80, 0xC6, 0x13, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialNetworkImmunityPeriod`.
    pub fn initial_network_immunity_period() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_NETWORK_IMMUNITY_PERIOD_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialNetworkMinLockCost`.
    pub const INITIAL_NETWORK_MIN_LOCK_COST_BYTES: &[u8] =
        &[0x00, 0x10, 0xA5, 0xD4, 0xE8, 0x00, 0x00, 0x00];
    /// Decodes `InitialNetworkMinLockCost`.
    pub fn initial_network_min_lock_cost()
    -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_NETWORK_MIN_LOCK_COST_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `InitialSubnetOwnerCut`.
    pub const INITIAL_SUBNET_OWNER_CUT_BYTES: &[u8] = &[0x14, 0x2E];
    /// Decodes `InitialSubnetOwnerCut`.
    pub fn initial_subnet_owner_cut() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_SUBNET_OWNER_CUT_BYTES,
            crate::codec::decode::decode_type_43,
        )
    }

    /// Raw SCALE bytes of `InitialNetworkLockReductionInterval`.
    pub const INITIAL_NETWORK_LOCK_REDUCTION_INTERVAL_BYTES: &[u8] =
        &[0xC0, 0x89, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialNetworkLockReductionInterval`.
    pub fn initial_network_lock_reduction_interval() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_NETWORK_LOCK_REDUCTION_INTERVAL_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialNetworkRateLimit`.
    pub const INITIAL_NETWORK_RATE_LIMIT_BYTES: &[u8] =
        &[0x20, 0x1C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialNetworkRateLimit`.
    pub fn initial_network_rate_limit() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_NETWORK_RATE_LIMIT_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `KeySwapCost`.
    pub const KEY_SWAP_COST_BYTES: &[u8] = &[0x00, 0xE1, 0xF5, 0x05, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `KeySwapCost`.
    pub fn key_swap_cost() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(KEY_SWAP_COST_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `AlphaHigh`.
    pub const ALPHA_HIGH_BYTES: &[u8] = &[0x66, 0xE6];
    /// Decodes `AlphaHigh`.
    pub fn alpha_high() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(ALPHA_HIGH_BYTES, crate::codec::decode::decode_type_43)
    }

    /// Raw SCALE bytes of `AlphaLow`.
    pub const ALPHA_LOW_BYTES: &[u8] = &[0x33, 0xB3];
    /// Decodes `AlphaLow`.
    pub fn alpha_low() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(ALPHA_LOW_BYTES, crate::codec::decode::decode_type_43)
    }

    /// Raw SCALE bytes of `LiquidAlphaOn`.
    pub const LIQUID_ALPHA_ON_BYTES: &[u8] = &[0x00];
    /// Decodes `LiquidAlphaOn`.
    pub fn liquid_alpha_on() -> Result<bool, crate::error::DecodeError> {
        crate::codec::decode_complete(LIQUID_ALPHA_ON_BYTES, crate::codec::decode::decode_type_10)
    }

    /// Raw SCALE bytes of `Yuma3On`.
    pub const YUMA3_ON_BYTES: &[u8] = &[0x00];
    /// Decodes `Yuma3On`.
    pub fn yuma3_on() -> Result<bool, crate::error::DecodeError> {
        crate::codec::decode_complete(YUMA3_ON_BYTES, crate::codec::decode::decode_type_10)
    }

    /// Raw SCALE bytes of `InitialColdkeySwapAnnouncementDelay`.
    pub const INITIAL_COLDKEY_SWAP_ANNOUNCEMENT_DELAY_BYTES: &[u8] = &[0xA0, 0x8C, 0x00, 0x00];
    /// Decodes `InitialColdkeySwapAnnouncementDelay`.
    pub fn initial_coldkey_swap_announcement_delay() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_COLDKEY_SWAP_ANNOUNCEMENT_DELAY_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `InitialColdkeySwapReannouncementDelay`.
    pub const INITIAL_COLDKEY_SWAP_REANNOUNCEMENT_DELAY_BYTES: &[u8] = &[0x20, 0x1C, 0x00, 0x00];
    /// Decodes `InitialColdkeySwapReannouncementDelay`.
    pub fn initial_coldkey_swap_reannouncement_delay() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_COLDKEY_SWAP_REANNOUNCEMENT_DELAY_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `InitialDissolveNetworkScheduleDuration`.
    pub const INITIAL_DISSOLVE_NETWORK_SCHEDULE_DURATION_BYTES: &[u8] = &[0xA0, 0x8C, 0x00, 0x00];
    /// Decodes `InitialDissolveNetworkScheduleDuration`.
    pub fn initial_dissolve_network_schedule_duration() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_DISSOLVE_NETWORK_SCHEDULE_DURATION_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `InitialTaoWeight`.
    pub const INITIAL_TAO_WEIGHT_BYTES: &[u8] = &[0xFC, 0x62, 0xE0, 0x3E, 0xFA, 0x3C, 0x7C, 0x0D];
    /// Decodes `InitialTaoWeight`.
    pub fn initial_tao_weight() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(INITIAL_TAO_WEIGHT_BYTES, crate::codec::decode::decode_type_7)
    }

    /// Raw SCALE bytes of `InitialEmaPriceHalvingPeriod`.
    pub const INITIAL_EMA_PRICE_HALVING_PERIOD_BYTES: &[u8] =
        &[0x80, 0x13, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialEmaPriceHalvingPeriod`.
    pub fn initial_ema_price_halving_period() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_EMA_PRICE_HALVING_PERIOD_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `InitialStartCallDelay`.
    pub const INITIAL_START_CALL_DELAY_BYTES: &[u8] =
        &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialStartCallDelay`.
    pub fn initial_start_call_delay() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_START_CALL_DELAY_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `KeySwapOnSubnetCost`.
    pub const KEY_SWAP_ON_SUBNET_COST_BYTES: &[u8] =
        &[0x40, 0x42, 0x0F, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `KeySwapOnSubnetCost`.
    pub fn key_swap_on_subnet_cost() -> Result<crate::types::TaoBalance, crate::error::DecodeError>
    {
        crate::codec::decode_complete(
            KEY_SWAP_ON_SUBNET_COST_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `HotkeySwapOnSubnetInterval`.
    pub const HOTKEY_SWAP_ON_SUBNET_INTERVAL_BYTES: &[u8] =
        &[0x20, 0x1C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `HotkeySwapOnSubnetInterval`.
    pub fn hotkey_swap_on_subnet_interval() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            HOTKEY_SWAP_ON_SUBNET_INTERVAL_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `LeaseDividendsDistributionInterval`.
    pub const LEASE_DIVIDENDS_DISTRIBUTION_INTERVAL_BYTES: &[u8] = &[0x64, 0x00, 0x00, 0x00];
    /// Decodes `LeaseDividendsDistributionInterval`.
    pub fn lease_dividends_distribution_interval() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            LEASE_DIVIDENDS_DISTRIBUTION_INTERVAL_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `MaxImmuneUidsPercentage`.
    pub const MAX_IMMUNE_UIDS_PERCENTAGE_BYTES: &[u8] = &[0x50];
    /// Decodes `MaxImmuneUidsPercentage`.
    pub fn max_immune_uids_percentage() -> Result<crate::types::Percent, crate::error::DecodeError>
    {
        crate::codec::decode_complete(
            MAX_IMMUNE_UIDS_PERCENTAGE_BYTES,
            crate::codec::decode::decode_type_196,
        )
    }

    /// Raw SCALE bytes of `SubtensorPalletId`.
    pub const SUBTENSOR_PALLET_ID_BYTES: &[u8] = &[0x73, 0x75, 0x62, 0x74, 0x65, 0x6E, 0x73, 0x72];
    /// Decodes `SubtensorPalletId`.
    pub fn subtensor_pallet_id() -> Result<crate::types::PalletId, crate::error::DecodeError> {
        crate::codec::decode_complete(
            SUBTENSOR_PALLET_ID_BYTES,
            crate::codec::decode::decode_type_591,
        )
    }

    /// Raw SCALE bytes of `BurnAccountId`.
    pub const BURN_ACCOUNT_ID_BYTES: &[u8] = &[0x62, 0x75, 0x72, 0x6E, 0x74, 0x6E, 0x73, 0x72];
    /// Decodes `BurnAccountId`.
    pub fn burn_account_id() -> Result<crate::types::PalletId, crate::error::DecodeError> {
        crate::codec::decode_complete(BURN_ACCOUNT_ID_BYTES, crate::codec::decode::decode_type_591)
    }

    /// Raw SCALE bytes of `InitialMaxEpochsPerBlock`.
    pub const INITIAL_MAX_EPOCHS_PER_BLOCK_BYTES: &[u8] = &[0x02];
    /// Decodes `InitialMaxEpochsPerBlock`.
    pub fn initial_max_epochs_per_block() -> Result<u8, crate::error::DecodeError> {
        crate::codec::decode_complete(
            INITIAL_MAX_EPOCHS_PER_BLOCK_BYTES,
            crate::codec::decode::decode_type_2,
        )
    }
}

/// Constants of pallet `Utility`.
pub mod utility {
    /// Raw SCALE bytes of `batched_calls_limit`.
    pub const BATCHED_CALLS_LIMIT_BYTES: &[u8] = &[0xAA, 0x2A, 0x00, 0x00];
    /// Decodes `batched_calls_limit`.
    pub fn batched_calls_limit() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            BATCHED_CALLS_LIMIT_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }
}

/// Constants of pallet `Multisig`.
pub mod multisig {
    /// Raw SCALE bytes of `DepositBase`.
    pub const DEPOSIT_BASE_BYTES: &[u8] = &[0x00, 0x29, 0xDE, 0x07, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `DepositBase`.
    pub fn deposit_base() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(DEPOSIT_BASE_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `DepositFactor`.
    pub const DEPOSIT_FACTOR_BYTES: &[u8] = &[0x00, 0x48, 0xE8, 0x01, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `DepositFactor`.
    pub fn deposit_factor() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(DEPOSIT_FACTOR_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `MaxSignatories`.
    pub const MAX_SIGNATORIES_BYTES: &[u8] = &[0x64, 0x00, 0x00, 0x00];
    /// Decodes `MaxSignatories`.
    pub fn max_signatories() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_SIGNATORIES_BYTES, crate::codec::decode::decode_type_4)
    }
}

/// Constants of pallet `Scheduler`.
pub mod scheduler {
    /// Raw SCALE bytes of `MaximumWeight`.
    pub const MAXIMUM_WEIGHT_BYTES: &[u8] = &[
        0x0B, 0x00, 0x00, 0xDD, 0x0E, 0xE9, 0x02, 0x13, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC,
        0xCC,
    ];
    /// Decodes `MaximumWeight`.
    pub fn maximum_weight() -> Result<crate::types::Weight, crate::error::DecodeError> {
        crate::codec::decode_complete(MAXIMUM_WEIGHT_BYTES, crate::codec::decode::decode_type_12)
    }

    /// Raw SCALE bytes of `MaxScheduledPerBlock`.
    pub const MAX_SCHEDULED_PER_BLOCK_BYTES: &[u8] = &[0x32, 0x00, 0x00, 0x00];
    /// Decodes `MaxScheduledPerBlock`.
    pub fn max_scheduled_per_block() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_SCHEDULED_PER_BLOCK_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }
}

/// Constants of pallet `Proxy`.
pub mod proxy {
    /// Raw SCALE bytes of `ProxyDepositBase`.
    pub const PROXY_DEPOSIT_BASE_BYTES: &[u8] = &[0x00, 0x87, 0x93, 0x03, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `ProxyDepositBase`.
    pub fn proxy_deposit_base() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(PROXY_DEPOSIT_BASE_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `ProxyDepositFactor`.
    pub const PROXY_DEPOSIT_FACTOR_BYTES: &[u8] = &[0x40, 0x8A, 0xF7, 0x01, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `ProxyDepositFactor`.
    pub fn proxy_deposit_factor() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            PROXY_DEPOSIT_FACTOR_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `MaxProxies`.
    pub const MAX_PROXIES_BYTES: &[u8] = &[0x14, 0x00, 0x00, 0x00];
    /// Decodes `MaxProxies`.
    pub fn max_proxies() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_PROXIES_BYTES, crate::codec::decode::decode_type_4)
    }

    /// Raw SCALE bytes of `MaxPending`.
    pub const MAX_PENDING_BYTES: &[u8] = &[0x4B, 0x00, 0x00, 0x00];
    /// Decodes `MaxPending`.
    pub fn max_pending() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_PENDING_BYTES, crate::codec::decode::decode_type_4)
    }

    /// Raw SCALE bytes of `AnnouncementDepositBase`.
    pub const ANNOUNCEMENT_DEPOSIT_BASE_BYTES: &[u8] =
        &[0x00, 0x51, 0x25, 0x02, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `AnnouncementDepositBase`.
    pub fn announcement_deposit_base() -> Result<crate::types::TaoBalance, crate::error::DecodeError>
    {
        crate::codec::decode_complete(
            ANNOUNCEMENT_DEPOSIT_BASE_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `AnnouncementDepositFactor`.
    pub const ANNOUNCEMENT_DEPOSIT_FACTOR_BYTES: &[u8] =
        &[0x00, 0x99, 0x0D, 0x04, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `AnnouncementDepositFactor`.
    pub fn announcement_deposit_factor()
    -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            ANNOUNCEMENT_DEPOSIT_FACTOR_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }
}

/// Constants of pallet `Commitments`.
pub mod commitments {
    /// Raw SCALE bytes of `MaxFields`.
    pub const MAX_FIELDS_BYTES: &[u8] = &[0x03, 0x00, 0x00, 0x00];
    /// Decodes `MaxFields`.
    pub fn max_fields() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_FIELDS_BYTES, crate::codec::decode::decode_type_4)
    }

    /// Raw SCALE bytes of `InitialDeposit`.
    pub const INITIAL_DEPOSIT_BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `InitialDeposit`.
    pub fn initial_deposit() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(INITIAL_DEPOSIT_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `FieldDeposit`.
    pub const FIELD_DEPOSIT_BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `FieldDeposit`.
    pub fn field_deposit() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(FIELD_DEPOSIT_BYTES, crate::codec::decode::decode_type_6)
    }
}

/// Constants of pallet `SafeMode`.
pub mod safe_mode {
    /// Raw SCALE bytes of `EnterDuration`.
    pub const ENTER_DURATION_BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00];
    /// Decodes `EnterDuration`.
    pub fn enter_duration() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(ENTER_DURATION_BYTES, crate::codec::decode::decode_type_4)
    }

    /// Raw SCALE bytes of `ExtendDuration`.
    pub const EXTEND_DURATION_BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00];
    /// Decodes `ExtendDuration`.
    pub fn extend_duration() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(EXTEND_DURATION_BYTES, crate::codec::decode::decode_type_4)
    }

    /// Raw SCALE bytes of `EnterDepositAmount`.
    pub const ENTER_DEPOSIT_AMOUNT_BYTES: &[u8] = &[0x00];
    /// Decodes `EnterDepositAmount`.
    pub fn enter_deposit_amount()
    -> Result<Option<crate::types::TaoBalance>, crate::error::DecodeError> {
        crate::codec::decode_complete(
            ENTER_DEPOSIT_AMOUNT_BYTES,
            crate::codec::decode::decode_type_119,
        )
    }

    /// Raw SCALE bytes of `ExtendDepositAmount`.
    pub const EXTEND_DEPOSIT_AMOUNT_BYTES: &[u8] = &[0x00];
    /// Decodes `ExtendDepositAmount`.
    pub fn extend_deposit_amount()
    -> Result<Option<crate::types::TaoBalance>, crate::error::DecodeError> {
        crate::codec::decode_complete(
            EXTEND_DEPOSIT_AMOUNT_BYTES,
            crate::codec::decode::decode_type_119,
        )
    }

    /// Raw SCALE bytes of `ReleaseDelay`.
    pub const RELEASE_DELAY_BYTES: &[u8] = &[0x00];
    /// Decodes `ReleaseDelay`.
    pub fn release_delay() -> Result<Option<u32>, crate::error::DecodeError> {
        crate::codec::decode_complete(RELEASE_DELAY_BYTES, crate::codec::decode::decode_type_57)
    }
}

/// Constants of pallet `EVM`.
pub mod evm {
    /// Raw SCALE bytes of `NativeDepositSupported`.
    pub const NATIVE_DEPOSIT_SUPPORTED_BYTES: &[u8] = &[0x01];
    /// Decodes `NativeDepositSupported`.
    pub fn native_deposit_supported() -> Result<bool, crate::error::DecodeError> {
        crate::codec::decode_complete(
            NATIVE_DEPOSIT_SUPPORTED_BYTES,
            crate::codec::decode::decode_type_10,
        )
    }
}

/// Constants of pallet `Drand`.
pub mod drand {
    /// Raw SCALE bytes of `UnsignedPriority`.
    pub const UNSIGNED_PRIORITY_BYTES: &[u8] = &[0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `UnsignedPriority`.
    pub fn unsigned_priority() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(UNSIGNED_PRIORITY_BYTES, crate::codec::decode::decode_type_7)
    }

    /// Raw SCALE bytes of `HttpFetchTimeout`.
    pub const HTTP_FETCH_TIMEOUT_BYTES: &[u8] = &[0xE8, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `HttpFetchTimeout`.
    pub fn http_fetch_timeout() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(HTTP_FETCH_TIMEOUT_BYTES, crate::codec::decode::decode_type_7)
    }
}

/// Constants of pallet `Crowdloan`.
pub mod crowdloan {
    /// Raw SCALE bytes of `PalletId`.
    pub const PALLET_ID_BYTES: &[u8] = &[0x62, 0x74, 0x2F, 0x63, 0x6C, 0x6F, 0x61, 0x6E];
    /// Decodes `PalletId`.
    pub fn pallet_id() -> Result<crate::types::PalletId, crate::error::DecodeError> {
        crate::codec::decode_complete(PALLET_ID_BYTES, crate::codec::decode::decode_type_591)
    }

    /// Raw SCALE bytes of `MinimumDeposit`.
    pub const MINIMUM_DEPOSIT_BYTES: &[u8] = &[0x00, 0xE4, 0x0B, 0x54, 0x02, 0x00, 0x00, 0x00];
    /// Decodes `MinimumDeposit`.
    pub fn minimum_deposit() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(MINIMUM_DEPOSIT_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `AbsoluteMinimumContribution`.
    pub const ABSOLUTE_MINIMUM_CONTRIBUTION_BYTES: &[u8] =
        &[0x00, 0xE1, 0xF5, 0x05, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `AbsoluteMinimumContribution`.
    pub fn absolute_minimum_contribution()
    -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            ABSOLUTE_MINIMUM_CONTRIBUTION_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `MinimumBlockDuration`.
    pub const MINIMUM_BLOCK_DURATION_BYTES: &[u8] = &[0xE0, 0xC4, 0x00, 0x00];
    /// Decodes `MinimumBlockDuration`.
    pub fn minimum_block_duration() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MINIMUM_BLOCK_DURATION_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `MaximumBlockDuration`.
    pub const MAXIMUM_BLOCK_DURATION_BYTES: &[u8] = &[0x80, 0x97, 0x06, 0x00];
    /// Decodes `MaximumBlockDuration`.
    pub fn maximum_block_duration() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAXIMUM_BLOCK_DURATION_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `RefundContributorsLimit`.
    pub const REFUND_CONTRIBUTORS_LIMIT_BYTES: &[u8] = &[0x32, 0x00, 0x00, 0x00];
    /// Decodes `RefundContributorsLimit`.
    pub fn refund_contributors_limit() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            REFUND_CONTRIBUTORS_LIMIT_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `MaxContributors`.
    pub const MAX_CONTRIBUTORS_BYTES: &[u8] = &[0xF4, 0x01, 0x00, 0x00];
    /// Decodes `MaxContributors`.
    pub fn max_contributors() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_CONTRIBUTORS_BYTES, crate::codec::decode::decode_type_4)
    }
}

/// Constants of pallet `Swap`.
pub mod swap {
    /// Raw SCALE bytes of `ProtocolId`.
    pub const PROTOCOL_ID_BYTES: &[u8] = &[0x74, 0x65, 0x6E, 0x2F, 0x73, 0x77, 0x61, 0x70];
    /// Decodes `ProtocolId`.
    pub fn protocol_id() -> Result<crate::types::PalletId, crate::error::DecodeError> {
        crate::codec::decode_complete(PROTOCOL_ID_BYTES, crate::codec::decode::decode_type_591)
    }

    /// Raw SCALE bytes of `MaxFeeRate`.
    pub const MAX_FEE_RATE_BYTES: &[u8] = &[0x10, 0x27];
    /// Decodes `MaxFeeRate`.
    pub fn max_fee_rate() -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_FEE_RATE_BYTES, crate::codec::decode::decode_type_43)
    }

    /// Raw SCALE bytes of `MinimumLiquidity`.
    pub const MINIMUM_LIQUIDITY_BYTES: &[u8] = &[0xE8, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `MinimumLiquidity`.
    pub fn minimum_liquidity() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(MINIMUM_LIQUIDITY_BYTES, crate::codec::decode::decode_type_7)
    }

    /// Raw SCALE bytes of `MinimumReserve`.
    pub const MINIMUM_RESERVE_BYTES: &[u8] = &[0x40, 0x42, 0x0F, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `MinimumReserve`.
    pub fn minimum_reserve() -> Result<crate::types::NonZeroU64, crate::error::DecodeError> {
        crate::codec::decode_complete(MINIMUM_RESERVE_BYTES, crate::codec::decode::decode_type_676)
    }
}

/// Constants of pallet `Contracts`.
pub mod contracts {
    /// Raw SCALE bytes of `Schedule`.
    pub const SCHEDULE_BYTES: &[u8] = &[
        0x04, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00, 0x80, 0x60, 0xEA, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xEB, 0x04, 0x00, 0x00,
    ];
    /// Decodes `Schedule`.
    pub fn schedule() -> Result<crate::types::Schedule, crate::error::DecodeError> {
        crate::codec::decode_complete(SCHEDULE_BYTES, crate::codec::decode::decode_type_686)
    }

    /// Raw SCALE bytes of `DepositPerByte`.
    pub const DEPOSIT_PER_BYTE_BYTES: &[u8] = &[0x1E, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `DepositPerByte`.
    pub fn deposit_per_byte() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(DEPOSIT_PER_BYTE_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `DefaultDepositLimit`.
    pub const DEFAULT_DEPOSIT_LIMIT_BYTES: &[u8] =
        &[0x00, 0x2C, 0xE1, 0x01, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `DefaultDepositLimit`.
    pub fn default_deposit_limit() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            DEFAULT_DEPOSIT_LIMIT_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `DepositPerItem`.
    pub const DEPOSIT_PER_ITEM_BYTES: &[u8] = &[0x4B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `DepositPerItem`.
    pub fn deposit_per_item() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(DEPOSIT_PER_ITEM_BYTES, crate::codec::decode::decode_type_6)
    }

    /// Raw SCALE bytes of `CodeHashLockupDepositPercent`.
    pub const CODE_HASH_LOCKUP_DEPOSIT_PERCENT_BYTES: &[u8] = &[0x00, 0xA3, 0xE1, 0x11];
    /// Decodes `CodeHashLockupDepositPercent`.
    pub fn code_hash_lockup_deposit_percent()
    -> Result<crate::types::Perbill, crate::error::DecodeError> {
        crate::codec::decode_complete(
            CODE_HASH_LOCKUP_DEPOSIT_PERCENT_BYTES,
            crate::codec::decode::decode_type_425,
        )
    }

    /// Raw SCALE bytes of `MaxCodeLen`.
    pub const MAX_CODE_LEN_BYTES: &[u8] = &[0x00, 0x00, 0x02, 0x00];
    /// Decodes `MaxCodeLen`.
    pub fn max_code_len() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(MAX_CODE_LEN_BYTES, crate::codec::decode::decode_type_4)
    }

    /// Raw SCALE bytes of `MaxStorageKeyLen`.
    pub const MAX_STORAGE_KEY_LEN_BYTES: &[u8] = &[0x80, 0x00, 0x00, 0x00];
    /// Decodes `MaxStorageKeyLen`.
    pub fn max_storage_key_len() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_STORAGE_KEY_LEN_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `MaxTransientStorageSize`.
    pub const MAX_TRANSIENT_STORAGE_SIZE_BYTES: &[u8] = &[0x00, 0x00, 0x10, 0x00];
    /// Decodes `MaxTransientStorageSize`.
    pub fn max_transient_storage_size() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_TRANSIENT_STORAGE_SIZE_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `MaxDelegateDependencies`.
    pub const MAX_DELEGATE_DEPENDENCIES_BYTES: &[u8] = &[0x20, 0x00, 0x00, 0x00];
    /// Decodes `MaxDelegateDependencies`.
    pub fn max_delegate_dependencies() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_DELEGATE_DEPENDENCIES_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `UnsafeUnstableInterface`.
    pub const UNSAFE_UNSTABLE_INTERFACE_BYTES: &[u8] = &[0x00];
    /// Decodes `UnsafeUnstableInterface`.
    pub fn unsafe_unstable_interface() -> Result<bool, crate::error::DecodeError> {
        crate::codec::decode_complete(
            UNSAFE_UNSTABLE_INTERFACE_BYTES,
            crate::codec::decode::decode_type_10,
        )
    }

    /// Raw SCALE bytes of `MaxDebugBufferLen`.
    pub const MAX_DEBUG_BUFFER_LEN_BYTES: &[u8] = &[0x00, 0x00, 0x20, 0x00];
    /// Decodes `MaxDebugBufferLen`.
    pub fn max_debug_buffer_len() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_DEBUG_BUFFER_LEN_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `Environment`.
    pub const ENVIRONMENT_BYTES: &[u8] = &[];
    /// Decodes `Environment`.
    pub fn environment() -> Result<(), crate::error::DecodeError> {
        crate::codec::decode_complete(ENVIRONMENT_BYTES, crate::codec::decode::decode_type_689)
    }

    /// Raw SCALE bytes of `ApiVersion`.
    pub const API_VERSION_BYTES: &[u8] = &[0x04, 0x00];
    /// Decodes `ApiVersion`.
    pub fn api_version() -> Result<crate::types::ApiVersion, crate::error::DecodeError> {
        crate::codec::decode_complete(API_VERSION_BYTES, crate::codec::decode::decode_type_696)
    }
}

/// Constants of pallet `LimitOrders`.
pub mod limit_orders {
    /// Raw SCALE bytes of `MaxOrdersPerBatch`.
    pub const MAX_ORDERS_PER_BATCH_BYTES: &[u8] = &[0x64, 0x00, 0x00, 0x00];
    /// Decodes `MaxOrdersPerBatch`.
    pub fn max_orders_per_batch() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_ORDERS_PER_BATCH_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `PalletId`.
    pub const PALLET_ID_BYTES: &[u8] = &[0x62, 0x74, 0x2F, 0x6C, 0x69, 0x6D, 0x69, 0x74];
    /// Decodes `PalletId`.
    pub fn pallet_id() -> Result<crate::types::PalletId, crate::error::DecodeError> {
        crate::codec::decode_complete(PALLET_ID_BYTES, crate::codec::decode::decode_type_591)
    }

    /// Raw SCALE bytes of `PalletHotkey`.
    pub const PALLET_HOTKEY_BYTES: &[u8] = &[
        0x6D, 0x6F, 0x64, 0x6C, 0x62, 0x74, 0x2F, 0x6C, 0x6D, 0x68, 0x6B, 0x79, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00,
    ];
    /// Decodes `PalletHotkey`.
    pub fn pallet_hotkey() -> Result<crate::types::AccountId32, crate::error::DecodeError> {
        crate::codec::decode_complete(PALLET_HOTKEY_BYTES, crate::codec::decode::decode_type_0)
    }

    /// Raw SCALE bytes of `LinkedOutputTtl`.
    pub const LINKED_OUTPUT_TTL_BYTES: &[u8] = &[0x00, 0xB0, 0xF8, 0x9E, 0x03, 0x00, 0x00, 0x00];
    /// Decodes `LinkedOutputTtl`.
    pub fn linked_output_ttl() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(LINKED_OUTPUT_TTL_BYTES, crate::codec::decode::decode_type_7)
    }
}

/// Constants of pallet `HashedAccounts`.
pub mod hashed_accounts {
    /// Raw SCALE bytes of `RegistrationDeposit`.
    pub const REGISTRATION_DEPOSIT_BYTES: &[u8] = &[0x00, 0xC2, 0xEB, 0x0B, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `RegistrationDeposit`.
    pub fn registration_deposit() -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            REGISTRATION_DEPOSIT_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `MlDsaRegistrationDeposit`.
    pub const ML_DSA_REGISTRATION_DEPOSIT_BYTES: &[u8] =
        &[0x00, 0xC2, 0xEB, 0x0B, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `MlDsaRegistrationDeposit`.
    pub fn ml_dsa_registration_deposit()
    -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            ML_DSA_REGISTRATION_DEPOSIT_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `DerivedRegistrationDeposit`.
    pub const DERIVED_REGISTRATION_DEPOSIT_BYTES: &[u8] =
        &[0x00, 0xC2, 0xEB, 0x0B, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `DerivedRegistrationDeposit`.
    pub fn derived_registration_deposit()
    -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(
            DERIVED_REGISTRATION_DEPOSIT_BYTES,
            crate::codec::decode::decode_type_6,
        )
    }

    /// Raw SCALE bytes of `MldsaAccountProfiles`.
    pub const MLDSA_ACCOUNT_PROFILES_BYTES: &[u8] = &[0x04, 0x05];
    /// Decodes `MldsaAccountProfiles`.
    pub fn mldsa_account_profiles() -> Result<[u8; 2], crate::error::DecodeError> {
        crate::codec::decode_complete(
            MLDSA_ACCOUNT_PROFILES_BYTES,
            crate::codec::decode::decode_type_222,
        )
    }

    /// Raw SCALE bytes of `FalconAccountProfiles`.
    pub const FALCON_ACCOUNT_PROFILES_BYTES: &[u8] = &[0x06, 0x07, 0x08, 0x09];
    /// Decodes `FalconAccountProfiles`.
    pub fn falcon_account_profiles() -> Result<[u8; 4], crate::error::DecodeError> {
        crate::codec::decode_complete(
            FALCON_ACCOUNT_PROFILES_BYTES,
            crate::codec::decode::decode_type_19,
        )
    }

    /// Raw SCALE bytes of `OffCurveAutoRegister`.
    pub const OFF_CURVE_AUTO_REGISTER_BYTES: &[u8] = &[0x01];
    /// Decodes `OffCurveAutoRegister`.
    pub fn off_curve_auto_register() -> Result<bool, crate::error::DecodeError> {
        crate::codec::decode_complete(
            OFF_CURVE_AUTO_REGISTER_BYTES,
            crate::codec::decode::decode_type_10,
        )
    }
}

/// Constants of pallet `PqKeys`.
pub mod pq_keys {
    /// Raw SCALE bytes of `MaxPqPublicKeyLen`.
    pub const MAX_PQ_PUBLIC_KEY_LEN_BYTES: &[u8] = &[0xA0, 0x07, 0x00, 0x00];
    /// Decodes `MaxPqPublicKeyLen`.
    pub fn max_pq_public_key_len() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_PQ_PUBLIC_KEY_LEN_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `MaxMigrationProofLen`.
    pub const MAX_MIGRATION_PROOF_LEN_BYTES: &[u8] = &[0x00, 0x00, 0x04, 0x00];
    /// Decodes `MaxMigrationProofLen`.
    pub fn max_migration_proof_len() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_MIGRATION_PROOF_LEN_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `MaxMigrationsPerBlock`.
    pub const MAX_MIGRATIONS_PER_BLOCK_BYTES: &[u8] = &[0x04, 0x00, 0x00, 0x00];
    /// Decodes `MaxMigrationsPerBlock`.
    pub fn max_migrations_per_block() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_MIGRATIONS_PER_BLOCK_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }

    /// Raw SCALE bytes of `MigrationLongevity`.
    pub const MIGRATION_LONGEVITY_BYTES: &[u8] = &[0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `MigrationLongevity`.
    pub fn migration_longevity() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MIGRATION_LONGEVITY_BYTES,
            crate::codec::decode::decode_type_7,
        )
    }

    /// Raw SCALE bytes of `MigrationPriority`.
    pub const MIGRATION_PRIORITY_BYTES: &[u8] = &[0xE8, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    /// Decodes `MigrationPriority`.
    pub fn migration_priority() -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(MIGRATION_PRIORITY_BYTES, crate::codec::decode::decode_type_7)
    }
}

/// Constants of pallet `Lending`.
pub mod lending {
    /// Raw SCALE bytes of `PalletId`.
    pub const PALLET_ID_BYTES: &[u8] = &[0x62, 0x74, 0x2F, 0x6C, 0x65, 0x6E, 0x64, 0x73];
    /// Decodes `PalletId`.
    pub fn pallet_id() -> Result<crate::types::PalletId, crate::error::DecodeError> {
        crate::codec::decode_complete(PALLET_ID_BYTES, crate::codec::decode::decode_type_591)
    }

    /// Raw SCALE bytes of `MaxPositionsPerHolder`.
    pub const MAX_POSITIONS_PER_HOLDER_BYTES: &[u8] = &[0x00, 0x01, 0x00, 0x00];
    /// Decodes `MaxPositionsPerHolder`.
    pub fn max_positions_per_holder() -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(
            MAX_POSITIONS_PER_HOLDER_BYTES,
            crate::codec::decode::decode_type_4,
        )
    }
}
