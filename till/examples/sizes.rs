//! How much space a plain reference, a reference to a trait object, and a Box take.

use std::mem::size_of;

use till::{Item, Line, Snack};

fn main() {
    println!("&Snack           {:>2} bytes", size_of::<&Snack>());
    println!("&dyn Item        {:>2} bytes", size_of::<&dyn Item>());
    println!("Box<Snack>       {:>2} bytes", size_of::<Box<Snack>>());
    println!("Box<dyn Item>    {:>2} bytes", size_of::<Box<dyn Item>>());
    println!("Snack            {:>2} bytes", size_of::<Snack>());
    println!("Line             {:>2} bytes", size_of::<Line>());
}
