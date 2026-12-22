//! afisha: today's schedule, the longest title, screenings by the hour.

use afisha::{OwnedSession, hour, longest_title, parse_schedule};

const SCHEDULE: &str = "\
10:00;Mirror;hall 3
12:30;Ivan's Childhood;hall 1
15:00;Stalker;hall 1
broken line
18:30;Solaris;hall 2
21:00;Andrei Rublev;hall 1
";

fn main() {
    let sessions = parse_schedule(SCHEDULE);
    for s in &sessions {
        println!("{:>5}  {:<18}{}", s.time, s.film, s.hall);
    }
    if let Some(title) = longest_title(&sessions) {
        println!("\nlongest title: {title}");
    }

    let evening: Vec<OwnedSession> = sessions
        .iter()
        .filter(|s| hour(s.time).parse::<u8>().is_ok_and(|h| h >= 18))
        .map(|s| s.to_owned_session())
        .collect();
    println!("evening screenings: {}", evening.len());
}
