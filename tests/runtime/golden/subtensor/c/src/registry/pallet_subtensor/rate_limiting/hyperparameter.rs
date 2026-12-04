//! The type `pallet_subtensor.utils.rate_limiting.Hyperparameter`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_subtensor::rate_limiting::hyperparameter;

use crate::input::Mirror;

/// The C layout of the input of `pallet_subtensor.utils.rate_limiting.Hyperparameter`.
///
/// C type: `BittensorMetalNodeSubtensorPalletSubtensorUtilsRateLimitingHyperparameter`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Hyperparameter {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<Hyperparameter>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorUtilsRateLimitingHyperparameter` is 1 bytes"
);
const _: () = assert!(
    align_of::<Hyperparameter>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorUtilsRateLimitingHyperparameter` is aligned to 1"
);

impl Mirror for Hyperparameter {
    type Native<'call> = hyperparameter::Hyperparameter;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(hyperparameter::Hyperparameter::Unspecified),
            1 => Ok(hyperparameter::Hyperparameter::ServingRateLimit),
            2 => Ok(hyperparameter::Hyperparameter::MaxDifficulty),
            3 => Ok(hyperparameter::Hyperparameter::AdjustmentAlpha),
            4 => Ok(hyperparameter::Hyperparameter::MaxWeightLimit),
            5 => Ok(hyperparameter::Hyperparameter::ImmunityPeriod),
            6 => Ok(hyperparameter::Hyperparameter::MinAllowedWeights),
            7 => Ok(hyperparameter::Hyperparameter::Kappa),
            8 => Ok(hyperparameter::Hyperparameter::Rho),
            9 => Ok(hyperparameter::Hyperparameter::ActivityCutoff),
            10 => Ok(hyperparameter::Hyperparameter::PowRegistrationAllowed),
            11 => Ok(hyperparameter::Hyperparameter::MinBurn),
            12 => Ok(hyperparameter::Hyperparameter::MaxBurn),
            13 => Ok(hyperparameter::Hyperparameter::BondsMovingAverage),
            14 => Ok(hyperparameter::Hyperparameter::BondsPenalty),
            15 => Ok(hyperparameter::Hyperparameter::CommitRevealEnabled),
            16 => Ok(hyperparameter::Hyperparameter::LiquidAlphaEnabled),
            17 => Ok(hyperparameter::Hyperparameter::AlphaValues),
            18 => Ok(hyperparameter::Hyperparameter::WeightCommitInterval),
            19 => Ok(hyperparameter::Hyperparameter::TransferEnabled),
            20 => Ok(hyperparameter::Hyperparameter::AlphaSigmoidSteepness),
            21 => Ok(hyperparameter::Hyperparameter::Yuma3Enabled),
            22 => Ok(hyperparameter::Hyperparameter::BondsResetEnabled),
            23 => Ok(hyperparameter::Hyperparameter::ImmuneNeuronLimit),
            24 => Ok(hyperparameter::Hyperparameter::RecycleOrBurn),
            25 => Ok(hyperparameter::Hyperparameter::MaxAllowedUids),
            26 => Ok(hyperparameter::Hyperparameter::BurnHalfLife),
            27 => Ok(hyperparameter::Hyperparameter::BurnIncreaseMult),
            28 => Ok(hyperparameter::Hyperparameter::SubnetEmissionEnabled),
            29 => Ok(hyperparameter::Hyperparameter::MinChildkeyTake),
            30 => Ok(hyperparameter::Hyperparameter::ActivityCutoffFactorMilli),
            31 => Ok(hyperparameter::Hyperparameter::TriggerEpoch),
            32 => Ok(hyperparameter::Hyperparameter::CollateralLockShare),
            33 => Ok(hyperparameter::Hyperparameter::CollateralDrainRatio),
            34 => Ok(hyperparameter::Hyperparameter::LiquidAlphaConsensusMode),
            35 => Ok(hyperparameter::Hyperparameter::EpochConsensus),
            36 => Ok(hyperparameter::Hyperparameter::BurnRegistrationAllowed),
            37 => Ok(hyperparameter::Hyperparameter::MinDifficulty),
            38 => Ok(hyperparameter::Hyperparameter::Difficulty),
            39 => Ok(hyperparameter::Hyperparameter::EmissionWeights),
            40 => Ok(hyperparameter::Hyperparameter::SubnetGammaEnabled),
            41 => Ok(hyperparameter::Hyperparameter::CommitBurn),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
