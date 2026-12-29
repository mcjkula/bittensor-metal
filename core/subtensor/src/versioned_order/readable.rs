//! The readable payload of an order: its fields as text between `<Bytes>` and `</Bytes>`.

use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::{hash, ss58};

use crate::versioned_order::{self, Amount, Fields, OrderType, PayloadError};

/// Digits of the largest `u64`.
const MAX_DECIMAL_DIGITS: usize = 20;

/// The base of a decimal digit.
const DECIMAL_BASE: u64 = 10;

/// Lowercase hexadecimal digits.
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// Bits of a hexadecimal digit.
const NIBBLE_BITS: u32 = 4;

/// The low digit of a byte.
const LOW_NIBBLE: u8 = 0x0F;

// laws: unverified -- derived Debug formats foreign bittensor_crypto Blake2b hasher
/// Where readable text goes.
#[derive(Debug)]
enum Destination<'output> {
    /// Nowhere; only its length is counted.
    Measure,
    /// Into an output.
    Output(&'output mut [u8]),
    /// Into a hash.
    Hash(&'output mut Blake2b<{ hash::BLAKE2_256_BYTES }>),
}

// laws: unverified -- derived Debug formats foreign bittensor_crypto Blake2b hasher
/// Writes the readable payload of an order.
#[derive(Debug)]
struct Writer<'output> {
    /// Where the text goes.
    destination: Destination<'output>,
    /// Bytes written so far.
    written: usize,
}

