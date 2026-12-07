//! Collects the deterministic, sorted archive manifest from git-tracked files and a vendored
//! dependency tree.
//!
//! Only the explicit tracked-file allowlist and the isolated vendor directory enter the manifest,
//! so untracked files and directories in the checkout root are excluded by construction.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read as _};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::ustar;

/// Program queried for tracked checkout files.
const GIT_PROGRAM: &str = "git";

/// Archive mount directory for vendored Cargo sources.
const VENDOR_PREFIX: &str = "vendor";

/// Maximum byte length accepted from `git ls-files --cached -z`.
pub(crate) const MAX_FILE_LIST_BYTES: u64 = 16 * 1024 * 1024;

/// Maximum number of entries collected into one archive manifest.
pub(crate) const MAX_ENTRIES: usize = 65_536;

/// Maximum directory nesting depth walked under the vendor root.
pub(crate) const MAX_WALK_DEPTH: u8 = 64;

/// Remaining directory nesting budget of a recursive vendor walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Depth {
    /// Directory levels that may still be entered.
    remaining: u8,
}

impl Depth {
    /// Standard walk budget for the vendor tree.
    pub(crate) const ROOT: Self = Self { remaining: MAX_WALK_DEPTH };

    /// Spends one nesting level, or returns `None` when the budget is exhausted.
    const fn descend(self) -> Option<Self> {
        match self.remaining.checked_sub(1_u8) {
            Some(remaining) => Some(Self { remaining }),
            None => None,
        }
    }
}

/// POSIX `st_mode` file-type bitmask (`S_IFMT`).
const FILE_TYPE_MASK: u32 = 0o170_000;

/// POSIX `st_mode` value for a regular file (`S_IFREG`).
const FILE_TYPE_REGULAR: u32 = 0o100_000;

/// POSIX `st_mode` value for a directory (`S_IFDIR`).
const FILE_TYPE_DIRECTORY: u32 = 0o040_000;

/// POSIX execute permission bits (`u+x`, `g+x`, `o+x`).
const EXECUTE_BITS: u32 = 0o111;

/// Regular file permission class in the archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileMode {
    /// Executable regular file (`0o755`).
    Executable,
    /// Non-executable regular file (`0o644`).
    Regular,
}

/// Payload of an archive entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EntryContent {
    /// Directory (`0o755`, zero bytes).
    Directory,
    /// Regular file backed by a host path and verified byte length.
    File {
        /// Normalized POSIX mode.
        mode: FileMode,
        /// Byte length read from `symlink_metadata`.
        size: u64,
        /// Host path to stream bytes from.
        source: PathBuf,
    },
}

/// One entry in the deterministic archive manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    /// Relative path inside the archive prefix, without leading or trailing `/`.
    pub archive_path: String,
    /// Directory or regular file payload.
    pub content: EntryContent,
}

/// Location where a filesystem or subprocess operation failed while building the manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ManifestLocation {
    /// Standard output of `git ls-files`.
    GitOutput,
    /// A tracked file in the checkout root.
    TrackedFile,
    /// The vendored dependency directory or one of its entries.
    Vendor,
}

/// Limits enforced while collecting the archive manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Limits {
    /// Maximum total entries (directories and files combined).
    pub max_entries: usize,
    /// Maximum byte length of one regular file.
    pub max_file_bytes: u64,
    /// Directory recursion budget under the vendor directory.
    pub max_walk_depth: Depth,
}

impl Limits {
    /// Standard manifest limits for source packaging.
    pub(crate) const STANDARD: Self = Self {
        max_entries: MAX_ENTRIES,
        max_file_bytes: ustar::MAX_FILE_BYTES,
        max_walk_depth: Depth::ROOT,
    };
}

