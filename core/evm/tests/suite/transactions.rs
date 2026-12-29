//! Transaction vectors not held in a table: wire hashes of fixed
//! transactions, failures that leave the output alone, malformed signed encodings, and the
//! legacy EIP-155 chain domain at the edges of a `u64`.

use bittensor_crypto::secp256k1::PrivateKey;
use bittensor_evm::rlp::DecodeError;
use bittensor_evm::transaction::item::{AccessListError, AuthorizationListError};
use bittensor_evm::transaction::sender::{self, RecoverSenderError};
use bittensor_evm::transaction::{
    self, Eip1559, Eip2930, Eip7702, HashError, Legacy, SignError, SignedEncodeError, Transaction,
};

use crate::support;

/// The byte a test fills its buffers with, to see which bytes a call writes.
const MARKER: u8 = 0xA5;

/// The address of the private key 1.
const KEY_ONE_ADDRESS: &str = "7e5f4552091a69125d5dfcb7b8c2659029395bdf";

/// A legacy transaction at an edge of the EIP-155 chain domain, signed with the private key 1.
struct ChainRow {
    /// The chain id.
    chain_id: u64,
    /// The nonce.
    nonce: u128,
    /// The EIP-155 signing hash, as hex.
    signing_hash: &'static str,
    /// The signature: r, s and the recovery id, as hex.
    signature: &'static str,
    /// The signed encoding, as hex.
    signed: &'static str,
    /// The sender, as hex.
    sender: &'static str,
    /// The signed encoding with a v of one leading zero byte, as hex.
    nonminimal: &'static str,
}

