//! The type `pallet_contracts.wasm.Determinism`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_contracts::wasm::determinism;

use crate::input::Mirror;

/// The C layout of the input of `pallet_contracts.wasm.Determinism`
/// (`BittensorMetalNodeSubtensorPalletContractsWasmDeterminism`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Determinism {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<Determinism>() == 1,
    "`BittensorMetalNodeSubtensorPalletContractsWasmDeterminism` is 1 bytes"
);
const _: () = assert!(
    align_of::<Determinism>() == 1,
    "`BittensorMetalNodeSubtensorPalletContractsWasmDeterminism` is aligned to 1"
);

impl Mirror for Determinism {
    type Native<'call> = determinism::Determinism;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(determinism::Determinism::Enforced),
            1 => Ok(determinism::Determinism::Relaxed),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
