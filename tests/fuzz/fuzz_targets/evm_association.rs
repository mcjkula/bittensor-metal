//! EVM key associations over any hotkey, block number and signature: totality of the recovery of
//! the address.
//!
//! The input is the 32-byte hotkey, the block number and the 65-byte signature.

#![no_main]

use bittensor_evm::association;
use fuzz::Input;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let hotkey = input.array::<32>();
    let block_number = input.value();
    let signature = input.array::<65>();
    let _: Result<_, _> = association::recover(&hotkey, block_number, &signature);
});
