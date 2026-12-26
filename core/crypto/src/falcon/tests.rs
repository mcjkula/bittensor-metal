//! Unit tests and bit-exact KATs for original padded Falcon-512 and Falcon-1024.

extern crate alloc;

use alloc::{boxed, format, vec};
use core::str;

use zeroize::Zeroize as _;

use crate::curve25519;
use crate::falcon::fpr::Fpr;
use crate::falcon::keygen::KeygenWork;
use crate::falcon::{
    self, HashToPoint, KeygenScratch512, KeygenScratch1024, SecretKey512, SecretKey1024,
    SignScratch512, SignScratch1024, VerifyError, VerifyScratch512, VerifyScratch1024, codec,
    keygen, mp31, mq, sampler, verify,
};
use crate::hash::hkdf::HkdfSha512;
use crate::hash::keccak::Shake256;
use crate::hash::{self, sha2};

/// Pornin original Falcon-512 KAT message (16 bytes).
const PORNIN_512_MSG_HEX: &str = "dbd71151d7a9b83b0b6e2556ac824225";

/// Pornin original Falcon-512 KAT public key (897 bytes).
const PORNIN_512_PK_HEX: &str = concat!(
    "091164798255c8c721e8aa5a4ae3ab9ad824d9f98a81724d26517cd6d2354ceb",
    "51b30a006d40ab3bb8a43f4b50b74000d9b098d0a903291c9eb172b994e1e7af",
    "ac4d2c952944715e086a1980047d3822c75187d74fa2184a6a1f9fe30eac998b",
    "00aa8689be52925d69672ddd4b17918f827c156d9458a0b05f1c9ac007e56c86",
    "f5e84ab846df2b8449e8a99154be302474e747dc868052f7e146b03eb00e09f3",
    "9dc28bc4810793245a6ab04dc6974957ace9a0b8ec994a9a19994b3a14bc5c61",
    "2b884fe028069d65f776da0eb6a28504b7836e964600b9c3ef730562ddc87be9",
    "3b9186aadab807f615557ac4911fcb00301612e690845109e456e70a99bfbdf8",
    "da07625f9fea908339d85ca995766835c4d99ffa8708adaa936c319fc7cfc648",
    "2e940f452e2bdf8c8ca147178e587139cde26b562c4e71b425bae6c7abb20f13",
    "4cee7e8cd5019589dddb6caaf025d2a4cf28859b52fb20aa44782b86cf4a2f71",
    "6c1d2963509c29ba3d65a18eaa6b29baa93f2b8f0dd063722f284fa969da0a4c",
    "dfc98c0abfe60c8e938429da80496fb49dc43f6a40646eac71f6b98f5de2960e",
    "4a02bba6d13db9fb445b59ddbef0fbb9e09e08ad3917b4a78f9869a625a705c7",
    "7f1bce6ad973d09e590d42b09503fa9220f17820a0fea7053e798a02d0047ebb",
    "b866cbd65c68c78b1721de87acd566dda80e3c5ed7b108e79e6620afd2f15893",
    "02b63e62aae2c826ac7332f0acfab756c688d8926d58f4242517c98e917d62aa",
    "dd57ae51fa3c70d1d19bbeb03f6857c1bb0aeed7674b5bea84fa67150a1fd214",
    "66cb9a5a13acb1329130d25ff778f6619619eca65e794d8b3518979688c8b219",
    "d4496d867a53fde4659125a3a194c714b5f5b80684cebc95a8a3059e08ab2d04",
    "fc3b10cb938f1e53021ea40d0a1e229bdf08a105b59ea6c32308260644abe756",
    "720a71fee11c280b0ca02a947ca22295dd17e4652dc6587e374bd05b9538f064",
    "33209aa21bca958bcec2fe9f75682190a17660da7207ec2fd42ed8240842dccd",
    "0551c7207d1ce851ac49f07689e2ae7de379b4133497482cf7846df70e586b71",
    "0f44bb7f263c19151af89ad1ad6152d6478c6d3f65fed4d0ad1823b74491e0b5",
    "6a00644ec178363c13a509208f4f8c83e4d5eebf7e3cbb193018b257798c82f8",
    "6dab852e4900aa41091d72f10101cec640281fe3b1618402893d9607aeba2044",
    "ed42a843b88d32e680fc5b849ae193d4a00cc524993d561b8e112441c9332250",
    "05",
);

/// Pornin original Falcon-512 KAT signature (666 bytes).
const PORNIN_512_SIG_HEX: &str = concat!(
    "39d33b744e2ceadc9c9deb583e2d091f65e623e6dfeafbb27b287137d08ace8f",
    "ae59e59b76568913b72f6a8fce049c154bc6a5494ffe4a5b6d8d75fdec7395e4",
    "7bded536b270314dd4073d72a536ed7f9e96fa48f04c427b3ad34396078df9cf",
    "3271fce47194ccefa1071a7ef24098372aad45a6e2929c830f8aa32568691347",
    "78290ac8e5a56583a1348cc5a5997a937583a6d02408ce8ad695bcf6a48cb97b",
    "943c088d10ec1886312a0e39df86883429fbebe62eb49ca2956143ce53063dc4",
    "7129d33c2ab5dbdb5df0f1514606e71beafce39a5b0aaa437e2c2efeac7b71be",
    "4bfafdeedc3752876a6b8eeba5d4c65e24ceeb5b978855d79cd30c61adfe6cf3",
    "1c8bff9b56a631cd635a83af5a8c3a294990b1ef79d4c64f9f004f0c429fb9f3",
    "551b79aef1b4a4d41b54a7c92332ccfac30e894f99ead77a98ce93ae0d2def8c",
    "65508a7c957c6b4dae61a5284b4ce8e2b65b4c7d9e4a5f7aef0492b78ed76a33",
    "d20c32db58902276b51b3cd56bb07534a88d4025515aaad33f45548fecea106b",
    "5bea66b4a0fbb08c13abe08adef96a04d68f729bbd0d3539623829791d47a0b8",
    "73b9bee6dc78475d069cee90e6fd63ee3cecdc473bd1323735fde745ad754171",
    "eb30d614daee543fbfbb59bb89a05908173d0f7a48ab6f8872b30a2f996ba6eb",
    "556f950d749d5269f0b3356ae4b44daf8e3667594e41b794cb481d11cc8be2ca",
    "06b90e9094cb1c03448164ddd71e0b948a6f5015211e46bb12a1216412e33ed8",
    "c690c637bd33581c6a0cd593c12f79c2a320dd71e203c3184ca08fcfcb0d52e9",
    "6b4d9adec31d2f153a1b76d834ce00b9cc9437d91e74382bc7bd0e609aadbd97",
    "75d0eb15af5575c461a55ba52ed12523649f9ff922a37923c99f49cea601c949",
    "6f9c0e7e33e77085a7fcd839f789a00000000000000000000000",
);

/// Pornin original Falcon-1024 KAT message (16 bytes).
const PORNIN_1024_MSG_HEX: &str = "b87670516460a6ea2cc450374b6c1cb6";

