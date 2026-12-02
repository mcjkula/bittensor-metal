//! The end of every panic path, which no linked program keeps.

unsafe extern "C" {
    /// Never defined, so a link that keeps a panic path fails on this name.
    ///
    /// Calling it has no precondition to state: no program that calls it links.
    fn bittensor_metal_panic_path_survived_optimization() -> !;
}

/// Ends a panic path; the panic handler of the static library's root calls it.
pub fn path_survived() -> ! {
    // SAFETY: the symbol is never defined, so a program in which this call survives optimization
    // does not link and the call never runs.
    unsafe { bittensor_metal_panic_path_survived_optimization() }
}
