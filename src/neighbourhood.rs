//! Neighbourhood has two variants: Moore & VonNeumann

/// Which cells count as neighbours of a cell.
///
/// Offsets are `(dx, dy)` relative to the cell, with `x` growing to the right
/// and `y` growing downwards (row 0 is the top row).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Neighbourhood {
    /// The 8 surrounding cells.
    Moore,
    /// The 4 orthogonally adjacent cells.
    VonNeumann,
}

const MOORE: [(isize, isize); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

const VON_NEUMANN: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

impl Neighbourhood {
    /// Positions of the neighbours relative to the cell, as `(dx, dy)`.
    ///
    /// Order (rules receive neighbour states in this same order):
    /// - `Moore`: row by row, top-left to bottom-right, skipping the cell itself:
    ///   `(-1,-1) (0,-1) (1,-1) (-1,0) (1,0) (-1,1) (0,1) (1,1)`
    /// - `VonNeumann`: clockwise starting from the top: up, right, down, left.
    pub fn neighbours(&self) -> &'static [(isize, isize)] {
        match self {
            Neighbourhood::Moore => &MOORE,
            Neighbourhood::VonNeumann => &VON_NEUMANN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_follow_documented_order() {
        assert_eq!(
            Neighbourhood::Moore.neighbours(),
            &[
                (-1, -1),
                (0, -1),
                (1, -1),
                (-1, 0),
                (1, 0),
                (-1, 1),
                (0, 1),
                (1, 1)
            ]
        );
        assert_eq!(
            Neighbourhood::VonNeumann.neighbours(),
            &[(0, -1), (1, 0), (0, 1), (-1, 0)]
        );
    }
}