impl Writer<'_> {
    /// Writes `bytes`.
    // reason: keeps 3-arm Destination dispatch (12-byte enum on Cortex-M33) out of 26 call sites
    // in `payload` (PR1).
    #[inline(never)]
    fn write(&mut self, bytes: &[u8]) -> Result<(), PayloadError> {
        let end = self.written.checked_add(bytes.len()).ok_or(PayloadError::MetadataMismatch)?;
        match &mut self.destination {
            Destination::Measure => {}
            Destination::Output(output) => {
                let room = output.get_mut(self.written..end).ok_or(PayloadError::OutputTooSmall)?;
                versioned_order::copy(bytes, room)?;
            }
            Destination::Hash(state) => state.update_public(bytes),
        }
        self.written = end;
        Ok(())
    }

    /// Writes `value` in decimal without leading zeros.
    // reason: keeps the 20-byte decimal buffer and shared formatter out of `payload`'s stack frame
    // on Cortex-M33 (PR1).
    #[inline(never)]
    fn decimal(&mut self, value: u64) -> Result<(), PayloadError> {
        let mut digits = [0_u8; MAX_DECIMAL_DIGITS];
        let mut used: usize = 0;
        let mut remaining = value;
        for slot in digits.iter_mut().rev() {
            let [low, ..] = (remaining % DECIMAL_BASE).to_le_bytes();
            *slot = b'0'.wrapping_add(low);
            used = used.saturating_add(1);
            remaining /= DECIMAL_BASE;
            if remaining == 0 {
                break;
            }
        }
        self.write(digits.get(MAX_DECIMAL_DIGITS.saturating_sub(used)..).unwrap_or(&[]))
    }

    /// Writes the SS58 address of `account` under `prefix`.
    // reason: keeps the 50-byte SS58 address buffer and shared formatter out of `payload`'s stack
    // frame on Cortex-M33 (PR1).
    #[inline(never)]
    fn account(
        &mut self,
        account: &[u8; versioned_order::ACCOUNT_BYTES],
        prefix: u16,
    ) -> Result<(), PayloadError> {
        let mut address = [0_u8; ss58::MAX_ADDRESS_BYTES];
        let Ok(len) = ss58::encode(account, prefix, &mut address) else {
            return Err(PayloadError::MetadataMismatch);
        };
        self.write(address.get(..len).unwrap_or(&[]))
    }

    /// Writes `bytes` in lowercase hexadecimal.
    // reason: keeps the 64-byte hex buffer out of `payload`'s stack frame on Cortex-M33 (PR2).
    #[inline(never)]
    fn hex(&mut self, bytes: &[u8; hash::BLAKE2_256_BYTES]) -> Result<(), PayloadError> {
        let mut text = [0_u8; 2 * hash::BLAKE2_256_BYTES];
        let (pairs, _) = text.as_chunks_mut::<2>();
        // reason: the text holds two digits for each byte.
        for (pair, byte) in pairs.iter_mut().zip(bytes) {
            let high = HEX_DIGITS.get(usize::from(byte >> NIBBLE_BITS)).copied().unwrap_or(b'0');
            let low = HEX_DIGITS.get(usize::from(byte & LOW_NIBBLE)).copied().unwrap_or(b'0');
            *pair = [high, low];
        }
        self.write(&text)
    }

    /// Writes the readable payload of `fields` with addresses under `prefix`.
    fn payload(&mut self, fields: &Fields<'_>, prefix: u16) -> Result<(), PayloadError> {
        self.write(versioned_order::BYTES_OPEN)?;
        self.write(b"TAO.com order ")?;
        self.write(if fields.has_linked_order.is_some() { b"v2: " } else { b"v1: " })?;
        self.write(match fields.order_type {
            OrderType::LimitBuy => b"Limit buy ",
            OrderType::TakeProfit => b"Take-profit ",
            OrderType::StopLoss => b"Stop-loss ",
        })?;
        match fields.amount {
            Amount::Fixed(amount) => self.decimal(amount)?,
            Amount::Linked { provider, share } => {
                self.decimal(u64::from(share))?;
                self.write(b" ppb of order 0x")?;
                self.hex(provider)?;
                self.write(b" output")?;
            }
        }
        self.write(b" on subnet ")?;
        self.decimal(u64::from(fields.netuid))?;
        self.write(match fields.order_type {
            OrderType::LimitBuy => b", limit price ",
            OrderType::TakeProfit | OrderType::StopLoss => b", trigger price ",
        })?;
        self.decimal(fields.limit_price)?;
        self.write(b", expiry ")?;
        self.decimal(fields.expiry)?;
        self.write(b", hotkey ")?;
        self.account(fields.hotkey, prefix)?;
        self.write(b", fee ")?;
        self.decimal(u64::from(fields.fee_rate))?;
        self.write(b" to ")?;
        self.account(fields.fee_recipient, prefix)?;
        self.write(b", relayer ")?;
        match fields.relayers {
            None => self.write(b"none")?,
            Some(relayers) => self.relayers(relayers, prefix)?,
        }
        self.write(b", max slippage ")?;
        match fields.max_slippage {
            None => self.write(b"none")?,
            Some(slippage) => self.decimal(u64::from(slippage))?,
        }
        self.write(b", chain ")?;
        self.decimal(fields.chain_id)?;
        self.write(b", partial fills ")?;
        self.write(if fields.partial_fills { b"true" } else { b"false" })?;
        self.write(b", signer ")?;
        self.account(fields.signer, prefix)?;
        if let Some(has_linked_order) = fields.has_linked_order {
            self.write(b", has-linked-order ")?;
            self.write(if has_linked_order { b"true" } else { b"false" })?;
        }
        self.write(versioned_order::BYTES_CLOSE)
    }

    /// Writes the relayers joined by `+`, or `[]` for none.
    fn relayers(&mut self, relayers: &[u8], prefix: u16) -> Result<(), PayloadError> {
        let (accounts, _) = relayers.as_chunks::<{ versioned_order::ACCOUNT_BYTES }>();
        let Some((first, rest)) = accounts.split_first() else { return self.write(b"[]") };
        self.account(first, prefix)?;
        for account in rest {
            self.write(b"+")?;
            self.account(account, prefix)?;
        }
        Ok(())
    }
}

/// Returns the bytes of the readable payload of `fields` with addresses under `prefix`.
pub(crate) fn byte_len(fields: &Fields<'_>, prefix: u16) -> Result<usize, PayloadError> {
    let mut writer = Writer { destination: Destination::Measure, written: 0 };
    writer.payload(fields, prefix)?;
    Ok(writer.written)
}

/// Writes the readable payload of `fields` to `output`, which is as long.
pub(crate) fn write(
    fields: &Fields<'_>,
    prefix: u16,
    output: &mut [u8],
) -> Result<(), PayloadError> {
    let mut writer = Writer { destination: Destination::Output(output), written: 0 };
    writer.payload(fields, prefix)
}

/// Feeds the readable payload of `fields` to `state`, returning how many bytes were hashed.
pub(crate) fn hash(
    fields: &Fields<'_>,
    prefix: u16,
    state: &mut Blake2b<{ hash::BLAKE2_256_BYTES }>,
) -> Result<usize, PayloadError> {
    let mut writer = Writer { destination: Destination::Hash(state), written: 0 };
    writer.payload(fields, prefix)?;
    Ok(writer.written)
}
