use std::{error::Error, fmt};

use num_bigint::BigUint;

use crate::{AllocationConstraints, AllocationError};

#[cfg(test)]
mod tests;

/// A failed allocation or a failure to obtain randomness from the operating system.
#[derive(Debug)]
pub enum SecureAllocationError {
    /// The requested amounts or result capacity could not be satisfied.
    Allocation(AllocationError),
    /// The operating system failed to supply a random draw.
    Entropy(getrandom::Error),
}

impl fmt::Display for SecureAllocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Allocation(err) => err.fmt(f),
            Self::Entropy(err) => write!(f, "could not obtain system randomness: {err}"),
        }
    }
}

impl Error for SecureAllocationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Allocation(err) => Some(err),
            Self::Entropy(err) => Some(err),
        }
    }
}

/// Samples uniformly over ordered integer allocations satisfying the constraints.
///
/// Uses operating-system randomness when there is a choice. Intended for small
/// tranche counts. Exact combinatorial counting grows expensive with the count,
/// but does not require a table indexed by the monetary total.
///
/// ```
/// use stochastic_allocation::{allocate_secure, AllocationConstraints};
/// let bounds = AllocationConstraints::new(4, 100_000, 600_000)?;
/// let parts = allocate_secure(1_000_000, &bounds)?;
/// assert_eq!(parts.iter().sum::<u64>(), 1_000_000);
/// assert!(parts.iter().all(|part| (100_000..=600_000).contains(part)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn allocate_secure(
    total: u64,
    constraints: &AllocationConstraints,
) -> Result<Vec<u64>, SecureAllocationError> {
    sample(total, constraints, getrandom::fill)
}

fn sample(
    total: u64,
    constraints: &AllocationConstraints,
    fill: impl FnMut(&mut [u8]) -> Result<(), getrandom::Error>,
) -> Result<Vec<u64>, SecureAllocationError> {
    constraints
        .validate_total(total)
        .map_err(SecureAllocationError::Allocation)?;
    let count = constraints.allocation_count();
    let mut amounts = Vec::new();
    amounts
        .try_reserve_exact(count)
        .map_err(|_| SecureAllocationError::Allocation(AllocationError::AllocationFailure))?;

    let above_min = total - constraints.min_total();
    let below_max = constraints.max_total() - total;
    // Reflection is a bijection. Count from the closer end to reduce arithmetic.
    let reflect = below_max < above_min;
    let mut slack = above_min.min(below_max);
    let width = constraints.max() - constraints.min();
    let amount = |extra| {
        if reflect {
            constraints.max() - extra
        } else {
            constraints.min() + extra
        }
    };
    let choices = ways_through(count as u64, slack, width, width);
    let mut rank = uniform_rank(&choices, fill).map_err(SecureAllocationError::Entropy)?;
    for left in (2..=count as u64).rev() {
        if slack == 0 {
            amounts.resize(count, amount(0));
            return Ok(amounts);
        }
        // Construction validated count * max, so suffix capacity fits u64.
        let first = slack.saturating_sub((left - 1) * width);
        let mut low = first;
        let mut high = width.min(slack);
        // All suffixes with the same next value occupy one contiguous block
        // of ranks. Find its first value, then translate to a rank within it.
        while low < high {
            let mid = low + (high - low) / 2;
            if ways_through(left, slack, width, mid) > rank {
                high = mid;
            } else {
                low = mid + 1;
            }
        }
        if low > first {
            rank -= ways_through(left, slack, width, low - 1);
        }
        amounts.push(amount(low));
        slack -= low;
    }
    amounts.push(amount(slack));
    Ok(amounts)
}

// A uniform bit string, conditioned on being below the limit, is a uniform
// rank. Masking the unused high bits gives acceptance greater than 1/2.
fn uniform_rank(
    limit: &BigUint,
    mut fill: impl FnMut(&mut [u8]) -> Result<(), getrandom::Error>,
) -> Result<BigUint, getrandom::Error> {
    let bits = (limit - 1u32).bits();
    if bits == 0 {
        return Ok(BigUint::ZERO);
    }
    let mut bytes = vec![0; bits.div_ceil(8) as usize];
    let mask = u8::MAX >> ((8 - bits % 8) % 8);
    loop {
        fill(&mut bytes)?;
        bytes[0] &= mask;
        let rank = BigUint::from_bytes_be(&bytes);
        if &rank < limit {
            return Ok(rank);
        }
    }
}

// Number of ordered, bounded compositions of sum into parts with the first
// value <= first_max. Inclusion-exclusion enforces width on the other slots.
// For each subset of slots exceeding width, shift them down by width + 1.
// Stars and bars counts the remaining unrestricted compositions. Subtract the
// compositions whose first value is also outside its specified bound.
fn ways_through(parts: u64, sum: u64, width: u64, first_max: u64) -> BigUint {
    let rest = parts - 1;
    let sum = u128::from(sum);
    let step = u128::from(width) + 1;
    let mut add = BigUint::ZERO;
    let mut subtract = BigUint::ZERO;
    let mut subsets = BigUint::from(1u32);
    for j in 0..=rest.min((sum / step) as u64) {
        let remainder = sum - u128::from(j) * step;
        let top = remainder + u128::from(rest);
        let mut ways = binomial(top, rest);
        if remainder > u128::from(first_max) {
            ways -= binomial(top - u128::from(first_max) - 1, rest);
        }
        let term = &subsets * ways;
        if j % 2 == 0 {
            add += term;
        } else {
            subtract += term;
        }
        subsets *= rest - j;
        subsets /= j + 1;
    }
    add - subtract
}

fn binomial(n: u128, k: u64) -> BigUint {
    let k = u128::from(k).min(n - u128::from(k));
    let mut value = BigUint::from(1u32);
    for i in 1..=k {
        value *= n - k + i;
        value /= i;
    }
    value
}
