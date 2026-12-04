use stochastic_allocation::{allocate, AllocationConstraints, AllocationError};

fn main() -> Result<(), AllocationError> {
    let constraints = AllocationConstraints::new(4, 10, 40)?;
    let parts = allocate(100, &constraints)?;
    println!("{parts:?} (total: {})", parts.iter().sum::<u64>());
    Ok(())
}
