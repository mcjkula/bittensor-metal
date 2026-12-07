//! Deterministic POSIX.1-1988 `ustar` archive writer.
//!
//! Every entry carries normalized metadata (`uid = 0`, `gid = 0`, `mtime = 0`, empty `uname` and
//! `gname`, and mode `0o755` for directories and executables or `0o644` for regular files) so
//! identical inputs produce byte-identical archives across hosts and runs.

use core::hash::BuildHasher;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use crate::manifest::{Entry, EntryContent, FileMode};

/// Size of one `ustar` block in bytes.
pub(crate) const BLOCK_BYTES: usize = 512;

/// Longest `name` field in a `ustar` header.
pub(crate) const MAX_NAME_LEN: usize = 100;

/// Longest `prefix` field in a `ustar` header.
pub(crate) const MAX_PREFIX_LEN: usize = 155;

/// Longest path representable in a `ustar` header (`prefix` + `/` + `name`).
pub(crate) const MAX_USTAR_PATH_LEN: usize = MAX_PREFIX_LEN + 1 + MAX_NAME_LEN;

/// Maximum file size accepted by the archive writer (64 MiB).
pub(crate) const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// Chunk buffer size used when streaming file contents into the archive.
const COPY_BUFFER_BYTES: usize = 8_192;

/// Header offset of the octal file mode field.
const MODE_OFFSET: usize = 100;

/// Header offset of the octal user identifier field.
const UID_OFFSET: usize = 108;

/// Header offset of the octal group identifier field.
const GID_OFFSET: usize = 116;

/// Header offset of the octal byte-length field.
const SIZE_OFFSET: usize = 124;

/// Number of octal digits in the byte-length field.
const SIZE_DIGITS: usize = 11;

/// Header offset of the octal modification-time field.
const MTIME_OFFSET: usize = 136;

/// Header offset of the header checksum field.
const CHECKSUM_OFFSET: usize = 148;

/// Length of the header checksum field.
const CHECKSUM_LEN: usize = 8;

/// Number of octal digits in the checksum field.
const CHECKSUM_DIGITS: usize = 6;

/// Offset of the NUL byte that terminates the checksum digits.
const CHECKSUM_NUL_OFFSET: usize = 154;

/// Header offset of the single-byte entry type flag.
const TYPEFLAG_OFFSET: usize = 156;

/// Header offset of the `ustar\0` magic field.
const MAGIC_OFFSET: usize = 257;

/// Header offset of the `00` version field.
const VERSION_OFFSET: usize = 263;

/// Header offset of the device major number field.
const DEVMAJOR_OFFSET: usize = 329;

/// Header offset of the device minor number field.
const DEVMINOR_OFFSET: usize = 337;

/// Header offset of the path prefix field.
const PREFIX_OFFSET: usize = 345;

/// Octal mode string for a regular non-executable file (`0o644`).
const MODE_REGULAR: &[u8; 8] = b"0000644\0";

/// Octal mode string for a directory or executable regular file (`0o755`).
const MODE_EXECUTABLE: &[u8; 8] = b"0000755\0";

/// Normalized zero octal value for 8-byte fields (`uid`, `gid`, `devmajor`, `devminor`).
const ZERO_OCTAL_8: &[u8; 8] = b"0000000\0";

/// Normalized zero octal value for 12-byte fields (`mtime`).
const ZERO_OCTAL_12: &[u8; 12] = b"00000000000\0";

/// POSIX.1-1988 `ustar` magic bytes.
const USTAR_MAGIC: &[u8; 6] = b"ustar\0";

/// POSIX.1-1988 `ustar` version bytes.
const USTAR_VERSION: &[u8; 2] = b"00";

/// Type flag for a regular file.
const TYPEFLAG_FILE: u8 = b'0';

/// Type flag for a directory.
const TYPEFLAG_DIRECTORY: u8 = b'5';

/// Bitmask for a byte count modulo [`BLOCK_BYTES`].
const BLOCK_MASK: u64 = 511;

