# arenas-nostd

A bump and chunked arena allocator written in Rust (`no_std`-oriented).

## Overview

`rarena` allocates values, slices, and arrays linearly from arena chunks with alignment handling, reuses existing chunks after a `reset()`, and grows across linked chunks as capacity is reached.

## Example

```rust
use rarena::Arenas;

let mut arenas = Arenas::with_capacity(4096);

let n = arenas.alloc(42_i32);
*n += 8;
assert_eq!(*n, 50);

let slice = arenas.alloc_slice::<u64>(4);
slice[0] = 100;

arenas.reset();
// Existing chunks can be reused without reallocating the chain.