/// The chain ids either side of each power of two a `v` crosses, up to `u64::MAX`.
const CHAIN_ROWS: [ChainRow; 14] = [
    ChainRow {
        chain_id: 46,
        nonce: 0,
        signing_hash: "a79ef857a58468dc250ee1d689b0520bef18df7fcbd141d1a97709af81bd7cac",
        signature: "868d2c478f1c850933bb731201f8633a671134e0697f8a0d05b317a6bef9c4174586697473767c67101008ffd361a1d6a17f5d86e4f2ecc473ff5ad0b3de612001",
        signed: "f860800182520894111111111111111111111111111111111111111180808180a0868d2c478f1c850933bb731201f8633a671134e0697f8a0d05b317a6bef9c417a04586697473767c67101008ffd361a1d6a17f5d86e4f2ecc473ff5ad0b3de6120",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f86180018252089411111111111111111111111111111111111111118080820080a0868d2c478f1c850933bb731201f8633a671134e0697f8a0d05b317a6bef9c417a04586697473767c67101008ffd361a1d6a17f5d86e4f2ecc473ff5ad0b3de6120",
    },
    ChainRow {
        chain_id: 46,
        nonce: 3,
        signing_hash: "c1079c6fa344f0811941eced610b0ff630ff1b561313118daff40e68bec982cb",
        signature: "e441187dea266e9e720c78110b5edd642c51de187c12b9923225474a443164483521e201fd1c84ae8174db456154dbfde79bed807006883e205d5e0d408aa95600",
        signed: "f85f030182520894111111111111111111111111111111111111111180807fa0e441187dea266e9e720c78110b5edd642c51de187c12b9923225474a44316448a03521e201fd1c84ae8174db456154dbfde79bed807006883e205d5e0d408aa956",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f8610301825208941111111111111111111111111111111111111111808082007fa0e441187dea266e9e720c78110b5edd642c51de187c12b9923225474a44316448a03521e201fd1c84ae8174db456154dbfde79bed807006883e205d5e0d408aa956",
    },
    ChainRow {
        chain_id: 9_223_372_036_854_775_789,
        nonce: 0,
        signing_hash: "002a763994f178cb4ddb05746bb4901b5bce10e60db36ef12d3fe9f3c1282e04",
        signature: "2d66c986a1aa81ca530863453f51e7f01de6df9e0cead05958f156d7de2b7e015bbee8767eb4c97ecb9c28dfdb5f0b5c734764cd448b320ceda16350f01628c500",
        signed: "f8678001825208941111111111111111111111111111111111111111808088fffffffffffffffda02d66c986a1aa81ca530863453f51e7f01de6df9e0cead05958f156d7de2b7e01a05bbee8767eb4c97ecb9c28dfdb5f0b5c734764cd448b320ceda16350f01628c5",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f868800182520894111111111111111111111111111111111111111180808900fffffffffffffffda02d66c986a1aa81ca530863453f51e7f01de6df9e0cead05958f156d7de2b7e01a05bbee8767eb4c97ecb9c28dfdb5f0b5c734764cd448b320ceda16350f01628c5",
    },
    ChainRow {
        chain_id: 9_223_372_036_854_775_789,
        nonce: 5,
        signing_hash: "25c36ecc88feca291aeadc979a3665a5a7404be21487d95430bd7afae125ad8a",
        signature: "2296121b183de1f83694e316dfe4b6914d611beb25cfb15ff097a2456c1af42c7fe9ba8303cb76797171949db4a77882aa9b186f1de0063deaf2bb882fb48c0601",
        signed: "f8670501825208941111111111111111111111111111111111111111808088fffffffffffffffea02296121b183de1f83694e316dfe4b6914d611beb25cfb15ff097a2456c1af42ca07fe9ba8303cb76797171949db4a77882aa9b186f1de0063deaf2bb882fb48c06",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f868050182520894111111111111111111111111111111111111111180808900fffffffffffffffea02296121b183de1f83694e316dfe4b6914d611beb25cfb15ff097a2456c1af42ca07fe9ba8303cb76797171949db4a77882aa9b186f1de0063deaf2bb882fb48c06",
    },
    ChainRow {
        chain_id: 9_223_372_036_854_775_790,
        nonce: 0,
        signing_hash: "c823ed22e848e2cfc45e590bc3d66cb729d415312ad31ed1d049bc797d5407b0",
        signature: "500dbaab15dbee6f90b72268514b2497b3fdb2a6ea3c2c5ffab03dc1cbfe35a65bf66dc22fed5abba9b2ad4718f9d19f3dd447878461e39e7dbb2c1fdc3be23101",
        signed: "f8688001825208941111111111111111111111111111111111111111808089010000000000000000a0500dbaab15dbee6f90b72268514b2497b3fdb2a6ea3c2c5ffab03dc1cbfe35a6a05bf66dc22fed5abba9b2ad4718f9d19f3dd447878461e39e7dbb2c1fdc3be231",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f869800182520894111111111111111111111111111111111111111180808a00010000000000000000a0500dbaab15dbee6f90b72268514b2497b3fdb2a6ea3c2c5ffab03dc1cbfe35a6a05bf66dc22fed5abba9b2ad4718f9d19f3dd447878461e39e7dbb2c1fdc3be231",
    },
    ChainRow {
        chain_id: 9_223_372_036_854_775_790,
        nonce: 1,
        signing_hash: "1de5813a2694be99a87a5a1c550fef8ac8dc59b82033e65d6c4fe144e3606380",
        signature: "4b78b39abc302e8dd742587582a1786bb1f5e377141e1c24b2c5e796247d729e500620fa9931099c135f65e673c48b0cf777fa769667c67d1c92ff0409795ff800",
        signed: "f8670101825208941111111111111111111111111111111111111111808088ffffffffffffffffa04b78b39abc302e8dd742587582a1786bb1f5e377141e1c24b2c5e796247d729ea0500620fa9931099c135f65e673c48b0cf777fa769667c67d1c92ff0409795ff8",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f868010182520894111111111111111111111111111111111111111180808900ffffffffffffffffa04b78b39abc302e8dd742587582a1786bb1f5e377141e1c24b2c5e796247d729ea0500620fa9931099c135f65e673c48b0cf777fa769667c67d1c92ff0409795ff8",
    },
    ChainRow {
        chain_id: 9_223_372_036_854_775_791,
        nonce: 0,
        signing_hash: "3036364f519e8f349d863c927621989b0fa6614a8ff32991cf816fddbfd20cde",
        signature: "ba381d19c06bc473b9c3c0cf0951c93776e7143995ea6e9439825330c1981de712f95673fcb8b5a827b858cbd4e4c49b61cf1ebb0a999f43ab48abee59be1d0800",
        signed: "f8688001825208941111111111111111111111111111111111111111808089010000000000000001a0ba381d19c06bc473b9c3c0cf0951c93776e7143995ea6e9439825330c1981de7a012f95673fcb8b5a827b858cbd4e4c49b61cf1ebb0a999f43ab48abee59be1d08",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f869800182520894111111111111111111111111111111111111111180808a00010000000000000001a0ba381d19c06bc473b9c3c0cf0951c93776e7143995ea6e9439825330c1981de7a012f95673fcb8b5a827b858cbd4e4c49b61cf1ebb0a999f43ab48abee59be1d08",
    },
    ChainRow {
        chain_id: 9_223_372_036_854_775_791,
        nonce: 2,
        signing_hash: "b7388e9b538bb97899eec52644e46058a36c6f506ec62216aa06c0e25edbff49",
        signature: "9070bad518e9c898102f6ed72759139ddb4fd8cc15df351778ef32abab67fa7c32f9fd313d125a2b0934921c8f94f3800eea858610b7e78c93c52028f2b787ff01",
        signed: "f8680201825208941111111111111111111111111111111111111111808089010000000000000002a09070bad518e9c898102f6ed72759139ddb4fd8cc15df351778ef32abab67fa7ca032f9fd313d125a2b0934921c8f94f3800eea858610b7e78c93c52028f2b787ff",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f869020182520894111111111111111111111111111111111111111180808a00010000000000000002a09070bad518e9c898102f6ed72759139ddb4fd8cc15df351778ef32abab67fa7ca032f9fd313d125a2b0934921c8f94f3800eea858610b7e78c93c52028f2b787ff",
    },
    ChainRow {
        chain_id: 18_446_744_073_709_551_597,
        nonce: 0,
        signing_hash: "e36f91c8891b19f1658a56a3f9a1dcf71f319b92fb0b8f06eb7cedf93042af03",
        signature: "db71d7d29f74b626822964ba0c1bcb2addff2010c78e90f1460b8559775d1fca2792922eaf6dc3ec30fc929dde97f9a9e5dc0cabb5dfc8f0b9b71a3140b4f2f501",
        signed: "f868800182520894111111111111111111111111111111111111111180808901fffffffffffffffea0db71d7d29f74b626822964ba0c1bcb2addff2010c78e90f1460b8559775d1fcaa02792922eaf6dc3ec30fc929dde97f9a9e5dc0cabb5dfc8f0b9b71a3140b4f2f5",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f869800182520894111111111111111111111111111111111111111180808a0001fffffffffffffffea0db71d7d29f74b626822964ba0c1bcb2addff2010c78e90f1460b8559775d1fcaa02792922eaf6dc3ec30fc929dde97f9a9e5dc0cabb5dfc8f0b9b71a3140b4f2f5",
    },
    ChainRow {
        chain_id: 18_446_744_073_709_551_597,
        nonce: 3,
        signing_hash: "10a57f25efbd3cc582a7d20005d1f565137e6f6e3b6f08ef9c6ef1275f04c555",
        signature: "adb30f44b768a3aab6f55bb4acb62178a201bce2a79275ea49149ec01632a3c8196cbe3d2346fedceb8b07a60588343af2b5bed3c0f8d55b53d55a5e1817c56100",
        signed: "f868030182520894111111111111111111111111111111111111111180808901fffffffffffffffda0adb30f44b768a3aab6f55bb4acb62178a201bce2a79275ea49149ec01632a3c8a0196cbe3d2346fedceb8b07a60588343af2b5bed3c0f8d55b53d55a5e1817c561",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f869030182520894111111111111111111111111111111111111111180808a0001fffffffffffffffda0adb30f44b768a3aab6f55bb4acb62178a201bce2a79275ea49149ec01632a3c8a0196cbe3d2346fedceb8b07a60588343af2b5bed3c0f8d55b53d55a5e1817c561",
    },
    ChainRow {
        chain_id: 18_446_744_073_709_551_598,
        nonce: 0,
        signing_hash: "4b620f6dcbe597a56b01455bf102e27f6e2f86180cb3025f72b059b5eb673339",
        signature: "ff19c82c176fb96351156315e929aeea3bcee678554a306daca24ea67cc3b3610bf8411a6e283f359c3e6fba7c7488c5c904bfbc9173f3122f40cf307e8697d101",
        signed: "f8688001825208941111111111111111111111111111111111111111808089020000000000000000a0ff19c82c176fb96351156315e929aeea3bcee678554a306daca24ea67cc3b361a00bf8411a6e283f359c3e6fba7c7488c5c904bfbc9173f3122f40cf307e8697d1",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f869800182520894111111111111111111111111111111111111111180808a00020000000000000000a0ff19c82c176fb96351156315e929aeea3bcee678554a306daca24ea67cc3b361a00bf8411a6e283f359c3e6fba7c7488c5c904bfbc9173f3122f40cf307e8697d1",
    },
    ChainRow {
        chain_id: 18_446_744_073_709_551_598,
        nonce: 2,
        signing_hash: "cbb6c169d85faee45257d5f5a725f62da77d446bb5a68757299a94380ee11c64",
        signature: "802185792ba65ad1139bf4c855698dda534b6376481020a0e1b7e418cb541fd31a53987585e6742e053e20e8febb50cdf7619bdb4857ee0cd689a3fa4c16b53b00",
        signed: "f868020182520894111111111111111111111111111111111111111180808901ffffffffffffffffa0802185792ba65ad1139bf4c855698dda534b6376481020a0e1b7e418cb541fd3a01a53987585e6742e053e20e8febb50cdf7619bdb4857ee0cd689a3fa4c16b53b",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f869020182520894111111111111111111111111111111111111111180808a0001ffffffffffffffffa0802185792ba65ad1139bf4c855698dda534b6376481020a0e1b7e418cb541fd3a01a53987585e6742e053e20e8febb50cdf7619bdb4857ee0cd689a3fa4c16b53b",
    },
    ChainRow {
        chain_id: 18_446_744_073_709_551_615,
        nonce: 0,
        signing_hash: "a10cff4a356e8bd6c085f2d46eda956a882b3e6da59e564868071adf16677908",
        signature: "1cdbb4dbb6e8328368fb0cb20a1e5882eef30648faf157ff2de5ea5695144523403337d1d8743c04bd0f8fd6a969a9318289241c5832f6b0f8db334fa347829001",
        signed: "f8688001825208941111111111111111111111111111111111111111808089020000000000000022a01cdbb4dbb6e8328368fb0cb20a1e5882eef30648faf157ff2de5ea5695144523a0403337d1d8743c04bd0f8fd6a969a9318289241c5832f6b0f8db334fa3478290",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f869800182520894111111111111111111111111111111111111111180808a00020000000000000022a01cdbb4dbb6e8328368fb0cb20a1e5882eef30648faf157ff2de5ea5695144523a0403337d1d8743c04bd0f8fd6a969a9318289241c5832f6b0f8db334fa3478290",
    },
    ChainRow {
        chain_id: 18_446_744_073_709_551_615,
        nonce: 1,
        signing_hash: "0e38654d3e65ba0c88c8600dc59dac2fdcd5f245c3622345de10e7ba062ff6d2",
        signature: "bcf809cb9b22f2946dc07d2e480dc5f547342021e4e2a8c745d4c35d8655cc1a5ce3b50aa72fa0fc502723df738a6f3837a603a4f0e39e76b80338a09e1c97ae00",
        signed: "f8680101825208941111111111111111111111111111111111111111808089020000000000000021a0bcf809cb9b22f2946dc07d2e480dc5f547342021e4e2a8c745d4c35d8655cc1aa05ce3b50aa72fa0fc502723df738a6f3837a603a4f0e39e76b80338a09e1c97ae",
        sender: "7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        nonminimal: "f869010182520894111111111111111111111111111111111111111180808a00020000000000000021a0bcf809cb9b22f2946dc07d2e480dc5f547342021e4e2a8c745d4c35d8655cc1aa05ce3b50aa72fa0fc502723df738a6f3837a603a4f0e39e76b80338a09e1c97ae",
    },
];