/// Header kind determining the type flag and normalized mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HeaderKind {
    /// Directory (`typeflag = '5'`, `mode = 0o755`).
    Directory,
    /// Executable regular file (`typeflag = '0'`, `mode = 0o755`).
    Executable,
    /// Regular file (`typeflag = '0'`, `mode = 0o644`).
    File,
}

/// Reasons writing a `ustar` archive fails.
#[derive(Debug)]
pub(crate) enum UstarError {
    /// The output directory or staging file cannot be created.
    Create(io::Error),
    /// An archive entry path is empty or contains a NUL byte.
    InvalidPath,
    /// A source file cannot be opened.
    Open(io::Error),
    /// An entry path does not fit in the `ustar` `prefix` and `name` fields.
    PathTooLong,
    /// Reading bytes from a source file failed.
    Read(io::Error),
    /// Renaming the staging file over the output path failed.
    Rename(io::Error),
    /// A source file's byte count differed from the size recorded in its header.
    SizeMismatch {
        /// Byte count written to the header.
        expected: u64,
        /// Byte count read from the file.
        found: u64,
    },
    /// A file size exceeds the `ustar` limit.
    SizeTooLarge,
    /// Writing bytes to the archive failed.
    Write(io::Error),
}

/// Splits `full_path` into `ustar` `(prefix, name)` components.
///
/// Paths of at most [`MAX_NAME_LEN`] bytes sit in `name` with an empty `prefix`. Longer paths are
/// split at a `/` boundary so `prefix` holds at most [`MAX_PREFIX_LEN`] bytes and `name` holds
/// between 1 and [`MAX_NAME_LEN`] bytes.
pub(crate) fn split_path(full_path: &str) -> Result<(&str, &str), UstarError> {
    let bytes = full_path.as_bytes();
    if bytes.is_empty() || bytes.contains(&0_u8) {
        return Err(UstarError::InvalidPath);
    }
    if bytes.len() <= MAX_NAME_LEN {
        return Ok(("", full_path));
    }
    if bytes.len() > MAX_USTAR_PATH_LEN {
        return Err(UstarError::PathTooLong);
    }
    let min_split = bytes.len().saturating_sub(MAX_NAME_LEN + 1).max(1_usize);
    let max_split = MAX_PREFIX_LEN.min(bytes.len().saturating_sub(2_usize));
    let window = bytes.get(min_split..=max_split).ok_or(UstarError::PathTooLong)?;
    let relative_slash =
        window.iter().rposition(|&byte| byte == b'/').ok_or(UstarError::PathTooLong)?;
    let split = min_split.saturating_add(relative_slash);
    let prefix = full_path.get(..split).ok_or(UstarError::PathTooLong)?;
    let name = full_path.get(split.saturating_add(1_usize)..).ok_or(UstarError::PathTooLong)?;
    Ok((prefix, name))
}

