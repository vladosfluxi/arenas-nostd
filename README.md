# 🏟️ arenas-nostd

A small, `no_std` bump allocator for Rust that grows in chunks.

Allocation just moves a pointer forward. When a chunk fills up, another is linked on, and `reset` lets you reuse them all without going back to the global allocator.

## ✨ Features

- **Fast bump allocation** for values, slices and raw layouts
- **Alignment handling** for mixed types
- **Automatic growth** across linked chunks
- **Cheap reuse** with `reset`
- **Arena-backed `Box`** that runs destructors when dropped
- **`no_std`**, needing only `alloc`

## 📦 Installation

```sh
cargo add arenas-nostd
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

## 📦 Box

`Box<'a, T>` is an owning pointer whose storage lives in the arena. Unlike plain `alloc`, it **drops the value** when it goes out of scope.

```rust
use arenas_nostd::{Arenas, Box};
use std::rc::Rc;

let arenas = Arenas::new();
let counter = Rc::new(());

{
    let mut n = Box::new_in(&arenas, 41);
    *n += 1;
    assert_eq!(*n, 42);

    let _owned = Box::new_in(&arenas, Rc::clone(&counter));
    assert_eq!(Rc::strong_count(&counter), 2);
} // both boxes dropped here

assert_eq!(Rc::strong_count(&counter), 1);
```

A `Box` borrows the arena, so `reset` can't be called while one is alive. Dropping a `Box` runs the destructor but doesn't free the bytes; `reset` does that.

| Method | Description |
| --- | --- |
| `Box::new_in(&arenas, value)` | Moves a value into the arena |
| `into_inner()` | Moves the value out |
| `leak()` | Returns `&'a mut T`; the destructor never runs |
| `into_raw()` | Returns `*mut T`; the destructor never runs, and the pointer is **not** tied to the arena |
| `unsafe from_raw(ptr)` | Rebuilds a `Box` from a raw pointer |

`Box` also implements `Deref`, `DerefMut`, `Borrow`, `Hash`, `Eq`, `Ord`, `Display` and `Debug`.

> It shares its name with the standard library's `Box`. If you use both, import it as `use arenas_nostd::Box as ArenaBox;`.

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

- **Destructors only run for values in a `Box`.** Anything stored with `alloc` or the slice methods is never dropped, so types such as `String` or `Vec` leak their heap memory.
- **`alloc_slice` is currently unsound.** It returns uninitialised memory as `&mut [T]`, and huge counts can overflow in release builds. Prefer `alloc_slice_copy` or `alloc_slice_clone`.
- **Zero capacity is not supported.** `with_capacity(0)` causes undefined behaviour.
- **`first`, `current` and `next_cap` are public** but internal. Do not modify them.
- **`into_raw` and `from_raw` bypass the borrow checker.** Don't use a raw pointer after `reset`.
