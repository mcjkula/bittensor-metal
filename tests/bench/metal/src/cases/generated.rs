//! Generated `node-subtensor` runtime interface and Subtensor workflow benchmarks.

use crypto::sr25519::{self, Keypair, SignInput, Signature};
use metadata::decode::open::Metadata;
use metadata::encoder::cursor::EncoderCursor;
use runtime::extrinsic::{self, message, sign, signed};
use runtime_interface::calls::subtensor_module::{add_stake, set_weights};
use runtime_interface::events::balances;
use runtime_interface::input::Encode as _;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::runtime_apis::account_nonce_api::account_nonce;
use runtime_interface::storage::subtensor_module::active;
use runtime_interface::storage::system;
use scale::primitive;

use crate::error::BenchError;
use crate::{cases, measure};

/// Expected encoded `SubtensorModule.add_stake` call (44 bytes).
const ADD_STAKE_EXPECTED: [u8; 44] = [
    0x07, 0x02, 0xB2, 0x20, 0x50, 0x80, 0x24, 0xCE, 0x70, 0xB0, 0xDD, 0x91, 0x91, 0x08, 0x06, 0xFB,
    0xDA, 0x46, 0x14, 0x70, 0x1C, 0xB7, 0x62, 0xF6, 0x69, 0x27, 0x6F, 0xE9, 0x78, 0x63, 0x6C, 0x4F,
    0xF8, 0x0C, 0x01, 0x00, 0x00, 0xCA, 0x9A, 0x3B, 0x00, 0x00, 0x00, 0x00,
];

/// Encoded `SubtensorModule.Active` value (`vec![true, false]`).
pub(crate) const ACTIVE_ENCODED: [u8; 3] = [8, 1, 0];

/// Batch count for 1,000-element generated workflows.
pub(crate) const BATCH_1000: usize = 1_000;

/// Byte length of one encoded `Balances::Endowed` event.
pub(crate) const BALANCES_EVENT_BYTES: usize = 41;

/// Base stake amount (`1_000_000_000` rao = 1 TAO).
const BASE_STAKE_AMOUNT: u64 = 1_000_000_000;

/// Output buffer capacity for a signed Subtensor extrinsic.
const EXTRINSIC_BUFFER_BYTES: usize = 512;

/// Buffer capacity for dynamic `add_stake` call encoding.
const CALL_BUFFER_BYTES: usize = 128;

/// Buffer capacity for generated `set_weights` call encoding.
const SET_WEIGHTS_BUFFER_BYTES: usize = 64;

/// `MultiAddress::Id` variant index in `node-subtensor`.
const ADDRESS_ID_TAG: u8 = 0;

/// `MultiSignature::Sr25519` variant index in `node-subtensor`.
const SIGNATURE_SR25519_TAG: u8 = 1;

/// Prepared inputs and buffers for generated Subtensor interface benchmarks.
pub(crate) struct GeneratedBench<'meta> {
    /// Opened FINNEY V16 metadata (for dynamic `add_stake` and any-runtime sign).
    metadata: &'meta Metadata<'meta>,
    /// 1,000 synthetic `AccountId32` inputs.
    accounts: Vec<[u8; 32]>,
    /// 1,000 little-endian `u32` nonce results.
    nonces: Vec<[u8; 4]>,
    /// Reusable buffer for 1,000 encoded `AccountNonceApi` inputs.
    encoded_accounts: Vec<[u8; 32]>,
    /// Reusable buffer for 1,000 decoded `AccountNonceApi` results.
    decoded_nonces: Vec<u32>,
    /// 1,000 varying encoded `Balances::Endowed` events.
    balances_events: Vec<[u8; BALANCES_EVENT_BYTES]>,
    /// Measured byte length of `add_stake` call.
    add_stake_call_len: usize,
    /// Measured byte length of `set_weights` call.
    set_weights_call_len: usize,
    /// Reference signed `add_stake` extrinsic (also handed to `ShieldFixture`).
    signed_extrinsic: Vec<u8>,
    /// Measured byte length of generated sr25519 extrinsic construction.
    generated_extrinsic_len: usize,
}

