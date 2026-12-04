//! The type `pallet_subtensor.rpc_info.metagraph.Metagraph.group_1`.

use scale::compact;

use crate::fixed::DecodeError;
use crate::registry::substrate_fixed::fixed_i128::FixedI128;
use crate::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;
use crate::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use crate::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.Metagraph.group_1`.
#[derive(Debug, Clone, Copy)]
pub struct Group1 {
    /// The `alpha_in` field of this event.
    pub alpha_in: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `alpha_out` field of this event.
    pub alpha_out: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `tao_in` field of this event.
    pub tao_in: PalletContractsWasmCodeDeposit,
    /// The `alpha_out_emission` field of this event.
    pub alpha_out_emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `alpha_in_emission` field of this event.
    pub alpha_in_emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `tao_in_emission` field of this event.
    pub tao_in_emission: PalletContractsWasmCodeDeposit,
    /// The `pending_alpha_emission` field of this event.
    pub pending_alpha_emission: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `pending_root_emission` field of this event.
    pub pending_root_emission: PalletContractsWasmCodeDeposit,
    /// The `subnet_volume` field of this event.
    pub subnet_volume: [u8; 16],
    /// The `moving_price` field of this event.
    pub moving_price: FixedI128,
    /// The `rho` field of this event.
    pub rho: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `kappa` field of this event.
    pub kappa: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `min_allowed_weights` field of this event.
    pub min_allowed_weights: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The `max_weights_limit` field of this event.
    pub max_weights_limit: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
}

impl Group1 {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (alpha_in, rest) = DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (alpha_out, rest) = DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (tao_in, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (alpha_out_emission, rest) =
            DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (alpha_in_emission, rest) =
            DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (tao_in_emission, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (pending_alpha_emission, rest) =
            DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (pending_root_emission, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
        let (subnet_volume, rest) = compact::decode::<u128>(rest)
            .map_err(DecodeError::Compact)
            .map(|(value, rest)| (value.to_le_bytes(), rest))?;
        let (moving_price, rest) = FixedI128::decode(rest)?;
        let (rho, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (kappa, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (min_allowed_weights, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        let (max_weights_limit, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
        Ok((
            Self {
                alpha_in,
                alpha_out,
                tao_in,
                alpha_out_emission,
                alpha_in_emission,
                tao_in_emission,
                pending_alpha_emission,
                pending_root_emission,
                subnet_volume,
                moving_price,
                rho,
                kappa,
                min_allowed_weights,
                max_weights_limit,
            },
            rest,
        ))
    }
}
