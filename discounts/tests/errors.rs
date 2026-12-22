//! Parse errors name the line, counting from one. This test appeared after a run of
//! `cargo mutants` (Chapter 26): not one property checked the line number.

use discounts::{ParseError, parse};

#[test]
fn errors_name_the_line_counting_from_one() {
    let error = parse("Popcorn;300;1\nCola;hundred;1\n").unwrap_err();
    assert_eq!(error, ParseError::Number { line: 2 });
    assert_eq!(error.to_string(), "line 2: price and qty must be numbers");
}
