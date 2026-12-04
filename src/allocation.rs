use crate::{AllocationConstraints, AllocationError};

/// Allocates `total` across the configured number of recipients.
///
/// The result conserves `total` exactly and each amount is within the
/// constraints' inclusive bounds. The `seed` makes the result reproducible.
/// Different seeds may produce different valid allocations. No claim of
/// cryptographic security or perfectly uniform sampling is made.
pub fn allocate(
    total: u64,
    constraints: &AllocationConstraints,
    seed: u64,
) -> Result<Vec<u64>, AllocationError> {
    if total < constraints.min_total() || total > constraints.max_total() {
        return Err(AllocationError::InfeasibleTotal {
            total,
            min_total: constraints.min_total(),
            max_total: constraints.max_total(),
        });
    }

    let mut rng = SplitMix64(seed);
    let mut remaining = total;
    let count = constraints.allocation_count();
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| AllocationError::AllocationFailure)?;

    for index in 0..count {
        let rest =
            u64::try_from(count - index - 1).map_err(|_| AllocationError::ArithmeticOverflow)?;
        let rest_min = constraints
            .min()
            .checked_mul(rest)
            .ok_or(AllocationError::ArithmeticOverflow)?;
        let rest_max = constraints
            .max()
            .checked_mul(rest)
            .ok_or(AllocationError::ArithmeticOverflow)?;
        let low = constraints.min().max(remaining.saturating_sub(rest_max));
        let high = constraints.max().min(
            remaining
                .checked_sub(rest_min)
                .ok_or(AllocationError::ArithmeticOverflow)?,
        );

        // Feasibility checks and the suffix bounds guarantee low <= high.
        let amount = rng.inclusive(low, high);
        remaining = remaining
            .checked_sub(amount)
            .ok_or(AllocationError::ArithmeticOverflow)?;
        result.push(amount);
    }

    debug_assert_eq!(remaining, 0);
    Ok(result)
}

/// Small, private, deterministic generator; avoids a runtime dependency.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    fn inclusive(&mut self, low: u64, high: u64) -> u64 {
        let span = u128::from(high) - u128::from(low) + 1;
        let offset = u128::from(self.next()) % span;
        (u128::from(low) + offset) as u64
    }
}