/// Pornin original Falcon-1024 KAT public key (1,793 bytes).
const PORNIN_1024_PK_HEX: &str = concat!(
    "0aab5887ca451b1e5cf5464503dca9b5f44c3a7786a9b1648014f224b4a11648",
    "40584034104513f614af92440417c0086b513a5514d01ccfb4b53d7c583dc90c",
    "be16586821652b79d049c56bacb67339e3253f60a2597c4f4920e2c9bfe00924",
    "02517a7e54e6d4bba8d681908ca39cecbc445ab976b4d6c34a76ad68ff086110",
    "497bd72fcede519542b387959955f24e4a75642f0c5617b2b7a9c8bd3e064be5",
    "60120d0d2e376e6b869ac2e8c8925f591718c71b0a1d7a90e61a429a995da258",
    "2cf8470a7e554ef8c7eed71f2a8e8114bc2b755aa67a62560c23712819943b23",
    "01223d3f5b6a056a41a02e24b29dc50d95560601dc1a6bf15184c52fd2ba70e4",
    "31a91a4b9de44c61c6ce0db8a19ad164d5a1b11df302f19fe773bc39565c2f67",
    "362af543b6de0302cab89bd40d271711841ba74b9b96059bd6989e905a309e64",
    "678b8b2cfcf81adf9cfa31e247456301a37145412956c09a40e1dfd8d7cac123",
    "b5bc0791aaa8131126c887c186790923abeac61abd780065158b2eb562ec30a4",
    "9255b7fcfa9a8ca15879f95938354608b8da33686fc7498140743003124183a2",
    "ca55d3dad7b000b4c7cb2f10055a572a92ac9d1cc6eaf721afef1a56859087a4",
    "677dd9b76822624e4e9de4a02780d89a5534c8f1840a482233a95befb5342c55",
    "c0f02c8a3dd6fd370fa17485e65f932fee0f50c8b8e78a525f1ce61f11e7d40a0",
    "3fd6eb99f97c8b262a92598c8d497b62ed6e36618033cbb9992ac554834d36b4",
    "a2fda56cc4d2615df402aa2afc3da8a1dad86a9c6e6d99695a6d10167c17500d",
    "8df74a4ca841cc9347a330ffbb0a90bc00dcf9b2310fba40752ea2df4c0b862a",
    "025678ee9296bd8e060ca7a8385907e3a2a4bf2962ee71e7ddcd7d3d0e708b94",
    "bca1ea0cc6380abd52e8b5c0378b6ea6a55c3646532d5b740740c20a5180180a",
    "156c19aa48715d9214e2129c049489a80dec9e157066a2844227f0de3788e68c",
    "13f19d1042eeba9210fc847c8b5b82329c678963d94e129b14d4a9de9fac7224",
    "552cc66a3dc85bf99cc7389cab90636be851c5bae91acd5a53d118dbee232091",
    "64c1e7daddc282008cc5c021dd8cad2810aa24ee3769d8c070d8f13445ac2bb0",
    "eba1bdd2d5d76ba114666d8a76295d0c1c9d96e98e49679cea5151b9e7472781",
    "d67a9b4b238c1e6ceb7f26a13086a8d66da7daa7bae6c6972b0fb82a5f55919c",
    "ebb8a5ce346d9f863e7d49f75d9a7355e29a00de4395a462758ba9207da5f214",
    "30b56fd3121967f67346456f8e098a2bab3872921205406f427c7134243aaab9",
    "847d59eacca83350e20248274b3b69152ac9b9806b60e4b904a64a5609629f02",
    "d7289973d5790bf4cdae4f599d4bfc25e95f3e93ca70d8952cd6b776de8ee90e",
    "1847562c81eb6dccefb0881678386c07c084cc6daaa88a840ed45daf0a790362",
    "40fd47aaf09bb6849b2011cdb51dc4649f81e2010fe353659d0a58f41bc05a7a",
    "93db7c48851c42caa41356110d4d86c0f10ec135116d125c4e863e2cb8c5be5e",
    "f1a2449d287ae34e693ee1c82ecf4c558252d79fef5548ee09e0d799f2511a8e",
    "dbcb699e4bac17238c6173013e3619d35b6eba4654419f92503c7ae8d7fedfb0",
    "8bc91a5a3ac2c04da04e89081ffe2cf9aa892bcb05ad3102846f9197b2455080",
    "796ddf23d474213cc05f90a425018a0547749c3697b5905e6b50bb28b7a4fd3b",
    "c57a76f9ef4d71f2b208b507e7a47856b4c08f6c198a26e681aefd3ef2ece421",
    "275f3652a529cc4df987e54761d1d9352edcd3b1dd11e93dc61b35f999e51e68",
    "e1c86daf4433d4cb898b41ad595d6902034b2d2bcd7b7a825d0593b8d0c9f8ee",
    "c2901293f67b9f9e8149dd15f550f044f9c52870078640f19218cdacc932d9f7",
    "026b9a0860d0f0e47f69fe4b1dd875f6504907fef746d0d0122c381bd60c14c5",
    "0c8e4b72b1de7f6886f358d5c90c4254cb7293e29aabfd22b311648252185b21",
    "6ddfd007eebdfaa35ce0ad619256ba964f18599915fc03d2510631855657210d",
    "a5c04138597a290aa1d701ef7a51c67af8ac8f566ded7a04c0eb482ff9ecf4f3",
    "259d5e9ea2154ae437bb52b7f2cea69329b5c4111690c7347d77441f8e6f4f9d",
    "e24486ae6d9de9f2b41764fda9c832c8699ddb92d9cfc9365e3b45759889b72d",
    "8026b69df2bd5bf57d2498713f6467bd207616f796004b0a4ada981acc98f44c",
    "9b0bef8474187444ae1fabb920dfea485ba6123199b7162fc64128e8539f263a",
    "1350878bcace361a5d65f61e8ca54f4da1526bd66529f8624065625c70003f06",
    "b3a0e44801b35b4ca036110a31a868a45980c085c23241750c98f2a20d01a07e",
    "820618689b58615458b5b35c1843c0ab2465d1ab2d446cb981e19593c42c1923",
    "106e1d2037780b6f488cdc322ae4d46d6c44a713bde0927455c5338808458fb5",
    "eda901939086eca0e16ce43354f42e6baa1c1c5afdc7a0a9e42e27e87d7aad66",
    "013d01767692a90f785190571316000e8501e3d1e364577a7798b31b061b2116",
    "6",
);

/// Pornin original Falcon-1024 KAT signature (1,280 bytes).
const PORNIN_1024_SIG_HEX: &str = concat!(
    "3a12b43c773f49a7d7ac4c1ca469c72aa64c6a0227bba8bb7b86e48cddc9346d",
    "1f7a9cb1a56d6bd45a9d4a60c9ff7e17cea21cf9455e259bcf71ef6722f3b467",
    "ff8ad4aebae3b1daf6b37398ad2e3ef37d218869665da41cdad5080b0d994216",
    "8436b9835cb7b66578da1895fe57f751cc26591572716a55fb7532e276d3d81a",
    "8bf998aa19c636016829ce7f76a07d2064759ba59befdfea72d629356611f275",
    "ccc232cf61e55219f30c89f0326d17b0fb47779b2e4d29b2d7666772c67cc146",
    "e51b7d8dd2194215bf4d15d7a920183624d2e6711b8e9a5f6b5cba91da1e1553",
    "a1c3316501539d4b62a61902de7c15b1184ab6565ca39f69f8e2353f085456f1",
    "61ed7eb0b69ad388495edef9cba76f1414ba5ce3174ad600c37931d5cb23597d",
    "8cb2ff7805511a73afd72ce18c9232e65119c4513397996f99564e18d8e139db",
    "de92186c2671da8a5d90aca1166e7d3da96c38500a65f747b4e7fcfedbbbff9d",
    "2dea542846f3929433126a435d36a19db60062da920723acf1e05ac204b8b984",
    "5600415db11a4a589c0b90a667d4fc2d61e543b22b57061dbd7f1a44cd8fcf31",
    "d4189df1213abd9caf7151ef6388f2e0ddf7f286553c83e51d5681879148195b",
    "f7cdc4c29c8eddf7e77e43f43694313bf99786fe6acb8fa765e3f94d48addb1c",
    "bfef1e195dcb4b91c5535a74187a511aba0ad7351dee172ad04bb07dc8be7df6",
    "1942b6bcba525cc62254c828a80d7f2ee85bacfb96528f62bebad7e84b1b86eb",
    "a3919acfdde8ad34df6717fa314ed75a3de7a350b56652498df96bb36a4c10b0",
    "f08b0a9f242d58d6afae60a42dca99aa2c93384110ad6211eae4f28739ed17f9",
    "0438fb75e638fe4db76794f62f767f96ae508d4d32da092e39063b8475863f11",
    "d3eb6a66b6935396692ed1ecdc857f4c6c7455db83b5675a5abe36dfb231ba46",
    "612f6319b7a91caa2b062a99d2dad7b2296b8ba0508a0eddd24b73e841f1802e",
    "dc2b6b203673bb2b3c65aa66e13875dc4bc7ee7130490efa7989b93df07bfdad",
    "784668907c08c0a32c59df9b4bb8452e7e449ab49262d1266369b6e028a9e22c",
    "69942903d719b5cf9b5c27ff20cfeadd9b2f1b86c7cae2cf36a328505dacd225",
    "00373535f7e8955b53857f93194c8a4c2f0cc2a80f865302c2a829f14785e0f1",
    "51e237c693fcf769c320c0d0ed5dcd61daa32ccc676f28acb56f06214c896693",
    "f32092b56f07c6b35a99a66f3376c9667354c84dad8839d83dc1c28995b7b8f4",
    "3759e595b57469713cc666bd7272ac522a7afdaa7f24261da1e6a799940b6dad",
    "6765f94b65d738d1aa705c62c7c4559db60d15ed25d2e34b17a1767c0f8fbf81",
    "a7af9ff8199c4adff757e690e4f86659d9681c7502d2a191e807d9555f12aa5d",
    "9746c8dfc8ba6c42322fd6f4eb75da0eaa0febbe4749766cffa056552ae6aef1",
    "126bf1617834bc47f1d187ca64b214aa5da1fad1d147c52b851c16a3e6cc4115",
    "d755404cc813fcc795342d60c7f0286fd67b6235edbb8d9c410a9befba8f7a2a",
    "2a6cddf2bd41bdce639884e3ac250172c593d9643139db4f3c3748b78d209bcf",
    "61b39d9bc6d02c176b646f8fb8a6cb0964104218fcba9ff16da9d4549f57a2bb",
    "f2ec383361a3fb501da93451ba446b9c31fb86d7ef4d96af3732bd4f1f747162",
    "4593a49fd08e6d37854bd4d62a9506da63866634a8982ec8811618d2d04f2b50",
    "84aeefd2f9ffefc99265535960f33bfebad326107646c3a3ce14d69e568d6f53",
    "56708a26cdf68ef885278b0ca2f5105fb459d800000000000000000000000000",
);

