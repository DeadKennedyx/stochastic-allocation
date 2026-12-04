use std::fmt;

use crate::AllocationError;

/// Inclusive lower and upper bounds for each allocation.
///
/// Instances are validated at construction, including aggregate capacity
/// overflow checks. `allocation_count` must be non-zero and `min` must not
/// exceed `max`. Debug formatting omits the configured values.
#[derive(Clone, Eq, PartialEq)]
pub struct AllocationConstraints {
    allocation_count: usize,
    min: u64,
    max: u64,
    min_total: u64,
    max_total: u64,
}

impl fmt::Debug for AllocationConstraints {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AllocationConstraints")
            .finish_non_exhaustive()
    }
}

impl AllocationConstraints {
    /// Creates constraints shared by every allocation.
    pub fn new(allocation_count: usize, min: u64, max: u64) -> Result<Self, AllocationError> {
        if allocation_count == 0 {
            return Err(AllocationError::ZeroAllocations);
        }
        if min > max {
            return Err(AllocationError::InvalidBounds { min, max });
        }
        let count =
            u64::try_from(allocation_count).map_err(|_| AllocationError::ArithmeticOverflow)?;
        let min_total = min
            .checked_mul(count)
            .ok_or(AllocationError::ArithmeticOverflow)?;
        let max_total = max
            .checked_mul(count)
            .ok_or(AllocationError::ArithmeticOverflow)?;
        Ok(Self {
            allocation_count,
            min,
            max,
            min_total,
            max_total,
        })
    }

    pub(crate) fn validate_total(&self, total: u64) -> Result<(), AllocationError> {
        if (self.min_total..=self.max_total).contains(&total) {
            return Ok(());
        }
        Err(AllocationError::InfeasibleTotal {
            total,
            min_total: self.min_total,
            max_total: self.max_total,
        })
    }

    /// Returns the required number of allocations.
    pub fn allocation_count(&self) -> usize {
        self.allocation_count
    }

    /// Returns the inclusive minimum amount for each allocation.
    pub fn min(&self) -> u64 {
        self.min
    }

    /// Returns the inclusive maximum amount for each allocation.
    pub fn max(&self) -> u64 {
        self.max
    }

    /// Returns the smallest total that can satisfy these constraints.
    pub fn min_total(&self) -> u64 {
        self.min_total
    }

    /// Returns the largest total that can satisfy these constraints.
    pub fn max_total(&self) -> u64 {
        self.max_total
    }
}
