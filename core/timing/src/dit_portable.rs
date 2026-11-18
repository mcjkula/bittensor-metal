//! The data-independent timing mode where there is none to set: on
//! processors other than `AArch64`, and under Miri, which runs no assembly.

/// Sets nothing, and returns that DIT was not set.
pub(crate) const fn enable() -> bool {
    false
}

/// Clears nothing, since [`enable`] set nothing.
pub(crate) const fn disable() {}

#[cfg(test)]
mod tests {
    use crate::DataIndependentTiming;

    #[test]
    fn enable_records_that_the_mode_was_not_set() {
        let timing = DataIndependentTiming::enable();
        assert!(!timing.was_enabled);
        drop(timing);
    }
}
