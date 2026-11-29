# What I learned

## 2026-11-29 ([changes](https://github.com/frodsan/reshard/tree/55ae571c398fc60bcabdfdbe4f2d7277bacb080e))

### Variables and functions

- Variables are read-only unless declared with `let mut`.
- A `;` after the last line makes a function return `()`, nothing.
- `println!` can name variables in the format string: `println!("{from} to {to}")`.

### Collections

- `Vec<T>` is Ruby's `Array`: `vec![1, 2]`, `v.push(3)`, `v.len()`, and `for n in &v` to loop without giving up the vector.
- An array `[T; N]` has a fixed size and a `Vec<T>` grows. A function that reads a list should take a slice `&[T]`, because it accepts both.

### Numbers

- Rust never mixes number types, so cast with `as`, like `key % count as u64`, and cast to the bigger type first because that never loses data.
- Integer overflow panics in debug builds and wraps in release builds, so pick the behavior with `wrapping_add`, `checked_add` (returns `None`) or `saturating_add` (stops at the max).

### Closures

- `||` starts a closure with no arguments, like Ruby's `-> { }`.
- `cond.then(|| value)` and `cond.then_some(value)` replace `if cond { Some(value) } else { None }`. `then` builds the value only when `cond` is true, and `then_some` always builds it, so use `then_some` for cheap values.

### Sharding algorithm

- The algorithm is jump consistent hash, from Google's paper [A Fast, Minimal Memory, Consistent Hash Algorithm](https://arxiv.org/abs/1406.2294) by John Lamping and Eric Veach.
- Modulo moves most keys, because `key % n` changes for almost every key when `n` changes. Going from 3 to 4 shards, a key stays only if `key % 3 == key % 4`.
- Jump hash moves only the keys the new shard needs. Each key either stays where it is or goes to the new shard, so no key moves between old shards.
- Example with 12 keys going from 3 to 4 shards:

| Key | Modulo 3 | Modulo 4 | Moved? | Jump 3 | Jump 4 | Moved? |
|----:|---------:|---------:|:------:|-------:|-------:|:------:|
| 0   | 0        | 0        |        | 0      | 0      |        |
| 1   | 1        | 1        |        | 0      | 0      |        |
| 2   | 2        | 2        |        | 0      | 3      | ✓      |
| 3   | 0        | 3        | ✓      | 2      | 3      | ✓      |
| 4   | 1        | 0        | ✓      | 1      | 1      |        |
| 5   | 2        | 1        | ✓      | 1      | 1      |        |
| 6   | 0        | 2        | ✓      | 2      | 2      |        |
| 7   | 1        | 3        | ✓      | 0      | 0      |        |
| 8   | 2        | 0        | ✓      | 0      | 0      |        |
| 9   | 0        | 1        | ✓      | 2      | 2      |        |
| 10  | 1        | 2        | ✓      | 2      | 2      |        |
| 11  | 2        | 3        | ✓      | 2      | 2      |        |

- Modulo moves 9 of the 12 keys, and some go from one old shard to another, like key 4 going from shard 1 to shard 0. Jump hash moves 2 keys, and both go to the new shard 3.
- With 10,000 keys, modulo moves 7,498 (75%) and jump hash moves 2,502 (25%). 25% is the minimum, because the new shard should hold a quarter of the keys.
