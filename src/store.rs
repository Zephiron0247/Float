// Bring in Rust's built-in HashMap (key -> value storage).
use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

// Bring in our error menu, data shapes, and expiry rulebook from Files 1–3.
use crate::error::FloatError;
use crate::model::{ExpiryRule, Note};
use crate::rules::Expirable;

// The locker room that holds every active note in memory.
pub struct NoteStore {
    notes: HashMap<String, Note>,  // Private: only NoteStore methods can touch this directly
}

impl NoteStore {
    // Creates an empty locker room starting at ID 1.
    pub fn new() -> Self {
        Self {
            notes: HashMap::new(),
        }
    }
    
    // Adds a new note to the store, or returns a FloatError if validation fails.
    pub fn add(&mut self, text: String, rule: ExpiryRule) -> Result<String, FloatError> {
        // `?` means: if Note::new fails, stop right here and return that error.
        let id = Self::generate_secret_id();
        let note = Note::new(id, text, rule)?;
        let key = note.id.clone();

        self.notes.insert(key.clone(), note); 
        Ok(key)
    }

    // Opens a note by ID, returning `(note_text, updated_status_label)`.
    pub fn open(&mut self, id: &str) -> Result<(String, String), FloatError> {
        // `get_mut` returns an Option (Some or None).
        // `.ok_or(...)` turns `None` into `Err(FloatError::NotFound)`.
        let note = self.notes.get_mut(id).ok_or(FloatError::NotFound)?;

        // If a timed note already ran out of time, delete it and return Expired.
        if note.is_expired() {
            self.notes.remove(id);
            return Err(FloatError::Expired);
        }

        // Count this view and grab copies of the text & badge before maybe deleting.
        note.record_view();
        let text = note.text.clone();
        let label = note.status_label();
        let expired_now = note.is_expired();

        // If that was the final view, remove the note so it floats away for good.
        if expired_now {
            self.notes.remove(id);
        }

        Ok((text, label))
    }

    // Builds a random 10-character secret code like "a7k2m9p4x1".
    fn generate_secret_id() -> String {
        const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
        (0..10)
            .map(|_| {
                let random_num = RandomState::new().build_hasher().finish() as usize;
                CHARS[random_num % CHARS.len()] as char
            })
            .collect()
    }

    // // Cleans out expired notes and returns a sorted list of `(id, status_label)`.
    // pub fn list_active(&mut self) -> Vec<(u64, String)> {
    //     // `retain` keeps only the notes where the check returns true (not expired).
    //     self.notes.retain(|_, note| !note.is_expired());

    //     // Turn the remaining notes into a Vec (list) of `(id, label)` pairs.
    //     let mut items: Vec<(u64, String)> = self
    //     .notes
    //     .values()
    //     .map(|note| (note.id, note.status_label()))
    //     .collect();

    //     // HashMap order is random, so sort by ID to keep the UI tidy.
    //     items.sort_by_key(|(id, _)| *id);
    //     items
    // }
}