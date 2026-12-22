//! A discount on the whole receipt, spread over its lines, and the receipt as text.

use std::fmt;

/// Spreads the discount `discount` over lines priced `prices`, in proportion to price.
///
/// Amounts are in kopecks. Each line gets its share rounded down; the leftover kopecks go
/// to the lines with the largest discarded remainder, or, in a tie, to the ones earlier in
/// the receipt. The shares add up to the discount, and none exceeds its line's price.
///
/// `None` if the discount is larger than the receipt total.
///
/// ```
/// assert_eq!(discounts::spread(100, &[100, 200]), Some(vec![33, 67]));
/// ```
pub fn spread(discount: u64, prices: &[u64]) -> Option<Vec<u64>> {
    let total: u128 = prices.iter().map(|&price| u128::from(price)).sum();
    if u128::from(discount) > total {
        return None;
    }
    if total == 0 {
        return Some(vec![0; prices.len()]);
    }
    let discount = u128::from(discount);
    let mut shares = Vec::with_capacity(prices.len());
    let mut rests = Vec::with_capacity(prices.len());
    for (index, &price) in prices.iter().enumerate() {
        let exact = discount * u128::from(price);
        shares.push(exact / total);
        rests.push((exact % total, index));
    }
    let given: u128 = shares.iter().sum();
    // Larger remainder first; if equal, the smaller index.
    rests.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for &(_, index) in rests.iter().take((discount - given) as usize) {
        shares[index] += 1;
    }
    // No share is larger than its line's price, and the price fits in u64.
    shares.into_iter().map(|share| u64::try_from(share).ok()).collect()
}

/// A receipt line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub title: String,
    pub price: u64,
    pub qty: u32,
}

/// An error in parsing the text of a receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The line doesn't have three fields.
    Fields { line: usize },
    /// The price or the quantity isn't a number.
    Number { line: usize },
    /// A backslash at the end of the title or before an unknown character.
    Escape { line: usize },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Fields { line } => write!(f, "line {line}: need three fields split by ';'"),
            ParseError::Number { line } => write!(f, "line {line}: price and qty must be numbers"),
            ParseError::Escape { line } => {
                write!(f, "line {line}: invalid backslash escape sequence")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// Receipt to text: one line per item, fields separated by `;`. In the title, `\`, `;`, and
/// newlines are escaped with a backslash.
pub fn to_text(lines: &[Line]) -> String {
    let mut out = String::new();
    for line in lines {
        for c in line.title.chars() {
            match c {
                '\\' => out.push_str("\\\\"),
                ';' => out.push_str("\\;"),
                '\n' => out.push_str("\\n"),
                c => out.push(c),
            }
        }
        out.push_str(&format!(";{};{}\n", line.price, line.qty));
    }
    out
}

/// Parses text written by [`to_text`].
pub fn parse(text: &str) -> Result<Vec<Line>, ParseError> {
    let mut lines = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let mut fields = Vec::new();
        let mut field = String::new();
        let mut chars = raw.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => match chars.next() {
                    Some('\\') => field.push('\\'),
                    Some(';') => field.push(';'),
                    Some('n') => field.push('\n'),
                    _ => return Err(ParseError::Escape { line }),
                },
                ';' => fields.push(std::mem::take(&mut field)),
                c => field.push(c),
            }
        }
        fields.push(field);
        let [title, price, qty] =
            <[String; 3]>::try_from(fields).map_err(|_| ParseError::Fields { line })?;
        let price = price.parse().map_err(|_| ParseError::Number { line })?;
        let qty = qty.parse().map_err(|_| ParseError::Number { line })?;
        lines.push(Line { title, price, qty });
    }
    Ok(lines)
}