/// Pornin `fn-dsa-kgen 0.3.0` (`SHAKE256_PRNG`) SHA-256 digests of `f || g || F || G` for
/// Falcon-512 seeds `"test0"..="test4"`.
const KAT_KG512_SHA256: [&str; 5] = [
    "e5b8d48e5ce74c62e3e0ccd40f7ce5762d3a329d5b85bfbb3af88d31bdceb3e6",
    "2771383de7a38daef285c71494fb0ab438be6a03843b7936901b831d0e846f3a",
    "4850f28b3cc310a01abdd6091ffcb1012102da51146bf47fb4045c9527daf22f",
    "7e2db5bed6b3d656b12bb33b7432fc4929bf56c69cf73db9b5ed56c29472d775",
    "8e4dd3c29b862bf392dfe1a97ef89991faef86987b6d8dca2140af316b47b260",
];

/// Pornin `fn-dsa-kgen 0.3.0` (`SHAKE256_PRNG`) SHA-256 digests of `f || g || F || G` for
/// Falcon-1024 seeds `"test0"..="test1"`.
const KAT_KG1024_SHA256: [&str; 2] = [
    "3801234739381254947850fa291fcd1fd4795eeb6ba3de540a6ce74043940982",
    "e4addc3cf7f628db91432344270b6877065cfc1e92d9cc06ea23a0299651c229",
];

/// Subtensor Falcon recovery fixture master seed (all-zero-entropy BIP-39 mnemonic).
const RECOVERY_MASTER_SEED_HEX: &str =
    "408b285c123836004f4b8842c89324c1f01382450c0d439af345ba7fc49acf70";

/// Decodes a hex string into a fixed byte array.
fn decode_hex_array<const N: usize>(hex: &str) -> [u8; N] {
    let mut output = [0_u8; N];
    let (pairs, rem) = hex.as_bytes().as_chunks::<2>();
    assert_eq!(rem.len(), 0);
    assert_eq!(pairs.len(), N);
    for (slot, pair) in output.iter_mut().zip(pairs) {
        *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
    }
    output
}

/// Allocates a zeroed `SignScratch512` on the heap.
fn boxed_sign_scratch_512() -> boxed::Box<SignScratch512> {
    boxed::Box::new(SignScratch512::EMPTY)
}

/// Allocates a zeroed `SignScratch1024` on the heap.
fn boxed_sign_scratch_1024() -> boxed::Box<SignScratch1024> {
    boxed::Box::new(SignScratch1024::EMPTY)
}

/// Allocates a zeroed `KeygenScratch512` on the heap.
fn boxed_keygen_scratch_512() -> boxed::Box<KeygenScratch512> {
    boxed::Box::new(KeygenScratch512::EMPTY)
}

/// Allocates a zeroed `KeygenScratch1024` on the heap.
fn boxed_keygen_scratch_1024() -> boxed::Box<KeygenScratch1024> {
    boxed::Box::new(KeygenScratch1024::EMPTY)
}

#[test]
fn fpr_arithmetic_and_rounding_edge_cases() {
    let zero = Fpr::ZERO;
    let neg_zero = Fpr::ZERO.neg();
    let one = Fpr::ONE;
    let half = one.half();
    let two = Fpr::from_i32(2);
    let three = Fpr::from_i32(3);
    let five = Fpr::from_i32(5);

    assert_eq!(zero, Fpr::from_bits(0));
    assert_eq!(neg_zero, Fpr::from_bits(1_u64 << 63_u32));
    assert_eq!(two.half(), one);

    // Round-ties-to-even for `rint`, plus `floor` and `trunc` on half-integers.
    assert_eq!(half.rint(), 0);
    assert_eq!(half.neg().rint(), 0);
    assert_eq!(three.half().rint(), 2);
    assert_eq!(three.half().neg().rint(), -2);
    assert_eq!(five.half().rint(), 2);
    assert_eq!(five.half().neg().rint(), -2);
    assert_eq!(three.half().floor(), 1);
    assert_eq!(three.half().neg().floor(), -2);
    assert_eq!(three.half().trunc(), 1);
    assert_eq!(three.half().neg().trunc(), -1);

    // Bit-exact IEEE-754 parity on `add`, `sub`, `mul`, `div`, `sqrt` across tricky values.
    let samples: [f64; 10] = [
        0.0_f64,
        -0.0_f64,
        1.0_f64,
        -1.0_f64,
        1.5_f64,
        -2.75_f64,
        12_289.0_f64,
        1.0_f64 / 3.0_f64,
        1.0_f64 / 12_289.0_f64,
        f64::from_bits(0x3FE6_A09E_667F_3BCD),
    ];
    for &left_f in &samples {
        let left = Fpr::from_bits(left_f.to_bits());
        if left_f >= 0.0_f64 {
            let expected_sqrt = if left_f == 0.0_f64 { 0.0_f64 } else { left_f.sqrt() };
            assert_eq!(left.sqrt(), Fpr::from_bits(expected_sqrt.to_bits()));
        }
        for &right_f in &samples {
            let right = Fpr::from_bits(right_f.to_bits());
            assert_eq!(left.add(right), Fpr::from_bits((left_f + right_f).to_bits()));
            assert_eq!(left.sub(right), Fpr::from_bits((left_f - right_f).to_bits()));
            assert_eq!(left.mul(right), Fpr::from_bits((left_f * right_f).to_bits()));
            if right_f != 0.0_f64 {
                let expected_div = if left_f == 0.0_f64 { 0.0_f64 } else { left_f / right_f };
                assert_eq!(left.div(right), Fpr::from_bits(expected_div.to_bits()));
            }
        }
    }

    // `expm_p63` on `0 <= scale < 1` decreases monotonically on `[0, ln 2)`.
    let scale = Fpr::ONE.half();
    let at_zero = Fpr::ZERO.expm_p63(scale);
    let at_quarter = Fpr::ONE.half().half().expm_p63(scale);
    let at_half = Fpr::ONE.half().expm_p63(scale);
    assert!(at_zero > at_quarter);
    assert!(at_quarter > at_half);
    assert!(at_half > (1_u64 << 61_u32));
}