/// Reasons collecting the archive manifest fails.
#[derive(Debug)]
pub(crate) enum ManifestError {
    /// Two inputs map to the same archive path, or a file collides with a directory.
    DuplicatePath,
    /// The tracked-file list contains no files.
    EmptyManifest,
    /// The tracked-file list output exceeds the configured byte limit.
    FileListTooLong,
    /// A regular file exceeds the archive byte limit.
    FileTooLarge,
    /// `git ls-files` exited with a non-zero status.
    GitExited {
        /// Exit code reported by the operating system, when available.
        exit_code: Option<i32>,
    },
    /// A relative path is empty, absolute, or contains `.` or `..` segments.
    InvalidPath,
    /// The NUL-delimited tracked-file list is missing its terminating NUL byte.
    MalformedFileList,
    /// The vendor directory tree nests deeper than the configured limit.
    NestingTooDeep,
    /// A tracked or vendored path is not valid UTF-8.
    NonUtf8Path(ManifestLocation),
    /// Reading a directory or `git` output failed.
    Read {
        /// What failed to be read.
        location: ManifestLocation,
        /// The underlying operating-system error.
        source: io::Error,
    },
    /// Spawning or waiting for `git` failed.
    Spawn(io::Error),
    /// Inspecting a file or directory with `symlink_metadata` failed.
    Stat {
        /// What failed to be inspected.
        location: ManifestLocation,
        /// The underlying operating-system error.
        source: io::Error,
    },
    /// The manifest or a vendor directory holds more entries than the limit.
    TooManyEntries,
    /// An entry is a symbolic link or another unsupported file type.
    UnsupportedFileKind(ManifestLocation),
}

/// Runs `git -C <root> ls-files --cached -z` and returns its bounded NUL-delimited output.
pub(crate) fn git_tracked_files(root: &Path, limit: u64) -> Result<Vec<u8>, ManifestError> {
    let mut command = Command::new(GIT_PROGRAM);
    let _: &mut Command = command.arg("-C").arg(root).args(["ls-files", "--cached", "-z"]);
    let _: &mut Command = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = command.spawn().map_err(ManifestError::Spawn)?;
    let mut output = Vec::new();
    let read_result = if let Some(stdout) = child.stdout.take() {
        stdout.take(limit.saturating_add(1_u64)).read_to_end(&mut output)
    } else {
        Ok(0_usize)
    };
    let status = child.wait().map_err(ManifestError::Spawn)?;
    let read_len = read_result
        .map_err(|source| ManifestError::Read { location: ManifestLocation::GitOutput, source })?;
    if u64::try_from(read_len).unwrap_or(u64::MAX) > limit {
        return Err(ManifestError::FileListTooLong);
    }
    if !status.success() {
        return Err(ManifestError::GitExited { exit_code: status.code() });
    }
    Ok(output)
}

/// Collects and sorts every tracked file from `tracked_list` under `root` and every file and
/// directory under `vendor`, mounted at `vendor/`.
pub(crate) fn collect(
    root: &Path,
    tracked_list: &[u8],
    vendor: &Path,
    limits: &Limits,
) -> Result<Vec<Entry>, ManifestError> {
    let mut table: BTreeMap<String, EntryContent> = BTreeMap::new();
    collect_tracked(root, tracked_list, limits, &mut table)?;
    collect_vendor(vendor, limits, &mut table)?;
    let mut entries = Vec::with_capacity(table.len());
    for (archive_path, content) in table {
        entries.push(Entry { archive_path, content });
    }
    Ok(entries)
}

/// Adds every NUL-terminated tracked path in `tracked_list` and its ancestor directories to `table`.
fn collect_tracked(
    root: &Path,
    tracked_list: &[u8],
    limits: &Limits,
    table: &mut BTreeMap<String, EntryContent>,
) -> Result<(), ManifestError> {
    if tracked_list.is_empty() {
        return Err(ManifestError::EmptyManifest);
    }
    let without_trailing_nul =
        tracked_list.strip_suffix(&[0_u8]).ok_or(ManifestError::MalformedFileList)?;
    for raw_path in without_trailing_nul.split(|&byte| byte == 0_u8) {
        let relative = OsStr::from_bytes(raw_path)
            .to_str()
            .ok_or(ManifestError::NonUtf8Path(ManifestLocation::TrackedFile))?;
        validate_relative_path(relative)?;
        let host_path = root.join(relative);
        let metadata = fs::symlink_metadata(&host_path).map_err(|source| ManifestError::Stat {
            location: ManifestLocation::TrackedFile,
            source,
        })?;
        let file_type = metadata.mode() & FILE_TYPE_MASK;
        if file_type != FILE_TYPE_REGULAR {
            return Err(ManifestError::UnsupportedFileKind(ManifestLocation::TrackedFile));
        }
        let size = metadata.len();
        if size > limits.max_file_bytes {
            return Err(ManifestError::FileTooLarge);
        }
        let mode = file_mode(metadata.mode());
        insert_ancestors(relative, limits.max_entries, table)?;
        insert_file(
            String::from(relative),
            EntryContent::File { mode, size, source: host_path },
            limits.max_entries,
            table,
        )?;
    }
    Ok(())
}

