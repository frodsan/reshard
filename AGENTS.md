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

## Plan

1. Modulo shard math. Done.
2. Jump consistent hash. Done.
3. Read the shard layout from TOML with `serde`, and handle errors with `Result`. Reject a shard count of 0, because `shard_for(key, 0)` returns `u32::MAX`.
4. SQLite shards with `rusqlite`. Copy rows in batches and make the copy resumable.
5. A `Shard` trait so storage can be swapped in tests.
6. Copy shards in parallel with threads.
7. Verify the copy and cut over.
8. Optional: Postgres with `sqlx` and `tokio`.

## Current state

Piece 3 is in progress. `src/config.rs` has the `Config` struct and 6 tests, pushed while they still fail so the owner can switch computers. The owner writes `parse` to make them pass. The hints so far: add `Deserialize` to the derive and use `toml::from_str`, convert the error with `map_err`, return early with `?`, and check for zero with a guard clause. Reading the config from a file comes after `parse` passes. Update this section when the state changes.
