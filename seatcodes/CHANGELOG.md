# Changes

## 0.2.0

### Incompatible changes

- `parse` returns `Result<Seat, SeatError>` instead of `Option<Seat>`: the error says
  what's wrong with the code. Before: `if let Some(seat) = parse(code)`, now:
  `if let Ok(seat) = parse(code)`. If you don't need the reason, `parse(code).ok()`
  returns the old `Option<Seat>`.

### New

- `parse_range` parses a range of seats in one row: "A3-A6".
- The row can be a lowercase letter: "a12".

## 0.1.0

- First version: `parse` parses a seat code like "A12".
