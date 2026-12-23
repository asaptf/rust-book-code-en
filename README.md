<p align="center"><a href="https://www.amazon.com/dp/B0HXDPMQL5"><img src="images/cover.png" width="280" alt="Cover of Rust for the Age of Agents: a crab holding up a terminal window"></a></p>

<h1 align="center">Rust for the Age of Agents</h1>

<p align="center"><b>Code for the book</b> by Andrey Sapunov</p>

<p align="center"><a href="https://github.com/asaptf/rust-book-code-ru">Русский</a> · <b>English</b></p>

<p align="center"><a href="https://www.amazon.com/dp/B0HXDPMQL5"><b>Get the book on Amazon</b></a></p>

<p align="center"><a href="https://github.com/asaptf/rust-book-code-en/actions/workflows/ci.yml"><img src="https://github.com/asaptf/rust-book-code-en/actions/workflows/ci.yml/badge.svg" alt="CI"></a></p>

All the examples from *Rust for the Age of Agents: The Language That Checks Code for You
and Your Agents*, [available on Amazon](https://www.amazon.com/dp/B0HXDPMQL5). Every example builds and passes its tests on
Linux, macOS, and Windows: CI checks that on every change.

## How to run it

You need Rust installed through rustup (Chapter 1). The compiler version is pinned in
`rust-toolchain.toml`, and rustup will install it on the first run.

```bash
git clone https://github.com/asaptf/rust-book-code-en.git
cd rust-book-code-en
cargo run -p ferris-walk      # run one example
cargo run -p word-freq -- word-freq/beach.txt   # an example with an argument
cargo run -p cinema -- 4      # seat a party of four at the movies
cargo test --workspace        # all the tests
cargo clippy --workspace      # the linter
```

## Examples by chapter

| Chapter | Folder | What's inside |
|---|---|---|
| 1. Your Workspace | `ferris-walk` | The first project: checking the installation |
| 2. An Editor That Knows Rust | `ferris-walk` | The same project: type hints, tests, and the debugger in an IDE |
| 3. Rust with an Agent | `beach-map` | Parsing coordinates: a human wrote the types and tests, an agent the implementation |
| 4. Hello, Cargo | `word-freq` | The most frequent words in a file: a dependency, a library and a program, debug and release |
| 5. Variables, Types, Expressions | `split-bill` | Splitting a bill: kopecks in `u64`, overflow, `as` versus `TryFrom`; the `overflow` and `casts` examples |
| 6. Functions and Control Flow | `cinema` | Seating a party in a movie theater: `if` and `loop` as expressions, loop labels, early return, the `!` type; the `labels` example |
| 7. Ownership | `multiplex` | Halls of any size on `Vec`: moves, `Clone`, handing ownership back on failure; the `sizes`, `drop_order`, and `exit_buffer` examples |
| 8. Borrowing | `box-office` | A box office with several halls: `&` and `&mut`, moving people between halls in two steps; the `split` example |
| 9. Strings and Slices | `marquee` | The board above the box office: `String` and `&str`, UTF-8, slices, `Cow`; the `lengths` and `concat` examples |
| 10. Structs and Methods | `showtime` | A screening: `Hall`, `Show`, the `ShowBuilder` builder, `Money` as a newtype |
| 11. Enums and `match` | `tickets` | Kinds of tickets and states of seats: `enum`, exhaustive `match`, `Option` |
| 12. Errors | `orders` | Orders from a file: `Result`, `?`, your own errors with `thiserror`, `anyhow` in `main` |
| 13. Collections | `bookings` | A program, bookings, and a waiting list: `BTreeMap`, `HashMap`, `HashSet`, `VecDeque` |
| 14. Modules, Crates, Visibility | `theater` | A hall laid out in modules: `mod`, `pub(crate)`, `pub use`, `#[non_exhaustive]` |
| 15. Generics and Traits | `tariffs` | A receipt for tickets, snacks, and combos: your own trait, generic functions, `Add`, `Sum`, `FromStr` |
| 16. Trait Objects and Dispatch | `till` | A mixed receipt: `Box<dyn Item>`, the size of fat pointers, an enum instead of a trait object |
| 17. Lifetimes | `afisha` | A schedule without copies: a struct with references, elision, `OwnedSession` |
| 18. Closures and Iterators | `revenue` | A day's revenue: closures, your own iterator, a loop and an iterator in assembly |
| 19. Smart Pointers | `loyalty` | A family bonus account: `Box`, `Rc` and `Weak`, `RefCell` and `Cell`, and the same thing without them |
| 20. Patterns and Advanced Types | `projector` | A screening as a state machine in types, parsing box office commands with patterns |
| 21. Macros | `ids` | Movie theater identifiers declared with `macro_rules!`, and a macro versus a function |
| 22. Unit, Integration, and Doc Tests | `refunds` | Ticket refund rules checked by three kinds of tests |
| 23. Test-First with an Agent | `seating` | Seating a group in a hall: the tests were written before the implementation |
| 24. Properties Instead of Examples | `discounts` | A discount spread over receipt lines, and a receipt to text and back; property tests with proptest |
| 25. Snapshots, Mocks, and Fixtures | `reminders` | Text message reminders about a screening: fakes, mockall mocks, and insta snapshots |
| 26. Fuzzing, Miri, and Mutation Testing | `seatspec` | A list of seats in one line; the fuzz target is in `seatspec/fuzz` (nightly) |
| 27. Benchmarks and Coverage | `topchart` | A box office chart from a sales log, a divan benchmark (`cargo bench -p topchart`) |
| 28. Threads, `Send`, and `Sync` | `sellout` | Box offices in threads sell seats in one hall: `thread::scope`, `Mutex`, a channel, an atomic |
| 29. Data Parallelism | `ticketcodes` | A day's ticket numbers and codes, sequentially and with rayon (`cargo bench -p ticketcodes`) |
| 30. Async | `showtimes` | Free seats across a chain of theaters on tokio: `JoinSet`, `timeout`, `spawn_blocking`, a test with paused time |
| 31. Reviewing Concurrent Code | `ticketdesk` | A box office after review: one state under one lock, a text message after the sale, a deadlock test with a timeout |
| 32. An Agent-Friendly Project | `pricelist` | Importing a price list without `f64`: strict lints in `Cargo.toml`, `clippy.toml` for tests, the package's own `AGENTS.md` |
| 33. How to Set a Task | `hallplan` | A hall schedule with cleaning between screenings: a task set by tests, and edge cases |
| 34. Typical Agent Mistakes | `loyalclub` | Three borrowing errors (E0502, E0499, E0515) fixed without `clone`, `RefCell`, or `'static` |
| 35. Reviewing Rust Code: A Checklist | `weekplan` | A week's schedule after review: one place that checks for overlaps, shifting and copying a day without silent errors; `REVIEW.md` with the checklist |
| 36. Dependencies and the Supply Chain | `salesreport`, `deny.toml` | JSON and date parsing on the standard library; `cargo deny` rules for the whole workspace |
| 37. A Command-Line Tool | `seance` | clap with subcommands and an environment variable, exit codes, a closed pipe, tests of the binary |
| 38. A Web Service | `repertoire` | axum: errors as HTTP, extractor rejections as JSON, shared state under a mutex, tests without a network |
| 39. A Database | `ticketdb` | sqlx and SQLite: migrations, queries checked at compile time, an idempotent sale, tests under load |
| 40. Observability | `checkout` | tracing and metrics: spans without personal data, levels for failures, low-cardinality labels, tests of logs and metrics |
| 41. Performance | `boxstats` | a quadratic search and string copies, measurements in release, the old version as a reference for a differential test |
| 42. `unsafe` and FFI | `seatbits` | a wrapper over a C library: ownership, copying the error, a lock against a race on a shared buffer, lints for `unsafe` |
| 43. WebAssembly and Embedded Systems | `seatmap` | `no_std` with `alloc`, printing behind the `std` feature, exact distances instead of `sqrt`, the old version as a reference |
| 44. A Pipeline from Scratch | `ticketfmt` | three mistakes only a full CI can see: Windows, a feature, the minimum version |
| 45. Quality Gates | `seatclass` | a public API under `cargo-semver-checks`, `#[non_exhaustive]`; `quality.yml` |
| 46. Builds and Artifacts | `showboard` | a Docker image on musl and `scratch`, stopping on SIGTERM, building from a workspace |
| 47. Releases | `seatcodes` | an incompatible 0.2.0 release: `include`, a CHANGELOG with a migration recipe, the README as a doctest |
| 48. Delivering to Production | `fares` | a discount behind a flag: a switch and a list of theaters, rereading settings on the fly, rollback |
| 49. An Agent in the Pipeline | `.github/` | read-only permissions, actions pinned by hash, `persist-credentials: false`, `dependabot.yml`, the `zizmor` job |

## How the repository is organized

- One Cargo workspace: `Cargo.toml` in the root lists all the examples, and the shared
  `target/` folder sits next to it.
- Shared lint rules are in `[workspace.lints]` in the root `Cargo.toml`.
- `rust-toolchain.toml` holds the compiler version, `rustfmt.toml` the formatting settings.
- `.github/workflows/ci.yml` is the CI pipeline (Chapter 44), `quality.yml` the quality gates (Chapter 45). The `docker` job in `ci.yml` checks the image from Chapter 46, the `zizmor` job in `quality.yml` checks the workflows themselves (Chapter 49).
- `AGENTS.md` has the rules for AI agents that work on this code (Chapter 3). `CLAUDE.md`
  includes it for Claude Code.

Found a mistake? Open an issue.
