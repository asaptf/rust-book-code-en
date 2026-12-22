//! reminders: one pass of reminders with the clock at 18:00 and a gateway that prints
//! messages instead of sending them.

use reminders::{Booking, Clock, Minutes, Sms, SmsError, remind};

struct Evening;

impl Clock for Evening {
    fn now(&self) -> Minutes {
        18 * 60
    }
}

struct Console;

impl Sms for Console {
    fn send(&self, phone: &str, text: &str) -> Result<(), SmsError> {
        println!("{phone}: {text}");
        Ok(())
    }
}

fn main() {
    let films = [
        ("Dune", 18 * 60 + 20),
        ("The Lord of the Rings: The Return of the King. Extended Edition", 18 * 60 + 45),
        ("Solaris", 21 * 60),
    ];
    let mut bookings: Vec<Booking> = films
        .iter()
        .enumerate()
        .map(|(n, &(film, starts_at))| Booking {
            phone: format!("+7000000000{}", n + 1),
            film: film.to_string(),
            starts_at,
            reminded: false,
        })
        .collect();
    let report = remind(&mut bookings, &Evening, &Console);
    println!("\n{report}");
}