/// The private key 1.
fn key_one() -> PrivateKey {
    let mut key = PrivateKey::ZERO;
    key.fill(&support::hex::<32>(
        "0000000000000000000000000000000000000000000000000000000000000001",
    ));
    key
}

/// A legacy transfer of nothing to the zero address with call data `data`.
fn legacy(data: &[u8]) -> Transaction<'_> {
    Transaction::Legacy(Legacy {
        chain_id: 1,
        nonce_le: support::quantity(0),
        gas_price_le: support::quantity(1),
        gas_limit_le: support::quantity(21_000),
        to: Some([0; 20]),
        value_le: support::quantity(0),
        data,
    })
}

/// An EIP-1559 transfer of nothing to the zero address with the access list `access_list_rlp`.
fn eip1559(access_list_rlp: &[u8]) -> Transaction<'_> {
    Transaction::Eip1559(Eip1559 {
        chain_id: 1,
        nonce_le: support::quantity(0),
        max_priority_fee_per_gas_le: support::quantity(1),
        max_fee_per_gas_le: support::quantity(2),
        gas_limit_le: support::quantity(21_000),
        to: Some([0; 20]),
        value_le: support::quantity(0),
        data: &[],
        access_list_rlp,
    })
}

/// An EIP-7702 transfer of nothing to the zero address with the authorization list
/// `authorization_list_rlp`.
fn eip7702(authorization_list_rlp: &[u8]) -> Transaction<'_> {
    Transaction::Eip7702(Eip7702 {
        chain_id: 1,
        nonce_le: support::quantity(0),
        max_priority_fee_per_gas_le: support::quantity(1),
        max_fee_per_gas_le: support::quantity(2),
        gas_limit_le: support::quantity(21_000),
        to: Some([0; 20]),
        value_le: support::quantity(0),
        data: &[],
        access_list_rlp: &[0xC0],
        authorization_list_rlp,
    })
}