#[test]
fn mq_radix4_ntt_round_trip_and_negacyclic_convolution_parity() {
    for index in 0_usize..1_024 {
        let mut expected: usize = 0;
        for bit in 0_u32..10 {
            if ((index >> bit) & 1) != 0 {
                expected |= 1_usize << (9_u32 - bit);
            }
        }
        assert_eq!(mp31::rev10(index), expected);
    }

    let modulus_i64 = i64::from(falcon::MODULUS);
    for logn in [falcon::LOGN_512, falcon::LOGN_1024] {
        let degree = 1_usize << logn;
        let mut poly_a = vec![0_u16; degree];
        let mut poly_b = vec![0_u16; degree];
        for index in 0..degree {
            let idx_u32 = u32::try_from(index).unwrap();
            poly_a[index] =
                u16::try_from((idx_u32.wrapping_mul(317).wrapping_add(19)) % 12_289).unwrap();
            poly_b[index] =
                u16::try_from((idx_u32.wrapping_mul(911).wrapping_add(7)) % 12_289).unwrap();
        }

        let mut round = poly_a.clone();
        mq::poly_ext_to_int(&mut round);
        mq::poly_int_to_ntt(logn, &mut round);
        mq::poly_ntt_to_int(logn, &mut round);
        mq::poly_int_to_ext(&mut round);
        assert_eq!(round, poly_a);

        let mut expected = vec![0_i64; degree];
        for (first, &val_a) in poly_a.iter().enumerate() {
            let coeff_a = i64::from(val_a);
            for (second, &val_b) in poly_b.iter().enumerate() {
                let prod = coeff_a * i64::from(val_b);
                let sum = first + second;
                if sum < degree {
                    expected[sum] += prod;
                } else {
                    expected[sum - degree] -= prod;
                }
            }
        }
        let mut expected_u16 = vec![0_u16; degree];
        for (slot, &value) in expected_u16.iter_mut().zip(&expected) {
            let rem = value.checked_rem_euclid(modulus_i64).unwrap();
            *slot = u16::try_from(rem).unwrap();
        }

        let mut lhs = poly_a;
        let mut rhs = poly_b;
        mq::poly_ext_to_int(&mut lhs);
        mq::poly_ext_to_int(&mut rhs);
        mq::poly_int_to_ntt(logn, &mut lhs);
        mq::poly_int_to_ntt(logn, &mut rhs);
        mq::poly_mul_ntt(&mut lhs, &rhs);
        mq::poly_ntt_to_int(logn, &mut lhs);
        mq::poly_int_to_ext(&mut lhs);
        assert_eq!(lhs, expected_u16);
    }
}

#[test]
fn codec_round_trip_and_noncanonical_rejection() {
    let mut coeffs = [0_u16; falcon::DEGREE_512];
    for (index, slot) in coeffs.iter_mut().enumerate() {
        *slot = u16::try_from((index * 239 + 11) % usize::from(falcon::MODULUS)).unwrap();
    }
    let mut encoded_pk = [0_u8; falcon::PUBLIC_KEY_BYTES_512 - 1];
    assert_eq!(codec::modq_encode(&coeffs, &mut encoded_pk), encoded_pk.len());
    let mut decoded_pk = [0_u16; falcon::DEGREE_512];
    assert_eq!(codec::modq_decode(&encoded_pk, &mut decoded_pk), Some(encoded_pk.len()));
    assert_eq!(decoded_pk, coeffs);
    let mut bad_pk = encoded_pk;
    bad_pk[0] = 0xC0;
    bad_pk[1] = (bad_pk[1] & 0x03) | 0x04;
    assert_eq!(codec::modq_decode(&bad_pk, &mut decoded_pk), None);

    for nbits in [5_u32, 6, 8] {
        let limit = i8::try_from((1_i32 << (nbits - 1_u32)) - 1_i32).unwrap();
        let mut poly = [0_i8; falcon::DEGREE_512];
        for (index, slot) in poly.iter_mut().enumerate() {
            let span = usize::try_from(i32::from(limit) * 2_i32 + 1_i32).unwrap();
            let raw = i32::try_from(index % span).unwrap() - i32::from(limit);
            *slot = i8::try_from(raw).unwrap();
        }
        let byte_len = (falcon::DEGREE_512 * usize::try_from(nbits).unwrap()) / 8;
        let mut encoded = vec![0_u8; byte_len];
        assert_eq!(codec::trim_i8_encode(&poly, nbits, &mut encoded), byte_len);
        let mut decoded = [0_i8; falcon::DEGREE_512];
        assert_eq!(codec::trim_i8_decode(&encoded, &mut decoded, nbits), Some(byte_len));
        assert_eq!(decoded, poly);
        let mut bad_trim = encoded;
        let mask_keep = u8::try_from((1_u32 << (8_u32 - nbits)) - 1_u32).unwrap();
        bad_trim[0] = (bad_trim[0] & mask_keep) | 0x80;
        assert_eq!(codec::trim_i8_decode(&bad_trim, &mut decoded, nbits), None);
    }

    let mut s2_bits = [0_u16; falcon::DEGREE_512];
    let mut expected_sqnorm: u32 = 0;
    for (index, slot) in s2_bits.iter_mut().enumerate() {
        let centered = i32::try_from(index % 17).unwrap() - 8_i32;
        expected_sqnorm = expected_sqnorm.wrapping_add((centered * centered).cast_unsigned());
        *slot = i16::try_from(centered).unwrap().cast_unsigned();
    }
    let mut sig_body = [0_u8; falcon::SIGNATURE_BYTES_512 - 1 - falcon::NONCE_BYTES];
    assert!(codec::comp_encode_u16_bits(&s2_bits, &mut sig_body));
    let mut mq_out = [0_u16; falcon::DEGREE_512];
    assert_eq!(codec::comp_decode_to_mq_and_sqnorm(&sig_body, &mut mq_out), Some(expected_sqnorm));
    let mut bad_pad = sig_body;
    bad_pad[bad_pad.len() - 1] = 0x01;
    assert_eq!(codec::comp_decode_to_mq_and_sqnorm(&bad_pad, &mut mq_out), None);
    let mut neg_zero_sig = [0_u8; falcon::SIGNATURE_BYTES_512 - 1 - falcon::NONCE_BYTES];
    neg_zero_sig[0] = 0x80;
    neg_zero_sig[1] = 0x80;
    assert_eq!(codec::comp_decode_to_mq_and_sqnorm(&neg_zero_sig, &mut mq_out), None);
    assert_eq!(codec::comp_decode_to_mq_and_sqnorm(&sig_body[..32], &mut mq_out), None);
}

#[test]
fn hash_to_point_streaming_matches_one_shot() {
    let nonce = [0xA5_u8; falcon::NONCE_BYTES];
    let message = b"bittensor-metal original falcon streaming hash_to_point test";

    let mut one_shot_512 = [0_u16; falcon::DEGREE_512];
    assert!(verify::hash_to_point_original(&nonce, message, &mut one_shot_512));
    let mut streamed_512 = [0_u16; falcon::DEGREE_512];
    let mut hasher_512 = HashToPoint::new(&nonce);
    hasher_512.update(&message[..13]);
    hasher_512.update(&message[13..37]);
    hasher_512.update(&message[37..]);
    assert!(hasher_512.finish_512(&mut streamed_512));
    assert_eq!(streamed_512, one_shot_512);
    for &coeff in &streamed_512 {
        assert!(coeff < falcon::MODULUS);
    }

    let mut one_shot_1024 = [0_u16; falcon::DEGREE_1024];
    assert!(verify::hash_to_point_original(&nonce, message, &mut one_shot_1024));
    let mut streamed_1024 = [0_u16; falcon::DEGREE_1024];
    let mut hasher_1024 = HashToPoint::new(&nonce);
    hasher_1024.update(&message[..5]);
    hasher_1024.update(&message[5..]);
    assert!(hasher_1024.finish_1024(&mut streamed_1024));
    assert_eq!(streamed_1024, one_shot_1024);
    for &coeff in &streamed_1024 {
        assert!(coeff < falcon::MODULUS);
    }
}