/// Walks `vendor` without following symbolic links and mounts its contents under `vendor/`.
fn collect_vendor(
    vendor: &Path,
    limits: &Limits,
    table: &mut BTreeMap<String, EntryContent>,
) -> Result<(), ManifestError> {
    let metadata = fs::symlink_metadata(vendor)
        .map_err(|source| ManifestError::Stat { location: ManifestLocation::Vendor, source })?;
    if metadata.mode() & FILE_TYPE_MASK != FILE_TYPE_DIRECTORY {
        return Err(ManifestError::UnsupportedFileKind(ManifestLocation::Vendor));
    }
    insert_directory(String::from(VENDOR_PREFIX), limits.max_entries, table)?;
    walk_vendor(vendor, VENDOR_PREFIX, limits.max_walk_depth, limits, table)
}

/// Recursively collects sorted entries of `directory` under `archive_prefix`.
fn walk_vendor(
    directory: &Path,
    archive_prefix: &str,
    depth: Depth,
    limits: &Limits,
    table: &mut BTreeMap<String, EntryContent>,
) -> Result<(), ManifestError> {
    let below = depth.descend().ok_or(ManifestError::NestingTooDeep)?;
    let read_dir = fs::read_dir(directory)
        .map_err(|source| ManifestError::Read { location: ManifestLocation::Vendor, source })?;
    let mut names: Vec<String> = Vec::new();
    // Bound: reading one past `max_entries` detects directories that exceed the limit.
    for item in read_dir.take(limits.max_entries.saturating_add(1_usize)) {
        let entry = item
            .map_err(|source| ManifestError::Read { location: ManifestLocation::Vendor, source })?;
        let raw_name = entry.file_name();
        let name = raw_name.to_str().ok_or(ManifestError::NonUtf8Path(ManifestLocation::Vendor))?;
        validate_segment(name)?;
        names.push(String::from(name));
    }
    if names.len() > limits.max_entries {
        return Err(ManifestError::TooManyEntries);
    }
    names.sort_unstable();
    for name in names {
        let host_path = directory.join(&name);
        let archive_path = format!("{archive_prefix}/{name}");
        let metadata = fs::symlink_metadata(&host_path)
            .map_err(|source| ManifestError::Stat { location: ManifestLocation::Vendor, source })?;
        match metadata.mode() & FILE_TYPE_MASK {
            FILE_TYPE_DIRECTORY => {
                insert_directory(archive_path.clone(), limits.max_entries, table)?;
                walk_vendor(&host_path, &archive_path, below, limits, table)?;
            }
            FILE_TYPE_REGULAR => {
                let size = metadata.len();
                if size > limits.max_file_bytes {
                    return Err(ManifestError::FileTooLarge);
                }
                let mode = file_mode(metadata.mode());
                insert_file(
                    archive_path,
                    EntryContent::File { mode, size, source: host_path },
                    limits.max_entries,
                    table,
                )?;
            }
            _ => return Err(ManifestError::UnsupportedFileKind(ManifestLocation::Vendor)),
        }
    }
    Ok(())
}

/// Inserts every ancestor directory of `relative_path` into `table`.
fn insert_ancestors(
    relative_path: &str,
    max_entries: usize,
    table: &mut BTreeMap<String, EntryContent>,
) -> Result<(), ManifestError> {
    for (index, &byte) in relative_path.as_bytes().iter().enumerate() {
        if byte == b'/'
            && let Some(ancestor) = relative_path.get(..index)
        {
            insert_directory(String::from(ancestor), max_entries, table)?;
        }
    }
    Ok(())
}

/// Inserts a directory entry, allowing duplicate directory records and rejecting file collisions.
fn insert_directory(
    path: String,
    max_entries: usize,
    table: &mut BTreeMap<String, EntryContent>,
) -> Result<(), ManifestError> {
    match table.get(&path) {
        Some(EntryContent::Directory) => Ok(()),
        Some(EntryContent::File { mode: _, size: _, source: _ }) => {
            Err(ManifestError::DuplicatePath)
        }
        None => {
            if table.len() >= max_entries {
                return Err(ManifestError::TooManyEntries);
            }
            let _: Option<EntryContent> = table.insert(path, EntryContent::Directory);
            Ok(())
        }
    }
}

