//! Standalone `Cargo.toml` manifests and crate root files for the emitted `c/` and `link_root/`
//! packages.

use core::fmt::Write as _;

use crate::c_emit::EmitError;
use crate::header::Target;
use crate::rust::{self, DependencySource};

/// Core Bittensor crates depended upon by the generated `c/` package: `(crate_name, core_subdir)`.
const C_CORE_DEPS: [(&str, &str); 6] = [
    ("bittensor-c", "c"),
    ("bittensor-crypto", "crypto"),
    ("bittensor-metadata", "metadata"),
    ("bittensor-runtime", "runtime"),
    ("bittensor-scale", "scale"),
    ("bittensor-subtensor", "subtensor"),
];

/// Pinned `zeroize` version matching the workspace lockfile.
const ZEROIZE_DEP: &str = "zeroize = { version = \"1.9.1\", default-features = false }\n";

/// Standalone `[profile.release]` matching the workspace release and panic-abort profile.
const RELEASE_PROFILE: &str = "\n[profile.release]\ncodegen-units = 1\ndebug = \"line-tables-only\"\nincremental = false\nlto = \"fat\"\nopt-level = 3\noverflow-checks = true\npanic = \"abort\"\n";

/// Renders `c/Cargo.toml` as a standalone Cargo package.
pub(crate) fn c_manifest(
    target: &Target<'_>,
    deps: &DependencySource,
) -> Result<String, EmitError> {
    let spec_name = spec_name_text(target)?;
    let pkg = format!("{}-c", target.runtime_name.crate_name);
    let mut output = String::new();
    writeln!(output, "[workspace]\n")?;
    writeln!(output, "[package]")?;
    writeln!(output, "name = \"{pkg}\"")?;
    writeln!(output, "version = \"0.1.0\"")?;
    writeln!(
        output,
        "description = \"Generated C exports for runtime {spec_name} from Metadata V16.\""
    )?;
    writeln!(output, "edition = \"2024\"")?;
    writeln!(output, "rust-version = \"1.100.0\"")?;
    writeln!(output, "license = \"MIT\"")?;
    writeln!(output, "publish = false\n")?;
    writeln!(output, "[dependencies]")?;
    for (crate_name, subdir) in C_CORE_DEPS {
        rust::write_toml_dep(crate_name, subdir, deps, &mut output)?;
    }
    output.push_str(ZEROIZE_DEP);
    output.push_str(RELEASE_PROFILE);
    Ok(output)
}

/// Renders `link_root/Cargo.toml` as a standalone Cargo package.
pub(crate) fn link_root_manifest(
    target: &Target<'_>,
    deps: &DependencySource,
) -> Result<String, EmitError> {
    let spec_name = spec_name_text(target)?;
    let c_pkg = format!("{}-c", target.runtime_name.crate_name);
    let pkg = format!("{}-link-root", target.runtime_name.crate_name);
    let mut output = String::new();
    writeln!(output, "[workspace]\n")?;
    writeln!(output, "[package]")?;
    writeln!(output, "name = \"{pkg}\"")?;
    writeln!(output, "version = \"0.1.0\"")?;
    writeln!(output, "description = \"Generated static library root for runtime {spec_name}.\"")?;
    writeln!(output, "edition = \"2024\"")?;
    writeln!(output, "rust-version = \"1.100.0\"")?;
    writeln!(output, "license = \"MIT\"")?;
    writeln!(output, "publish = false\n")?;
    writeln!(output, "[lib]")?;
    writeln!(output, "test = false")?;
    writeln!(output, "doctest = false")?;
    writeln!(output, "bench = false\n")?;
    writeln!(output, "[dependencies]")?;
    rust::write_toml_dep("bittensor-c", "c", deps, &mut output)?;
    writeln!(output, "{c_pkg} = {{ path = \"../c\" }}")?;
    output.push_str(RELEASE_PROFILE);
    Ok(output)
}

/// Renders `link_root/src/lib.rs` with the zero-panic-path link sentinel.
pub(crate) fn link_root_lib(target: &Target<'_>) -> String {
    let lib_ident = format!("{}_c", target.runtime_name.crate_name.replace('-', "_"));
    format!(
        "//! Generated static library link root.\n\
         \n\
         #![no_std]\n\
         \n\
         use core::panic::PanicInfo;\n\
         \n\
         use {lib_ident} as _;\n\
         use bittensor_c::panic;\n\
         \n\
         #[panic_handler]\n\
         fn panic(_info: &PanicInfo<'_>) -> ! {{\n\
             panic::path_survived()\n\
         }}\n"
    )
}

/// Renders `c/src/lib.rs` declaring all generated implementation modules and runtime identity.
pub(crate) fn c_lib(target: &Target<'_>) -> Result<String, EmitError> {
    let mut hash_hex = String::new();
    for (index, byte) in target.identity.metadata_hash.iter().enumerate() {
        if index != 0 {
            hash_hex.push_str(", ");
        }
        write!(hash_hex, "0x{byte:02X}")?;
    }
    Ok(format!(
        "//! Generated C exports for runtime `{}` (spec version {}).\n\
         \n\
         #![no_std]\n\
         \n\
         pub mod apis;\n\
         pub mod calls;\n\
         pub mod constants;\n\
         pub mod cursors;\n\
         pub mod decode;\n\
         pub mod encode;\n\
         pub mod events;\n\
         pub mod extensions;\n\
         pub mod extrinsic;\n\
         pub mod skip;\n\
         pub mod storage;\n\
         pub mod support;\n\
         pub mod types;\n\
         \n\
         /// Runtime spec version pinned by this generated package.\n\
         pub const SPEC_VERSION: u32 = {};\n\
         \n\
         /// Runtime transaction version pinned by this generated package.\n\
         pub const TRANSACTION_VERSION: u32 = {};\n\
         \n\
         /// BLAKE2b-256 digest binding this package to its exact Metadata V16.\n\
         pub const METADATA_HASH: [u8; 32] = [{hash_hex}];\n",
        target.runtime_name.stem,
        target.identity.spec_version,
        target.identity.spec_version,
        target.identity.transaction_version,
    ))
}

/// Validates and extracts ASCII `spec_name` from `target.identity`.
fn spec_name_text(target: &Target<'_>) -> Result<String, EmitError> {
    let text: String = target.identity.runtime_name.iter().copied().map(char::from).collect();
    if text.is_empty()
        || !text.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    {
        return Err(EmitError::Malformed);
    }
    Ok(text)
}
