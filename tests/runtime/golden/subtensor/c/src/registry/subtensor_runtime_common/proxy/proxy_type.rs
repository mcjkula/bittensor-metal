//! The type `subtensor_runtime_common.proxy.ProxyType`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::proxy::proxy_type;

use crate::input::Mirror;

/// The C layout of the input of `subtensor_runtime_common.proxy.ProxyType`
/// (`BittensorMetalNodeSubtensorSubtensorRuntimeCommonProxyProxyType`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ProxyType {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<ProxyType>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorRuntimeCommonProxyProxyType` is 1 bytes"
);
const _: () = assert!(
    align_of::<ProxyType>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorRuntimeCommonProxyProxyType` is aligned to 1"
);

impl Mirror for ProxyType {
    type Native<'call> = proxy_type::ProxyType;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(proxy_type::ProxyType::Any),
            1 => Ok(proxy_type::ProxyType::Owner),
            2 => Ok(proxy_type::ProxyType::NonCritical),
            3 => Ok(proxy_type::ProxyType::NonTransfer),
            4 => Ok(proxy_type::ProxyType::Senate),
            5 => Ok(proxy_type::ProxyType::NonFungible),
            6 => Ok(proxy_type::ProxyType::Triumvirate),
            7 => Ok(proxy_type::ProxyType::Governance),
            8 => Ok(proxy_type::ProxyType::Staking),
            9 => Ok(proxy_type::ProxyType::Registration),
            10 => Ok(proxy_type::ProxyType::Transfer),
            11 => Ok(proxy_type::ProxyType::SmallTransfer),
            12 => Ok(proxy_type::ProxyType::RootWeights),
            13 => Ok(proxy_type::ProxyType::ChildKeys),
            14 => Ok(proxy_type::ProxyType::SudoUncheckedSetCode),
            15 => Ok(proxy_type::ProxyType::SwapHotkey),
            16 => Ok(proxy_type::ProxyType::SubnetLeaseBeneficiary),
            17 => Ok(proxy_type::ProxyType::RootClaim),
            18 => Ok(proxy_type::ProxyType::BasketTrading),
            19 => Ok(proxy_type::ProxyType::Validate),
            20 => Ok(proxy_type::ProxyType::Weights),
            21 => Ok(proxy_type::ProxyType::Lock),
            22 => Ok(proxy_type::ProxyType::GammaSpend),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