/// Encodes one 512-byte POSIX `ustar` header into `block` without heap allocation.
pub(crate) fn encode_header(
    full_path: &str,
    kind: HeaderKind,
    size: u64,
    block: &mut [u8; BLOCK_BYTES],
) -> Result<(), UstarError> {
    if size > MAX_FILE_BYTES {
        return Err(UstarError::SizeTooLarge);
    }
    let (prefix, name) = split_path(full_path)?;
    *block = [0_u8; BLOCK_BYTES];
    write_bytes(block, 0_usize, name.as_bytes());
    let (mode, typeflag) = match kind {
        HeaderKind::Directory => (MODE_EXECUTABLE, TYPEFLAG_DIRECTORY),
        HeaderKind::Executable => (MODE_EXECUTABLE, TYPEFLAG_FILE),
        HeaderKind::File => (MODE_REGULAR, TYPEFLAG_FILE),
    };
    write_bytes(block, MODE_OFFSET, mode);
    write_bytes(block, UID_OFFSET, ZERO_OCTAL_8);
    write_bytes(block, GID_OFFSET, ZERO_OCTAL_8);
    write_octal(block, SIZE_OFFSET, SIZE_DIGITS, size)?;
    write_bytes(block, MTIME_OFFSET, ZERO_OCTAL_12);
    write_bytes(block, CHECKSUM_OFFSET, &[b' '; CHECKSUM_LEN]);
    if let Some(slot) = block.get_mut(TYPEFLAG_OFFSET) {
        *slot = typeflag;
    }
    write_bytes(block, MAGIC_OFFSET, USTAR_MAGIC);
    write_bytes(block, VERSION_OFFSET, USTAR_VERSION);
    write_bytes(block, DEVMAJOR_OFFSET, ZERO_OCTAL_8);
    write_bytes(block, DEVMINOR_OFFSET, ZERO_OCTAL_8);
    write_bytes(block, PREFIX_OFFSET, prefix.as_bytes());
    let mut sum: u32 = 0_u32;
    for &byte in block.iter() {
        sum = sum.saturating_add(u32::from(byte));
    }
    write_octal(block, CHECKSUM_OFFSET, CHECKSUM_DIGITS, u64::from(sum))?;
    if let Some(nul_slot) = block.get_mut(CHECKSUM_NUL_OFFSET) {
        *nul_slot = 0_u8;
    }
    Ok(())
}

/// Writes the complete `ustar` archive rooted at `prefix` for `entries` into `output` and flushes
/// `output`.
pub(crate) fn write_archive<W: Write>(
    prefix: &str,
    entries: &[Entry],
    output: &mut W,
) -> Result<(), UstarError> {
    if prefix.is_empty() || prefix.as_bytes().contains(&b'/') || prefix.as_bytes().contains(&0_u8) {
        return Err(UstarError::InvalidPath);
    }
    let mut header = [0_u8; BLOCK_BYTES];
    let mut copy_buffer = [0_u8; COPY_BUFFER_BYTES];
    let mut path_buffer = String::with_capacity(MAX_USTAR_PATH_LEN);

    path_buffer.push_str(prefix);
    path_buffer.push('/');
    encode_header(&path_buffer, HeaderKind::Directory, 0_u64, &mut header)?;
    output.write_all(&header).map_err(UstarError::Write)?;

    for entry in entries {
        path_buffer.clear();
        path_buffer.push_str(prefix);
        path_buffer.push('/');
        path_buffer.push_str(&entry.archive_path);
        match &entry.content {
            EntryContent::Directory => {
                path_buffer.push('/');
                encode_header(&path_buffer, HeaderKind::Directory, 0_u64, &mut header)?;
                output.write_all(&header).map_err(UstarError::Write)?;
            }
            EntryContent::File { mode, size, source } => {
                let header_kind = match *mode {
                    FileMode::Executable => HeaderKind::Executable,
                    FileMode::Regular => HeaderKind::File,
                };
                encode_header(&path_buffer, header_kind, *size, &mut header)?;
                output.write_all(&header).map_err(UstarError::Write)?;
                let mut file = File::open(source).map_err(UstarError::Open)?;
                stream_file_bytes(&mut file, *size, &mut copy_buffer, output)?;
            }
        }
    }

    let zero_block = [0_u8; BLOCK_BYTES];
    output.write_all(&zero_block).map_err(UstarError::Write)?;
    output.write_all(&zero_block).map_err(UstarError::Write)?;
    output.flush().map_err(UstarError::Write)
}

