# reshard

A CLI that moves rows between SQLite shard files when the shard count changes. The owner is a Ruby developer with 15+ years of experience who is learning Rust with this project.

## How to teach

- The owner writes the real code. Claude writes boilerplate and the failing tests that define each piece.
- Give hints, Ruby comparisons and explanations of compiler errors. Don't write the solution.
- Work one small piece at a time. Don't start the next piece until the owner asks.
- Check any reference implementation in a scratch directory outside the repo, never in `src/`.
- No code comments. Put CLI help text in clap attributes, like `#[arg(long, help = "...")]`.

## Workflow

- Run `cargo test`, `cargo fmt --check` and `cargo clippy` before each commit.
- Commit to `main` and push after each change the owner approves. Don't push failing tests. Keep new tests uncommitted until the owner's code passes them.
- `sed` on this machine is GNU sed, so use `sed -i`, not `sed -i ''`. `python3` isn't set up through asdf here.

## HISTORY.md

- One `## YYYY-MM-DD` heading per day. Under it, group the bullets by topic with `###` subtitles in sentence case, like `### Collections` or `### Numbers`.
- One short sentence per topic. Inline code is fine, no code blocks. A topic the owner wants explained in depth, like the sharding algorithm, can have a few sentences and a markdown table as an example.
- The owner trims details, so keep only what they'd want to remember.
- Put a `([changes](URL))` link after each date. The URL is a GitHub compare view from the last commit of the previous day to the last commit of this day: `https://github.com/frodsan/reshard/compare/OLD...NEW`. Find `OLD` with `git log --before=YYYY-MM-DD -1`.
- Propose the bullets in chat before writing them.

## Goal

At the end, `reshard` has four commands that read the same config file:

- `plan` reads the real keys from the shard files and reports which rows move where.
- `copy` copies each moving row to its new shard in batches, saves its progress after each batch so a rerun continues where it stopped, and copies shards in parallel. The old shards keep their rows.
- `verify` checks that every row is in the shard `shard_for` says, and that copies match the originals.
- `cutover` switches the config to the new shard count and deletes the moved rows from their old shards.

The command names and flags are a sketch. Decide the real ones with the owner in each piece.

## Plan

Each piece lists the Rust topics it teaches.

1. Modulo shard math. Variables, `Vec`, slices, `as` casts. Done.
2. Jump consistent hash. Integer overflow, wrapping math, iterators, closures. Done.
3. Read the config from TOML with `serde`, and reject a shard count of 0, because `shard_for(key, 0)` returns `u32::MAX`. `Result`, `?`, `map_err`, derive macros, reading files.
4. SQLite shards with `rusqlite`. Copy rows in batches and make the copy resumable. Ownership, borrowing, `Clone` and `Copy`, `Option`, error enums.
5. A `Shard` trait so tests can use in-memory shards. Traits, generics, `impl Trait` and `dyn Trait`.
6. Copy shards in parallel with threads. `std::thread`, `Send`, `Arc`, `Mutex`, channels.
7. `verify` and `cutover`. Integration tests that use temporary files.
8. Optional: Postgres with `sqlx` and `tokio`. `async` and `await`.

## Current state

Piece 3 is in progress. `src/config.rs` has the `Config` struct and 6 tests, pushed while they still fail so the owner can switch computers. The owner writes `parse` to make them pass. The hints so far: add `Deserialize` to the derive and use `toml::from_str`, convert the error with `map_err`, return early with `?`, and check for zero with a guard clause. Reading the config from a file comes after `parse` passes. Update this section when the state changes.
