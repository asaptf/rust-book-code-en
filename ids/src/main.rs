//! ids: identifiers declared with a macro.

use ids::{FilmId, HallId, TicketId, max_number, max_of};

fn main() {
    let film = FilmId::new(7);
    let hall = HallId::new(2);
    let ticket = TicketId::new(1_204);
    println!("film {film}, hall {hall}, ticket {ticket}");
    println!("film number: {}", film.number());

    let sold = [12, 40, 7];
    println!("most sold (function): {:?}", max_number(&sold));
    println!("most sold (macro): {}", max_of!(sold[0], sold[1], sold[2]));
}
