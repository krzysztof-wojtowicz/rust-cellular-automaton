//! Error type shared by the whole library.

use thiserror::Error;

/// Every kind of error the library can report.
#[derive(Debug, Error)]
pub enum Error {
    /// Coordinates outside the grid were used.
    #[error("position ({x}, {y}) is outside the {width}x{height} grid")]
    OutOfBounds {
        x: usize,
        y: usize,
        width: usize,
        height: usize,
    },

    /// A grid with zero width or height was requested.
    #[error("invalid grid size {width}x{height}: both dimensions must be positive")]
    InvalidSize { width: usize, height: usize },

    /// A pattern contains a character no cell state maps to.
    #[error("unknown symbol '{symbol}' at line {line}, column {column}")]
    UnknownSymbol {
        symbol: char,
        line: usize,
        column: usize,
    },

    /// Pattern rows have different lengths.
    #[error("line {line} has length {found}, expected {expected}")]
    RaggedRows {
        line: usize,
        expected: usize,
        found: usize,
    },

    /// A pattern has no cells.
    #[error("pattern is empty")]
    EmptyPattern,

    /// A pattern pasted at the given position does not fit in the target grid.
    #[error(
        "{pattern_width}x{pattern_height} pattern at ({x}, {y}) \
         does not fit in the {width}x{height} grid"
    )]
    PatternDoesNotFit {
        pattern_width: usize,
        pattern_height: usize,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
    },

    /// A rule name or B/S rule string could not be parsed.
    #[error(
        "invalid rule '{0}': expected life, brain, ant, wire \
         or a B/S rule string like B3/S23"
    )]
    InvalidRule(String),

    /// Reading or writing a file failed.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Shorthand for results returned by this library.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn out_of_bounds_message() {
        let err = Error::OutOfBounds {
            x: 5,
            y: 7,
            width: 3,
            height: 4,
        };
        assert_eq!(err.to_string(), "position (5, 7) is outside the 3x4 grid");
    }

    #[test]
    fn invalid_size_message() {
        let err = Error::InvalidSize {
            width: 0,
            height: 4,
        };
        assert_eq!(
            err.to_string(),
            "invalid grid size 0x4: both dimensions must be positive"
        );
    }

    #[test]
    fn unknown_symbol_message() {
        let err = Error::UnknownSymbol {
            symbol: 'x',
            line: 2,
            column: 3,
        };
        assert_eq!(err.to_string(), "unknown symbol 'x' at line 2, column 3");
    }

    #[test]
    fn ragged_rows_message() {
        let err = Error::RaggedRows {
            line: 3,
            expected: 4,
            found: 2,
        };
        assert_eq!(err.to_string(), "line 3 has length 2, expected 4");
    }

    #[test]
    fn empty_pattern_message() {
        assert_eq!(Error::EmptyPattern.to_string(), "pattern is empty");
    }

    #[test]
    fn pattern_does_not_fit_message() {
        let err = Error::PatternDoesNotFit {
            pattern_width: 3,
            pattern_height: 3,
            x: 8,
            y: 0,
            width: 10,
            height: 10,
        };
        assert_eq!(
            err.to_string(),
            "3x3 pattern at (8, 0) does not fit in the 10x10 grid"
        );
    }

    #[test]
    fn invalid_rule_message() {
        let err = Error::InvalidRule("B9/S".to_string());
        assert_eq!(
            err.to_string(),
            "invalid rule 'B9/S': expected life, brain, ant, wire \
             or a B/S rule string like B3/S23"
        );
    }

    #[test]
    fn io_error_converts_with_question_mark() {
        fn read() -> Result<String> {
            Ok(std::fs::read_to_string("/definitely/not/a/real/file")?)
        }
        assert!(matches!(read(), Err(Error::Io(_))));
    }
}