impl<'meta> GeneratedBench<'meta> {
    /// Verifies reference encodings and populates the 1,000-element generated workflow fixtures.
    pub(crate) fn try_new(
        metadata: &'meta Metadata<'meta>,
        keypair: &Keypair,
        entropy: &[u8; 32],
        signature: &Signature,
    ) -> Result<Self, BenchError> {
        let mut accounts = Vec::with_capacity(BATCH_1000);
        let mut nonces = Vec::with_capacity(BATCH_1000);
        let mut balances_events = Vec::with_capacity(BATCH_1000);
        for index in 0..BATCH_1000 {
            let mut account = [0x5A_u8; 32];
            if let Some(first) = account.first_mut() {
                *first = u8::try_from(index & usize::from(u8::MAX)).unwrap_or(0);
            }
            accounts.push(account);
            let nonce = u32::try_from(index).unwrap_or(u32::MAX);
            nonces.push(nonce.to_le_bytes());
            balances_events.push(make_balances_event(&account, index));
        }

        let hotkey = expected_add_stake_hotkey()?;
        let mut call_buf = [0_u8; CALL_BUFFER_BYTES];
        let add_stake_call_len = encode_add_stake_dynamic(metadata, 0, &hotkey, &mut call_buf)?;
        if call_buf.get(..add_stake_call_len) != Some(ADD_STAKE_EXPECTED.as_slice()) {
            return Err(BenchError::OutputMismatch);
        }
        let mut generated_call = [0_u8; add_stake::Arguments::ENCODED_BYTES];
        let args = add_stake::Arguments {
            hotkey: AccountId32 { value: hotkey },
            netuid: NetUid { value: 1 },
            amount_staked: TaoBalance { value: BASE_STAKE_AMOUNT },
        };
        let _ = args
            .encode_into(&mut generated_call)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        if generated_call != ADD_STAKE_EXPECTED {
            return Err(BenchError::OutputMismatch);
        }

        let mut set_weights_buf = [0_u8; SET_WEIGHTS_BUFFER_BYTES];
        let set_weights_call_len = encode_set_weights_once(0, &mut set_weights_buf)?;

        let mut signed_buf = [0_u8; EXTRINSIC_BUFFER_BYTES];
        let signed_len = sign_add_stake(keypair, entropy, &mut signed_buf)?;
        let mut any_buf = [0_u8; EXTRINSIC_BUFFER_BYTES];
        let any_len = sign_add_stake_any_runtime(metadata, keypair, entropy, &mut any_buf)?;
        let signed_slice = signed_buf.get(..signed_len).ok_or(BenchError::OutputMismatch)?;
        let any_slice = any_buf.get(..any_len).ok_or(BenchError::OutputMismatch)?;
        if signed_slice != any_slice {
            return Err(BenchError::OutputMismatch);
        }

        let mut ext_buf = [0_u8; EXTRINSIC_BUFFER_BYTES];
        let generated_extrinsic_len = encode_add_stake_extrinsic(signature, &mut ext_buf)?;
        let ext_slice = ext_buf.get(..generated_extrinsic_len).ok_or(BenchError::OutputMismatch)?;
        let mut cursor = runtime_interface::extrinsic::DECODER
            .open(ext_slice)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        if runtime_interface::extrinsic::DECODER
            .next(ext_slice, &mut cursor)
            .map_err(|_failed| BenchError::InvalidOperation)?
            .is_none()
        {
            return Err(BenchError::OutputMismatch);
        }

        Ok(Self {
            metadata,
            accounts,
            nonces,
            encoded_accounts: vec![[0_u8; 32]; BATCH_1000],
            decoded_nonces: vec![0_u32; BATCH_1000],
            balances_events,
            add_stake_call_len,
            set_weights_call_len,
            signed_extrinsic: Vec::from(signed_slice),
            generated_extrinsic_len,
        })
    }

