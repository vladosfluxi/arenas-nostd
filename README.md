# 🏟️ arenas-nostd

A small, `no_std` bump allocator for Rust that grows in chunks.

Allocation just moves a pointer forward. When a chunk fills up, another is linked on, and `reset` lets you reuse them all without going back to the global allocator.

## ✨ Features

- **Fast bump allocation** for values, slices and raw layouts
- **Alignment handling** for mixed types
- **Automatic growth** across linked chunks
- **Cheap reuse** with `reset`
- **`no_std`**, needing only `alloc`

## 📦 Installation

```toml
[dependencies]
arenas-nostd = "0.1.2"
```

Requires Rust 1.84 or newer and a global allocator.

## 🚀 Quick start

```rust
use arenas_nostd::Arenas;

let mut arenas = Arenas::with_capacity(4096);

// A single value
let n = arenas.alloc(42_i32);
*n += 8;
assert_eq!(*n, 50);

// A slice
let numbers = arenas.alloc_slice_copy(&[1_u64, 2, 3, 4]);
numbers[0] = 100;
assert_eq!(numbers[0], 100);

// Start over, keeping the chunks
arenas.reset();
assert_eq!(arenas.allocated_bytes(), 0);
```

## 🧰 API at a glance

### Creating

| Method | Description |
| --- | --- |
| `Arenas::new()` | Starts with a 4096-byte chunk |
| `Arenas::with_capacity(bytes)` | Starts with a chunk of the given size |
| `Arenas::with_layout(layout)` | Starts with a chunk of the given layout |

### Allocating

| Method | Description |
| --- | --- |
| `alloc(value)` | Moves one value into the arena |
| `alloc_slice_copy(&slice)` | Copies a slice of `Copy` items |
| `alloc_slice_clone(&slice)` | Clones a slice item by item |
| `alloc_slice::<T>(count)` | Reserves an **uninitialised** slice (see Safety) |
| `alloc_layout(layout)` | Reserves uninitialised bytes |

### Managing and inspecting

| Method | Description |
| --- | --- |
| `reset()` | Rewinds every chunk |
| `chunk_count()` | Number of chunks |
| `total_capacity()` | Bytes reserved |
| `allocated_bytes()` | Bytes used, including padding |
| `fill_ratio()` | Average chunk fill (0–100) |

## 🔁 How growth works

```text
 first                                current
   │                                     │
   ▼                                     ▼
┌──────────┐      ┌────────────────┐      ┌──────────────────────┐
│ chunk 1  │ ───▶ │    chunk 2     │ ───▶ │       chunk 3        │
│  4 KiB   │      │     8 KiB      │      │       16 KiB         │
└──────────┘      └────────────────┘      └──────────────────────┘
```

Each new chunk is usually twice the size of the last, and larger if a single request needs it.

## ♻️ Lifetimes and reset

References returned by the arena borrow it. Because `reset` takes `&mut self`, the compiler stops you from using them afterwards.

```rust
use arenas_nostd::Arenas;

let mut arenas = Arenas::new();
let value = arenas.alloc(1);
*value += 1; // last use of `value`
arenas.reset(); // fine
```

## ⚠️ Safety and limitations

- **Destructors never run.** Values such as `String` or `Vec` stored in the arena leak their heap memory.
- **`alloc_slice` is currently unsound.** It returns uninitialised memory as `&mut [T]`, and huge counts can overflow in release builds. Prefer `alloc_slice_copy` or `alloc_slice_clone`.
- **Zero capacity is not supported.** `with_capacity(0)` causes undefined behaviour.
- **`first`, `current` and `next_cap` are public** but internal. Do not modify them.

## 🧪 Testing

```sh
cargo test
cargo +nightly miri test
```
