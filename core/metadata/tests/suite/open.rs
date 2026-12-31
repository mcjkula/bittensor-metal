use core::fmt::Write as _;

use bittensor_crypto::hash;
use bittensor_metadata::decode::census::{self, WorkspaceCounts};
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::{DecodeError, OpenError};
use bittensor_metadata::registry::TypeId;

/// Bytes of a type summary record.
const SUMMARY_BYTES: usize = 12 + size_of::<usize>();

/// Expected metadata fields for each fixture and the BLAKE2b-256 digest of each workspace
/// table: type offsets, dense extrinsic types, summaries, children, variant records, active
/// extension offsets, storage offsets, variant children and zero-reachability rows.
const OPENED: [Opened; 7] = [
    Opened {
        bytes: vectors::metadata::ROCOCO_V15,
        required: 99_258,
        spec_name: b"rococo",
        spec_version: 1_021_002,
        transaction_version: 26,
        ss58_prefix: 42,
        call_ty: 8,
        extension_count: 11,
        tables: [
            (12_132, "f81c54cedad2284a5f22cd625eebdcc599af08c1221dbce1b1493840189b0d96"),
            (4_044, "0c5da7c12c4ad7121f5bc5f62a57727e0164f593dfc02d83f18ed30d8ef41a66"),
            (20_220, "0c96fb78eb1a27ff68785e38516ea6e38e7daded9a531ca43783d822541d57e3"),
            (11_820, "98dddfe5b2055cd26ef4e7b59c38a10d9f0c433768608ee0f7dafa613dd2c0b2"),
            (22_968, "6b63a66d5a0d8e8186d4afb917692dbfe29f9f86135da99241f5d3c5fe6ba937"),
            (44, "5f6d4d837e24476536cc57d7079ad7dcc023099d29fc0601f98cf4f12870ebf8"),
            (2_392, "d9a619d5a22ac829cdf8669ac22b2c12960fb0731c7c03cbb48f413188d8c612"),
            (11_532, "d7369f1da9092aa61a944f6ad45fb1a57c828760f5a4c79f132f5d204d08198d"),
            (12_495, "0893118b79b13dbfcd6d78e78a23bb2fc89b7aff0de7884d20f34f900a58a1b7"),
        ],
        content_hash: "fd7ef0bfda54c7458252c071f22df1931a49b9ec737f74fc8cc68eafeb82e97b",
    },
    Opened {
        bytes: vectors::metadata::SUBTENSOR_SPEC419_V15,
        required: 73_246,
        spec_name: b"node-subtensor",
        spec_version: 419,
        transaction_version: 1,
        ss58_prefix: 42,
        call_ty: 251,
        extension_count: 13,
        tables: [
            (9_300, "3ed4d4c29be2aea52abab716ea80befd2c1b7c20dbc5d07b9db7146491a84a8a"),
            (3_100, "49325c9e9cd6263048a2400167edbeac0a12beae8cb35fead574d184de0ea8de"),
            (15_500, "c6db475f718fff2bc781a760f3f3c274e810dc6c3ef74c121e5884fbe11e0c3f"),
            (13_188, "66ad624fc557aa967ef0de7cc20a6697495fc57e2d12d11ff7434944d9db951e"),
            (15_192, "22e2ea58384571cb2e87a59bf059146d696e9303734c3985a989f40f61f45549"),
            (52, "94b9205e758458bd23874a689ad803bddb0b964d2e6fd99bb3935436dcfd32f2"),
            (2_888, "faf62e19a414f520772d4ffff43599c3359b3e51f55d2f0de5442abf4ace8555"),
            (7_696, "daa097d40f8ccd89d93c4928a33b160400011edda22fe0dfef6c3a7b64afec02"),
            (5_655, "832b99323bceb0652c57363091155dfef312c0b1d6da55a243f1b8c0a02b90c0"),
        ],
        content_hash: "1c321d57444b709fd1e8d55c3478a65fd67697035fe0ae03b2bab6ae75f567b5",
    },
    Opened {
        bytes: vectors::metadata::SUBTENSOR_SPEC452_V15,
        required: 76_397,
        spec_name: b"node-subtensor",
        spec_version: 452,
        transaction_version: 1,
        ss58_prefix: 42,
        call_ty: 140,
        extension_count: 13,
        tables: [
            (9_624, "79dd571c71aab7458d58cffde101a2838d8f15a99e3d4e9c80ef4b65557f6822"),
            (3_208, "06090c17b753e8c2b4571c2bccddfb414f5429f751e090ddce3d8d7ed1aafc2e"),
            (16_040, "6de6d5418f671e50d50120bc0c30c6b05b91107cf6d02776808a9414be6362c1"),
            (13_272, "835ee15221b7bd78a4dd48a434e2e627e3b43f3fa6c5d38507678e170b3b2ac3"),
            (15_712, "9a64d1151531c4b406c9c1d30386cc84ea62ad120add3e6443c4e1b8b5779bb0"),
            (52, "03245c19f4f6b5210bc66df9ebe835aaffc884a3045c0d1bfcb4badf48be31d2"),
            (3_048, "2af4d58f42f8220928ff90e83bf3a060758429f6f27320d84df1efaf312dd747"),
            (7_864, "da81a83fdef7d7e0e877fa0e5b95a362a222b6eade67b4ca01968dbec068d7da"),
            (6_902, "d111c09d4366aa3c7c51b94ef77af4a1184611c18408323305a2fbd4b7d83aee"),
        ],
        content_hash: "d64a410df7a824ec79d948d938588f7cb98bf9d104972b527b10e168054a065e",
    },
    Opened {
        bytes: vectors::metadata::SUBTENSOR_SPEC432,
        required: 72_426,
        spec_name: b"node-subtensor",
        spec_version: 432,
        transaction_version: 1,
        ss58_prefix: 42,
        call_ty: 140,
        extension_count: 13,
        tables: [
            (9_252, "e7d638ece95bfc82a003188e5293acc86d6d316c92585129a2f0c87fa5eec23e"),
            (3_084, "12121494dc2d4e1bb7ac58571c6f2ee63f6002717cc416d2a701e1d9dc6bcdb7"),
            (15_420, "7fecca2d9692e91381a1e8b7bbca2af0f9a7b1bd4dd1fc3c475d4a8008a518b2"),
            (12_180, "7c20f7d372563f606e6bb4710536de5dff446f4546708558cdb779a06dfe0396"),
            (15_064, "9183e4407910851d598bb522648f06636efe3908fb3b633e430cbf3ff616fe0a"),
            (52, "9a2223abee4dcf83e37176212d7200aad7ab7b539cf50d35a738c3452eed0f97"),
            (2_800, "3dfd4f4671a8ad29fbc8aa3d41a03dc623e670162395499aff2949990f8cabe4"),
            (7_464, "ec7d66bfd8153ae66841f150c22c9d27f11eec1cdce9f1e3660c25d27b99728b"),
            (6_435, "a1b4d72523b08a3c2ea859ce9091a34b31f97a62faf49861bc6be8295e329f8f"),
        ],
        content_hash: "e0e04d354ba421fa06cfbff51b3bbfc814511edd6eccd4724dfb378eaa73480f",
    },
    Opened {
        bytes: vectors::metadata::POLKADOT_ASSET_HUB_V16,
        required: 122_856,
        spec_name: b"statemint",
        spec_version: 2_005_000,
        transaction_version: 15,
        ss58_prefix: 0,
        call_ty: 8,
        extension_count: 13,
        tables: [
            (14_736, "32cade821af5a604e3baeae2c3c69e49339a4958325c735cd68aa56fa7a8fc46"),
            (4_912, "1164ec564b8e9d161e437bef4f20956b943d0fe3bfc35d20040d8c1489de428d"),
            (24_560, "cbcef45b2135504aca8b385d7c201232b3f3b82dd8b6873bc9e86605c6bc1de4"),
            (15_864, "f173cf7b0fff550e6af80f9689903dd05537c22d5c9f095f8fccdb1be75253b1"),
            (28_416, "576052b0d9a57f1aee9c5a38d1a47c7e677cad97b468858ca93102d3cef39b9f"),
            (52, "7d36c84433bfefd78dc84d85aa6fdfc41cf0cd3b95733d8c13c827c3d52156a2"),
            (2_952, "334abcd9e25715cb85bced0d02d4d7c4d2fa0606cfd745faa871c58f96d3e09a"),
            (15_756, "696acf77925288a171aa131aff49f3e5b99699dfd763e7860ff92372ee220edc"),
            (13_905, "38bbed1be0c750d7431282e459955e19ecdca5610fb6517ec142898e34a37606"),
        ],
        content_hash: "3a73c6ad1d45cfb057404af9be489d84e7eb8e53855363c7f6ebdc50164d750d",
    },
    Opened {
        bytes: vectors::metadata::SUBTENSOR_LARGE_EXTENSIONS,
        required: 106_113,
        spec_name: b"node-subtensor",
        spec_version: 452,
        transaction_version: 1,
        ss58_prefix: 42,
        call_ty: 140,
        extension_count: 2061,
        tables: [
            (9_624, "79dd571c71aab7458d58cffde101a2838d8f15a99e3d4e9c80ef4b65557f6822"),
            (3_208, "06090c17b753e8c2b4571c2bccddfb414f5429f751e090ddce3d8d7ed1aafc2e"),
            (16_040, "6de6d5418f671e50d50120bc0c30c6b05b91107cf6d02776808a9414be6362c1"),
            (13_272, "835ee15221b7bd78a4dd48a434e2e627e3b43f3fa6c5d38507678e170b3b2ac3"),
            (15_712, "9a64d1151531c4b406c9c1d30386cc84ea62ad120add3e6443c4e1b8b5779bb0"),
            (8_244, "c8f1efa2698f51b3d29d5b225294c0c6796395f9eb0f1c2a66fa8924a37e7791"),
            (3_048, "b6dfe11bdf5266a8ead22e17e83d8c9b07af93c44c47275de4685e9ad7bc657e"),
            (7_864, "da81a83fdef7d7e0e877fa0e5b95a362a222b6eade67b4ca01968dbec068d7da"),
            (6_902, "d111c09d4366aa3c7c51b94ef77af4a1184611c18408323305a2fbd4b7d83aee"),
        ],
        content_hash: "bd5dd279ae8c9e0021ca8729fc4b5b23ac9523ad9d720c1b55b58338bbd94aec",
    },
    Opened {
        bytes: subtensor_metadata::METADATA,
        required: 100_600,
        spec_name: b"node-subtensor",
        spec_version: 607,
        transaction_version: 3,
        ss58_prefix: 42,
        call_ty: 162,
        extension_count: 14,
        tables: [
            (11_928, "26e8f1210824f6dc13c28d31283a2cbb95b2650d1d20911e3c94da5907156ec7"),
            (3_976, "4d0bbb19ffe3bea893ab01d48543d0b6140968a10e8c86dee57fdc0b5d51a667"),
            (19_880, "62fda9d5c6a3fb5d9d91ce7dec951004709d4bc0bb83a395c0a0b1b71942ee9b"),
            (17_976, "a729f32c65c762b3208f173d7a532fd361b610197f033a28979a668b236b500b"),
            (20_096, "b45817c812aa88bd03a612c8e591c629f94c22c9663ddc9f101919eb2e50a157"),
            (56, "599075df94d2f776ad6857d0c2d3669741776ad95dbbeb244d30c7bb7da37092"),
            (4_704, "a65ebfbef1150aba626ee976e246e36567ecacae16019f2c7928e12b96a51b61"),
            (11_044, "3f63542125a398d90edb4a2add1567c46fafe74c2ee3d2094ce645e57fedd13f"),
            (9_789, "4116e26a225e0b7771b5fa1a2a76ea7d4a7dd51e1efdb0a90b6bdde01e5eb96b"),
        ],
        content_hash: "2b0def65118a3ed6d52eb13cc63068a61a0322379c49d72a738eac42ba87f1b4",
    },
];

