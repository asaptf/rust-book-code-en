//! When Rust frees values. To run it: `cargo run -p multiplex --example drop_order`.

/// A ticket that tells you when it's being destroyed. Structs are chapter 10,
/// the `Drop` trait is this one.
struct Ticket {
    seat: String,
}

impl Drop for Ticket {
    fn drop(&mut self) {
        println!("  drop: ticket {}", self.seat);
    }
}

fn ticket(seat: &str) -> Ticket {
    Ticket { seat: seat.to_string() }
}

/// Takes ownership of the ticket and frees it at the end.
fn use_ticket(t: Ticket) {
    println!("  entering the hall with ticket {}", t.seat);
}

fn main() {
    println!("1. Reverse order at the end of a block:");
    {
        let _a = ticket("3-1");
        let _b = ticket("3-2");
        println!("  end of the block");
    }

    println!("2. A move into a function:");
    let c = ticket("4-7");
    use_ticket(c);
    println!("  back in main");

    println!("3. An explicit drop:");
    let d = ticket("5-5");
    drop(d);
    println!("  after drop");

    println!("4. A new value in the variable:");
    let mut e = ticket("1-1");
    println!("  the variable holds ticket {}", e.seat);
    e = ticket("1-2");
    println!("  the variable holds ticket {}", e.seat);
    println!("end of main");
}