#[test]
fn sizing_reads_no_private_key() {
    let transaction = Transaction::Legacy(Legacy {
        chain_id: 1,
        nonce_le: support::quantity(0),
        gas_price_le: support::quantity(1),
        gas_limit_le: support::quantity(0x5208),
        to: None,
        value_le: support::quantity(0),
        data: &[],
    });
    let Err(SignError::OutputTooSmall { required }) =
        transaction::sign(&transaction, &PrivateKey::ZERO, &mut [])
    else {
        panic!("an empty output asks for the bound")
    };
    assert_ne!(required, 0);
}

#[test]
fn eip2930_and_eip7702_hash_and_sign_for_the_key() {
    let eip2930 = Transaction::Eip2930(Eip2930 {
        chain_id: 1,
        nonce_le: support::quantity(0),
        gas_price_le: support::quantity(1),
        gas_limit_le: support::quantity(21_000),
        to: Some([0; 20]),
        value_le: support::quantity(0),
        data: &[],
        access_list_rlp: &[0xC0],
    });
    assert_eq!(
        transaction::signing_hash(&eip2930),
        Ok(support::hex("f53e45cff49e0636ce0ce4d3c18ba11ea2ea4c325348a996ea3971311cc7877c"))
    );
    let authorization: [u8; 28] =
        support::hex("dbda0194000000000000000000000000000000000000000080800101");
    let typed = eip7702(&authorization);
    assert_eq!(
        transaction::signing_hash(&typed),
        Ok(support::hex("303083a1e2bc31555a9da83a5511c93d1121897c376c5360b78bc7141ff2cbb7"))
    );
    let mut output = [0_u8; 256];
    let key = key_one();
    let eip2930_len = transaction::sign(&eip2930, &key, &mut output).unwrap();
    assert_eq!(output[0], 0x01);
    assert_eq!(sender::recover(&output[..eip2930_len]), Ok(support::hex(KEY_ONE_ADDRESS)));
    let eip7702_len = transaction::sign(&typed, &key, &mut output).unwrap();
    assert_eq!(output[0], 0x04);
    assert_eq!(sender::recover(&output[..eip7702_len]), Ok(support::hex(KEY_ONE_ADDRESS)));
}

