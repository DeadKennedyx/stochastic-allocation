# stochastic-allocation

`stochastic-allocation` is a lightweight Rust library for distributing an exact
integer total among a configured number of bounded allocations. It contains
mathematical primitives only; transaction execution and application logic are
out of scope.

## Usage

Call `allocate` with integer amounts in a single asset's smallest unit.

```rust
use stochastic_allocation::{allocate, AllocationConstraints};

// Illustrative quote limits and a spendable total in satoshis.
let bounds = AllocationConstraints::new(4, 100_000, 600_000)?;
let tranches = allocate(1_000_000, &bounds)?;
assert_eq!(tranches.iter().sum::<u64>(), 1_000_000);
# Ok::<(), stochastic_allocation::AllocationError>(())
```

Each feasible ordered split is equally likely, including splits with equal or
round amounts. The sampler uses the operating system's random source to choose
an unbiased integer rank and maps it to exactly one split. An entropy failure
returns an error. A forced split needs no random draw. Exact counting is intended
for small tranche counts. Its cost grows with the count even for a fixed total.

For a swap, supply bounds from a current quote. Reserve fees paid separately
before splitting. If fees are deducted from the tranche, include them when
converting a required net minimum to a gross input minimum. Use the larger of
the applicable minima and the smaller of the applicable maxima, expressed in the
same asset and on the same side of the quote. These bounds are shared by every
tranche. Check each actual output against its own asset's rules and refresh the
quote for the return leg. Bitcoin dust depends on the output script and relay
fee policy. Show percentages only after computing the integer amounts.

## Public API

- `AllocationConstraints::new(count, min, max)` validates inclusive per-item
  bounds and checked aggregate capacity.
- `allocate(total, &constraints)` returns exactly `count` `u64` amounts,
  each within bounds, whose sum is exactly `total`.
- `AllocationError` reports invalid constraints, infeasible totals, integer
  overflow, and failures to reserve memory or obtain OS randomness.

Run `cargo test` to check the distribution, bounds, totals, and error paths.
See `examples/basic.rs` for a complete program.

## Migrating from 0.1

Remove `features = ["secure"]` from the dependency if present. Replace
`allocate_secure(total, &bounds)` or `allocate(total, &bounds, seed)` with
`allocate(total, &bounds)`. Handle errors directly as `AllocationError`,
including `AllocationError::Entropy` if the OS random source fails.

## License

Licensed under either the MIT License or Apache License, Version 2.0, at your
option. See `LICENSE-MIT` and `LICENSE-APACHE`.
