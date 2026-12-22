# Rules for agents in this repository

A movie theater chain's price list. The code runs at box offices: a wrong price costs money.

## What is where

- `src/lib.rs`: the price list types and calculations. Public API: everything marked `pub`.
- `tests/`: integration tests, one file per topic.

## Before you say "done"

Run these from the repository root. All of them must pass without errors or warnings:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

If something doesn't pass, the task isn't done. Don't report success until you've seen the
green output with your own eyes. If you can't make it green, stop and write what's in
the way.

## Money

- Money is whole kopecks in `u64`. No `f32`/`f64` for money, not in storage, not in
  intermediate calculations, not when parsing strings.
- A price in text is parsed into kopecks using integers only. A string that can't be
  parsed exactly is an error, not something to round.

## Code

- Outside tests, no `unwrap()`, `expect()`, `panic!`, indexing `[i]` that can go out of
  bounds, `todo!()`, or `unimplemented!()`. Errors are returned through `Result` with your
  own error type (an `enum`), not a `String`.
- Don't use `as` for numbers: there's `From`, `TryFrom`, and `try_into()`.
- Don't add `.clone()` to calm the borrow checker.
- `unsafe` is forbidden.
- Don't add dependencies without being asked.
- Document public functions and types with `///` comments, with an example if the
  function parses input.

## Tests

- Don't change or delete existing tests.
- New behavior means a new test. Input parsing needs tests both for valid input and for
  every kind of error.

## Size of changes

One task is one logical change. Don't change the existing public API without being asked,
and don't do refactorings "while you're at it".