/// Writes the archive atomically to `target`: stages beside `target`, syncs, and renames.
///
/// On any failure after the staging file is created, the staging file is removed and `target` is
/// left untouched.
pub(crate) fn write_atomic<S: BuildHasher>(
    target: &Path,
    prefix: &str,
    entries: &[Entry],
    keys: &S,
) -> Result<(), UstarError> {
    if let Some(parent) = target.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(UstarError::Create)?;
    }
    let mut staging_name = OsString::from(target);
    staging_name.push(format!(".{:016x}", keys.hash_one(target)));
    let staging = PathBuf::from(staging_name);
    let file = File::create_new(&staging).map_err(UstarError::Create)?;
    let result = write_staged(file, prefix, entries)
        .and_then(|()| fs::rename(&staging, target).map_err(UstarError::Rename));
    if result.is_err() {
        // reason: the first failure is the one reported; a staging file left behind names its target.
        fs::remove_file(&staging).unwrap_or(());
    }
    result
}

/// Streams exactly `expected_size` bytes from `reader` into `output` using `buffer`, then writes
/// zero padding to reach a multiple of [`BLOCK_BYTES`].
fn stream_file_bytes<R: Read, W: Write>(
    reader: &mut R,
    expected_size: u64,
    buffer: &mut [u8; COPY_BUFFER_BYTES],
    output: &mut W,
) -> Result<(), UstarError> {
    let mut bounded = reader.take(expected_size.saturating_add(1_u64));
    let mut written: u64 = 0_u64;
    // Bound: `bounded` yields at most `expected_size + 1` bytes before returning `Ok(0)`.
    loop {
        let count = match bounded.read(buffer) {
            Ok(0_usize) => break,
            Ok(count) => count,
            Err(source) if source.kind() == io::ErrorKind::Interrupted => continue,
            Err(source) => return Err(UstarError::Read(source)),
        };
        let chunk_len = u64::try_from(count).unwrap_or(u64::MAX);
        written = written.saturating_add(chunk_len);
        if written > expected_size {
            return Err(UstarError::SizeMismatch { expected: expected_size, found: written });
        }
        if let Some(chunk) = buffer.get(..count) {
            output.write_all(chunk).map_err(UstarError::Write)?;
        }
    }
    if written != expected_size {
        return Err(UstarError::SizeMismatch { expected: expected_size, found: written });
    }
    let remainder = usize::try_from(expected_size & BLOCK_MASK).unwrap_or(0_usize);
    if remainder != 0_usize {
        let padding_len = BLOCK_BYTES.saturating_sub(remainder);
        let zeros = [0_u8; BLOCK_BYTES];
        if let Some(padding) = zeros.get(..padding_len) {
            output.write_all(padding).map_err(UstarError::Write)?;
        }
    }
    Ok(())
}

/// Writes the archive to the newly created staging `file`, flushes the buffer, and syncs storage.
fn write_staged(file: File, prefix: &str, entries: &[Entry]) -> Result<(), UstarError> {
    let mut writer = BufWriter::new(file);
    write_archive(prefix, entries, &mut writer)?;
    let synced = writer.into_inner().map_err(|failure| UstarError::Write(failure.into_error()))?;
    synced.sync_all().map_err(UstarError::Write)
}

/// Copies `source` into `block` starting at `offset`.
fn write_bytes(block: &mut [u8; BLOCK_BYTES], offset: usize, source: &[u8]) {
    if let Some(target) = block.get_mut(offset..offset.saturating_add(source.len())) {
        // reason: `target` was sliced to `offset..offset + source.len()`, so both slices have length `source.len()`.
        for (destination, &byte) in target.iter_mut().zip(source) {
            *destination = byte;
        }
    }
}

