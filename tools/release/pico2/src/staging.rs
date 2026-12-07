//! Replaces a file through a staging file beside it, so a reader sees the
//! old content or the new content, never a part.

use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::Path;

/// Suffix of the staging file beside the target.
const STAGING_SUFFIX: &str = ".tmp";

/// Reasons a file is not replaced.
#[derive(Debug)]
pub(crate) enum ReplaceError {
    /// The staging file cannot be created, or is left from an earlier run.
    Create(io::Error),
    /// The target path names no file.
    MissingFileName,
    /// The staging file cannot be renamed over the target.
    Rename(io::Error),
    /// The staging file cannot be synced to storage.
    Sync(io::Error),
    /// The staging file cannot be written.
    Write(io::Error),
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(
    failure: &ReplaceError,
    diagnostics: &mut W,
) -> io::Result<()> {
    match failure {
        ReplaceError::Create(source) => {
            write!(diagnostics, "cannot create the staging file: {source}")
        }
        ReplaceError::MissingFileName => diagnostics.write_all(b"the output path names no file"),
        ReplaceError::Rename(source) => {
            write!(diagnostics, "cannot rename the staging file over the output: {source}")
        }
        ReplaceError::Sync(source) => {
            write!(diagnostics, "cannot sync the staging file: {source}")
        }
        ReplaceError::Write(source) => {
            write!(diagnostics, "cannot write the staging file: {source}")
        }
    }
}

/// Replaces the file at `target` with `content`: writes the staging file
/// named `target` with `.tmp` appended, syncs it, and renames it over the
/// target. A staging file left behind is an error, not overwritten. On a
/// write, sync, or rename failure, the newly created staging file is removed.
pub(crate) fn replace(target: &Path, content: &[u8]) -> Result<(), ReplaceError> {
    let name = target.file_name().ok_or(ReplaceError::MissingFileName)?;
    let mut staging_name = name.to_os_string();
    staging_name.push(STAGING_SUFFIX);
    let staging = target.with_file_name(staging_name);
    let file = File::create_new(&staging).map_err(ReplaceError::Create)?;
    let result = write_and_rename(file, &staging, target, content);
    if result.is_err() {
        // reason: cleanup after a failed stage must not mask the original failure.
        fs::remove_file(&staging).unwrap_or(());
    }
    result
}

/// Writes `content` to `file`, syncs it, and renames `staging` over `target`.
fn write_and_rename(
    mut file: File,
    staging: &Path,
    target: &Path,
    content: &[u8],
) -> Result<(), ReplaceError> {
    file.write_all(content).map_err(ReplaceError::Write)?;
    file.sync_all().map_err(ReplaceError::Sync)?;
    drop(file);
    fs::rename(staging, target).map_err(ReplaceError::Rename)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::tests::{Scratch, content};

    #[test]
    fn replace_writes_a_new_file() {
        let scratch = Scratch::new("staging-new");
        let target = scratch.path("report.json");
        replace(&target, b"{}\n").unwrap();
        let written = content(&target);
        let staged = scratch.path("report.json.tmp").exists();
        scratch.remove();
        assert_eq!(written, b"{}\n");
        assert!(!staged);
    }

    #[test]
    fn replace_replaces_an_existing_file() {
        let scratch = Scratch::new("staging-existing");
        let target = scratch.write("report.json", b"old content");
        replace(&target, b"new").unwrap();
        let written = content(&target);
        scratch.remove();
        assert_eq!(written, b"new");
    }

    #[test]
    fn replace_refuses_a_leftover_staging_file() {
        let scratch = Scratch::new("staging-leftover");
        let _: PathBuf = scratch.write("report.json.tmp", b"partial");
        let target = scratch.write("report.json", b"old");
        let result = replace(&target, b"new");
        let kept = content(&target);
        scratch.remove();
        assert!(matches!(result, Err(ReplaceError::Create(_))), "{result:?}");
        assert_eq!(kept, b"old");
    }

    #[test]
    fn replace_rejects_a_path_without_a_file_name() {
        let result = replace(Path::new("/"), b"");
        assert!(matches!(result, Err(ReplaceError::MissingFileName)), "{result:?}");
    }

    #[test]
    fn replace_reports_a_target_that_cannot_take_the_staging_file() {
        let scratch = Scratch::new("staging-directory");
        let target = scratch.path("report.json");
        fs::create_dir_all(target.join("inner")).unwrap();
        let result = replace(&target, b"new");
        let staged_remains = scratch.path("report.json.tmp").exists();
        assert!(matches!(result, Err(ReplaceError::Rename(_))), "{result:?}");
        assert!(!staged_remains);
        fs::remove_dir_all(&target).unwrap();
        replace(&target, b"recovered").unwrap();
        let written = content(&target);
        scratch.remove();
        assert_eq!(written, b"recovered");
    }
}
