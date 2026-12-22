//! What's on the stack and what's on the heap: `cargo run -p multiplex --example sizes`.

use std::mem::size_of;

use multiplex::empty_hall;

fn main() {
    println!("[[bool; 8]; 5]  {:>3} bytes", size_of::<[[bool; 8]; 5]>());
    println!("Vec<Vec<bool>>  {:>3} bytes", size_of::<Vec<Vec<bool>>>());
    println!("String          {:>3} bytes", size_of::<String>());

    let hall = empty_hall(12, 20);
    println!("\n12×20 hall: len {}, capacity {}", hall.len(), hall.capacity());
    println!("the rows are on the heap at    {:p}", hall.as_ptr());

    let moved = hall; // a move: 24 bytes are copied, the heap stays put
    println!("after the move                 {:p}", moved.as_ptr());

    let copy = moved.clone(); // a clone: new memory for all the rows
    println!("the clone's rows               {:p}", copy.as_ptr());
}