#[test]
fn signing_failures_leave_the_output_alone() {
    let transaction = legacy(b"atomic");
    let key = key_one();
    let mut full = [0_u8; 256];
    let complete_len = transaction::sign(&transaction, &key, &mut full).unwrap();
    let mut output = [MARKER; 256];
    assert_eq!(
        transaction::sign(&transaction, &PrivateKey::ZERO, &mut output),
        Err(SignError::InvalidPrivateKey)
    );
    assert_eq!(output, [MARKER; 256]);
    assert_eq!(
        transaction::sign(&transaction, &key, &mut output[..complete_len - 1]),
        Err(SignError::OutputTooSmall { required: complete_len })
    );
    assert_eq!(output, [MARKER; 256]);
    let malformed_access_list = eip1559(&[0xC1, 0x80]);
    assert_eq!(
        transaction::sign(&malformed_access_list, &key, &mut output),
        Err(SignError::InvalidTransaction(HashError::InvalidAccessList(
            AccessListError::InvalidAccessList
        )))
    );
    assert_eq!(output, [MARKER; 256]);
    let empty_authorizations = eip7702(&[0xC0]);
    let rejected =
        HashError::InvalidAuthorizationList(AuthorizationListError::InvalidAuthorizationList);
    assert_eq!(
        transaction::sign(&empty_authorizations, &key, &mut output),
        Err(SignError::InvalidTransaction(rejected))
    );
    assert_eq!(output, [MARKER; 256]);
    assert_eq!(transaction::signing_hash(&empty_authorizations), Err(rejected));
    let mut signature = [0_u8; 65];
    signature[31] = 1;
    signature[63] = 1;
    assert_eq!(
        transaction::signed_encode(&empty_authorizations, &signature, &mut output),
        Err(SignedEncodeError::InvalidTransaction(rejected))
    );
    assert_eq!(output, [MARKER; 256]);
}

