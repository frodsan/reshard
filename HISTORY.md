# What I learned

## 2026-11-29 ([code at end of day](https://github.com/frodsan/reshard/tree/7d98477f02125c9a74f5107fd690373539e2b36b))

- Variables are read-only unless declared with `let mut`.
- `Vec<T>` is Ruby's `Array`: `vec![1, 2]`, `v.push(3)`, `v.len()`, and `for n in &v` to loop without giving up the vector.
- An array `[T; N]` has a fixed size and a `Vec<T>` grows. A function that reads a list should take a slice `&[T]`, because it accepts both.
- Rust never mixes number types, so cast with `as`, like `key % count as u64`, and cast to the bigger type first because that never loses data.
- The sharding algorithm comes from [A Fast, Minimal Memory, Consistent Hash Algorithm](https://arxiv.org/abs/1406.2294). It moves far fewer keys than modulo when shards are added.
- Integer overflow panics in debug builds and wraps in release builds, so pick the behavior with `wrapping_add`, `checked_add` (returns `None`) or `saturating_add` (stops at the max).
- A `;` after the last line makes a function return `()`, nothing.