/// Inserts a regular file entry, rejecting any duplicate path or collision with a directory.
fn insert_file(
    path: String,
    content: EntryContent,
    max_entries: usize,
    table: &mut BTreeMap<String, EntryContent>,
) -> Result<(), ManifestError> {
    if table.contains_key(&path) {
        return Err(ManifestError::DuplicatePath);
    }
    if table.len() >= max_entries {
        return Err(ManifestError::TooManyEntries);
    }
    let _: Option<EntryContent> = table.insert(path, content);
    Ok(())
}

/// Validates a `/`-separated relative path with no empty, `.`, or `..` segments.
fn validate_relative_path(path: &str) -> Result<(), ManifestError> {
    if path.is_empty() || path.starts_with('/') || path.ends_with('/') {
        return Err(ManifestError::InvalidPath);
    }
    for segment in path.split('/') {
        validate_segment(segment)?;
    }
    Ok(())
}

/// Validates one path segment: non-empty, not `.` or `..`, and free of `/` and NUL.
fn validate_segment(segment: &str) -> Result<(), ManifestError> {
    let is_special = segment.is_empty() || segment == "." || segment == "..";
    let has_forbidden = segment.as_bytes().contains(&b'/') || segment.as_bytes().contains(&0_u8);
    if is_special || has_forbidden {
        return Err(ManifestError::InvalidPath);
    }
    Ok(())
}

/// Normalizes a POSIX `st_mode` to executable (`0o755`) or regular (`0o644`).
const fn file_mode(raw_mode: u32) -> FileMode {
    if raw_mode & EXECUTE_BITS != 0_u32 { FileMode::Executable } else { FileMode::Regular }
}

