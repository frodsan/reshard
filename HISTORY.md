# What I learned

## 2026-11-29

### `let` vs `let mut`

- Variables are read-only by default. Ruby is the opposite.
- Add `mut` to change a value. The compiler checks this, not the runtime.

```rust
let moves = Vec::new();
moves.push(1);          // error: not mutable

let mut moves = Vec::new();
moves.push(1);          // ok
```

### Vectors

- `Vec<T>` is Ruby's `Array`. It grows, and every item has the same type.

```rust
let mut v = Vec::new();     // empty, type inferred from use
let v2 = vec![10, 20, 30];  // with values

v.push(10);                 // Ruby: v << 10
v.len();                    // Ruby: v.length, returns usize
v.is_empty();               // Ruby: v.empty?
```

- Loop with `&` to borrow, so the vector is still usable after.

```rust
for n in &v2 { }            // n is &i32
for &n in &v2 { }           // n is i32
for (i, n) in v2.iter().enumerate() { }  // Ruby: each_with_index
```

### Array vs vector vs slice

- Array `[T; N]` has a fixed size. You can't push to it.
- Vector `Vec<T>` grows. Use it most of the time.
- Slice `&[T]` is a borrowed view of an array or a vector.
- Take a slice as a parameter, so the function accepts both.

```rust
fn total(keys: &[u64]) -> u64 { keys.iter().sum() }

total(&[1, 2, 3]);          // array
total(&vec![1, 2, 3]);      // vector
```

### Casting with `as`

- Rust never mixes integer types. `u64 % u32` doesn't compile.
- Cast with `as`. Cast to the bigger type first, because that never loses data.

```rust
fn shard_for(key: u64, shard_count: u32) -> u32 {
    (key % shard_count as u64) as u32
}
```

## 2026-11-29, piece 2: jump consistent hash

### The algorithm

- Goal: when a shard is added, only the keys the new shard needs move. Modulo moves almost all of them.
- Picture adding shards one at a time. At each step a key moves to the new shard with chance `1 / shard_count`, or stays.
- Jump hash rolls a dice seeded with the key and computes the next step where the key moves: `j = (b + 1) / r`.
- The dice is `key * 2862933555777941757 + 1`, wrapping at 2^64. Only the top 31 bits are used (`key >> 33`), because the low bits repeat in patterns.
- It takes about 11 jumps for 1,000 shards.
- Paper: [A Fast, Minimal Memory, Consistent Hash Algorithm](https://arxiv.org/abs/1406.2294), Lamping and Veach, Google, 2014.

### Integer overflow

- Integers have a fixed size. Ruby's grow, Rust's don't.
- Overflow panics in debug builds and wraps silently in release builds.
- Pick the behavior with a method.

```rust
let x: u8 = 250;
x + 10                  // debug: panic
x.wrapping_add(10)      // 4, wraps around
x.checked_add(10)       // None, didn't fit
x.saturating_add(10)    // 255, stops at the max
```

### Functions

- A `;` after the last line makes the function return `()`, nothing.

```rust
fn double(x: u32) -> u32 {
    x * 2       // returns x * 2
}               // with `x * 2;` it would not compile
```
