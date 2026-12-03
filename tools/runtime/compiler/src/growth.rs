//! Growth of a collection that input fills: each has a named limit, and reaching it is told
//! apart from the heap's refusal.

/// Reasons a collection did not take one more element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrowError {
    /// The collection holds as many elements as its limit allows.
    LimitReached,
    /// The heap refused the room for one more element.
    OutOfMemory,
}

/// Appends `item` to `items`, which may hold at most `limit` elements.
pub fn push<T>(items: &mut Vec<T>, item: T, limit: usize) -> Result<(), GrowError> {
    if items.len() >= limit {
        return Err(GrowError::LimitReached);
    }
    let Ok(()) = items.try_reserve(1) else { return Err(GrowError::OutOfMemory) };
    // Holds after the reservation, and keeps the growth of `push` out of the optimized code.
    if items.len() < items.capacity() {
        items.push(item);
    }
    Ok(())
}

/// Returns an empty vector with room for `count` elements, where `count` comes from input and
/// may be at most `limit`.
pub fn with_room<T>(count: usize, limit: usize) -> Result<Vec<T>, GrowError> {
    if count > limit {
        return Err(GrowError::LimitReached);
    }
    let mut items = Vec::new();
    let Ok(()) = items.try_reserve_exact(count) else { return Err(GrowError::OutOfMemory) };
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Limit of the collections these tests fill.
    const MAX_ITEMS: usize = 3;

    #[test]
    fn push_fills_a_collection_to_its_limit_and_refuses_one_more() {
        let mut items = Vec::new();
        for item in 0..MAX_ITEMS {
            assert_eq!(push(&mut items, item, MAX_ITEMS), Ok(()));
        }
        assert_eq!(push(&mut items, MAX_ITEMS, MAX_ITEMS), Err(GrowError::LimitReached));
        assert_eq!(items, [0, 1, 2]);
    }

    #[test]
    fn with_room_refuses_the_largest_count_before_reserving() {
        assert_eq!(with_room::<u64>(usize::MAX, MAX_ITEMS), Err(GrowError::LimitReached));
        assert_eq!(
            with_room::<u64>(MAX_ITEMS, MAX_ITEMS).map(|items| items.capacity() >= MAX_ITEMS),
            Ok(true)
        );
    }

    #[test]
    fn with_room_reports_a_refused_reservation() {
        assert_eq!(with_room::<u64>(usize::MAX, usize::MAX), Err(GrowError::OutOfMemory));
        let mut items = vec![0_u64; 1];
        assert_eq!(push(&mut items, 1, usize::MAX), Ok(()));
    }
}
