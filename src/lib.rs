//! Uniformly sample a bounded integer allocation using operating-system randomness.
//!
//! The crate provides mathematical allocation primitives only. It has no
//! transaction, network, or application-specific behavior.

#![forbid(unsafe_code)]

mod allocation;
mod constraints;
mod error;

pub use allocation::allocate;
pub use constraints::AllocationConstraints;
pub use error::AllocationError;

#[cfg(test)]
mod tests {
    use super::AllocationConstraints;

    #[test]
    fn constraint_capacity_is_exact() {
        let constraints = AllocationConstraints::new(4, 2, 7).unwrap();
        assert_eq!(constraints.min_total(), 8);
        assert_eq!(constraints.max_total(), 28);
    }
}
