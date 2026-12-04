use stochastic_allocation::{allocate, AllocationConstraints, AllocationError};

fn main() -> Result<(), AllocationError> {
    let constraints = AllocationConstraints::new(4, 10, 40)?;
    let _parts = allocate(100, &constraints)?;
    Ok(())
}
