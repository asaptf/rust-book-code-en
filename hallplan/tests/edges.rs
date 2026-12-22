//! Edge cases missing from tests/plan.rs. Chapter 33 checks the agents' solutions with them.

use hallplan::{AddError, Schedule, Session, SessionId};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn s(hall: u32, start: u32, length: u32) -> Session {
    Session { hall, start, length }
}

fn overlap(r: Result<SessionId, AddError>) -> Option<SessionId> {
    match r {
        Err(AddError::Overlap { with }) => Some(with),
        _ => None,
    }
}

fn check(name: &str, fails: &mut Vec<String>, f: impl FnOnce() -> bool) {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(true) => {}
        Ok(false) => fails.push(format!("WRONG: {name}")),
        Err(_) => fails.push(format!("PANIC: {name}")),
    }
}

#[test]
fn edge_cases() {
    let mut fails = Vec::new();
    check("a 15-minute break after a screening is allowed", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 600, 120)).is_ok() && p.add(s(1, 735, 90)).is_ok()
    });
    check("a 14-minute break after a screening conflicts with it", &mut fails, || {
        let mut p = Schedule::new();
        let a = p.add(s(1, 600, 120)).unwrap();
        overlap(p.add(s(1, 734, 90))) == Some(a)
    });
    check("a 14-minute break before a screening is a conflict", &mut fails, || {
        let mut p = Schedule::new();
        let a = p.add(s(1, 600, 120)).unwrap();
        overlap(p.add(s(1, 400, 186))) == Some(a)
    });
    check("a 15-minute break before a screening is allowed", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 600, 120)).unwrap();
        p.add(s(1, 400, 185)).is_ok()
    });
    check("back-to-back screenings (break of 0) are a conflict", &mut fails, || {
        let mut p = Schedule::new();
        let a = p.add(s(1, 600, 120)).unwrap();
        overlap(p.add(s(1, 720, 60))) == Some(a)
    });
    check("a different hall is fine", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 600, 120)).unwrap();
        p.add(s(2, 600, 120)).is_ok()
    });
    check("the new screening completely covers the old one", &mut fails, || {
        let mut p = Schedule::new();
        let a = p.add(s(1, 600, 60)).unwrap();
        overlap(p.add(s(1, 500, 300))) == Some(a)
    });
    check("same interval is a conflict", &mut fails, || {
        let mut p = Schedule::new();
        let a = p.add(s(1, 600, 60)).unwrap();
        overlap(p.add(s(1, 600, 60))) == Some(a)
    });
    check("zero length is an error and is not added", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 600, 0)).is_err() && p.hall(1).is_empty()
    });
    check("of several conflicting ones, the earliest is named", &mut fails, || {
        let mut p = Schedule::new();
        let _late = p.add(s(1, 900, 100)).unwrap();
        let early = p.add(s(1, 600, 100)).unwrap();
        overlap(p.add(s(1, 650, 300))) == Some(early)
    });
    check("the earliest, even if it was added last of three", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 1000, 50)).unwrap();
        p.add(s(1, 800, 50)).unwrap();
        let first = p.add(s(1, 600, 50)).unwrap();
        overlap(p.add(s(1, 500, 600))) == Some(first)
    });
    check("a rejected screening is not in the schedule", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 600, 120)).unwrap();
        let _ = p.add(s(1, 700, 60));
        p.hall(1).len() == 1
    });
    check("end of the week: start + length > u32::MAX without a panic", &mut fails, || {
        let mut p = Schedule::new();
        let _ = p.add(s(1, u32::MAX - 10, 100));
        let _ = p.add(s(1, u32::MAX - 200, 100));
        true
    });
    check("a screening at the upper limit doesn't conflict with an early one", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 0, 100)).unwrap();
        p.add(s(1, u32::MAX - 200, 100)).is_ok()
    });
    assert!(fails.is_empty(), "{fails:#?}");
}
