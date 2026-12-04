//! Exact integer allocation across a configured number of bounded recipients.
//!
//! The crate provides mathematical allocation primitives only. It has no
//! transaction, network, or application-specific behavior.

#![forbid(unsafe_code)]

mod allocation;
mod constraints;
mod error;
#[cfg(feature = "secure")]
mod secure;

pub use allocation::allocate;
pub use constraints::AllocationConstraints;
pub use error::AllocationError;
#[cfg(feature = "secure")]
pub use secure::{allocate_secure, SecureAllocationError};

#[cfg(test)]
mod tests {
    use super::{allocate, AllocationConstraints};

    #[test]
    fn allocation_repeats_for_the_same_seed() {
        let constraints = AllocationConstraints::new(3, 0, 10).unwrap();
        assert_eq!(
            allocate(12, &constraints, 123).unwrap(),
            allocate(12, &constraints, 123).unwrap()
        );
    }

    #[test]
    fn constraint_capacity_is_exact() {
        let constraints = AllocationConstraints::new(4, 2, 7).unwrap();
        assert_eq!(constraints.min_total(), 8);
        assert_eq!(constraints.max_total(), 28);
    }
}
