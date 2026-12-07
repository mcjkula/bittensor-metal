//! Paths as Python's `pathlib` and `shutil.which` treat them.

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

/// Directories that `shutil.which` searches when the environment has no `PATH`: the `CS_PATH`
/// of the system.
const DEFAULT_SEARCH_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

/// Separator of the directories of `PATH`.
const SEARCH_PATH_SEPARATOR: u8 = b':';

/// Separator of the components of a path.
const SEPARATOR: char = '/';

/// The mode bits that grant execution to the owner, the group or others.
const EXECUTE_BITS: u32 = 0o111;

/// `text` as Python's `str(Path(text))` writes it: repeated separators collapsed, `.` components
/// and a trailing separator removed, and a leading `//`, which POSIX leaves to the system, kept.
pub(crate) fn normalized(text: &str) -> String {
    let root = if text.starts_with("//") && !text.starts_with("///") {
        "//"
    } else if text.starts_with(SEPARATOR) {
        "/"
    } else {
        ""
    };
    let mut normal = String::from(root);
    let mut separator = "";
    for component in text.split(SEPARATOR).filter(|component| !matches!(*component, "" | ".")) {
        normal.push_str(separator);
        normal.push_str(component);
        separator = "/";
    }
    if normal.is_empty() {
        normal.push('.');
    }
    normal
}

/// The path of the program `command` as Python's `shutil.which(command)` finds it, or `None`.
///
/// A command that holds a separator names its file directly. Otherwise each directory of
/// `search_path`, or of the system's default when there is none, is tried in order, each once. A
/// relative path is checked against `root`, and is returned as it is found. An empty `PATH`
/// finds nothing.
pub(crate) fn which(command: &OsStr, search_path: Option<&OsStr>, root: &Path) -> Option<PathBuf> {
    if command.as_bytes().contains(&b'/') {
        let found =
            if is_executable(&root.join(command)) { Some(PathBuf::from(command)) } else { None };
        return found;
    }
    let directories = match search_path {
        Some(directories) => directories.as_bytes(),
        None => DEFAULT_SEARCH_PATH.as_bytes(),
    };
    if directories.is_empty() {
        return None;
    }
    for (position, directory) in segments(directories).enumerate() {
        if segments(directories).take(position).any(|earlier| earlier == directory) {
            continue;
        }
        let candidate = join(OsStr::from_bytes(directory), command);
        if is_executable(&root.join(&candidate)) {
            return Some(candidate);
        }
    }
    None
}

/// The directories of the search path `directories`.
fn segments(directories: &[u8]) -> impl Iterator<Item = &[u8]> {
    directories.split(|&byte| byte == SEARCH_PATH_SEPARATOR)
}

/// Python's `os.path.join(directory, command)`.
fn join(directory: &OsStr, command: &OsStr) -> PathBuf {
    if directory.is_empty() {
        return PathBuf::from(command);
    }
    Path::new(directory).join(command)
}

/// Whether `path` names a file that is not a directory and that someone may execute.
fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else { return false };
    !metadata.is_dir() && metadata.permissions().mode() & EXECUTE_BITS != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalized_matches_python_pathlib() {
        assert_eq!(normalized("/a//b/./c/"), "/a/b/c");
        assert_eq!(normalized("/a/../b"), "/a/../b");
        assert_eq!(normalized("//a/b"), "//a/b");
        assert_eq!(normalized("///a"), "/a");
        assert_eq!(normalized("./a"), "a");
        assert_eq!(normalized(""), ".");
        assert_eq!(normalized("/"), "/");
    }

    #[test]
    fn which_searches_each_directory_in_order() {
        let found =
            which(OsStr::new("sh"), Some(OsStr::new("/nonexistent:/bin:/bin")), Path::new("/"));
        assert_eq!(found, Some(PathBuf::from("/bin/sh")));
    }

    #[test]
    fn which_finds_nothing_in_an_empty_search_path() {
        assert_eq!(which(OsStr::new("sh"), Some(OsStr::new("")), Path::new("/")), None);
    }

    #[test]
    fn which_uses_the_system_default_without_a_search_path() {
        assert_eq!(which(OsStr::new("sh"), None, Path::new("/")), Some(PathBuf::from("/bin/sh")));
    }

    #[test]
    fn which_checks_a_command_with_a_separator_against_the_root() {
        assert_eq!(
            which(OsStr::new("bin/sh"), None, Path::new("/")),
            Some(PathBuf::from("bin/sh"))
        );
        assert_eq!(which(OsStr::new("bin"), Some(OsStr::new("/")), Path::new("/")), None);
        assert_eq!(which(OsStr::new("./etc/hosts"), None, Path::new("/")), None);
    }

    #[test]
    fn which_resolves_an_empty_directory_against_the_root() {
        assert_eq!(
            which(OsStr::new("sh"), Some(OsStr::new(":")), Path::new("/bin")),
            Some(PathBuf::from("sh"))
        );
    }
}