    /// Measured byte length of `add_stake` call.
    pub(crate) const fn add_stake_call_len(&self) -> usize {
        self.add_stake_call_len
    }

    /// Measured byte length of `set_weights` call.
    pub(crate) const fn weights_call_len(&self) -> usize {
        self.set_weights_call_len
    }

    /// Reference signed `add_stake` extrinsic bytes.
    pub(crate) fn signed_extrinsic(&self) -> &[u8] {
        &self.signed_extrinsic
    }

    /// Measured byte length of generated sr25519 extrinsic construction.
    pub(crate) const fn generated_extrinsic_len(&self) -> usize {
        self.generated_extrinsic_len
    }

    /// Runs `workflow.subtensor.add_stake_call`.
    pub(crate) fn add_stake_call_dynamic(&self) -> Result<u64, BenchError> {
        let hotkey = expected_add_stake_hotkey()?;
        let mut checksum: u64 = 0;
        for index in 0..cases::crypto::MICRO_ITERATIONS {
            let variation = u16::try_from(index).unwrap_or(0);
            let mut output = [0_u8; CALL_BUFFER_BYTES];
            let written = encode_add_stake_dynamic(self.metadata, variation, &hotkey, &mut output)?;
            let expected = expected_add_stake_bytes(index);
            let encoded = output.get(..written).ok_or(BenchError::OutputMismatch)?;
            if encoded != expected.as_slice() {
                return Err(BenchError::OutputMismatch);
            }
            checksum = checksum.wrapping_add(measure::observe_bytes(encoded));
        }
        Ok(checksum)
    }

    /// Runs `workflow.subtensor.add_stake_call_generated_1000`.
    pub(crate) fn add_stake_call_generated_1000(&self) -> Result<u64, BenchError> {
        let _ = self;
        let hotkey = expected_add_stake_hotkey()?;
        let mut checksum: u64 = 0;
        for index in 0..BATCH_1000 {
            let netuid = u16::try_from(index.wrapping_add(1)).unwrap_or(u16::MAX);
            let amount = BASE_STAKE_AMOUNT.wrapping_add(u64::try_from(index).unwrap_or(0));
            let args = add_stake::Arguments {
                hotkey: AccountId32 { value: hotkey },
                netuid: NetUid { value: netuid },
                amount_staked: TaoBalance { value: amount },
            };
            let mut output = [0_u8; add_stake::Arguments::ENCODED_BYTES];
            let _ = measure::opaque(&args)
                .encode_into(&mut output)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            checksum = checksum.wrapping_add(measure::observe_bytes(measure::opaque(&output)));
        }
        Ok(checksum)
    }

    /// Runs `workflow.subtensor.set_weights_call_generated`.
    pub(crate) fn weights_call_generated(&self) -> Result<u64, BenchError> {
        let _ = self;
        let mut checksum: u64 = 0;
        for index in 0..cases::crypto::MICRO_ITERATIONS {
            let variation = u16::try_from(index).unwrap_or(0);
            let mut output = [0_u8; SET_WEIGHTS_BUFFER_BYTES];
            let written = encode_set_weights_once(variation, &mut output)?;
            let slice = output.get(..written).ok_or(BenchError::OutputMismatch)?;
            checksum = checksum.wrapping_add(measure::observe_bytes(slice));
        }
        Ok(checksum)
    }

    /// Runs `workflow.subtensor.add_stake_sign`.
    pub(crate) fn add_stake_sign_generated(
        &self,
        keypair: &Keypair,
        entropy: &[u8; 32],
    ) -> Result<u64, BenchError> {
        let _ = self;
        let mut output = [0_u8; EXTRINSIC_BUFFER_BYTES];
        let written = sign_add_stake(keypair, entropy, &mut output)?;
        let slice = output.get(..written).ok_or(BenchError::OutputMismatch)?;
        Ok(measure::observe_bytes(slice))
    }