/// Writes `value` as `digits` zero-padded octal ASCII digits into `block` starting at `offset`.
fn write_octal(
    block: &mut [u8; BLOCK_BYTES],
    offset: usize,
    digits: usize,
    value: u64,
) -> Result<(), UstarError> {
    let mut remaining = value;
    if let Some(target) = block.get_mut(offset..offset.saturating_add(digits)) {
        for slot in target.iter_mut().rev() {
            // reason: `remaining & 7` lies in `0..=7`, so `b'0' + digit` is an octal ASCII digit.
            let digit = u8::try_from(remaining & 7_u64).unwrap_or(0_u8);
            *slot = b'0'.saturating_add(digit);
            remaining >>= 3_u32;
        }
    }
    if remaining != 0_u64 {
        return Err(UstarError::SizeTooLarge);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use core::hash::BuildHasherDefault;
    use std::collections::hash_map::DefaultHasher;
    use std::fs::OpenOptions;

    use allocators::{AllocationCounts, CountingSystem};

    use super::*;

    /// Creates a file containing `content` at `path`, truncating any previous copy.
    fn write_test_file(path: &Path, content: &[u8]) {
        let mut file =
            OpenOptions::new().write(true).create(true).truncate(true).open(path).unwrap();
        file.write_all(content).unwrap();
    }

    #[test]
    fn split_path_keeps_paths_up_to_100_bytes_in_name() {
        let exact = "a".repeat(MAX_NAME_LEN);
        assert_eq!(split_path(&exact).unwrap(), ("", exact.as_str()));
    }

    #[test]
    fn split_path_splits_paths_over_100_bytes_across_prefix_and_name() {
        let long = format!("prefix/{}", "b".repeat(MAX_NAME_LEN));
        assert_eq!(split_path(&long).unwrap(), ("prefix", "b".repeat(MAX_NAME_LEN).as_str()));

        let max = format!("{}/{}", "p".repeat(MAX_PREFIX_LEN), "n".repeat(MAX_NAME_LEN));
        assert_eq!(max.len(), MAX_USTAR_PATH_LEN);
        assert_eq!(
            split_path(&max).unwrap(),
            ("p".repeat(MAX_PREFIX_LEN).as_str(), "n".repeat(MAX_NAME_LEN).as_str())
        );
    }

    #[test]
    fn split_path_rejects_paths_past_the_ustar_limit_or_with_overlong_names() {
        let too_long = format!("{}/{}", "p".repeat(MAX_PREFIX_LEN + 1), "n".repeat(MAX_NAME_LEN));
        assert!(matches!(split_path(&too_long), Err(UstarError::PathTooLong)));

        let long_leaf = format!("dir/{}", "f".repeat(MAX_NAME_LEN + 1));
        assert!(matches!(split_path(&long_leaf), Err(UstarError::PathTooLong)));

        let no_slash = "x".repeat(MAX_NAME_LEN + 1);
        assert!(matches!(split_path(&no_slash), Err(UstarError::PathTooLong)));

        assert!(matches!(split_path(""), Err(UstarError::InvalidPath)));
        assert!(matches!(split_path("a\0b"), Err(UstarError::InvalidPath)));
    }

    #[test]
    fn split_path_handles_a_long_directory_ending_in_a_slash() {
        let directory = format!("root/{}/", "d".repeat(98));
        assert_eq!(directory.len(), 104);
        let (prefix, name) = split_path(&directory).unwrap();
        assert_eq!(prefix, "root");
        assert_eq!(name, format!("{}/", "d".repeat(98)));
    }

    #[test]
    fn encode_header_writes_deterministic_posix_ustar_fields_and_checksum() {
        let mut block = [0_u8; BLOCK_BYTES];
        encode_header("pkg-0.1.0/src/lib.rs", HeaderKind::File, 513_u64, &mut block).unwrap();
        assert_eq!(&block[0..20], b"pkg-0.1.0/src/lib.rs");
        assert_eq!(block[20], 0_u8);
        assert_eq!(&block[MODE_OFFSET..MODE_OFFSET + 8], b"0000644\0");
        assert_eq!(&block[UID_OFFSET..UID_OFFSET + 8], b"0000000\0");
        assert_eq!(&block[GID_OFFSET..GID_OFFSET + 8], b"0000000\0");
        assert_eq!(&block[SIZE_OFFSET..SIZE_OFFSET + 12], b"00000001001\0");
        assert_eq!(&block[MTIME_OFFSET..MTIME_OFFSET + 12], b"00000000000\0");
        assert_eq!(block[TYPEFLAG_OFFSET], b'0');
        assert_eq!(&block[MAGIC_OFFSET..MAGIC_OFFSET + 6], b"ustar\0");
        assert_eq!(&block[VERSION_OFFSET..VERSION_OFFSET + 2], b"00");
        assert_eq!(&block[265..329], &[0_u8; 64]);
        assert_eq!(&block[DEVMAJOR_OFFSET..DEVMAJOR_OFFSET + 8], b"0000000\0");
        assert_eq!(&block[DEVMINOR_OFFSET..DEVMINOR_OFFSET + 8], b"0000000\0");
        assert_eq!(block[CHECKSUM_NUL_OFFSET], 0_u8);
        assert_eq!(block[CHECKSUM_NUL_OFFSET + 1], b' ');

        let stored = core::str::from_utf8(&block[CHECKSUM_OFFSET..CHECKSUM_OFFSET + 6]).unwrap();
        let parsed = u32::from_str_radix(stored, 8).unwrap();
        let mut verify_block = block;
        for slot in &mut verify_block[CHECKSUM_OFFSET..CHECKSUM_OFFSET + CHECKSUM_LEN] {
            *slot = b' ';
        }
        let expected: u32 = verify_block.iter().map(|&byte| u32::from(byte)).sum();
        assert_eq!(parsed, expected);
    }

    #[test]
    fn encode_header_distinguishes_directories_and_executables_and_checks_size_limit() {
        let mut directory = [0_u8; BLOCK_BYTES];
        encode_header("pkg-0.1.0/", HeaderKind::Directory, 0_u64, &mut directory).unwrap();
        assert_eq!(&directory[MODE_OFFSET..MODE_OFFSET + 8], b"0000755\0");
        assert_eq!(directory[TYPEFLAG_OFFSET], b'5');

        let mut executable = [0_u8; BLOCK_BYTES];
        encode_header("pkg-0.1.0/run.sh", HeaderKind::Executable, MAX_FILE_BYTES, &mut executable)
            .unwrap();
        assert_eq!(&executable[MODE_OFFSET..MODE_OFFSET + 8], b"0000755\0");
        assert_eq!(executable[TYPEFLAG_OFFSET], b'0');

        let too_large = encode_header(
            "pkg-0.1.0/huge.bin",
            HeaderKind::File,
            MAX_FILE_BYTES + 1_u64,
            &mut executable,
        );
        assert!(matches!(too_large, Err(UstarError::SizeTooLarge)));
    }

    #[test]
    fn stream_file_bytes_pads_to_512_byte_blocks_and_detects_size_mismatch() {
        let mut buffer = [0_u8; COPY_BUFFER_BYTES];
        for (length, expected_total) in
            [(0_usize, 0_usize), (1, 512), (511, 512), (512, 512), (513, 1024)]
        {
            let payload = vec![0x5A_u8; length];
            let mut input = payload.as_slice();
            let mut output = Vec::new();
            stream_file_bytes(&mut input, u64::try_from(length).unwrap(), &mut buffer, &mut output)
                .unwrap();
            assert_eq!(output.len(), expected_total);
            assert_eq!(&output[..length], payload.as_slice());
            assert!(output[length..].iter().all(|&byte| byte == 0_u8));
        }

        let short_data = b"abc";
        let mut short_reader = short_data.as_slice();
        let mut output = Vec::new();
        let short_result = stream_file_bytes(&mut short_reader, 4_u64, &mut buffer, &mut output);
        assert!(matches!(short_result, Err(UstarError::SizeMismatch { expected: 4, found: 3 })));

        let long_data = b"abcde";
        let mut long_reader = long_data.as_slice();
        output.clear();
        let long_result = stream_file_bytes(&mut long_reader, 4_u64, &mut buffer, &mut output);
        assert!(matches!(long_result, Err(UstarError::SizeMismatch { expected: 4, found: 5 })));
    }

    #[test]
    fn write_archive_is_reproducible_and_rejects_invalid_prefix_and_missing_source() {
        let directory = Path::new("/tmp/source-package-ustar-repro");
        fs::create_dir_all(directory).unwrap();
        let file_path = directory.join("hello.txt");
        write_test_file(&file_path, b"hello world\n");
        let entries = [
            Entry { archive_path: String::from("dir"), content: EntryContent::Directory },
            Entry {
                archive_path: String::from("dir/hello.txt"),
                content: EntryContent::File {
                    mode: FileMode::Regular,
                    size: 12_u64,
                    source: file_path.clone(),
                },
            },
        ];
        let mut first = Vec::new();
        let mut second = Vec::new();
        write_archive("pkg-0.1.0", &entries, &mut first).unwrap();
        write_archive("pkg-0.1.0", &entries, &mut second).unwrap();
        assert_eq!(first, second);
        // Root dir header + dir header + file header + 1 data block + 2 zero blocks = 6 * 512.
        assert_eq!(first.len(), 6 * BLOCK_BYTES);
        assert!(first[4 * BLOCK_BYTES..].iter().all(|&byte| byte == 0_u8));

        assert!(matches!(
            write_archive("bad/prefix", &entries, &mut first),
            Err(UstarError::InvalidPath)
        ));

        let missing = [Entry {
            archive_path: String::from("gone.txt"),
            content: EntryContent::File {
                mode: FileMode::Regular,
                size: 1_u64,
                source: directory.join("does-not-exist"),
            },
        }];
        assert!(matches!(
            write_archive("pkg-0.1.0", &missing, &mut first),
            Err(UstarError::Open(_))
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn write_atomic_removes_staging_file_and_leaves_target_intact_when_rename_fails() {
        let directory = Path::new("/tmp/source-package-ustar-atomic");
        if directory.exists() {
            fs::remove_dir_all(directory).unwrap();
        }
        let target_dir = directory.join("existing-dir");
        fs::create_dir_all(&target_dir).unwrap();
        let keys: BuildHasherDefault<DefaultHasher> = BuildHasherDefault::new();
        let result = write_atomic(&target_dir, "pkg-0.1.0", &[], &keys);
        assert!(matches!(result, Err(UstarError::Rename(_))));
        assert!(target_dir.is_dir());

        let remaining: Vec<_> = fs::read_dir(directory).unwrap().collect();
        assert_eq!(remaining.len(), 1);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn write_archive_reports_a_full_output_buffer() {
        let mut storage = [0_u8; 128];
        let mut output: &mut [u8] = &mut storage;
        let result = write_archive("pkg-0.1.0", &[], &mut output);
        assert!(matches!(result, Err(UstarError::Write(_))));
    }

    #[test]
    fn hot_path_header_encoding_and_streaming_make_zero_heap_allocations() {
        let mut block = [0_u8; BLOCK_BYTES];
        let mut copy_buffer = [0_u8; COPY_BUFFER_BYTES];
        let payload = [0x42_u8; 1_000];
        let mut output = Vec::with_capacity(4_096);

        encode_header(
            "bittensor-metal-0.1.0/core/scale/src/lib.rs",
            HeaderKind::File,
            1_000_u64,
            &mut block,
        )
        .unwrap();
        let mut reader = payload.as_slice();
        stream_file_bytes(&mut reader, 1_000_u64, &mut copy_buffer, &mut output).unwrap();
        output.clear();

        let before = CountingSystem::counts();
        encode_header(
            "bittensor-metal-0.1.0/tests/runtime/golden/subtensor/interface/src/registry/tuples/pallet_subtensor_rpc_info_metagraph_selective_metagraph_commitments_view_some_value_item.rs",
            HeaderKind::File,
            1_000_u64,
            &mut block,
        )
        .unwrap();
        let mut second_reader = payload.as_slice();
        stream_file_bytes(&mut second_reader, 1_000_u64, &mut copy_buffer, &mut output).unwrap();
        let after = CountingSystem::counts();

        assert_eq!(output.len(), 1_024);
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }
}
