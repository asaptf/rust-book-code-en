//! The same rules through mockall: expectations instead of recording.

use mockall::predicate::eq;
use mockall::{Sequence, mock};
use reminders::{Booking, Clock, Minutes, Sms, SmsError, remind};

mock! {
    Clock {}
    impl Clock for Clock {
        fn now(&self) -> Minutes;
    }
}

mock! {
    Sms {}
    impl Sms for Sms {
        fn send(&self, phone: &str, text: &str) -> Result<(), SmsError>;
    }
}

fn booking(phone: &str, starts_at: Minutes) -> Booking {
    Booking { phone: phone.to_string(), film: "Dune".to_string(), starts_at, reminded: false }
}

#[test]
fn sends_the_expected_text_once() {
    let mut clock = MockClock::new();
    clock.expect_now().return_const(1080u32);
    let mut sms = MockSms::new();
    sms.expect_send()
        .with(eq("+70000000001"), eq("\"Dune\" starts at 18:20. See you there!"))
        .times(1)
        .returning(|_, _| Ok(()));

    let mut bookings = vec![booking("+70000000001", 1100)];
    remind(&mut bookings, &clock, &sms);
}

#[test]
fn a_dead_gateway_postpones_the_rest_without_trying() {
    let clock = {
        let mut clock = MockClock::new();
        clock.expect_now().return_const(1080u32);
        clock
    };
    let mut sms = MockSms::new();
    let mut order = Sequence::new();
    sms.expect_send()
        .with(eq("+70000000001"), mockall::predicate::always())
        .times(1)
        .in_sequence(&mut order)
        .returning(|_, _| Ok(()));
    sms.expect_send()
        .with(eq("+70000000002"), mockall::predicate::always())
        .times(1)
        .in_sequence(&mut order)
        .returning(|_, _| Err(SmsError::Unavailable));
    // There's no expectation for the third number: calling send for it will fail the test.

    let mut bookings = vec![
        booking("+70000000001", 1100),
        booking("+70000000002", 1100),
        booking("+70000000003", 1100),
    ];
    let report = remind(&mut bookings, &clock, &sms);
    assert_eq!(report.postponed, ["+70000000002", "+70000000003"]);
}
