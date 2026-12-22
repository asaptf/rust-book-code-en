# seatcodes

Seat codes in a movie theater hall: "A12" is row A, seat 12.

```rust
let seat = seatcodes::parse("A12").unwrap();
assert_eq!((seat.row, seat.number), ('A', 12));

let seats = seatcodes::parse_range("a3-a5").unwrap();
assert_eq!(seats.len(), 3);
```
