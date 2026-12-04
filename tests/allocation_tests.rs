use stochastic_allocation::{allocate, AllocationConstraints, AllocationError};

#[test]
fn conserves_total_and_respects_bounds() {
    let constraints = AllocationConstraints::new(7, 2, 19).unwrap();
    for _ in 0..128 {
        let result = allocate(83, &constraints).unwrap();
        assert_eq!(result.len(), 7);
        assert_eq!(result.iter().copied().sum::<u64>(), 83);
        assert!(result.iter().all(|value| (2..=19).contains(value)));
    }
}

#[test]
fn rejects_impossible_totals_with_bounds() {
    let constraints = AllocationConstraints::new(3, 4, 8).unwrap();
    assert_eq!(
        allocate(11, &constraints),
        Err(AllocationError::InfeasibleTotal {
            total: 11,
            min_total: 12,
            max_total: 24
        })
    );
    assert!(matches!(
        allocate(25, &constraints),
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
        allocate(0, &constraints),
        Err(AllocationError::AllocationFailure)
    );
}

#[test]
fn diagnostics_omit_allocation_amounts() {
    let bounds = AllocationConstraints::new(4, 111_111, 222_222).unwrap();
    let invalid_bounds = AllocationConstraints::new(4, 222_222, 111_111).unwrap_err();
    let infeasible_total = allocate(123_456, &bounds).unwrap_err();

    let mut diagnostics = vec![format!("{bounds:?}"), format!("{bounds:#?}")];
    for error in [invalid_bounds, infeasible_total] {
        diagnostics.extend([
            error.to_string(),
            format!("{error:?}"),
            format!("{error:#?}"),
        ]);
    }
    for diagnostic in diagnostics {
        for value in [
            111_111,
            222_222,
            123_456,
            bounds.min_total(),
            bounds.max_total(),
        ] {
            assert!(
                !diagnostic.contains(&value.to_string()),
                "amount in diagnostic"
            );
        }
    }
}

#[test]
fn handles_zero_and_extreme_values() {
    let zeros = AllocationConstraints::new(4, 0, 0).unwrap();
    assert_eq!(allocate(0, &zeros).unwrap(), vec![0; 4]);

    let one_extreme = AllocationConstraints::new(1, u64::MAX, u64::MAX).unwrap();
    assert_eq!(allocate(u64::MAX, &one_extreme).unwrap(), vec![u64::MAX]);

    let wide = AllocationConstraints::new(1, 0, u64::MAX).unwrap();
    assert_eq!(allocate(u64::MAX, &wide).unwrap(), vec![u64::MAX]);
}

/// Deterministic property-style sweep over generated valid constraint sets.
#[test]
fn generated_feasible_cases_always_conserve_and_respect_constraints() {
    for case in 0u64..512 {
        let count = (case as usize % 12) + 1;
        let min = (case * 17) % 11;
        let max = min + (case * 31) % 23;
        let constraints = AllocationConstraints::new(count, min, max).unwrap();
        let width = constraints.max_total() - constraints.min_total();
        let total = constraints.min_total() + (case * 13) % (width + 1);
        let allocations = allocate(total, &constraints).unwrap();

        assert_eq!(allocations.len(), count);
        assert_eq!(allocations.iter().copied().sum::<u64>(), total);
        assert!(allocations.iter().all(|value| (min..=max).contains(value)));
    }
}