#[test]
fn pornin_original_falcon_512_kat_and_negatives() {
    let public_key = decode_hex_array::<{ falcon::PUBLIC_KEY_BYTES_512 }>(PORNIN_512_PK_HEX);
    let message = decode_hex_array::<16>(PORNIN_512_MSG_HEX);
    let signature = decode_hex_array::<{ falcon::SIGNATURE_BYTES_512 }>(PORNIN_512_SIG_HEX);
    let mut scratch = VerifyScratch512::EMPTY;

    assert_eq!(
        falcon::verify_512_original(&public_key, &message, &signature, &mut scratch),
        Ok(())
    );

    let mut point = [0_u16; falcon::DEGREE_512];
    let nonce =
        signature[1..1 + falcon::NONCE_BYTES].first_chunk::<{ falcon::NONCE_BYTES }>().unwrap();
    let mut hasher = HashToPoint::new(nonce);
    hasher.update(&message);
    assert!(hasher.finish_512(&mut point));
    assert_eq!(falcon::verify_512_point(&public_key, &point, &signature, &mut scratch), Ok(()));

    let mut bad_pk_header = public_key;
    bad_pk_header[0] ^= 0x01;
    assert_eq!(
        falcon::verify_512_original(&bad_pk_header, &message, &signature, &mut scratch),
        Err(VerifyError::InvalidPublicKey)
    );

    let mut bad_sig_header = signature;
    bad_sig_header[0] ^= 0x01;
    assert_eq!(
        falcon::verify_512_original(&public_key, &message, &bad_sig_header, &mut scratch),
        Err(VerifyError::InvalidSignature)
    );

    let mut bad_padding = signature;
    bad_padding[falcon::SIGNATURE_BYTES_512 - 1] = 0x01;
    assert_eq!(
        falcon::verify_512_original(&public_key, &message, &bad_padding, &mut scratch),
        Err(VerifyError::InvalidSignature)
    );

    let mut bad_message = message;
    bad_message[0] ^= 0x01;
    assert_eq!(
        falcon::verify_512_original(&public_key, &bad_message, &signature, &mut scratch),
        Err(VerifyError::NormExceeded)
    );

    let mut bad_nonce = signature;
    bad_nonce[5] ^= 0x80;
    assert_eq!(
        falcon::verify_512_original(&public_key, &message, &bad_nonce, &mut scratch),
        Err(VerifyError::NormExceeded)
    );
}

#[test]
fn pornin_original_falcon_1024_kat_and_negatives() {
    let public_key = decode_hex_array::<{ falcon::PUBLIC_KEY_BYTES_1024 }>(PORNIN_1024_PK_HEX);
    let message = decode_hex_array::<16>(PORNIN_1024_MSG_HEX);
    let signature = decode_hex_array::<{ falcon::SIGNATURE_BYTES_1024 }>(PORNIN_1024_SIG_HEX);
    let mut scratch = VerifyScratch1024::EMPTY;

    assert_eq!(
        falcon::verify_1024_original(&public_key, &message, &signature, &mut scratch),
        Ok(())
    );

    let mut point = [0_u16; falcon::DEGREE_1024];
    let nonce =
        signature[1..1 + falcon::NONCE_BYTES].first_chunk::<{ falcon::NONCE_BYTES }>().unwrap();
    let mut hasher = HashToPoint::new(nonce);
    hasher.update(&message);
    assert!(hasher.finish_1024(&mut point));
    assert_eq!(falcon::verify_1024_point(&public_key, &point, &signature, &mut scratch), Ok(()));

    let mut bad_pk_header = public_key;
    bad_pk_header[0] = 0x09;
    assert_eq!(
        falcon::verify_1024_original(&bad_pk_header, &message, &signature, &mut scratch),
        Err(VerifyError::InvalidPublicKey)
    );

    let mut bad_padding = signature;
    bad_padding[falcon::SIGNATURE_BYTES_1024 - 1] = 0x01;
    assert_eq!(
        falcon::verify_1024_original(&public_key, &message, &bad_padding, &mut scratch),
        Err(VerifyError::InvalidSignature)
    );

    let mut bad_message = message;
    bad_message[15] ^= 0x40;
    assert_eq!(
        falcon::verify_1024_original(&public_key, &bad_message, &signature, &mut scratch),
        Err(VerifyError::NormExceeded)
    );
}

/// Checks the NTRU identity `f*G - g*F = 12289 mod (X^n + 1)` directly on decoded `(f, g, F, G)`.
fn assert_ntru_equation(degree: usize, polys: &[i8]) {
    let poly_f = &polys[..degree];
    let poly_g = &polys[degree..2 * degree];
    let poly_cap_f = &polys[2 * degree..3 * degree];
    let poly_cap_g = &polys[3 * degree..4 * degree];
    let mut product = vec![0_i32; 2 * degree];
    for first in 0..degree {
        let f_coeff = i32::from(poly_f[first]);
        let g_coeff = i32::from(poly_g[first]);
        for second in 0..degree {
            let cap_f_coeff = i32::from(poly_cap_f[second]);
            let cap_g_coeff = i32::from(poly_cap_g[second]);
            product[first + second] += f_coeff * cap_g_coeff - g_coeff * cap_f_coeff;
        }
    }
    assert_eq!(product[0] - product[degree], i32::from(falcon::MODULUS));
    for index in 1..degree {
        assert_eq!(product[index] - product[index + degree], 0_i32);
    }
}

#[test]
fn pornin_fn_dsa_kgen_512_kats_bit_exact() {
    let mut keygen_scratch = boxed_keygen_scratch_512();
    let mut sign_scratch = boxed_sign_scratch_512();
    for (index, expected_hex) in KAT_KG512_SHA256.iter().enumerate() {
        let seed = [b't', b'e', b's', b't', b'0' + u8::try_from(index).unwrap()];
        let mut public_key = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
        let mut secret_key = SecretKey512::ZERO;
        {
            let mut work = KeygenWork::new(
                &mut keygen_scratch.polys,
                &mut keygen_scratch.u16s,
                &mut keygen_scratch.u32s,
                &mut keygen_scratch.fxr,
            );
            assert!(keygen::from_seed_core(
                falcon::LOGN_512,
                &seed,
                secret_key.expose_secret_mut(),
                &mut public_key,
                &mut work,
            ));
        }
        let mut raw_bytes = [0_u8; 4 * falcon::DEGREE_512];
        for (slot, &coeff) in raw_bytes.iter_mut().zip(&keygen_scratch.polys) {
            *slot = coeff.cast_unsigned();
        }
        let mut digest = [0_u8; sha2::SHA256_DIGEST_BYTES];
        sha2::sha256_public(&raw_bytes, &mut digest);
        assert_eq!(digest, decode_hex_array::<{ sha2::SHA256_DIGEST_BYTES }>(expected_hex));
        if index == 0 {
            assert_ntru_equation(falcon::DEGREE_512, &keygen_scratch.polys);
            let mut derived_pk = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
            assert_eq!(
                falcon::public_key_512(&secret_key, &mut sign_scratch, &mut derived_pk),
                Ok(())
            );
            assert_eq!(derived_pk, public_key);
        }
    }
}

