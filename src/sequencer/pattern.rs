/// Tracker pattern data - the core of the Renoise-like workflow.

use serde::{Deserialize, Serialize};

pub const MAX_ROWS: usize = 256;
pub const MAX_COLUMNS: usize = 16; // tracks/channels

/// A single cell in the pattern grid.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct NoteCell {
    pub note: Option<u8>,       // MIDI note number (0-127), None = empty
    pub instrument: Option<u8>, // instrument number
    pub velocity: Option<u8>,   // velocity (0-127)
    pub pan: Option<u8>,        // panning (0-127, 64=center)
}

impl NoteCell {
    pub fn empty() -> Self {
        NoteCell {
            note: None,
            instrument: None,
            velocity: None,
            pan: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.note.is_none() && self.instrument.is_none() && self.velocity.is_none()
    }
}

/// A pattern is a grid of note data: rows × columns.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pub rows: usize,
    pub columns: usize,
    pub data: Vec<Vec<NoteCell>>, // [row][column]
    pub name: String,
}

impl Pattern {
    pub fn new(rows: usize, columns: usize) -> Self {
        let rows = rows.min(MAX_ROWS);
        let columns = columns.min(MAX_COLUMNS);
        Pattern {
            rows,
            columns,
            data: vec![vec![NoteCell::empty(); columns]; rows],
            name: "Untitled".to_string(),
        }
    }

    pub fn get(&self, row: usize, col: usize) -> &NoteCell {
        &self.data[row][col]
    }

    pub fn set(&mut self, row: usize, col: usize, cell: NoteCell) {
        if row < self.rows && col < self.columns {
            self.data[row][col] = cell;
        }
    }

    pub fn clear_cell(&mut self, row: usize, col: usize) {
        if row < self.rows && col < self.columns {
            self.data[row][col] = NoteCell::empty();
        }
    }

    pub fn set_note(&mut self, row: usize, col: usize, note: u8, instrument: u8, velocity: u8) {
        if row < self.rows && col < self.columns {
            self.data[row][col] = NoteCell {
                note: Some(note),
                instrument: Some(instrument),
                velocity: Some(velocity),
                pan: None,
            };
        }
    }
}

/// Convert a note name (e.g., "C-4", "A#3") to MIDI number.
pub fn note_name_to_midi(name: &str) -> Option<u8> {
    let name = name.trim().to_uppercase();
    if name == "OFF" {
        return Some(255); // special: note off
    }

    let note_part = name.chars().next()?;
    let rest = &name[1..];

    let base = match note_part {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };

    let (acc, octave_str) = if rest.starts_with('#') {
        (1, &rest[1..])
    } else if rest.starts_with('B') {
        (-1, &rest[1..])
    } else {
        (0, rest)
    };

    let octave: i32 = octave_str.parse().ok()?;
    let midi = (octave + 1) * 12 + base + acc;
    if midi >= 0 && midi <= 127 {
        Some(midi as u8)
    } else {
        None
    }
}

/// Convert MIDI note number to display name.
pub fn midi_to_note_name(note: u8) -> String {
    if note == 255 {
        return "OFF".to_string();
    }
    let names = ["C-", "C#", "D-", "D#", "E-", "F-", "F#", "G-", "G#", "A-", "A#", "B-"];
    let octave = (note / 12) as i32 - 1;
    let idx = (note % 12) as usize;
    format!("{}{}", names[idx], octave)
}
