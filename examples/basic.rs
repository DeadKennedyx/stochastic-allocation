use stochastic_allocation::{allocate, AllocationConstraints};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let constraints = AllocationConstraints::new(4, 10, 40)?;
    let parts = allocate(100, &constraints, 42)?;
    println!("{parts:?} (total: {})", parts.iter().sum::<u64>());
    Ok(())
}
