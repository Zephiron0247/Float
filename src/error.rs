// Bring in Rust's built-in formatting tools so we can turn errors into readable text.
use std::fmt;

// `Debug` lets Rust print this error for developers (like console.log).
// `PartialEq` lets us compare two errors using `==`.
#[derive(Debug, PartialEq)]
pub enum FloatError {
    EmptyText,      // User tried to create a blank note
    InvalidLimit,  // User set 0 views or 0 seconds
    NotFound,     // No note exists with that ID
    Expired,     // The note ran out of views or time
}

// `Display` is a built-in Rust trait that decides how a value looks to normal users.
impl fmt::Display for FloatError{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `match self` checks which error happened and forces us to handle all 4 cases.
        let message = match self {
            FloatError::EmptyText => "Note text cannot be empty.",
            FloatError::InvalidLimit => "Limit must be greater than zero.",
            FloatError::NotFound => "Note not found.",
            FloatError::Expired => "This note has already floated away.",
        };

        // Send the chosen text into the output formatter `f`.
        write!(f, "{}", message)
    }
}