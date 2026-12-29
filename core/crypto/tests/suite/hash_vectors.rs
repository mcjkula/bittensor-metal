//! Hash known-answer test vectors.

use core::array;

use bittensor_crypto::hash;
use bittensor_crypto::hash::blake3::{self, Blake3};
use bittensor_crypto::hash::hmac::{BlockHash, Hmac, HmacSha256, HmacSha512};
use bittensor_crypto::hash::keccak::{self, Keccak256, Shake128, Shake256};
use bittensor_crypto::hash::sha2::{self, Sha512};
use bittensor_crypto::hash::xxhash::{self, XxHash64};

use crate::hex;

/// A message whose length is one byte either side of the Keccak-256 rate, with its digests.
struct RateVector {
    /// The message, as hex.
    input: &'static str,
    /// Its Keccak-256 digest, from OpenSSL 3.
    keccak_256: &'static str,
    /// Its SHA3-256 digest, from the XKCP short-message KAT.
    sha3_256: &'static str,
}

/// The input of the BLAKE3 and Keccak tests: byte `i` is `i` modulo 256.
fn counting<const N: usize>() -> [u8; N] {
    array::from_fn(|index| index.to_le_bytes()[0])
}

#[test]
fn fragmented_blake3_matches_one_shot_chunk_boundaries() {
    let input: [u8; 2050] = counting();
    let mut expected = [0; blake3::DIGEST_BYTES];
    hash::blake3(&input, &mut expected);
    let mut state = Blake3::EMPTY;
    for part in
        [&input[..1], &input[1..1024], &input[1024..1025], &input[1025..2048], &input[2048..]]
    {
        state.update(part);
    }
    let mut digest = [0; blake3::DIGEST_BYTES];
    state.finalize(&mut digest);
    assert_eq!(digest, expected);
    hash::blake3(&[], &mut expected);
    let mut empty = Blake3::EMPTY;
    empty.finalize(&mut digest);
    assert_eq!(digest, expected);
}

#[test]
fn shake_readers_stream_independently_of_the_absorbing_state() {
    let input: [u8; 2 * keccak::RATE_SHAKE128 + 3] = counting();
    let mut whole = [0; 3 * keccak::RATE_SHAKE128 + 7];
    let mut xof = Shake128::EMPTY;
    xof.update(&input);
    xof.reader().squeeze(&mut whole);
    let mut state = Shake128::EMPTY;
    state.update(&input[..keccak::RATE_SHAKE128 - 1]);
    state.update(&input[keccak::RATE_SHAKE128 - 1..]);
    let mut reader = state.reader();
    state = Shake128::EMPTY;
    state.update(b"independent absorbing state");
    let mut pieces = [0; 3 * keccak::RATE_SHAKE128 + 7];
    let (first, rest) = pieces.split_at_mut_checked(1).expect("the split is inside");
    let (second, third) =
        rest.split_at_mut_checked(keccak::RATE_SHAKE128).expect("the split is inside");
    reader.squeeze(first);
    reader.squeeze(second);
    reader.squeeze(third);
    assert_eq!(pieces, whole);

    let mut shake256 = Shake256::EMPTY;
    shake256.update(b"");
    let mut output = [0; 32];
    shake256.reader().squeeze(&mut output);
    assert_eq!(
        output,
        hex::array("46b9dd2b0ba88d13233b3feb743eeb243fcd52ea62b81b82b50c27646ed5762f")
    );
}

#[test]
fn hmac_streams_match_one_shot_tags_for_short_and_long_keys() {
    let key = [0xAA; sha2::SHA512_BLOCK_BYTES + 1];
    let input = [0x37; sha2::SHA512_DIGEST_BYTES + 3];
    for key_len in [20, sha2::SHA256_BLOCK_BYTES + 1, key.len()] {
        let mut expected = [0; sha2::SHA512_DIGEST_BYTES];
        HmacSha512::mac(&input, &key[..key_len], &mut expected);
        let mut actual = [0; sha2::SHA512_DIGEST_BYTES];
        HmacSha512::with_key(&key[..key_len], |state| stream(&input, state, &mut actual));
        assert_eq!(actual, expected);

        let mut expected_256 = [0; sha2::SHA256_DIGEST_BYTES];
        HmacSha256::mac(&input, &key[..key_len], &mut expected_256);
        let mut actual_256 = [0; sha2::SHA256_DIGEST_BYTES];
        HmacSha256::with_key(&key[..key_len], |state| stream(&input, state, &mut actual_256));
        assert_eq!(actual_256, expected_256);
    }
}

#[test]
fn sha512_and_hmac_sha512_vectors() {
    let mut digest = [0; sha2::SHA512_DIGEST_BYTES];
    Sha512::hash(b"", &mut digest);
    assert_eq!(
        digest,
        hex::array(
            "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce\
             47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e"
        )
    );
    Sha512::hash(b"abc", &mut digest);
    assert_eq!(
        digest,
        hex::array(
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a\
             2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        )
    );
    HmacSha512::mac(b"Hi There", &[0x0B; 20], &mut digest);
    assert_eq!(
        digest,
        hex::array(
            "87aa7cdea5ef619d4ff0b4241a1d6cb02379f4e2ce4ec2787ad0b30545e17cde\
             daa833b7d6b8a702038b274eaea3f4e4be9d914eeb61f1702e696c203a126854"
        )
    );
    HmacSha512::mac(
        b"Test Using Larger Than Block-Size Key - Hash Key First",
        &[0xAA; 131],
        &mut digest,
    );
    assert_eq!(
        digest,
        hex::array(
            "80b24263c7c1a3ebb71493c1dd7be8b49b46d1f41b4aeec1121b013783f8f352\
             6b56d037e05f2598bd0fd2215d6a1e5295e64f73f63f0aec8b915a985d786598"
        )
    );
}

