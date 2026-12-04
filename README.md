# stochastic-allocation

`stochastic-allocation` is a lightweight Rust library for distributing an exact
integer total among a configured number of bounded allocations. It contains
mathematical primitives only; transaction execution and application logic are
out of scope.

## Usage

### Unpredictable amounts

Enable the `secure` Cargo feature on your `stochastic-allocation` dependency.
Call `allocate_secure` with integer amounts in a single asset's smallest unit.

```rust
use stochastic_allocation::{allocate_secure, AllocationConstraints};

// Illustrative quote limits and a spendable total in satoshis.
let bounds = AllocationConstraints::new(4, 100_000, 600_000)?;
let tranches = allocate_secure(1_000_000, &bounds)?;
assert_eq!(tranches.iter().sum::<u64>(), 1_000_000);
# Ok::<(), Box<dyn std::error::Error>>(())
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

### Reproducible allocations

```rust
use stochastic_allocation::{allocate, AllocationConstraints};

let constraints = AllocationConstraints::new(4, 10, 40)?;
let allocations = allocate(100, &constraints, 42)?;
assert_eq!(allocations.iter().sum::<u64>(), 100);
# Ok::<(), stochastic_allocation::AllocationError>(())
```

The seed makes repeated calls reproducible. The generator is intended for
reproducible allocation variation and tests; it is not cryptographically secure
and does not promise perfectly uniform sampling.

## Public API

- `AllocationConstraints::new(count, min, max)` validates inclusive per-item
  bounds and checked aggregate capacity.
- `allocate(total, &constraints, seed)` returns exactly `count` `u64` amounts,
  each within bounds, whose sum is exactly `total`.
- `AllocationError` reports invalid bounds, zero count, infeasible totals, and
  integer overflow.

Run `cargo test --all-features` for deterministic synthetic property-style
checks and edge cases. See `examples/basic.rs` for a complete program.

## License

Licensed under either the MIT License or Apache License, Version 2.0, at your
option. See `LICENSE-MIT` and `LICENSE-APACHE`.
