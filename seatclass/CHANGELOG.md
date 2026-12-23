# Changelog

## 0.4.0

An incompatible release: before 1.0 that means a minor version bump.

- `SeatKind::Sofa`: a sofa for two, letter `D`, priced as two standard seats.
- `Counts::sofa`: the number of sofas in a row.
- `SeatKind` and `Counts` are marked `#[non_exhaustive]`. A `match` on `SeatKind` needs a
  `_` arm, and `Counts` can't be built with a literal from outside. In return, the next
  category will come out as a minor release.

## 0.3.0

- `SeatKind::Wheelchair`: a place for a viewer in a wheelchair, priced as a standard seat.
- `SeatKind::from_str` understands the letters `S`, `V`, `W`.

## 0.2.0

- `Price` stores kopecks (`u64`) instead of rubles (`f64`).

## 0.1.0

- First release.
