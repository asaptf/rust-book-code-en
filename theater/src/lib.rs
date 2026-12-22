//! A movie theater hall split into modules. Chapter 14.
//!
//! Only what's listed in `pub use` below is visible from outside:
//! `Money`, `Hall`, `SellError`. The rows, the report format, and the count of
//! sold seats are internals that can change without breaking the calling code.

mod hall;
mod money;
mod report;

pub use hall::{Hall, SellError};
pub use money::Money;