#[test]
fn pornin_fn_dsa_kgen_1024_kats_bit_exact() {
    let mut keygen_scratch = boxed_keygen_scratch_1024();
    let mut sign_scratch = boxed_sign_scratch_1024();
    for (index, expected_hex) in KAT_KG1024_SHA256.iter().enumerate() {
        let seed = [b't', b'e', b's', b't', b'0' + u8::try_from(index).unwrap()];
        let mut public_key = [0_u8; falcon::PUBLIC_KEY_BYTES_1024];
        let mut secret_key = SecretKey1024::ZERO;
        {
            let mut work = KeygenWork::new(
                &mut keygen_scratch.polys,
                &mut keygen_scratch.u16s,
                &mut keygen_scratch.u32s,
                &mut keygen_scratch.fxr,
            );
            assert!(keygen::from_seed_core(
                falcon::LOGN_1024,
                &seed,
                secret_key.expose_secret_mut(),
                &mut public_key,
                &mut work,
            ));
        }
        let mut raw_bytes = vec![0_u8; 4 * falcon::DEGREE_1024];
        for (slot, &coeff) in raw_bytes.iter_mut().zip(&keygen_scratch.polys) {
            *slot = coeff.cast_unsigned();
        }
        let mut digest = [0_u8; sha2::SHA256_DIGEST_BYTES];
        sha2::sha256_public(&raw_bytes, &mut digest);
        assert_eq!(digest, decode_hex_array::<{ sha2::SHA256_DIGEST_BYTES }>(expected_hex));
        if index == 0 {
            assert_ntru_equation(falcon::DEGREE_1024, &keygen_scratch.polys);
            let mut derived_pk = [0_u8; falcon::PUBLIC_KEY_BYTES_1024];
            assert_eq!(
                falcon::public_key_1024(&secret_key, &mut sign_scratch, &mut derived_pk),
                Ok(())
            );
            assert_eq!(derived_pk, public_key);
        }
    }
}

/// Derives a Subtensor per-index Falcon seed (`HKDF-SHA512`) and 32-byte keygen seed (`SHAKE256`).
fn subtensor_falcon_keygen_seed(
    master_seed: &[u8; 32],
    profile: u8,
    index: u64,
) -> [u8; falcon::SEED_BYTES] {
    let mut info = [0_u8; 11];
    info[0] = 2;
    info[1] = profile;
    info[2] = 0;
    for (slot, &byte) in info[3..].iter_mut().zip(&index.to_le_bytes()) {
        *slot = byte;
    }
    let mut seed32 = [0_u8; 32];
    assert_eq!(
        HkdfSha512::derive(b"bittensor/falcon/v1/derive", master_seed, &info, &mut seed32),
        Ok(())
    );
    let mut sponge = Shake256::EMPTY;
    sponge.update(b"bittensor/falcon/v1/keygen");
    sponge.update(&[2, profile]);
    sponge.update(&seed32);
    let mut reader = sponge.reader();
    let mut keygen_seed = [0_u8; falcon::SEED_BYTES];
    reader.squeeze(&mut keygen_seed);
    keygen_seed
}

/// Computes a Subtensor 64-byte Falcon commitment and 32-byte account ID from `public_key`.
fn subtensor_commitment_and_account(profile: u8, public_key: &[u8]) -> ([u8; 64], [u8; 32]) {
    let mut sponge = Shake256::EMPTY;
    sponge.update(b"bittensor/falcon/v1/key");
    sponge.update(&[2, profile]);
    sponge.update(public_key);
    let mut reader = sponge.reader();
    let mut commitment = [0_u8; 64];
    reader.squeeze(&mut commitment);

    let mut account_input = [0_u8; 27 + 2 + 64];
    for (slot, &byte) in account_input[..27].iter_mut().zip(b"bittensor/falcon/v1/account") {
        *slot = byte;
    }
    account_input[27] = 2;
    account_input[28] = profile;
    for (slot, &byte) in account_input[29..].iter_mut().zip(&commitment) {
        *slot = byte;
    }
    let mut account = [0_u8; 32];
    hash::blake2_256_public(&account_input, &mut account);
    (commitment, account)
}

#[test]
fn subtensor_falcon_512_recovery_vectors() {
    let master = decode_hex_array::<32>(RECOVERY_MASTER_SEED_HEX);
    let mut kg_scratch = boxed_keygen_scratch_512();

    // Profile 7 (Falcon-512 fixed): search index 0..256 for legacy-rejected account ID.
    let expected_fixed = decode_hex_array::<64>(concat!(
        "f6aa11c692344eef51a0aa4b3db0c1f1eec8e8d1693a39572ff1a155deb380fc",
        "2002ebf57dcb5b1ca239413440a73214e85027efa38fcef4597b5743da793a21",
    ));
    let mut found_pk = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
    let mut found_sk = SecretKey512::ZERO;
    let mut found_commitment = [0_u8; 64];
    for index in 0_u64..256 {
        let seed = subtensor_falcon_keygen_seed(&master, 7, index);
        assert_eq!(
            falcon::keygen_512_from_seed(&seed, &mut kg_scratch, &mut found_pk, &mut found_sk),
            Ok(())
        );
        let (commitment, account) = subtensor_commitment_and_account(7, &found_pk);
        if commitment != [0_u8; 64] && curve25519::rejects_legacy_public_keys(&account) {
            found_commitment = commitment;
            break;
        }
    }
    assert_eq!(found_commitment, expected_fixed);

    // Profile 6 (Falcon-512 rotating): generations 0, 7, 8 match exact Subtensor commitments.
    let rotating_cases: [(u64, &str); 3] = [
        (
            0,
            concat!(
                "5c7137cd27990fee7911e060de0483e2bbb8932cc0213f4cbb51f1dfd4be07b0",
                "6fa137850c079f83b1dcfbb0d6652395da0dd1f1243bff58f571a4f0c445fec7",
            ),
        ),
        (
            7,
            concat!(
                "990e37be1e3dbec2d835758e5f2bb275e35a8c1a38bbb5a3aa612579dd5abe1f",
                "85a7393d3f29d94b0d17e5e996490eaf3b54c14070ea056b0533284cb75a1cf0",
            ),
        ),
        (
            8,
            concat!(
                "9500a972b5e8fc4f32d81ba606034d26a57d147cbf1642808f478aeb179e5e04",
                "3f1dd07be3ff1b53014c7da9ac840f9a464a76540224abe7c635f2685fa3213c",
            ),
        ),
    ];
    for (generation, expected_hex) in rotating_cases {
        let seed = subtensor_falcon_keygen_seed(&master, 6, generation);
        let mut pk = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
        let mut sk = SecretKey512::ZERO;
        assert_eq!(falcon::keygen_512_from_seed(&seed, &mut kg_scratch, &mut pk, &mut sk), Ok(()));
        let (commitment, _) = subtensor_commitment_and_account(6, &pk);
        assert_eq!(commitment, decode_hex_array::<64>(expected_hex));
    }
}

#[test]
fn subtensor_falcon_512_sign_and_verify() {
    let master = decode_hex_array::<32>(RECOVERY_MASTER_SEED_HEX);
    let mut kg_scratch = boxed_keygen_scratch_512();
    let mut sign_scratch = boxed_sign_scratch_512();
    let mut verify_scratch = VerifyScratch512::EMPTY;

    let seed = subtensor_falcon_keygen_seed(&master, 6, 0);
    let mut pk = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
    let mut sk = SecretKey512::ZERO;
    assert_eq!(falcon::keygen_512_from_seed(&seed, &mut kg_scratch, &mut pk, &mut sk), Ok(()));

    let message = b"bittensor-metal falcon-512 end-to-end signing test";
    let entropy = [0x42_u8; 32];
    let mut sig_a = [0_u8; falcon::SIGNATURE_BYTES_512];
    let mut sig_b = [0_u8; falcon::SIGNATURE_BYTES_512];
    assert_eq!(
        falcon::sign_512_original(&sk, message, &entropy, &mut sign_scratch, &mut sig_a),
        Ok(())
    );
    let mut stream_xof = Shake256::EMPTY;
    stream_xof.update(&entropy);
    let mut stream = stream_xof.reader();
    assert_eq!(
        falcon::sign_512_from_stream(&sk, message, &mut stream, &mut sign_scratch, &mut sig_b),
        Ok(())
    );
    assert_eq!(sig_a, sig_b);
    assert_eq!(falcon::verify_512_original(&pk, message, &sig_a, &mut verify_scratch), Ok(()));
    assert_eq!(
        falcon::verify_512_original(&pk, b"tampered", &sig_a, &mut verify_scratch),
        Err(VerifyError::NormExceeded)
    );
}

