use std::collections::{BTreeMap, BTreeSet};

use super::*;

#[test]
fn each_feasible_vector_has_exactly_one_rank() {
    // Enumerate vectors independently of the counting and decoding algorithm.
    for count in 1usize..=5 {
        for min in [0, 3] {
            for width in 0u64..=4 {
                let c = AllocationConstraints::new(count, min, min + width).unwrap();
                let radix = width + 1;
                let mut groups = BTreeMap::<u64, BTreeSet<Vec<u64>>>::new();
                for mut code in 0..radix.pow(count as u32) {
                    let mut vector = Vec::new();
                    for _ in 0..count {
                        vector.push(min + code % radix);
                        code /= radix;
                    }
                    groups
                        .entry(vector.iter().sum())
                        .or_default()
                        .insert(vector);
                }
                for (total, expected) in groups {
                    let slack = (total - c.min_total()).min(c.max_total() - total);
                    assert_eq!(
                        ways_through(count as u64, slack, width, width),
                        BigUint::from(expected.len())
                    );
                    let mut actual = BTreeSet::new();
                    for rank in 0..expected.len() {
                        let encoded = (rank as u64).to_be_bytes();
                        let mut draws = 0;
                        let vector = sample(total, &c, |bytes| {
                            draws += 1;
                            assert_eq!(draws, 1, "an in-range rank was rejected");
                            bytes.copy_from_slice(&encoded[encoded.len() - bytes.len()..]);
                            Ok(())
                        })
                        .unwrap();
                        assert!(actual.insert(vector), "two ranks decoded to the same split");
                    }
                    assert_eq!(actual, expected);
                }
            }
        }
    }
}

#[test]
fn rejects_an_out_of_range_rank_and_propagates_entropy_failures() {
    let c = AllocationConstraints::new(3, 0, 1).unwrap();
    let mut bytes_to_try = [0xff, 1].into_iter();
    let parts = sample(1, &c, |bytes| {
        bytes.copy_from_slice(&[bytes_to_try.next().unwrap()]);
        Ok(())
    })
    .unwrap();
    assert_eq!(bytes_to_try.next(), None);
    assert_eq!(parts, [0, 1, 0]);
    let mut calls = 0;
    let result = sample(1, &c, |bytes| {
        calls += 1;
        if calls == 1 {
            bytes.fill(0xff);
            Ok(())
        } else {
            Err(getrandom::Error::UNEXPECTED)
        }
    });
    assert!(
        matches!(result, Err(SecureAllocationError::Entropy(e)) if e == getrandom::Error::UNEXPECTED)
    );
}

#[test]
fn handles_infeasible_and_forced_totals_before_drawing() {
    let c = AllocationConstraints::new(4, 10, 40).unwrap();
    for total in [39, 161] {
        assert!(matches!(sample(total, &c, |_| panic!("unexpected draw")),
            Err(SecureAllocationError::Allocation(AllocationError::InfeasibleTotal {
                total: t, min_total: 40, max_total: 160,
            })) if t == total));
    }
    for (total, expected) in [(40, 10), (160, 40)] {
        assert_eq!(
            sample(total, &c, |_| panic!("unexpected draw")).unwrap(),
            [expected; 4]
        );
    }
    let c = AllocationConstraints::new(1, 0, u64::MAX).unwrap();
    assert_eq!(
        sample(u64::MAX - 1, &c, |_| panic!("unexpected draw")).unwrap(),
        [u64::MAX - 1]
    );
    let c = AllocationConstraints::new(usize::MAX, 0, 0).unwrap();
    assert!(matches!(
        allocate_secure(0, &c),
        Err(SecureAllocationError::Allocation(
            AllocationError::AllocationFailure
        ))
    ));
}

#[test]
fn large_counts_of_possible_splits_and_totals_use_exact_arithmetic() {
    let cap = u64::MAX / 4;
    let c = AllocationConstraints::new(4, 0, cap).unwrap();
    assert!(ways_through(4, 2 * cap, cap, cap).bits() > 128);
    for total in [1, cap, 2 * cap, c.max_total() - 1] {
        let parts = allocate_secure(total, &c).unwrap();
        assert_eq!(parts.len(), 4);
        assert!(parts.iter().all(|&v| v <= cap));
        assert_eq!(
            parts.iter().map(|&v| u128::from(v)).sum::<u128>(),
            u128::from(total)
        );
    }
}
