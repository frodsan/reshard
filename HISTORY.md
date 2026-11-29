# What I learned

## 2026-11-29

- Variables are read-only unless declared with `let mut`.
- `Vec<T>` is Ruby's `Array`: `vec![1, 2]`, `v.push(3)`, `v.len()`, and `for n in &v` to loop without giving up the vector.
- An array `[T; N]` has a fixed size and a `Vec<T>` grows. A function that reads a list should take a slice `&[T]`, because it accepts both.
- Rust never mixes number types, so cast with `as`, like `key % count as u64`, and cast to the bigger type first because that never loses data.
- Consistent hashing moves only the keys a new shard needs. Modulo moves almost all of them.
- Jump hash pictures adding shards one at a time, rolls a dice seeded with the key, and jumps to the next shard count where the key moves: `j = (b + 1) / r`.
- The dice is `key * 2862933555777941757 + 1`, wrapping at 2^64, and only its top 31 bits are used (`key >> 33`) because the low bits repeat in patterns.
- Jump hash paper: [A Fast, Minimal Memory, Consistent Hash Algorithm](https://arxiv.org/abs/1406.2294), Lamping and Veach, Google, 2014.
- Integer overflow panics in debug builds and wraps in release builds, so pick the behavior with `wrapping_add`, `checked_add` (returns `None`) or `saturating_add` (stops at the max).
- A `;` after the last line makes a function return `()`, nothing.