#[test]
fn subtensor_falcon_1024_recovery_vectors() {
    let master = decode_hex_array::<32>(RECOVERY_MASTER_SEED_HEX);
    let mut kg_scratch = boxed_keygen_scratch_1024();

    // Profile 9 (Falcon-1024 fixed).
    let expected_fixed = decode_hex_array::<64>(concat!(
        "193b47f776273b8a416ee35ff87560011ccd612653de9eb66c536bb36f961502",
        "ffb92256cf74422768dd08fd919fd1ac1202fb9ccbb79095d15e569620b5cdf7",
    ));
    let mut found_pk = [0_u8; falcon::PUBLIC_KEY_BYTES_1024];
    let mut found_sk = SecretKey1024::ZERO;
    let mut found_commitment = [0_u8; 64];
    for index in 0_u64..256 {
        let seed = subtensor_falcon_keygen_seed(&master, 9, index);
        assert_eq!(
            falcon::keygen_1024_from_seed(&seed, &mut kg_scratch, &mut found_pk, &mut found_sk),
            Ok(())
        );
        let (commitment, account) = subtensor_commitment_and_account(9, &found_pk);
        if commitment != [0_u8; 64] && curve25519::rejects_legacy_public_keys(&account) {
            found_commitment = commitment;
            break;
        }
    }
    assert_eq!(found_commitment, expected_fixed);

    // Profile 8 (Falcon-1024 rotating): generations 0, 7, 8.
    let rotating_cases: [(u64, &str); 3] = [
        (
            0,
            concat!(
                "175720b8870ecd47bbe45a266b0b46d9d51cc39bbcf966f87b19d3bc6c1d62ca",
                "ae2e78352d74b466a48d36660fda4dd44f83fe86377ce3ebc8d6ad58fb04e8b9",
            ),
        ),
        (
            7,
            concat!(
                "a451e7283265e526714c8c115de3e86ee51a8bc94819ed3e03726a5f03e48aa0",
                "e15d075deab38e06b3e58b64aaba36dd5a973b675f5bbf25a16bcab6a41d5c51",
            ),
        ),
        (
            8,
            concat!(
                "9e8c3e68c420d8d70f361bbcf9a268657d7d02ffb036e0799d51afbe61443ca6",
                "6a477011ef81be6ce2608a779e0567bf9dafca04bbbfdba42d0b3d6aa93e272b",
            ),
        ),
    ];
    for (generation, expected_hex) in rotating_cases {
        let seed = subtensor_falcon_keygen_seed(&master, 8, generation);
        let mut pk = [0_u8; falcon::PUBLIC_KEY_BYTES_1024];
        let mut sk = SecretKey1024::ZERO;
        assert_eq!(falcon::keygen_1024_from_seed(&seed, &mut kg_scratch, &mut pk, &mut sk), Ok(()));
        let (commitment, _) = subtensor_commitment_and_account(8, &pk);
        assert_eq!(commitment, decode_hex_array::<64>(expected_hex));
    }
}

#[test]
fn subtensor_falcon_1024_sign_and_verify() {
    let master = decode_hex_array::<32>(RECOVERY_MASTER_SEED_HEX);
    let mut kg_scratch = boxed_keygen_scratch_1024();
    let mut sign_scratch = boxed_sign_scratch_1024();
    let mut verify_scratch = VerifyScratch1024::EMPTY;

    let seed = subtensor_falcon_keygen_seed(&master, 8, 0);
    let mut pk = [0_u8; falcon::PUBLIC_KEY_BYTES_1024];
    let mut sk = SecretKey1024::ZERO;
    assert_eq!(falcon::keygen_1024_from_seed(&seed, &mut kg_scratch, &mut pk, &mut sk), Ok(()));

    let message = b"bittensor-metal falcon-1024 end-to-end signing test";
    let entropy = [0x99_u8; 32];
    let mut sig_a = [0_u8; falcon::SIGNATURE_BYTES_1024];
    let mut sig_b = [0_u8; falcon::SIGNATURE_BYTES_1024];
    assert_eq!(
        falcon::sign_1024_original(&sk, message, &entropy, &mut sign_scratch, &mut sig_a),
        Ok(())
    );
    let mut stream_xof = Shake256::EMPTY;
    stream_xof.update(&entropy);
    let mut stream = stream_xof.reader();
    assert_eq!(
        falcon::sign_1024_from_stream(&sk, message, &mut stream, &mut sign_scratch, &mut sig_b),
        Ok(())
    );
    assert_eq!(sig_a, sig_b);
    assert_eq!(falcon::verify_1024_original(&pk, message, &sig_a, &mut verify_scratch), Ok(()));
    assert_eq!(
        falcon::verify_1024_original(&pk, b"tampered", &sig_a, &mut verify_scratch),
        Err(VerifyError::NormExceeded)
    );
}

#[test]
fn secret_types_redact_debug_and_zeroize() {
    let mut sk512 = SecretKey512::ZERO;
    sk512.fill(&[0xAB_u8; falcon::SECRET_KEY_BYTES_512]);
    let mut sk1024 = SecretKey1024::ZERO;
    sk1024.fill(&[0xCD_u8; falcon::SECRET_KEY_BYTES_1024]);
    let sign_scratch_512 = boxed_sign_scratch_512();
    let sign_scratch_1024 = boxed_sign_scratch_1024();
    let kg_scratch_512 = boxed_keygen_scratch_512();
    let kg_scratch_1024 = boxed_keygen_scratch_1024();

    assert_eq!(format!("{sk512:?}"), "SecretKey512(<redacted>)");
    assert_eq!(format!("{sk1024:?}"), "SecretKey1024(<redacted>)");
    assert_eq!(format!("{sign_scratch_512:?}"), "SignScratch512(<redacted>)");
    assert_eq!(format!("{sign_scratch_1024:?}"), "SignScratch1024(<redacted>)");
    assert_eq!(format!("{kg_scratch_512:?}"), "KeygenScratch512(<redacted>)");
    assert_eq!(format!("{kg_scratch_1024:?}"), "KeygenScratch1024(<redacted>)");

    sk512.zeroize();
    assert_eq!(sk512.expose_secret(), &[0_u8; falcon::SECRET_KEY_BYTES_512]);
    sk1024.zeroize();
    assert_eq!(sk1024.expose_secret(), &[0_u8; falcon::SECRET_KEY_BYTES_1024]);
}

#[test]
fn verify_point_rejects_noncanonical_coefficients() {
    let pk512 = decode_hex_array::<{ falcon::PUBLIC_KEY_BYTES_512 }>(PORNIN_512_PK_HEX);
    let msg512 = decode_hex_array::<16>(PORNIN_512_MSG_HEX);
    let sig512 = decode_hex_array::<{ falcon::SIGNATURE_BYTES_512 }>(PORNIN_512_SIG_HEX);
    let mut scratch512 = VerifyScratch512::EMPTY;
    let mut point512 = [0_u16; falcon::DEGREE_512];
    let nonce512 =
        sig512[1..1 + falcon::NONCE_BYTES].first_chunk::<{ falcon::NONCE_BYTES }>().unwrap();
    let mut h512 = HashToPoint::new(nonce512);
    h512.update(&msg512);
    assert!(h512.finish_512(&mut point512));
    assert_eq!(falcon::verify_512_point(&pk512, &point512, &sig512, &mut scratch512), Ok(()));

    let mut aliased512 = point512;
    aliased512[0] = point512[0] + falcon::MODULUS;
    assert_eq!(
        falcon::verify_512_point(&pk512, &aliased512, &sig512, &mut scratch512),
        Err(VerifyError::InvalidSignature)
    );
    let mut exact_mod512 = point512;
    exact_mod512[0] = falcon::MODULUS;
    assert_eq!(
        falcon::verify_512_point(&pk512, &exact_mod512, &sig512, &mut scratch512),
        Err(VerifyError::InvalidSignature)
    );
    let mut tail_bad512 = point512;
    tail_bad512[falcon::DEGREE_512 - 1] = u16::MAX;
    assert_eq!(
        falcon::verify_512_point(&pk512, &tail_bad512, &sig512, &mut scratch512),
        Err(VerifyError::InvalidSignature)
    );

    let pk1024 = decode_hex_array::<{ falcon::PUBLIC_KEY_BYTES_1024 }>(PORNIN_1024_PK_HEX);
    let msg1024 = decode_hex_array::<16>(PORNIN_1024_MSG_HEX);
    let sig1024 = decode_hex_array::<{ falcon::SIGNATURE_BYTES_1024 }>(PORNIN_1024_SIG_HEX);
    let mut scratch1024 = VerifyScratch1024::EMPTY;
    let mut point1024 = [0_u16; falcon::DEGREE_1024];
    let nonce1024 =
        sig1024[1..1 + falcon::NONCE_BYTES].first_chunk::<{ falcon::NONCE_BYTES }>().unwrap();
    let mut h1024 = HashToPoint::new(nonce1024);
    h1024.update(&msg1024);
    assert!(h1024.finish_1024(&mut point1024));
    assert_eq!(falcon::verify_1024_point(&pk1024, &point1024, &sig1024, &mut scratch1024), Ok(()));

    let mut aliased1024 = point1024;
    aliased1024[0] = point1024[0] + falcon::MODULUS;
    assert_eq!(
        falcon::verify_1024_point(&pk1024, &aliased1024, &sig1024, &mut scratch1024),
        Err(VerifyError::InvalidSignature)
    );
    let mut exact_mod1024 = point1024;
    exact_mod1024[0] = falcon::MODULUS;
    assert_eq!(
        falcon::verify_1024_point(&pk1024, &exact_mod1024, &sig1024, &mut scratch1024),
        Err(VerifyError::InvalidSignature)
    );
}

