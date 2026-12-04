use std::error::Error;
use std::fmt;

/// Errors returned when constraints are invalid or a total cannot be allocated.
/// Formatting an error omits amounts and bounds. Callers can inspect the fields directly.
#[derive(Clone, Eq, PartialEq)]
pub enum AllocationError {
    /// No allocations were requested.
    ZeroAllocations,
    /// The inclusive minimum is greater than the maximum.
    InvalidBounds { min: u64, max: u64 },
    /// A count-times-bound or related integer calculation overflowed.
    ArithmeticOverflow,
    /// The requested number of results could not be reserved in memory.
    AllocationFailure,
    /// The operating system failed to supply a random draw.
    Entropy(getrandom::Error),
    /// The requested total is outside the feasible aggregate bounds.
    InfeasibleTotal {
        total: u64,
        min_total: u64,
        max_total: u64,
    },
}

impl fmt::Display for AllocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroAllocations => write!(f, "allocation count must be greater than zero"),
            Self::InvalidBounds { .. } => f.write_str("minimum allocation exceeds maximum"),
            Self::ArithmeticOverflow => write!(f, "integer overflow while validating allocation"),
            Self::AllocationFailure => write!(f, "could not reserve memory for allocation results"),
            Self::Entropy(err) => write!(f, "could not obtain system randomness: {err}"),
            Self::InfeasibleTotal { .. } => f.write_str("total is outside the feasible range"),
        }
    }
}

impl fmt::Debug for AllocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroAllocations => f.write_str("ZeroAllocations"),
            Self::InvalidBounds { .. } => f.debug_struct("InvalidBounds").finish_non_exhaustive(),
            Self::ArithmeticOverflow => f.write_str("ArithmeticOverflow"),
            Self::AllocationFailure => f.write_str("AllocationFailure"),
            Self::Entropy(err) => f.debug_tuple("Entropy").field(err).finish(),
            Self::InfeasibleTotal { .. } => {
                f.debug_struct("InfeasibleTotal").finish_non_exhaustive()
            }
        }
    }
}

impl Error for AllocationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Entropy(err) => Some(err),
            _ => None,
        }
    }
}
