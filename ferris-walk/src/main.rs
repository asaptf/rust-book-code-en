//! Ferris the crab walks sideways. The example for chapters 1 and 2:
//! we use it to check the installation and see what an IDE can do.

/// The crab's position on the sand.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    x: i32,
    y: i32,
}

impl Position {
    /// A step sideways: only `x` changes, because crabs don't walk forward.
    fn step_sideways(self, steps: i32) -> Position {
        Position { x: self.x + steps, y: self.y }
    }
}

fn main() {
    let start = Position { x: 0, y: 0 };
    let path: Vec<Position> = (1..=3).map(|n| start.step_sideways(n)).collect();

    for p in &path {
        println!("Ferris is at ({}, {})", p.x, p.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crab_moves_only_sideways() {
        let p = Position { x: 0, y: 0 }.step_sideways(2);
        assert_eq!(p, Position { x: 2, y: 0 });
    }
}