    /// Runs `workflow.subtensor.add_stake_sign_any_runtime`.
    pub(crate) fn add_stake_sign_any_runtime(
        &self,
        keypair: &Keypair,
        entropy: &[u8; 32],
    ) -> Result<u64, BenchError> {
        let mut output = [0_u8; EXTRINSIC_BUFFER_BYTES];
        let written = sign_add_stake_any_runtime(self.metadata, keypair, entropy, &mut output)?;
        let slice = output.get(..written).ok_or(BenchError::OutputMismatch)?;
        Ok(measure::observe_bytes(slice))
    }

    /// Runs `workflow.subtensor.add_stake_extrinsic_generated`.
    pub(crate) fn add_stake_extrinsic_generated(
        &self,
        signature: &Signature,
    ) -> Result<u64, BenchError> {
        let _ = self;
        let mut checksum: u64 = 0;
        for _ in 0..cases::crypto::MICRO_ITERATIONS {
            let mut output = [0_u8; EXTRINSIC_BUFFER_BYTES];
            let written = encode_add_stake_extrinsic(signature, &mut output)?;
            let slice = output.get(..written).ok_or(BenchError::OutputMismatch)?;
            checksum = checksum.wrapping_add(measure::observe_bytes(slice));
        }
        Ok(checksum)
    }

    /// Runs `workflow.storage.system_account_generated_100` or `1000`.
    pub(crate) fn system_accounts_generated(
        &self,
        accounts: &[[u8; 56]],
        count: usize,
    ) -> Result<u64, BenchError> {
        let _ = self;
        let slice = accounts.get(..count).ok_or(BenchError::InvalidFixture)?;
        let mut checksum = measure::SYSTEM_ACCOUNT_CHECKSUM_SEED;
        for encoded in slice {
            let decoded = measure::opaque(
                system::account::decode(measure::opaque(encoded.as_slice()))
                    .map_err(|_failed| BenchError::InvalidOperation)?,
            );
            for value in [
                u128::from(decoded.nonce),
                u128::from(decoded.consumers),
                u128::from(decoded.providers),
                u128::from(decoded.sufficients),
                u128::from(decoded.data.free.value),
                u128::from(decoded.data.reserved.value),
                u128::from(decoded.data.frozen.value),
                u128::from_le_bytes(decoded.data.flags.value),
            ] {
                checksum = measure::mix_system_account_leaf(checksum, value);
            }
        }
        Ok(checksum)
    }

    /// Runs `workflow.storage.system_account_key_generated_1000`.
    pub(crate) fn system_account_key_generated_1000(&self) -> Result<u64, BenchError> {
        let mut observation: u64 = 0;
        for account in &self.accounts {
            let mut output = [0_u8; system::account::KEY_BYTES];
            let key = system::account::Key { field_0: AccountId32 { value: *account } };
            let written = system::account::encode_into(measure::opaque(&key), &mut output)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            if written != system::account::KEY_BYTES {
                return Err(BenchError::OutputMismatch);
            }
            let first = output.first().copied().ok_or(BenchError::OutputMismatch)?;
            let last = output.last().copied().ok_or(BenchError::OutputMismatch)?;
            observation = observation.wrapping_add(u64::from(first)).wrapping_add(u64::from(last));
        }
        Ok(observation)
    }

    /// Runs `workflow.storage.active_view_generated_1000`.
    pub(crate) fn active_view_generated_1000(&self) -> Result<u64, BenchError> {
        let _ = self;
        let mut observation: u64 = 0;
        for _ in 0..BATCH_1000 {
            let decoded = active::decode(measure::opaque(&ACTIVE_ENCODED))
                .map_err(|_failed| BenchError::InvalidOperation)?;
            if decoded.length != 2 {
                return Err(BenchError::OutputMismatch);
            }
            let (first, rest) = primitive::decode_bool(decoded.encoded)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            let (second, tail) =
                primitive::decode_bool(rest).map_err(|_failed| BenchError::InvalidOperation)?;
            if !first || second || !tail.is_empty() {
                return Err(BenchError::OutputMismatch);
            }
            observation = observation.wrapping_add(u64::from(u8::from(first) + u8::from(second)));
        }
        Ok(observation)
    }

