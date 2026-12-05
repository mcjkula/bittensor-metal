//! The EVM transaction vectors: their keys, hashes and signatures as byte arrays, and each
//! transaction as an initialized `BittensorMetalEvm*Transaction`.

use vectors::evm;
use vectors::table::Row;

use crate::emit::{self, Emitter};
use crate::error::FixtureError;

/// Bytes of a 256-bit little-endian integer field.
const WORD_BYTES: usize = 32;

/// The byte fields of a transaction that a transaction holds as a slice.
const SLICE_FIELDS: [&str; 3] = ["data", "access_list_rlp", "authorization_list_rlp"];

/// The integer fields of a transaction, each a 256-bit little-endian word.
const WORD_FIELDS: [&str; 6] =
    ["nonce", "gas_limit", "value", "gas_price", "max_priority_fee_per_gas", "max_fee_per_gas"];

/// Defines every EVM transaction vector.
pub(crate) fn evm(output: &mut Emitter) -> Result<(), FixtureError> {
    for transaction in evm::TRANSACTION.rows() {
        one(&transaction, output)?;
    }
    Ok(())
}

/// Defines the transaction `transaction` and the arrays it points to.
fn one(transaction: &Row, output: &mut Emitter) -> Result<(), FixtureError> {
    let kind = emit::cell(transaction, "kind")?.as_str();
    let name = format!("evm_{kind}");
    for field in ["private_key", "signing_hash", "signed", "sender"] {
        output.field_fmt(format_args!("{name}_{field}"), transaction, field)?;
    }
    for field in SLICE_FIELDS {
        let value = emit::cell(transaction, field)?;
        if !value.as_str().is_empty() {
            output.hex_fmt(format_args!("{name}_{field}"), value)?;
        }
    }
    let mut signature = emit::decode(emit::cell(transaction, "r")?)?;
    signature.extend(emit::decode(emit::cell(transaction, "s")?)?);
    let recovery: u8 = emit::unsigned(transaction, "recovery_id")?;
    let parity: u8 = emit::unsigned(transaction, "y_parity")?;
    signature.push(recovery.checked_add(parity).ok_or(FixtureError::Overflow)?);
    output.bytes_fmt(format_args!("{name}_signature"), &signature)?;
    let type_name = match kind {
        "legacy" => "Legacy",
        "eip2930" => "Eip2930",
        "eip1559" => "Eip1559",
        "eip7702" => "Eip7702",
        _ => return Err(FixtureError::MissingItem),
    };
    let legacy_fee = matches!(kind, "legacy" | "eip2930");
    output
        .header(format_args!("extern const BittensorMetalEvm{type_name}Transaction {name};\n"))?;
    let chain_id: u64 = emit::unsigned(transaction, "chain_id")?;
    output.source(format_args!("const BittensorMetalEvm{type_name}Transaction {name} = {{\n.chain_id = UINT64_C({chain_id}),\n"))?;
    for field in WORD_FIELDS {
        let fee_of_other_kind = if field == "gas_price" {
            !legacy_fee
        } else {
            field.starts_with("max_") && legacy_fee
        };
        if fee_of_other_kind {
            continue;
        }
        let value: u64 = emit::unsigned(transaction, field)?;
        let mut word = [0_u8; WORD_BYTES];
        let low = word.first_chunk_mut::<{ size_of::<u64>() }>().ok_or(FixtureError::Overflow)?;
        *low = value.to_le_bytes();
        output.source(format_args!(".{field}_le = {{.bytes = "))?;
        output.initializer(&word)?;
        output.source_text("},\n");
    }
    let to = emit::decode(emit::cell(transaction, "to")?)?;
    let present = u8::from(!to.is_empty());
    output.source(format_args!(".to = {{.present = {present}, .value = {{.bytes = "))?;
    output.initializer(if to.is_empty() { &[0] } else { &to })?;
    output.source_text("}},\n");
    for field in SLICE_FIELDS {
        let absent = match field {
            "access_list_rlp" => kind == "legacy",
            "authorization_list_rlp" => kind != "eip7702",
            _ => false,
        };
        if absent {
            continue;
        }
        if emit::cell(transaction, field)?.as_str().is_empty() {
            output.source(format_args!(".{field} = {{NULL, 0}},\n"))?;
        } else {
            output
                .source(format_args!(".{field} = {{{name}_{field}, sizeof({name}_{field})}},\n"))?;
        }
    }
    output.source_text("};\n");
    Ok(())
}
