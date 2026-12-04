use std::error::Error;
use std::fmt;

/// Errors returned when constraints are invalid or a total cannot be allocated.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AllocationError {
    /// No allocations were requested.
    ZeroAllocations,
    /// The inclusive minimum is greater than the maximum.
    InvalidBounds { min: u64, max: u64 },
    /// A count-times-bound or related integer calculation overflowed.
    ArithmeticOverflow,
    /// The requested number of results could not be reserved in memory.
    AllocationFailure,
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
            Self::InvalidBounds { min, max } => {
                write!(f, "minimum allocation {min} exceeds maximum {max}")
            }
            Self::ArithmeticOverflow => write!(f, "integer overflow while validating allocation"),
            Self::AllocationFailure => write!(f, "could not reserve memory for allocation results"),
            Self::InfeasibleTotal {
                total,
                min_total,
                max_total,
            } => write!(
                f,
                "total {total} is outside feasible range {min_total}..={max_total}"
            ),
        }
    }
}

impl Error for AllocationError {}
