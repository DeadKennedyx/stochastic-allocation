use stochastic_allocation::{allocate, AllocationConstraints, AllocationError};

#[test]
fn conserves_total_and_respects_bounds() {
    let constraints = AllocationConstraints::new(7, 2, 19).unwrap();
    for seed in 0..128 {
        let result = allocate(83, &constraints, seed).unwrap();
        assert_eq!(result.len(), 7);
        assert_eq!(result.iter().copied().sum::<u64>(), 83);
        assert!(result.iter().all(|value| (2..=19).contains(value)));
    }
}

#[test]
fn allocation_is_reproducible_for_a_seed() {
    let constraints = AllocationConstraints::new(5, 0, 100).unwrap();
    assert_eq!(
        allocate(101, &constraints, 0xC0FFEE).unwrap(),
        allocate(101, &constraints, 0xC0FFEE).unwrap()
    );
}

#[test]
fn rejects_impossible_totals_with_bounds() {
    let constraints = AllocationConstraints::new(3, 4, 8).unwrap();
    assert_eq!(
        allocate(11, &constraints, 1),
        Err(AllocationError::InfeasibleTotal {
            total: 11,
            min_total: 12,
            max_total: 24
        })
    );
    assert!(matches!(
        allocate(25, &constraints, 1),
        Err(AllocationError::InfeasibleTotal { .. })
    ));
}

#[test]
fn rejects_invalid_constraints_and_aggregate_overflow() {
    assert_eq!(
        AllocationConstraints::new(0, 0, 1),
        Err(AllocationError::ZeroAllocations)
    );
    assert_eq!(
        AllocationConstraints::new(2, 3, 2),
        Err(AllocationError::InvalidBounds { min: 3, max: 2 })
    );
    assert_eq!(
        AllocationConstraints::new(2, 0, u64::MAX),
        Err(AllocationError::ArithmeticOverflow)
    );
}

#[test]
fn rejects_result_capacity_that_cannot_be_reserved() {
    let constraints = AllocationConstraints::new(usize::MAX, 0, 0).unwrap();
    assert_eq!(
        allocate(0, &constraints, 0),
        Err(AllocationError::AllocationFailure)
    );
}

#[test]
fn handles_zero_and_extreme_values() {
    let zeros = AllocationConstraints::new(4, 0, 0).unwrap();
    assert_eq!(allocate(0, &zeros, 5).unwrap(), vec![0; 4]);

    let one_extreme = AllocationConstraints::new(1, u64::MAX, u64::MAX).unwrap();
    assert_eq!(allocate(u64::MAX, &one_extreme, 8).unwrap(), vec![u64::MAX]);

    let wide = AllocationConstraints::new(1, 0, u64::MAX).unwrap();
    assert!(allocate(u64::MAX, &wide, 9).unwrap().contains(&u64::MAX));
}

/// Deterministic property-style sweep over generated valid constraint sets.
#[test]
fn generated_feasible_cases_always_conserve_and_respect_constraints() {
    for case_seed in 0u64..512 {
        let count = (case_seed as usize % 12) + 1;
        let min = case_seed.wrapping_mul(17) % 11;
        let max = min + (case_seed.wrapping_mul(31) % 23);
        let constraints = AllocationConstraints::new(count, min, max).unwrap();
        let width = constraints.max_total() - constraints.min_total();
        let total = constraints.min_total() + case_seed.wrapping_mul(13) % (width + 1);
        let allocations = allocate(total, &constraints, case_seed ^ 0x5EED).unwrap();

        assert_eq!(allocations.len(), count);
        assert_eq!(allocations.iter().copied().sum::<u64>(), total);
        assert!(allocations.iter().all(|value| (min..=max).contains(value)));
    }
}
