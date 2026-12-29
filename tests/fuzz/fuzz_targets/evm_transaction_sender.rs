//! Signed EVM transactions over any input: totality of sender recovery.

#![no_main]

use bittensor_evm::transaction::sender;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let _: Result<_, _> = sender::recover(input);
});
