//! String length in bytes and in characters (`char`) for different alphabets.
//! `Ame\u{301}lie` is the same "Amélie", but its é is written as two characters:
//! an "e" and a separate accent mark.

use marquee::shorten;

fn main() {
    for s in ["Heat", "Брат", "Amélie", "Ame\u{301}lie", "🎬"] {
        println!("{s:<8} bytes: {:>2}  chars: {}", s.len(), s.chars().count());
    }

    let title = "Брат";
    println!("get(..2) = {:?}", title.get(..2));
    println!("get(..3) = {:?}", title.get(..3));

    // We cut by characters, but the accent is a character of its own, and it gets lost.
    println!("{}", shorten("Ame\u{301}lie", 4));
}
