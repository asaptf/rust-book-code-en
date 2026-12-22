//! Three ways to build a string: `push_str`, `+`, and `format!`.

fn main() {
    let mut line = String::from("Stalker");
    line.push_str(", ");
    line.push('2');
    line.push_str("nd hall");
    println!("{line}");

    let title = String::from("Brother");
    let time = String::from("21:00");
    // `+` takes ownership of the left string and appends the right one by reference.
    let show = title + " " + &time;
    println!("{show}");
    // println!("{title}"); // E0382: title was moved into show

    let hall = 2;
    let show = format!("{show}, hall {hall}");
    println!("{show}");
}