#[test]
fn sha512_streaming_and_padding_vectors() {
    let message: &[u8] = b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmn\
                           hijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu";
    let mut state = Sha512::EMPTY;
    state.update(&message[..1]);
    state.update(&message[1..111]);
    state.update(&message[111..]);
    let mut digest = [0; sha2::SHA512_DIGEST_BYTES];
    state.finalize(&mut digest);
    assert_eq!(
        digest,
        hex::array(
            "8e959b75dae313da8cf4f72814fc143f8f7779c6eb9f7fa17299aeadb6889018\
             501d289e4900f7e4331b99dec4b5433ac7d329eeb6dd26545e96e55b874be909"
        )
    );
    let mut million = Sha512::EMPTY;
    let chunk = [b'a'; 1000];
    for _ in 0_u32..1000 {
        million.update(&chunk);
    }
    million.finalize(&mut digest);
    assert_eq!(
        digest,
        hex::array(
            "e718483d0ce769644e2e42c7bc15b4638e1f98b13b2044285632a803afa973eb\
             de0ff244877ea60a4cb0432ce577c31beb009c5c2c49aa2e4eadb217ad8cc09b"
        )
    );
}

#[test]
fn keccak_256_transfer_selector_prefix() {
    let mut digest = [0; keccak::DIGEST_256_BYTES];
    hash::keccak_256(b"transfer(address,uint256)", &mut digest);
    assert_eq!(digest[..4], [0xA9, 0x05, 0x9C, 0xBB]);
}

#[test]
fn keccak_256_segmented_input_is_byte_identical() {
    let input: [u8; 300] = counting();
    let mut state = Keccak256::EMPTY;
    for part in [&input[..1], &input[1..136], &[], &input[136..272], &input[272..]] {
        state.update(part);
    }
    let mut digest = [0; keccak::DIGEST_256_BYTES];
    state.finalize(&mut digest);
    let mut expected = [0; keccak::DIGEST_256_BYTES];
    hash::keccak_256(&input, &mut expected);
    assert_eq!(digest, expected);
}

#[test]
fn xxhash64_streaming_preserves_fragmented_bytes() {
    let input: [u8; 257] = array::from_fn(|index| index.wrapping_mul(131).to_le_bytes()[0]);
    for seed in 0..4 {
        let mut state = XxHash64::with_seed(seed);
        let mut start = 0;
        for end in [31, 32, 33, 64, 127, 128, 129, input.len()] {
            state.update(&input[start..end]);
            start = end;
        }
        assert_eq!(state.finish(), xxhash::digest(seed, &input));
    }
}

#[test]
fn keccak_rate_boundaries_match_xkcp_and_openssl_vectors() {
    let rows = [
        RateVector {
            input: "b771d5cef5d1a41a93d15643d7181d2a2ef0a8e84d91812f20ed21f147bef732bf3a60ef4067c37\
                    34b85bc8cd471780f10dc9e8291b58339a677b960218f71e793f2797aea349406512829065d37bb5\
                    5ea796fa4f56fd8896b49b2cd19b43215ad967c712b24e5032d065232e02c127409d2ed4146b9d75\
                    d763d52db98d949d3b0fed6a8052fbb",
            keccak_256: "bd6f5492582a7c1b116304de28314df9fffe95b0da11af52fe9440a717a34859",
            sha3_256: "a19eee92bb2097b64e823d597798aa18be9b7c736b8059abfd6779ac35ac81b5",
        },
        RateVector {
            input: "04410e31082a47584b406f051398a6abe74e4da59bb6f85e6b49e8a1f7f2ca00dfba5462c2cd2bf\
                    de8b64fb21d70c083f11318b56a52d03b81cac5eec29eb31bd0078b6156786da3d6d8c33098c5c47\
                    bb67ac64db14165af65b44544d806dde5f487d5373c7f9792c299e9686b7e5821e7c8e2458315b99\
                    6b5677d926dac57b3f22da873c601016a0d",
            keccak_256: "a95d50b50b4545f0947441df74a1e9d74622eb3baa49c1bbfc3a0cce6619c1aa",
            sha3_256: "d52432cf3b6b4b949aa848e058dcd62d735e0177279222e7ac0af8504762faa0",
        },
    ];
    for row in rows {
        let input = hex::bytes(row.input);
        let mut digest = [0; keccak::DIGEST_256_BYTES];
        hash::keccak_256(&input, &mut digest);
        assert_eq!(digest, hex::array(row.keccak_256));
        hash::sha3_256(&input, &mut digest);
        assert_eq!(digest, hex::array(row.sha3_256));
    }
}

/// Absorbs `input` in two parts, split after its third byte, and writes the tag.
fn stream<H: BlockHash>(input: &[u8], state: &mut Hmac<H>, output: &mut H::Digest) {
    let (head, tail) = input.split_at_checked(3).unwrap_or((input, &[]));
    state.update(head);
    state.update(tail);
    state.finalize(output);
}
