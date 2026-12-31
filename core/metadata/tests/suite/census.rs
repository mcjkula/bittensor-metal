use bittensor_metadata::decode::DecodeError;
use bittensor_metadata::decode::census::{self, SizeError, WorkspaceCounts};

/// The error of malformed bytes after a valid header.
const MALFORMED: SizeError = SizeError::MalformedMetadata(DecodeError::Malformed);

const FIXTURES: [Fixture; 7] = [
    Fixture {
        name: "rococo_v15",
        bytes: vectors::metadata::ROCOCO_V15,
        counts: [1011, 985, 49, 2871, 2883, 67, 299, 11, 257],
        size: 99_258,
    },
    Fixture {
        name: "subtensor_spec419_v15",
        bytes: vectors::metadata::SUBTENSOR_SPEC419_V15,
        counts: [775, 1099, 29, 1899, 1924, 28, 361, 13, 257],
        size: 73_246,
    },
    Fixture {
        name: "subtensor_spec452_v15",
        bytes: vectors::metadata::SUBTENSOR_SPEC452_V15,
        counts: [802, 1106, 34, 1964, 1966, 28, 381, 13, 257],
        size: 76_397,
    },
    Fixture {
        name: "subtensor_spec432",
        bytes: vectors::metadata::SUBTENSOR_SPEC432,
        counts: [771, 1015, 33, 1883, 1866, 28, 350, 13, 257],
        size: 72_426,
    },
    Fixture {
        name: "polkadot_asset_hub_v16",
        bytes: vectors::metadata::POLKADOT_ASSET_HUB_V16,
        counts: [1228, 1322, 45, 3552, 3939, 70, 369, 18, 257],
        size: 122_856,
    },
    Fixture {
        name: "subtensor_large_extensions",
        bytes: vectors::metadata::SUBTENSOR_LARGE_EXTENSIONS,
        counts: [802, 1106, 34, 1964, 1966, 28, 381, 2061, 2061],
        size: 106_113,
    },
    Fixture {
        name: "subtensor_pinned_v16",
        bytes: subtensor_metadata::METADATA,
        counts: [994, 1498, 39, 2512, 2761, 32, 588, 14, 363],
        size: 100_600,
    },
];

/// One fixture with its counts and its workspace size.
struct Fixture {
    name: &'static str,
    bytes: &'static [u8],
    counts: [usize; 9],
    size: usize,
}

fn as_array(counts: &WorkspaceCounts) -> [usize; 9] {
    [
        counts.type_count,
        counts.type_children,
        counts.zero_rows,
        counts.variants,
        counts.variant_children,
        counts.pallets,
        counts.storage,
        counts.extensions,
        counts.names,
    ]
}

#[test]
fn every_fixture_counts_expected_tables_and_workspace_len() {
    let mut work = vec![0_u8; 1_usize << 20_u32];
    for fixture in &FIXTURES {
        let counts = census::count_workspace(fixture.bytes, &mut work).unwrap();
        assert_eq!(as_array(&counts), fixture.counts, "{}", fixture.name);
        assert_eq!(census::workspace_len(fixture.bytes), Ok(fixture.size), "{}", fixture.name);
    }
}

#[test]
fn zero_rows_do_not_depend_on_the_work_buffer_length() {
    let mut work = vec![0_u8; 1_usize << 12_u32];
    for fixture in &FIXTURES {
        for length in [0, 255, 256, 257, 300, 1_usize << 12_u32] {
            let counts = census::count_workspace(fixture.bytes, &mut work[..length]).unwrap();
            assert_eq!(as_array(&counts), fixture.counts, "{} {length}", fixture.name);
        }
    }
}

#[test]
fn a_one_byte_truncation_of_every_fixture_is_malformed() {
    for fixture in &FIXTURES {
        let truncated = &fixture.bytes[..fixture.bytes.len() - 1];
        assert_eq!(census::workspace_len(truncated), Err(MALFORMED), "{}", fixture.name);
    }
}

#[test]
fn a_one_byte_extension_of_every_fixture_leaves_its_counts_unchanged() {
    for fixture in &FIXTURES {
        let mut extended = Vec::from(fixture.bytes);
        extended.push(0);
        let counts = census::count_workspace(&extended, &mut []).unwrap();
        assert_eq!(as_array(&counts), fixture.counts, "{}", fixture.name);
    }
}

#[test]
fn every_truncation_of_the_pinned_metadata_is_rejected() {
    let bytes = subtensor_metadata::METADATA;
    let mut work = vec![0_u8; 1_usize << 12_u32];
    for length in (0..bytes.len()).step_by(97) {
        assert!(census::count_workspace(&bytes[..length], &mut work).is_err(), "{length}");
    }
}
