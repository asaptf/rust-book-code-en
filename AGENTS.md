# Rules for agents in this repository

These are the examples for the book "Rust for the Age of Agents". Every example must build,
pass its tests, and stay quiet under clippy. The code is read by people who are only learning
Rust: write it so that you wouldn't be ashamed to show it in a book.

## Environment

- The Rust version and the edition are pinned in `rust-toolchain.toml` and `Cargo.toml`.
  Don't change them, even if you think newer is better.
- One Cargo workspace. A new example is a new folder and a line in `members` in the root
  `Cargo.toml`. A package turns on the shared lints: `[lints] workspace = true`.

## Before you say "done"

Run all three commands from the repository root. All of them must pass without errors or
warnings:

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

If something doesn't pass, the task isn't done. Don't report success until you've seen the
green output with your own eyes.

## Tests

- We work test-first: tests describe what has to be done. Your job is to make them green by
  changing the code, not the tests.
- Don't change or delete existing tests. If a test looks wrong, stop and explain why.
- New behavior means a new test.

## Code

- Outside tests, no `unwrap()`, `expect()`, `panic!`, `todo!()`, or `unimplemented!()`.
  Errors are returned through `Result` with your own error type.
- Don't add `.clone()` to calm the borrow checker. First try borrowing (`&`, `&mut`) or
  change the order of operations.
- Don't use `as` to convert numbers if a value can be lost: there's `TryFrom` / `try_into()`.
- `unsafe` is forbidden by the workspace lints. Don't try to get around the ban.
- Don't add dependencies without being asked. If there's no way without a crate, suggest it
  and explain why, but don't add it yourself.
- Document public functions and types with `///` comments.
- Identifiers, comments, and messages for people are in English.

## Size of changes

One task is one logical change. Don't touch files that have nothing to do with the task, and
don't do refactorings "while you're at it".