/// One fixture and what opening it yields.
struct Opened {
    bytes: &'static [u8],
    required: usize,
    spec_name: &'static [u8],
    spec_version: u32,
    transaction_version: u32,
    ss58_prefix: u16,
    call_ty: u32,
    extension_count: u32,
    tables: [(usize, &'static str); 9],
    content_hash: &'static str,
}

fn hex(bytes: &[u8]) -> String {
    let mut text = String::new();
    for byte in bytes {
        write!(text, "{byte:02x}").unwrap();
    }
    text
}

fn digest(bytes: &[u8]) -> String {
    let mut output = [0_u8; hash::BLAKE2_256_BYTES];
    hash::blake2_256(bytes, &mut output);
    hex(&output)
}

fn product(left: usize, right: usize) -> usize {
    left.checked_mul(right).unwrap()
}

fn sum(left: usize, right: usize) -> usize {
    left.checked_add(right).unwrap()
}

fn less_one(value: usize) -> usize {
    value.checked_sub(1).unwrap()
}

/// Returns a region of `count` records of `bytes` bytes, compared whole.
fn whole(count: usize, bytes: usize) -> (usize, Option<usize>) {
    (product(count, bytes), Some(product(count, bytes)))
}

/// Returns each workspace region in layout order: the bytes it takes, and the bytes compared
/// from its start, if any.
fn regions(counts: &WorkspaceCounts, extensions: usize) -> [(usize, Option<usize>); 10] {
    let types = counts.type_count;
    let shared = product(types.max(product(counts.names, 3)), 4);
    let row = sum(product(types.div_ceil(8), 2), 1);
    [
        whole(types, 12),
        (shared, Some(product(types, 4))),
        whole(types, SUMMARY_BYTES),
        whole(counts.type_children, 12),
        whole(counts.variants, 8),
        (product(counts.extensions, 4), Some(product(extensions, 4))),
        (product(counts.pallets, 24), None),
        whole(counts.storage, 8),
        whole(counts.variant_children, 4),
        whole(counts.zero_rows, row),
    ]
}

#[test]
fn every_fixture_opens_to_expected_tables_and_configuration() {
    for opened in &OPENED {
        let counts = census::count_workspace(opened.bytes, &mut []).unwrap();
        let size = census::workspace_len(opened.bytes).unwrap();
        assert_eq!(size, opened.required);
        let mut workspace = vec![0_u8; size];
        let mut offset = workspace.as_ptr().align_offset(4);
        let mut required = 0;
        let metadata =
            Metadata::open(opened.bytes, &mut workspace, &mut required).unwrap().unwrap();
        assert_eq!(required, opened.required);
        assert_eq!(metadata.spec_name(), opened.spec_name);
        assert_eq!(metadata.spec_version(), opened.spec_version);
        assert_eq!(metadata.transaction_version(), opened.transaction_version);
        assert_eq!(metadata.ss58_prefix(), opened.ss58_prefix);
        assert_eq!(metadata.call_ty(), TypeId::new(opened.call_ty));
        assert_eq!(metadata.extension_count(), Some(opened.extension_count));
        assert_eq!(hex(&metadata.content_hash()), opened.content_hash);
        let extensions = usize::try_from(opened.extension_count).unwrap();
        let mut compared = Vec::new();
        for (taken, length) in regions(&counts, extensions) {
            if let Some(length) = length {
                compared.push((length, digest(&workspace[offset..sum(offset, length)])));
            }
            offset = sum(offset, taken);
        }
        let expected: Vec<_> =
            opened.tables.iter().map(|&(length, digest)| (length, String::from(digest))).collect();
        assert_eq!(compared, expected);
    }
}

#[test]
fn a_short_workspace_reports_the_size_and_decodes_nothing() {
    for opened in &OPENED {
        let mut workspace = vec![0_u8; less_one(opened.required)];
        let mut required = 0;
        let result = Metadata::open(opened.bytes, &mut workspace, &mut required);
        assert_eq!(result, Ok(None));
        assert_eq!(required, opened.required);
        let mut short = vec![0_u8; less_one(opened.required)];
        assert_eq!(Metadata::init(opened.bytes, &mut short), Err(OpenError::InsufficientWorkspace));
    }
}

#[test]
fn a_one_byte_extension_is_malformed_with_the_size_reported() {
    for opened in &OPENED {
        let mut extended = Vec::from(opened.bytes);
        extended.push(0);
        let mut workspace = vec![0_u8; opened.required];
        let mut required = 0;
        assert_eq!(
            Metadata::open(&extended, &mut workspace, &mut required),
            Err(OpenError::MalformedMetadata(DecodeError::Malformed))
        );
        assert_eq!(required, opened.required);
    }
}

#[test]
fn a_one_byte_truncation_is_malformed_before_any_size_is_reported() {
    for opened in &OPENED {
        let truncated = &opened.bytes[..less_one(opened.bytes.len())];
        let mut workspace = vec![0_u8; opened.required];
        let mut required = 0;
        assert_eq!(
            Metadata::open(truncated, &mut workspace, &mut required),
            Err(OpenError::MalformedMetadata(DecodeError::Malformed))
        );
        assert_eq!(required, 0);
    }
}
