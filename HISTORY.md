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
