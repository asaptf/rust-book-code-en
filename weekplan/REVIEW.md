# Review checklist

1. Compare the description with `git show --stat`: which files changed, and are any extra?
2. Start with the tests. Which tests were changed or deleted? Have any checks become
   weaker? Will each new test fail if the implementation is wrong?
3. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and
   `cargo test`.
4. Public API: what changed in `pub` signatures, and does it break the calling code?
5. Errors: for every `Ok(())`, `if let`, `.ok()`, `unwrap_or*`, and `as`, ask what
   happens with bad input and whether an error disappears silently.
6. Invariants: if a type has a rule that its constructor or its add method checks,
   does the new code bypass it?
7. Deleted lines: what went away with them.
8. Boundaries: zero, the maximum, negative values, empty collections, identical
   arguments.