#[test]
fn verify_point_accepts_zero_s2_signature() {
    let pk512 = decode_hex_array::<{ falcon::PUBLIC_KEY_BYTES_512 }>(PORNIN_512_PK_HEX);
    let mut sig512 = [0_u8; falcon::SIGNATURE_BYTES_512];
    sig512[0] = falcon::SIGNATURE_HEADER_512;
    let zero_s2_512 = [0_u16; falcon::DEGREE_512];
    assert!(codec::comp_encode_u16_bits(&zero_s2_512, &mut sig512[1 + falcon::NONCE_BYTES..]));

    let mut scratch512 = VerifyScratch512::EMPTY;
    let zero_point_512 = [0_u16; falcon::DEGREE_512];
    assert_eq!(falcon::verify_512_point(&pk512, &zero_point_512, &sig512, &mut scratch512), Ok(()));

    let mut small_point_512 = zero_point_512;
    small_point_512[0] = 100;
    assert_eq!(
        falcon::verify_512_point(&pk512, &small_point_512, &sig512, &mut scratch512),
        Ok(())
    );
    let huge_point_512 = [6_000_u16; falcon::DEGREE_512];
    assert_eq!(
        falcon::verify_512_point(&pk512, &huge_point_512, &sig512, &mut scratch512),
        Err(VerifyError::NormExceeded)
    );

    let pk1024 = decode_hex_array::<{ falcon::PUBLIC_KEY_BYTES_1024 }>(PORNIN_1024_PK_HEX);
    let mut sig1024 = [0_u8; falcon::SIGNATURE_BYTES_1024];
    sig1024[0] = falcon::SIGNATURE_HEADER_1024;
    let zero_s2_1024 = [0_u16; falcon::DEGREE_1024];
    assert!(codec::comp_encode_u16_bits(&zero_s2_1024, &mut sig1024[1 + falcon::NONCE_BYTES..]));
    let mut scratch1024 = VerifyScratch1024::EMPTY;
    let zero_point_1024 = [0_u16; falcon::DEGREE_1024];
    assert_eq!(
        falcon::verify_1024_point(&pk1024, &zero_point_1024, &sig1024, &mut scratch1024),
        Ok(())
    );
}

#[test]
fn reduce_point_candidate_matches_modulo_exhaustively() {
    for candidate in 0_u16..61_445 {
        assert_eq!(verify::reduce_point_candidate(candidate), candidate % falcon::MODULUS);
    }
}

#[test]
fn mp31_radix4_ntt_and_derived_igm_match_reference() {
    for &prime_idx in &[0_usize, 1, 7, 150, 307] {
        let spec = &mp31::PRIMES[prime_idx];
        let prime = spec.prime();
        let p0i = spec.p0i();
        let r2 = spec.r2();
        for logn in 0_u32..=10 {
            let degree = 1_usize << logn;
            let mut gm = vec![0_u32; degree];
            let mut igm_derived = vec![0_u32; degree];
            let mut igm_direct = vec![0_u32; degree];
            mp31::mp_mkgmigm(logn, spec, &mut gm, &mut igm_derived);
            mp31::mp_mkigm(logn, spec, &mut igm_direct);
            assert_eq!(igm_derived, igm_direct, "prime_idx={prime_idx} logn={logn}");

            let mut poly = vec![0_u32; degree];
            for (index, slot) in poly.iter_mut().enumerate() {
                let idx_u32 = u32::try_from(index).unwrap();
                *slot = (idx_u32.wrapping_mul(1_234_567).wrapping_add(89)) % prime;
            }
            let original = poly.clone();
            mp31::mp_ntt(logn, &mut poly, &gm, spec);
            mp31::mp_intt(logn, &mut poly, &igm_derived, spec);
            assert_eq!(poly, original, "round-trip failed prime_idx={prime_idx} logn={logn}");
        }

        // Negacyclic convolution parity against schoolbook for both even and odd degrees.
        for logn in [4_u32, 5, 6, 7] {
            let degree = 1_usize << logn;
            let mut gm = vec![0_u32; degree];
            let mut igm = vec![0_u32; degree];
            mp31::mp_mkgmigm(logn, spec, &mut gm, &mut igm);
            let mut poly_a = vec![0_u32; degree];
            let mut poly_b = vec![0_u32; degree];
            for index in 0..degree {
                let idx_u32 = u32::try_from(index).unwrap();
                poly_a[index] = (idx_u32.wrapping_mul(997).wrapping_add(13)) % prime;
                poly_b[index] = (idx_u32.wrapping_mul(1_009).wrapping_add(29)) % prime;
            }
            let mut expected = vec![0_i128; degree];
            let prime_i128 = i128::from(prime);
            for (first, &a_val) in poly_a.iter().enumerate() {
                for (second, &b_val) in poly_b.iter().enumerate() {
                    let prod = i128::from(a_val) * i128::from(b_val);
                    if first + second < degree {
                        expected[first + second] += prod;
                    } else {
                        expected[first + second - degree] -= prod;
                    }
                }
            }
            let mut expected_u32 = vec![0_u32; degree];
            for (slot, &value) in expected_u32.iter_mut().zip(&expected) {
                *slot = u32::try_from(value.checked_rem_euclid(prime_i128).unwrap()).unwrap();
            }

            mp31::mp_ntt(logn, &mut poly_a, &gm, spec);
            mp31::mp_ntt(logn, &mut poly_b, &gm, spec);
            for (slot, &rhs) in poly_a.iter_mut().zip(&poly_b) {
                *slot = mp31::mp_mmul(mp31::mp_mmul(*slot, rhs, prime, p0i), r2, prime, p0i);
            }
            mp31::mp_intt(logn, &mut poly_a, &igm, spec);
            assert_eq!(poly_a, expected_u32);
        }
    }
}

#[test]
fn sampler_ber_exp_shift_clamp_and_codec_trim_edges() {
    for raw in 0_u32..=63 {
        assert_eq!(sampler::clamp_ber_exp_shift(raw), raw);
    }
    for &overflow_raw in &[64_u32, 65, 128, 65_599, 65_600, 65_601, 0x0001_0040, 0x7FFF_FFFF] {
        assert_eq!(sampler::clamp_ber_exp_shift(overflow_raw), 63);
    }

    // Branchless `trim_i8_decode` rejects forbidden `-128` at first, middle, and final positions.
    for position in [0_usize, 255, 511] {
        let mut encoded = [0_u8; falcon::DEGREE_512];
        encoded[position] = 0x80;
        let mut decoded = [0_i8; falcon::DEGREE_512];
        assert_eq!(codec::trim_i8_decode(&encoded, &mut decoded, 8), None);
    }
}
