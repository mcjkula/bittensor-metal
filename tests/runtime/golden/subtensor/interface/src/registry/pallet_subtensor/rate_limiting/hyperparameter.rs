//! The type `pallet_subtensor.utils.rate_limiting.Hyperparameter`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The input of `pallet_subtensor.utils.rate_limiting.Hyperparameter`.
#[derive(Debug, Clone, Copy)]
pub enum Hyperparameter {
    /// The variant `Unknown`.
    Unspecified,
    /// The variant `ServingRateLimit`.
    ServingRateLimit,
    /// The variant `MaxDifficulty`.
    MaxDifficulty,
    /// The variant `AdjustmentAlpha`.
    AdjustmentAlpha,
    /// The variant `MaxWeightLimit`.
    MaxWeightLimit,
    /// The variant `ImmunityPeriod`.
    ImmunityPeriod,
    /// The variant `MinAllowedWeights`.
    MinAllowedWeights,
    /// The variant `Kappa`.
    Kappa,
    /// The variant `Rho`.
    Rho,
    /// The variant `ActivityCutoff`.
    ActivityCutoff,
    /// The variant `PowRegistrationAllowed`.
    PowRegistrationAllowed,
    /// The variant `MinBurn`.
    MinBurn,
    /// The variant `MaxBurn`.
    MaxBurn,
    /// The variant `BondsMovingAverage`.
    BondsMovingAverage,
    /// The variant `BondsPenalty`.
    BondsPenalty,
    /// The variant `CommitRevealEnabled`.
    CommitRevealEnabled,
    /// The variant `LiquidAlphaEnabled`.
    LiquidAlphaEnabled,
    /// The variant `AlphaValues`.
    AlphaValues,
    /// The variant `WeightCommitInterval`.
    WeightCommitInterval,
    /// The variant `TransferEnabled`.
    TransferEnabled,
    /// The variant `AlphaSigmoidSteepness`.
    AlphaSigmoidSteepness,
    /// The variant `Yuma3Enabled`.
    Yuma3Enabled,
    /// The variant `BondsResetEnabled`.
    BondsResetEnabled,
    /// The variant `ImmuneNeuronLimit`.
    ImmuneNeuronLimit,
    /// The variant `RecycleOrBurn`.
    RecycleOrBurn,
    /// The variant `MaxAllowedUids`.
    MaxAllowedUids,
    /// The variant `BurnHalfLife`.
    BurnHalfLife,
    /// The variant `BurnIncreaseMult`.
    BurnIncreaseMult,
    /// The variant `SubnetEmissionEnabled`.
    SubnetEmissionEnabled,
    /// The variant `MinChildkeyTake`.
    MinChildkeyTake,
    /// The variant `ActivityCutoffFactorMilli`.
    ActivityCutoffFactorMilli,
    /// The variant `TriggerEpoch`.
    TriggerEpoch,
    /// The variant `CollateralLockShare`.
    CollateralLockShare,
    /// The variant `CollateralDrainRatio`.
    CollateralDrainRatio,
    /// The variant `LiquidAlphaConsensusMode`.
    LiquidAlphaConsensusMode,
    /// The variant `EpochConsensus`.
    EpochConsensus,
    /// The variant `BurnRegistrationAllowed`.
    BurnRegistrationAllowed,
    /// The variant `MinDifficulty`.
    MinDifficulty,
    /// The variant `Difficulty`.
    Difficulty,
    /// The variant `EmissionWeights`.
    EmissionWeights,
    /// The variant `SubnetGammaEnabled`.
    SubnetGammaEnabled,
    /// The variant `CommitBurn`.
    CommitBurn,
}

impl Encode for Hyperparameter {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Unspecified => input::write_bytes(&[0], output),
            Self::ServingRateLimit => input::write_bytes(&[1], output),
            Self::MaxDifficulty => input::write_bytes(&[2], output),
            Self::AdjustmentAlpha => input::write_bytes(&[3], output),
            Self::MaxWeightLimit => input::write_bytes(&[4], output),
            Self::ImmunityPeriod => input::write_bytes(&[5], output),
            Self::MinAllowedWeights => input::write_bytes(&[6], output),
            Self::Kappa => input::write_bytes(&[7], output),
            Self::Rho => input::write_bytes(&[8], output),
            Self::ActivityCutoff => input::write_bytes(&[9], output),
            Self::PowRegistrationAllowed => input::write_bytes(&[10], output),
            Self::MinBurn => input::write_bytes(&[11], output),
            Self::MaxBurn => input::write_bytes(&[12], output),
            Self::BondsMovingAverage => input::write_bytes(&[13], output),
            Self::BondsPenalty => input::write_bytes(&[14], output),
            Self::CommitRevealEnabled => input::write_bytes(&[15], output),
            Self::LiquidAlphaEnabled => input::write_bytes(&[16], output),
            Self::AlphaValues => input::write_bytes(&[17], output),
            Self::WeightCommitInterval => input::write_bytes(&[18], output),
            Self::TransferEnabled => input::write_bytes(&[19], output),
            Self::AlphaSigmoidSteepness => input::write_bytes(&[20], output),
            Self::Yuma3Enabled => input::write_bytes(&[21], output),
            Self::BondsResetEnabled => input::write_bytes(&[22], output),
            Self::ImmuneNeuronLimit => input::write_bytes(&[23], output),
            Self::RecycleOrBurn => input::write_bytes(&[24], output),
            Self::MaxAllowedUids => input::write_bytes(&[25], output),
            Self::BurnHalfLife => input::write_bytes(&[26], output),
            Self::BurnIncreaseMult => input::write_bytes(&[27], output),
            Self::SubnetEmissionEnabled => input::write_bytes(&[28], output),
            Self::MinChildkeyTake => input::write_bytes(&[29], output),
            Self::ActivityCutoffFactorMilli => input::write_bytes(&[30], output),
            Self::TriggerEpoch => input::write_bytes(&[31], output),
            Self::CollateralLockShare => input::write_bytes(&[32], output),
            Self::CollateralDrainRatio => input::write_bytes(&[33], output),
            Self::LiquidAlphaConsensusMode => input::write_bytes(&[34], output),
            Self::EpochConsensus => input::write_bytes(&[35], output),
            Self::BurnRegistrationAllowed => input::write_bytes(&[36], output),
            Self::MinDifficulty => input::write_bytes(&[37], output),
            Self::Difficulty => input::write_bytes(&[38], output),
            Self::EmissionWeights => input::write_bytes(&[39], output),
            Self::SubnetGammaEnabled => input::write_bytes(&[40], output),
            Self::CommitBurn => input::write_bytes(&[41], output),
        }
    }
}
