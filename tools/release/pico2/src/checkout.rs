//! The files of the checkout the program runs from.

use std::path::{Path, PathBuf};

use crate::header::{self, HeaderError};

/// The directory of the pinned GNU Arm tools, from the checkout root.
const TOOLCHAIN: &str = "references/arm-gnu-toolchain/bin";

/// The C header, from the checkout root.
const HEADER: &str = "include/bittensor_metal.h";

/// The source of the measurement firmware, from the checkout root.
const MEASUREMENT_SOURCE: &str = "tests/freestanding/pico2.c";

/// The source of the C ABI firmware, from the checkout root.
const C_ABI_SOURCE: &str = "tests/freestanding/c_abi/pico2.c";

/// The source of the constant-time firmware, from the checkout root.
const CONSTANT_TIME_SOURCE: &str = "tests/freestanding/constant_time.c";

/// The firmwares, each built from its own source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Firmware {
    /// The sr25519 C ABI firmware.
    CAbi,
    /// A constant-time firmware.
    ConstantTime,
    /// The measurement firmware.
    Measurement,
}

/// The paths of the checkout and the Shield scratch size of its C header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Checkout {
    /// The checkout root.
    root: PathBuf,
    /// Shield scratch size in bytes.
    shield_scratch_bytes: i128,
}

impl Checkout {
    /// Reads the checkout at `root`.
    pub(crate) fn read(root: &Path) -> Result<Self, HeaderError> {
        let shield_scratch_bytes = header::shield_scratch_bytes(&root.join(HEADER))?;
        Ok(Self { root: root.to_path_buf(), shield_scratch_bytes })
    }

    /// Returns the source file of `firmware`.
    pub(crate) fn source(&self, firmware: Firmware) -> PathBuf {
        self.root.join(match firmware {
            Firmware::CAbi => C_ABI_SOURCE,
            Firmware::ConstantTime => CONSTANT_TIME_SOURCE,
            Firmware::Measurement => MEASUREMENT_SOURCE,
        })
    }

    /// Returns the directory of the pinned GNU Arm tools.
    pub(crate) fn toolchain(&self) -> PathBuf {
        self.root.join(TOOLCHAIN)
    }

    /// Returns the Shield scratch size of the C header.
    pub(crate) const fn shield_scratch_bytes(&self) -> i128 {
        self.shield_scratch_bytes
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, OpenOptions};
    use std::io::Write as _;

    use super::*;
    use crate::tests::Scratch;

    #[test]
    fn read_takes_the_shield_scratch_size_from_the_header() {
        let scratch = Scratch::new("checkout-header");
        let root = scratch.path("checkout");
        fs::create_dir_all(root.join("include")).unwrap();
        let mut header = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(root.join(HEADER))
            .unwrap();
        header
            .write_all(
                b"BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t bittensor_metal_shield_scratch_len(void);\n",
            )
            .unwrap();
        drop(header);
        let checkout = Checkout::read(&root);
        scratch.remove();
        let checkout = checkout.unwrap();
        assert_eq!(checkout.shield_scratch_bytes(), 3200);
        assert_eq!(checkout.source(Firmware::CAbi), root.join("tests/freestanding/c_abi/pico2.c"));
        assert_eq!(checkout.toolchain(), root.join("references/arm-gnu-toolchain/bin"));
    }

    #[test]
    fn read_reports_a_checkout_without_the_header() {
        let scratch = Scratch::new("checkout-absent");
        let failure = Checkout::read(&scratch.path("checkout")).unwrap_err();
        scratch.remove();
        assert!(matches!(failure, HeaderError::Open(_)), "{failure:?}");
    }
}