    /// Runs `workflow.event.balances_view_generated_1000` and `balances_c_in_unit_generated_1000`.
    pub(crate) fn balances_events_generated_1000(&self) -> Result<u64, BenchError> {
        let mut observation: u64 = 0;
        for (index, encoded) in self.balances_events.iter().enumerate() {
            let event = balances::decode(measure::opaque(encoded.as_slice()))
                .map_err(|_failed| BenchError::InvalidOperation)?;
            let balances::Event::Endowed { account, free_balance } = event else {
                return Err(BenchError::OutputMismatch);
            };
            let mut expected_account = [0x5A_u8; 32];
            if let Some(first) = expected_account.first_mut() {
                *first = u8::try_from(index & usize::from(u8::MAX)).unwrap_or(0);
            }
            let expected_balance = u64::try_from(index.wrapping_add(1)).unwrap_or(u64::MAX);
            if account.value != expected_account || free_balance.value != expected_balance {
                return Err(BenchError::OutputMismatch);
            }
            let account0 = account.value.first().copied().ok_or(BenchError::OutputMismatch)?;
            observation =
                observation.wrapping_add(u64::from(account0)).wrapping_add(free_balance.value);
        }
        Ok(observation)
    }

    /// Runs `workflow.runtime_api.account_nonce_generated_1000`.
    pub(crate) fn account_nonce_generated_1000(&mut self) -> Result<u64, BenchError> {
        let mut observation: u64 = 0;
        for index in 0..BATCH_1000 {
            let account = self.accounts.get(index).copied().ok_or(BenchError::InvalidFixture)?;
            let encoded_slot =
                self.encoded_accounts.get_mut(index).ok_or(BenchError::InvalidFixture)?;
            let input = account_nonce::Input { account: AccountId32 { value: account } };
            let rest = measure::opaque(&input)
                .encode_into(encoded_slot)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            let written = account_nonce::Input::ENCODED_BYTES
                .checked_sub(rest.len())
                .ok_or(BenchError::OutputMismatch)?;
            if written != account_nonce::Input::ENCODED_BYTES {
                return Err(BenchError::OutputMismatch);
            }
            observation = observation.wrapping_add(u64::try_from(written).unwrap_or(u64::MAX));
            let nonce_bytes = self.nonces.get(index).ok_or(BenchError::InvalidFixture)?;
            let decoded = account_nonce::decode(measure::opaque(nonce_bytes.as_slice()))
                .map_err(|_failed| BenchError::InvalidOperation)?;
            if let Some(slot) = self.decoded_nonces.get_mut(index) {
                *slot = decoded;
            }
        }
        for index in 0..BATCH_1000 {
            let encoded = self.encoded_accounts.get(index).ok_or(BenchError::InvalidFixture)?;
            let account = self.accounts.get(index).ok_or(BenchError::InvalidFixture)?;
            let nonce =
                self.decoded_nonces.get(index).copied().ok_or(BenchError::InvalidFixture)?;
            if encoded != account || u64::from(nonce) != u64::try_from(index).unwrap_or(u64::MAX) {
                return Err(BenchError::OutputMismatch);
            }
            observation = observation.wrapping_add(u64::from(nonce));
        }
        Ok(observation)
    }
}

/// Extracts the 32-byte hotkey from [`ADD_STAKE_EXPECTED`].
fn expected_add_stake_hotkey() -> Result<[u8; 32], BenchError> {
    let slice = ADD_STAKE_EXPECTED.get(2..34).ok_or(BenchError::InvalidFixture)?;
    slice.as_array::<32>().copied().ok_or(BenchError::InvalidFixture)
}

