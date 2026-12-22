//! Handwritten fakes: a clock that shows a given time, and a gateway that records
//! what was sent and follows the rules of the real one.

use std::cell::RefCell;
use std::collections::HashMap;

use reminders::{Booking, Clock, Minutes, SMS_LIMIT, Sms, SmsError, remind};

struct FixedClock(Minutes);

impl Clock for FixedClock {
    fn now(&self) -> Minutes {
        self.0
    }
}

#[derive(Default)]
struct FakeSms {
    sent: RefCell<Vec<(String, String)>>,
    failures: HashMap<String, SmsError>,
}

impl FakeSms {
    fn failing(phone: &str, error: SmsError) -> FakeSms {
        FakeSms { failures: HashMap::from([(phone.to_string(), error)]), ..FakeSms::default() }
    }

    fn phones(&self) -> Vec<String> {
        self.sent.borrow().iter().map(|(phone, _)| phone.clone()).collect()
    }
}

impl Sms for FakeSms {
    fn send(&self, phone: &str, text: &str) -> Result<(), SmsError> {
        // The real gateway's rule: one message is at most SMS_LIMIT characters.
        assert!(text.chars().count() <= SMS_LIMIT, "{} characters: {text}", text.chars().count());
        if let Some(&error) = self.failures.get(phone) {
            return Err(error);
        }
        self.sent.borrow_mut().push((phone.to_string(), text.to_string()));
        Ok(())
    }
}

fn booking(phone: &str, starts_at: Minutes) -> Booking {
    Booking { phone: phone.to_string(), film: "Dune".to_string(), starts_at, reminded: false }
}

#[test]
fn reminds_only_about_the_next_hour() {
    // It's 18:00 now. The screenings are at 17:59, 18:00, 18:01, 19:00, and 19:01.
    let mut bookings = vec![
        booking("+70000000001", 1079),
        booking("+70000000002", 1080),
        booking("+70000000003", 1081),
        booking("+70000000004", 1140),
        booking("+70000000005", 1141),
    ];
    let sms = FakeSms::default();
    remind(&mut bookings, &FixedClock(1080), &sms);
    assert_eq!(sms.phones(), ["+70000000003", "+70000000004"]);
}

#[test]
fn nobody_is_reminded_twice() {
    let mut bookings = vec![booking("+70000000001", 1100)];
    let sms = FakeSms::default();
    remind(&mut bookings, &FixedClock(1080), &sms);
    remind(&mut bookings, &FixedClock(1085), &sms);
    assert_eq!(sms.phones(), ["+70000000001"]);
    assert!(bookings[0].reminded);
}

#[test]
fn a_bad_number_does_not_stop_the_others() {
    let mut bookings = vec![booking("+70000000001", 1100), booking("+70000000002", 1100)];
    let sms = FakeSms::failing("+70000000001", SmsError::BadNumber);
    let report = remind(&mut bookings, &FixedClock(1080), &sms);
    assert_eq!(report.bad_numbers, ["+70000000001"]);
    assert_eq!(sms.phones(), ["+70000000002"]);
    assert!(!bookings[0].reminded);
}

#[test]
fn a_dead_gateway_postpones_the_rest_without_trying() {
    let mut bookings = vec![
        booking("+70000000001", 1100),
        booking("+70000000002", 1100),
        booking("+70000000003", 1100),
    ];
    let sms = FakeSms::failing("+70000000002", SmsError::Unavailable);
    let report = remind(&mut bookings, &FixedClock(1080), &sms);
    assert_eq!(sms.phones(), ["+70000000001"]);
    assert_eq!(report.postponed, ["+70000000002", "+70000000003"]);
    assert!(!bookings[2].reminded);
}

#[test]
fn a_long_title_still_fits_one_sms() {
    let mut long = booking("+70000000001", 1100);
    long.film = "The Lord of the Rings: The Return of the King. Extended Edition".to_string();
    let sms = FakeSms::default();
    remind(&mut [long], &FixedClock(1080), &sms);
    let text = &sms.sent.borrow()[0].1;
    assert_eq!(text.chars().count(), SMS_LIMIT);
    assert!(text.contains("…\" starts at 18:20"), "{text}");
}