#[test]
fn signing_leaves_the_input_alone() {
    let data = *b"12345678";
    let transaction = legacy(&data);
    let mut output = [0_u8; 256];
    let _: usize = transaction::sign(&transaction, &key_one(), &mut output).unwrap();
    assert_eq!(&data, b"12345678");
}

#[test]
fn sender_recovery_rejects_malformed_input() {
    assert_eq!(sender::recover(&[]), Err(RecoverSenderError::MalformedTransaction));
    assert_eq!(
        sender::recover(&[0x01]),
        Err(RecoverSenderError::MalformedRlp(DecodeError::Malformed))
    );
    assert_eq!(sender::recover(&[0x02, 0xC0]), Err(RecoverSenderError::MalformedTransaction));
    assert_eq!(sender::recover(&[0x03]), Err(RecoverSenderError::UnsupportedTransactionType));
}

#[test]
fn sender_recovery_rejects_a_nonminimal_integer() {
    let signed = support::hex_bytes(concat!(
        "f86e8200018504a817c800825208943535353535353535353535353535353535353535880de0b6b3a7640000",
        "8026a0f3d5a3890fbcbd1f1f7c9affab932af4062e4f03e3ac8cea31ed36f705390da6a03cef06a6742d436a",
        "0c36ac89ca98197d44e122925ce59947d398172d97ce41cb"
    ));
    assert_eq!(sender::recover(&signed), Err(RecoverSenderError::MalformedTransaction));
}

#[test]
fn legacy_chain_ids_cover_the_whole_u64_domain() {
    let key = key_one();
    for row in &CHAIN_ROWS {
        let transaction = Transaction::Legacy(Legacy {
            chain_id: row.chain_id,
            nonce_le: support::quantity(row.nonce),
            gas_price_le: support::quantity(1),
            gas_limit_le: support::quantity(21_000),
            to: Some([0x11; 20]),
            value_le: support::quantity(0),
            data: &[],
        });
        assert_eq!(transaction::signing_hash(&transaction), Ok(support::hex(row.signing_hash)));
        let signature: [u8; 65] = support::hex(row.signature);
        let expected = support::hex_bytes(row.signed);
        assert_eq!(sender::recover(&expected), Ok(support::hex(row.sender)));
        let Err(SignError::OutputTooSmall { required: bound }) =
            transaction::sign(&transaction, &PrivateKey::ZERO, &mut [])
        else {
            panic!("an empty output asks for the bound")
        };
        assert!(bound >= expected.len());
        assert_eq!(
            transaction::signed_encode(&transaction, &signature, &mut []),
            Err(SignedEncodeError::OutputTooSmall { required: expected.len() })
        );
        let mut output = vec![0_u8; expected.len()];
        assert_eq!(transaction::sign(&transaction, &key, &mut output), Ok(expected.len()));
        assert_eq!(output, expected);
        output.fill(0);
        assert_eq!(
            transaction::signed_encode(&transaction, &signature, &mut output),
            Ok(expected.len())
        );
        assert_eq!(output, expected);
        for capacity in [1, expected.len() - 1] {
            let mut short = vec![MARKER; capacity];
            assert_eq!(
                transaction::sign(&transaction, &key, &mut short),
                Err(SignError::OutputTooSmall { required: expected.len() })
            );
            assert_eq!(
                transaction::signed_encode(&transaction, &signature, &mut short),
                Err(SignedEncodeError::OutputTooSmall { required: expected.len() })
            );
            assert!(short.iter().all(|byte| *byte == MARKER));
        }
        assert_eq!(
            sender::recover(&support::hex_bytes(row.nonminimal)),
            Err(RecoverSenderError::MalformedTransaction)
        );
    }
}

#[test]
fn legacy_recovery_rejects_derived_chains_outside_u64() {
    for v_bytes in ["020000000000000023", "020000000000000024"] {
        let signed = support::hex_bytes(&format!(
            "f8680101825208941111111111111111111111111111111111111111808089{v_bytes}{}",
            concat!(
                "a0bcf809cb9b22f2946dc07d2e480dc5f547342021e4e2a8c745d4c35d8655cc1a",
                "a05ce3b50aa72fa0fc502723df738a6f3837a603a4f0e39e76b80338a09e1c97ae"
            )
        ));
        assert_eq!(sender::recover(&signed), Err(RecoverSenderError::MalformedTransaction));
    }
}
