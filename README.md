# stochastic-allocation

`stochastic-allocation` is a lightweight Rust library for distributing an exact
integer total among a configured number of bounded allocations. It contains
mathematical primitives only; transaction execution and application logic are
out of scope.

## Usage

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
