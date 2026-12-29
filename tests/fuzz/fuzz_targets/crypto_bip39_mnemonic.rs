//! BIP-39 mnemonics and word prefixes over any input: totality; decoded entropy becomes a
//! mnemonic that gives the same entropy back; and the words a prefix names are exactly the words
//! that start with it.

#![no_main]

use bittensor_crypto::bip39::{self, MAX_ENTROPY_BYTES, MAX_MNEMONIC_BYTES, WORD_COUNT};

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    if let Ok(range) = bip39::prefix_range(input) {
        for index in 0..WORD_COUNT {
            let word = bip39::word(index).expect("every index below the count names a word");
            assert_eq!((range.first..range.end).contains(&index), word.starts_with(input));
        }
    }
    let mut entropy = [0_u8; MAX_ENTROPY_BYTES];
    let Ok(length) = bip39::mnemonic_to_entropy(input, &mut entropy) else { return };
    let mut mnemonic = [0_u8; MAX_MNEMONIC_BYTES];
    let written = bip39::entropy_to_mnemonic(&entropy[..length], &mut mnemonic)
        .expect("decoded entropy has a valid length");
    let mut again = [0_u8; MAX_ENTROPY_BYTES];
    assert_eq!(bip39::mnemonic_to_entropy(&mnemonic[..written], &mut again), Ok(length));
    assert_eq!(again, entropy);
});
