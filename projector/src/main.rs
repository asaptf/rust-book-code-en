//! projector: a screening from the schedule to the close of sales, by box office commands.

use projector::{Command, Screening, describe, parse_command};

fn main() {
    let screening = Screening::new("Solaris", 8);
    println!("\"{}\": {}", screening.film(), screening.status());
    let mut screening = screening.open_sales();
    println!("\"{}\": {}", screening.film(), screening.status());

    let script = ["sell 3", "report", "sell 9", "sell ten", "sell 5", "close"];
    for line in script {
        let Some(command) = parse_command(line) else {
            println!("  {line:<12} → command not understood");
            continue;
        };
        match command {
            Command::Sell(count) => match screening.sell(count) {
                Ok(left) => println!("  {line:<12} → sold, {left} free"),
                Err(e) => {
                    println!("  {line:<12} → refused: {} requested, {} free", e.asked, e.free)
                }
            },
            Command::Report => println!("  {line:<12} → {}", describe(screening.sold())),
            Command::Close => break,
        }
    }
    let closed = screening.close_sales();
    println!("\"{}\": {}, {}", closed.film(), closed.status(), describe(closed.sold()));
}
