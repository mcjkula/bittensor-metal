//! The names of the cases and of the checked fields of the measurement
//! report.

/// A case of the measurement report: a measurement or a resource row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Case {
    /// `blake2_256_32_bytes`.
    Blake2b256,
    /// `metadata_proof_transaction_init`.
    MetadataProofTransactionInit,
    /// `mini_secret_from_mnemonic`.
    MiniSecretFromMnemonic,
    /// `scale_u32_encode`.
    ScaleU32Encode,
    /// `shield_encrypt`.
    ShieldEncrypt,
    /// `shield_encrypt_max`.
    ShieldEncryptMax,
    /// `shield_keygen`.
    ShieldKeygen,
    /// `shield_proof_encode`.
    ShieldProofEncode,
    /// `shield_unshield_max`.
    ShieldUnshieldMax,
    /// `signing_shield_ecdsa`.
    SigningShieldEcdsa,
    /// `signing_shield_ecdsa_max`.
    SigningShieldEcdsaMax,
    /// `signing_shield_ed25519`.
    SigningShieldEd25519,
    /// `signing_shield_ed25519_max`.
    SigningShieldEd25519Max,
    /// `signing_shield_sr25519`.
    SigningShieldSr25519,
    /// `signing_shield_sr25519_max`.
    SigningShieldSr25519Max,
    /// `sr25519_keypair_from_mini_secret`.
    Sr25519KeypairFromMiniSecret,
    /// `sr25519_sign`.
    Sr25519Sign,
    /// `sr25519_verify`.
    Sr25519Verify,
}

impl Case {
    /// Returns the name of the case in the report.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Blake2b256 => "blake2_256_32_bytes",
            Self::MetadataProofTransactionInit => "metadata_proof_transaction_init",
            Self::MiniSecretFromMnemonic => "mini_secret_from_mnemonic",
            Self::ScaleU32Encode => "scale_u32_encode",
            Self::ShieldEncrypt => "shield_encrypt",
            Self::ShieldEncryptMax => "shield_encrypt_max",
            Self::ShieldKeygen => "shield_keygen",
            Self::ShieldProofEncode => "shield_proof_encode",
            Self::ShieldUnshieldMax => "shield_unshield_max",
            Self::SigningShieldEcdsa => "signing_shield_ecdsa",
            Self::SigningShieldEcdsaMax => "signing_shield_ecdsa_max",
            Self::SigningShieldEd25519 => "signing_shield_ed25519",
            Self::SigningShieldEd25519Max => "signing_shield_ed25519_max",
            Self::SigningShieldSr25519 => "signing_shield_sr25519",
            Self::SigningShieldSr25519Max => "signing_shield_sr25519_max",
            Self::Sr25519KeypairFromMiniSecret => "sr25519_keypair_from_mini_secret",
            Self::Sr25519Sign => "sr25519_sign",
            Self::Sr25519Verify => "sr25519_verify",
        }
    }
}

/// A checked field of the measurement report, of a measurement or of a
/// resource row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    /// `abi`.
    Abi,
    /// `active_core`.
    ActiveCore,
    /// `board`.
    Board,
    /// `clock_hz`.
    ClockHz,
    /// `control_cycles`.
    ControlCycles,
    /// `core`.
    Core,
    /// `input_bytes`.
    InputBytes,
    /// `mcu`.
    Mcu,
    /// `operations_per_sample`.
    OperationsPerSample,
    /// `output_bytes`.
    OutputBytes,
    /// `sample_count`.
    SampleCount,
    /// `samples_cycles`.
    SamplesCycles,
    /// `scratch_bytes`.
    ScratchBytes,
    /// `sdk_commit`.
    SdkCommit,
    /// `stack_baseline_bytes`.
    StackBaselineBytes,
    /// `stack_bytes`.
    StackBytes,
    /// `stack_guard_bytes`.
    StackGuardBytes,
    /// `stack_paint_boundary_bytes`.
    StackPaintBoundaryBytes,
    /// `timer`.
    Timer,
}

impl Field {
    /// Returns the key of the field in the report.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Abi => "abi",
            Self::ActiveCore => "active_core",
            Self::Board => "board",
            Self::ClockHz => "clock_hz",
            Self::ControlCycles => "control_cycles",
            Self::Core => "core",
            Self::InputBytes => "input_bytes",
            Self::Mcu => "mcu",
            Self::OperationsPerSample => "operations_per_sample",
            Self::OutputBytes => "output_bytes",
            Self::SampleCount => "sample_count",
            Self::SamplesCycles => "samples_cycles",
            Self::ScratchBytes => "scratch_bytes",
            Self::SdkCommit => "sdk_commit",
            Self::StackBaselineBytes => "stack_baseline_bytes",
            Self::StackBytes => "stack_bytes",
            Self::StackGuardBytes => "stack_guard_bytes",
            Self::StackPaintBoundaryBytes => "stack_paint_boundary_bytes",
            Self::Timer => "timer",
        }
    }
}
