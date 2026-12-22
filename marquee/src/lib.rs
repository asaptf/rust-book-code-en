//! The board above a movie theater's box office: film titles and screening times.
//! Titles can be in Russian, so we count the board's width in characters, not bytes.

use std::borrow::Cow;

/// Shortens a title to `max` characters. If the title doesn't fit,
/// the last character becomes an ellipsis, `…`.
///
/// A short title is returned as is, without copying:
/// `Cow::Borrowed` with the same slice. A new string is created only if
/// the title had to be cut.
///
/// A character here is a `char`. A letter written as two characters (such as "é"
/// as an "e" and a separate accent) may be torn apart at the cut.
pub fn shorten(title: &str, max: usize) -> Cow<'_, str> {
    if title.chars().count() <= max {
        return Cow::Borrowed(title);
    }
    if max == 0 {
        return Cow::Borrowed("");
    }
    // The byte position of character number `max - 1`: this is where we cut.
    // Cutting inside a character isn't allowed, so we ask `char_indices` for the position.
    match title.char_indices().nth(max - 1) {
        Some((end, _)) => Cow::Owned(format!("{}…", &title[..end])),
        None => Cow::Borrowed(title),
    }
}

/// A board line exactly `width` characters long: title on the left, time on the right.
pub fn board_line(title: &str, time: &str, width: usize) -> String {
    let room = width.saturating_sub(time.chars().count() + 1);
    let title = shorten(title, room);
    format!("{title:<room$} {time}")
}

/// Titles that contain `query`, ignoring case.
/// Returns references to the original titles and doesn't copy the titles themselves.
pub fn find_titles<'a>(titles: &[&'a str], query: &str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    titles.iter().filter(|title| title.to_lowercase().contains(&query)).copied().collect()
}

/// The first word of a title: a slice of the original string up to the first space.
pub fn first_word(title: &str) -> &str {
    match title.find(' ') {
        Some(end) => &title[..end],
        None => title,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_title_is_borrowed() {
        let title = "Сталкер";
        assert!(matches!(shorten(title, 10), Cow::Borrowed("Сталкер")));
    }

    #[test]
    fn long_title_is_cut_by_chars() {
        assert_eq!(shorten("Москва слезам не верит", 10), "Москва сл…");
        assert_eq!(shorten("Apocalypse Now", 10), "Apocalyps…");
    }

    #[test]
    fn zero_width() {
        assert_eq!(shorten("Сталкер", 0), "");
    }

    #[test]
    fn board_line_has_exact_width() {
        for title in ["Сталкер", "Москва слезам не верит", "Heat"] {
            let line = board_line(title, "13:30", 22);
            assert_eq!(line.chars().count(), 22, "{line}");
        }
    }

    #[test]
    fn find_ignores_case() {
        let titles = ["Сталкер", "Москва слезам не верит", "Брат"];
        assert_eq!(find_titles(&titles, "МОСКВА"), ["Москва слезам не верит"]);
        assert!(find_titles(&titles, "титаник").is_empty());
    }

    #[test]
    fn first_word_is_a_slice() {
        assert_eq!(first_word("Москва слезам не верит"), "Москва");
        assert_eq!(first_word("Сталкер"), "Сталкер");
    }
}