/// Returns the expected `add_stake` call bytes for iteration `index`.
fn expected_add_stake_bytes(index: u64) -> [u8; 44] {
    let mut expected = ADD_STAKE_EXPECTED;
    let netuid = u16::try_from(index.wrapping_add(1)).unwrap_or(u16::MAX).to_le_bytes();
    let amount = BASE_STAKE_AMOUNT.wrapping_add(index).to_le_bytes();
    if let Some(slot) = expected.get_mut(34..36) {
        // reason: `slot` is 2 bytes and `netuid` is a 2-byte little-endian array.
        for (target, source) in slot.iter_mut().zip(netuid) {
            *target = source;
        }
    }
    if let Some(slot) = expected.get_mut(36..44) {
        // reason: `slot` is 8 bytes and `amount` is an 8-byte little-endian array.
        for (target, source) in slot.iter_mut().zip(amount) {
            *target = source;
        }
    }
    expected
}

/// Constructs one encoded `Balances::Endowed` event for `account` and `index`.
fn make_balances_event(account: &[u8; 32], index: usize) -> [u8; BALANCES_EVENT_BYTES] {
    let mut event = [0_u8; BALANCES_EVENT_BYTES];
    if let Some(slot) = event.get_mut(1..33) {
        // reason: `slot` is 32 bytes and `account` is a 32-byte array.
        for (target, &source) in slot.iter_mut().zip(account) {
            *target = source;
        }
    }
    let balance = u64::try_from(index.wrapping_add(1)).unwrap_or(u64::MAX).to_le_bytes();
    if let Some(slot) = event.get_mut(33..41) {
        // reason: `slot` is 8 bytes and `balance` is an 8-byte little-endian array.
        for (target, source) in slot.iter_mut().zip(balance) {
            *target = source;
        }
    }
    event
}

/// Encodes `SubtensorModule.add_stake` dynamically through `EncoderCursor`.
fn encode_add_stake_dynamic(
    metadata: &Metadata<'_>,
    variation: u16,
    hotkey: &[u8; 32],
    output: &mut [u8],
) -> Result<usize, BenchError> {
    let netuid = variation.wrapping_add(1).to_le_bytes();
    let amount = BASE_STAKE_AMOUNT.wrapping_add(u64::from(variation)).to_le_bytes();
    let mut encoder =
        EncoderCursor::init_call(metadata, b"SubtensorModule", b"add_stake", output.len())
            .map_err(|_failed| BenchError::InvalidOperation)?;
    let _ = encoder
        .push_encoded(measure::opaque(hotkey.as_slice()), output)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    let _ = encoder
        .push_encoded(measure::opaque(&netuid), output)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    let _ = encoder
        .push_encoded(measure::opaque(&amount), output)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    encoder.finalize(output).map_err(|_failed| BenchError::InvalidOperation)
}

/// Encodes `SubtensorModule.set_weights` through the generated typed interface.
fn encode_set_weights_once(variation: u16, output: &mut [u8]) -> Result<usize, BenchError> {
    let dests = [1_u16, 2];
    let weights = [100_u16, 200];
    let args = set_weights::Arguments {
        netuid: NetUid { value: variation.wrapping_add(1) },
        dests: &dests,
        weights: &weights,
        version_key: u64::from(variation),
    };
    let total = output.len();
    let rest_len =
        measure::opaque(&args).write(output).map_err(|_failed| BenchError::InvalidOperation)?.len();
    total.checked_sub(rest_len).ok_or(BenchError::OutputMismatch)
}

/// Builds the sequential hotkey `[0, 1, ..., 31]` used by extrinsic benchmarks.
fn sequential_hotkey() -> [u8; 32] {
    let mut hotkey = [0_u8; 32];
    for (index, slot) in hotkey.iter_mut().enumerate() {
        *slot = u8::try_from(index).unwrap_or(0);
    }
    hotkey
}