#[cfg(test)]
mod tests {
    use std::fs::{OpenOptions, Permissions};
    use std::io::Write as _;
    use std::os::unix;
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    /// Creates a file with `content` and POSIX permissions `mode`.
    fn create_file(path: &Path, content: &[u8], mode: u32) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut file =
            OpenOptions::new().write(true).create(true).truncate(true).open(path).unwrap();
        file.write_all(content).unwrap();
        fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
    }

    /// Removes `directory` if present and creates a fresh empty directory there.
    fn reset_dir(directory: &Path) {
        if directory.exists() {
            fs::remove_dir_all(directory).unwrap();
        }
        fs::create_dir_all(directory).unwrap();
    }

    #[test]
    fn collect_sorts_entries_synthesizes_directories_and_excludes_untracked_files() {
        let base = Path::new("/tmp/source-package-manifest-basic");
        reset_dir(base);
        let root = base.join("checkout");
        let vendor = base.join("vendor_src");
        create_file(&root.join("z.txt"), b"zeta", 0o644);
        create_file(&root.join("tools/run.sh"), b"#!/bin/sh\n", 0o755);
        create_file(&root.join(".scratch/private.txt"), b"untracked", 0o644);
        create_file(&root.join("untracked.log"), b"ignored", 0o644);
        create_file(&vendor.join("zeroize-1.9.1/src/lib.rs"), b"// zeroize\n", 0o644);

        let tracked = b"z.txt\0tools/run.sh\0";
        let entries = collect(&root, tracked, &vendor, &Limits::STANDARD).unwrap();
        let paths: Vec<&str> = entries.iter().map(|entry| entry.archive_path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "tools",
                "tools/run.sh",
                "vendor",
                "vendor/zeroize-1.9.1",
                "vendor/zeroize-1.9.1/src",
                "vendor/zeroize-1.9.1/src/lib.rs",
                "z.txt",
            ]
        );
        assert!(matches!(
            entries[1].content,
            EntryContent::File { mode: FileMode::Executable, size: 10, source: _ }
        ));
        assert!(matches!(
            entries[6].content,
            EntryContent::File { mode: FileMode::Regular, size: 4, source: _ }
        ));
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn collect_rejects_malformed_empty_and_invalid_tracked_lists() {
        let base = Path::new("/tmp/source-package-manifest-invalid");
        reset_dir(base);
        let root = base.join("checkout");
        let vendor = base.join("vendor");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&vendor).unwrap();

        assert!(matches!(
            collect(&root, b"", &vendor, &Limits::STANDARD),
            Err(ManifestError::EmptyManifest)
        ));
        assert!(matches!(
            collect(&root, b"no-nul", &vendor, &Limits::STANDARD),
            Err(ManifestError::MalformedFileList)
        ));
        assert!(matches!(
            collect(&root, b"\xff\0", &vendor, &Limits::STANDARD),
            Err(ManifestError::NonUtf8Path(ManifestLocation::TrackedFile))
        ));
        for bad in [&b"/abs\0"[..], b"a/../b\0", b"a/./b\0", b"a//b\0", b"dir/\0"] {
            assert!(matches!(
                collect(&root, bad, &vendor, &Limits::STANDARD),
                Err(ManifestError::InvalidPath)
            ));
        }
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn collect_rejects_duplicates_collisions_missing_files_and_symlinks() {
        let base = Path::new("/tmp/source-package-manifest-errors");
        reset_dir(base);
        let root = base.join("checkout");
        let vendor = base.join("vendor");
        create_file(&root.join("a.txt"), b"a", 0o644);
        create_file(&root.join("vendor/collide.txt"), b"x", 0o644);
        create_file(&vendor.join("collide.txt"), b"y", 0o644);
        unix::fs::symlink(root.join("a.txt"), root.join("link.txt")).unwrap();

        assert!(matches!(
            collect(&root, b"a.txt\0a.txt\0", &vendor, &Limits::STANDARD),
            Err(ManifestError::DuplicatePath)
        ));
        assert!(matches!(
            collect(&root, b"vendor/collide.txt\0", &vendor, &Limits::STANDARD),
            Err(ManifestError::DuplicatePath)
        ));
        assert!(matches!(
            collect(&root, b"missing.txt\0", &vendor, &Limits::STANDARD),
            Err(ManifestError::Stat { location: ManifestLocation::TrackedFile, source: _ })
        ));
        assert!(matches!(
            collect(&root, b"link.txt\0", &vendor, &Limits::STANDARD),
            Err(ManifestError::UnsupportedFileKind(ManifestLocation::TrackedFile))
        ));

        unix::fs::symlink(vendor.join("collide.txt"), vendor.join("vlink.txt")).unwrap();
        assert!(matches!(
            collect(&root, b"a.txt\0", &vendor, &Limits::STANDARD),
            Err(ManifestError::UnsupportedFileKind(ManifestLocation::Vendor))
        ));
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn collect_enforces_entry_depth_and_file_size_bounds() {
        let base = Path::new("/tmp/source-package-manifest-bounds");
        reset_dir(base);
        let root = base.join("checkout");
        let vendor = base.join("vendor");
        create_file(&root.join("a.txt"), b"1234", 0o644);
        create_file(&vendor.join("d1/d2/file.rs"), b"ok", 0o644);

        let exact_size =
            Limits { max_entries: 10, max_file_bytes: 4, max_walk_depth: Depth { remaining: 3 } };
        assert_eq!(collect(&root, b"a.txt\0", &vendor, &exact_size).unwrap().len(), 5);

        let too_large =
            Limits { max_entries: 10, max_file_bytes: 3, max_walk_depth: Depth { remaining: 3 } };
        assert!(matches!(
            collect(&root, b"a.txt\0", &vendor, &too_large),
            Err(ManifestError::FileTooLarge)
        ));

        let too_deep =
            Limits { max_entries: 10, max_file_bytes: 4, max_walk_depth: Depth { remaining: 2 } };
        assert!(matches!(
            collect(&root, b"a.txt\0", &vendor, &too_deep),
            Err(ManifestError::NestingTooDeep)
        ));

        let too_many =
            Limits { max_entries: 4, max_file_bytes: 4, max_walk_depth: Depth { remaining: 3 } };
        assert!(matches!(
            collect(&root, b"a.txt\0", &vendor, &too_many),
            Err(ManifestError::TooManyEntries)
        ));
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn git_tracked_files_enforces_byte_limit_and_reports_non_git_directories() {
        let checkout = Path::new("../../..");
        let raw = git_tracked_files(checkout, MAX_FILE_LIST_BYTES).unwrap();
        assert_ne!(raw.len(), 0);
        assert!(raw.ends_with(&[0_u8]));

        let bounded = git_tracked_files(checkout, 16_u64);
        assert!(matches!(bounded, Err(ManifestError::FileListTooLong)));

        let not_a_repo = Path::new("/tmp");
        assert!(matches!(
            git_tracked_files(not_a_repo, MAX_FILE_LIST_BYTES),
            Err(ManifestError::GitExited { exit_code: Some(_) })
        ));
    }
}
