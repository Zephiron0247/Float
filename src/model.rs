// Bring in Rust's built-in stopwatch so we can track when a note was created.
use std::time::Instant;
// Bring in our custom error menu from File 1 (`src/error.rs`).
use crate::error::FloatError;

// An enum where each choice carries its own number inside it.
// `Clone` and `Copy` let Rust safely duplicate these small numbers when needed.
#[derive(Debug, Clone, Copy)]
pub enum ExpiryRule {
    Views(u32),     // Disappears after this many views (e.g., 3 views)
    Seconds(u64),   // Disappears after this many seconds (e.g., 60 seconds)
}

// The main data box for a single floating note.
#[derive(Debug, Clone)]
pub struct Note{
    pub id: String,           // Unique number for this note (1, 2, 3...) | // Secret code like "k9x2m7p4q1"
    pub text: String,      // The actual message
    pub rule: ExpiryRule,  // Either Views(...) or Seconds(...)
    pub created_at: Instant,  // Exact moment the note was born
}

// Attach actions (methods) directly to `Note`.
impl Note {
    pub fn new(id: String, text: String, rule: ExpiryRule) -> Result<Self, FloatError> {
        // Reject notes that are empty or only spaces.
        if text.trim().is_empty() {
            return Err(FloatError::EmptyText)
        }

        // Pull the number out of whichever rule was chosen and check it's above 0.
        let valid_limit = match rule {
            ExpiryRule::Views(v) => v > 0,
            ExpiryRule::Seconds(s) => s > 0,
        };

        if !valid_limit {
            return Err(FloatError::InvalidLimit)
        }

        // Everything passed! Build and return the Note wrapped in `Ok(...)`.
        Ok(Self {
            id, 
            text,
            rule,
            created_at: Instant::now(),  // Start the stopwatch right now
        })
    }
}