/// Signs `SubtensorModule.add_stake` using the generated call encoding and runtime framing.
fn sign_add_stake(
    keypair: &Keypair,
    entropy: &[u8; 32],
    output: &mut [u8],
) -> Result<usize, BenchError> {
    let hotkey = sequential_hotkey();
    let args = add_stake::Arguments {
        hotkey: AccountId32 { value: hotkey },
        netuid: NetUid { value: 1 },
        amount_staked: TaoBalance { value: BASE_STAKE_AMOUNT },
    };
    let mut call = [0_u8; add_stake::Arguments::ENCODED_BYTES];
    let _ = args.encode_into(&mut call).map_err(|_failed| BenchError::InvalidOperation)?;
    let payload = message::Payload {
        call: &call,
        extension: &cases::metadata::BENCH_EXTENSION,
        implicit: &cases::metadata::BENCH_IMPLICIT,
    };
    let mut message_buf = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
    let message_bytes = message::write_transaction_fixed(&payload, &mut message_buf)
        .ok_or(BenchError::InvalidOperation)?;
    let sign_input = SignInput { context: extrinsic::SUBSTRATE, message: message_bytes };
    let mut signature = [0_u8; sr25519::SIGNATURE_BYTES];
    keypair
        .sign(&sign_input, entropy, &mut signature)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    let account_id = keypair.public_key().bytes;
    let signer = signed::Signer {
        address_tag: ADDRESS_ID_TAG,
        account_id: &account_id,
        signature_tag: SIGNATURE_SR25519_TAG,
        signature: signed::MultiSignature::Sr25519(&signature),
    };
    signed::write_parts(&signer, &cases::metadata::BENCH_EXTENSION, &call, output)
        .map_err(|_failed| BenchError::InvalidOperation)
}

/// Signs `SubtensorModule.add_stake` through the metadata-validating `runtime::extrinsic::sign`.
fn sign_add_stake_any_runtime(
    metadata: &Metadata<'_>,
    keypair: &Keypair,
    entropy: &[u8; 32],
    output: &mut [u8],
) -> Result<usize, BenchError> {
    let hotkey = sequential_hotkey();
    let mut call = [0_u8; add_stake::Arguments::ENCODED_BYTES];
    let call_len = encode_add_stake_dynamic(metadata, 0, &hotkey, &mut call)?;
    let payload = message::Payload {
        call: call.get(..call_len).ok_or(BenchError::OutputMismatch)?,
        extension: &cases::metadata::BENCH_EXTENSION,
        implicit: &cases::metadata::BENCH_IMPLICIT,
    };
    sign::sr25519(metadata, measure::opaque(&payload), keypair, entropy, output)
        .map_err(|_failed| BenchError::InvalidOperation)
}

/// Encodes a pre-signed `SubtensorModule.add_stake` extrinsic through generated call + framing.
fn encode_add_stake_extrinsic(
    signature: &Signature,
    output: &mut [u8],
) -> Result<usize, BenchError> {
    let hotkey = sequential_hotkey();
    let args = add_stake::Arguments {
        hotkey: AccountId32 { value: hotkey },
        netuid: NetUid { value: 1 },
        amount_staked: TaoBalance { value: BASE_STAKE_AMOUNT },
    };
    let mut call = [0_u8; add_stake::Arguments::ENCODED_BYTES];
    let _ = args.encode_into(&mut call).map_err(|_failed| BenchError::InvalidOperation)?;
    let signer = signed::Signer {
        address_tag: ADDRESS_ID_TAG,
        account_id: &hotkey,
        signature_tag: SIGNATURE_SR25519_TAG,
        signature: signed::MultiSignature::Sr25519(&signature.bytes),
    };
    signed::write_parts(&signer, &cases::metadata::BENCH_EXTENSION, &call, output)
        .map_err(|_failed| BenchError::InvalidOperation)
}
