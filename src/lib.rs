//! Small inclusive-range helpers.
//!
//! The contract is stated twice on purpose — in README.md for a human and in
//! the tests below for a machine. Both say the same thing: a range includes
//! both of its ends.

/// Every integer from `low` to `high`, **including `high`**.
///
/// `inclusive_range(1, 5)` is `[1, 2, 3, 4, 5]`. When `high < low` the range
/// is empty.
pub fn inclusive_range(low: i64, high: i64) -> Vec<i64> {
    (low..=high).collect()
}

/// How many integers `inclusive_range(low, high)` contains.
///
/// `range_len(1, 5)` is `5` — both ends count.
pub fn range_len(low: i64, high: i64) -> usize {
    inclusive_range(low, high).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_inclusive_range_contains_both_of_its_ends() {
        assert_eq!(inclusive_range(1, 5), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_single_point_range_contains_that_point() {
        assert_eq!(inclusive_range(7, 7), vec![7]);
    }

    #[test]
    fn a_backwards_range_is_empty() {
        assert!(inclusive_range(3, 2).is_empty());
    }

    #[test]
    fn the_length_counts_both_ends() {
        assert_eq!(range_len(1, 5), 5);
        assert_eq!(range_len(0, 0), 1);
    }
}
