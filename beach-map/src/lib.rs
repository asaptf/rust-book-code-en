//! Beach map, the Chapter 3 example: a person writes types and tests, an agent the rest.
//!
//! The crab's coordinates arrive as a string like `"3,-2"`: first `x`, then `y`.

/// The crab's position on the sand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

/// What can go wrong when parsing a string of coordinates.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The string is empty or all whitespace.
    Empty,
    /// The string has no comma between `x` and `y`.
    MissingComma,
    /// One of the parts isn't an `i32` number. Holds that part, trimmed of whitespace.
    BadNumber(String),
}

/// Parses a string like `"x,y"` into a [`Position`].
///
/// Spaces around the numbers are allowed: `" 3 , -2 "` is the same as `"3,-2"`.
pub fn parse_position(s: &str) -> Result<Position, ParseError> {
    let input = s.trim();
    if input.is_empty() {
        return Err(ParseError::Empty);
    }

    let (x, y) = input.split_once(',').ok_or(ParseError::MissingComma)?;
    let x = x.trim();
    let y = y.trim();

    let x = x.parse::<i32>().map_err(|_| ParseError::BadNumber(x.to_owned()))?;
    let y = y.parse::<i32>().map_err(|_| ParseError::BadNumber(y.to_owned()))?;

    Ok(Position { x, y })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_pair() {
        assert_eq!(parse_position("3,-2"), Ok(Position { x: 3, y: -2 }));
    }

    #[test]
    fn trims_spaces_around_numbers() {
        assert_eq!(parse_position(" 3 , -2 "), Ok(Position { x: 3, y: -2 }));
    }

    #[test]
    fn empty_string_is_an_error() {
        assert_eq!(parse_position(""), Err(ParseError::Empty));
        assert_eq!(parse_position("   "), Err(ParseError::Empty));
    }

    #[test]
    fn number_without_comma_is_an_error() {
        assert_eq!(parse_position("3"), Err(ParseError::MissingComma));
    }

    #[test]
    fn reports_the_part_that_is_not_a_number() {
        assert_eq!(parse_position("3,crab"), Err(ParseError::BadNumber("crab".into())));
    }

    #[test]
    fn extra_parts_belong_to_y_and_are_rejected() {
        // We split at the first comma: everything after it has to be the number y.
        assert_eq!(parse_position("1,2,3"), Err(ParseError::BadNumber("2,3".into())));
    }

    #[test]
    fn overflow_is_an_error_not_a_panic() {
        assert_eq!(
            parse_position("99999999999,0"),
            Err(ParseError::BadNumber("99999999999".into()))
        );
    }
}
