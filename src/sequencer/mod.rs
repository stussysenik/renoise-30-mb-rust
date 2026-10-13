pub mod clip;
pub mod pattern;

pub use clip::*;
pub use pattern::*;

use serde::{Deserialize, Serialize};

/// The full sequencer state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sequencer {
    pub patterns: Vec<Pattern>,
    pub pattern_order: Vec<usize>, // which pattern plays in which order
    pub current_pattern: usize,
    pub current_row: usize,
    pub bpm: f64,
    pub lines_per_beat: u32,    // tracker convention: LPB
    pub ticks_per_line: u32,    // subdivisions per line
    pub playing: bool,
    pub looping: bool,

    pub clip_launcher: ClipLauncher,

    // Playback state
    pub samples_per_line: f64,
    pub sample_counter: f64,
}

impl Sequencer {
    pub fn new() -> Self {
        let mut seq = Sequencer {
            patterns: vec![Pattern::new(64, 8)],
            pattern_order: vec![0],
            current_pattern: 0,
            current_row: 0,
            bpm: 120.0,
            lines_per_beat: 4,
            ticks_per_line: 1,
            playing: false,
            looping: true,
            clip_launcher: ClipLauncher::new(8, 4),
            samples_per_line: 0.0,
            sample_counter: 0.0,
        };
        seq.calculate_timing(44100.0);
        seq
    }

    pub fn calculate_timing(&mut self, sample_rate: f64) {
        let beats_per_minute = self.bpm;
        let lines_per_minute = beats_per_minute * self.lines_per_beat as f64;
        let samples_per_minute = sample_rate * 60.0;
        self.samples_per_line = samples_per_minute / lines_per_minute;
        self.sample_counter = 0.0;
    }

    pub fn add_pattern(&mut self, rows: usize, columns: usize) -> usize {
        let idx = self.patterns.len();
        self.patterns.push(Pattern::new(rows, columns));
        idx
    }

    pub fn get_current_pattern(&self) -> &Pattern {
        &self.patterns[self.current_pattern]
    }

    pub fn get_current_pattern_mut(&mut self) -> &mut Pattern {
        &mut self.patterns[self.current_pattern]
    }

    /// Advance the sequencer by one sample. Returns note events for this tick.
    pub fn tick(&mut self, sample_rate: f64) -> Vec<(usize, u8, u8)> {
        let mut events = Vec::new();

        if !self.playing {
            return events;
        }

        self.sample_counter += 1.0;

        if self.sample_counter >= self.samples_per_line {
            self.sample_counter -= self.samples_per_line;
            self.current_row += 1;

            if self.current_row >= self.patterns[self.current_pattern].rows {
                self.current_row = 0;
                // Advance pattern order
                // (simplified: just loop current pattern)
            }

            // Trigger notes on this row
            let pat = &self.patterns[self.current_pattern];
            for col in 0..pat.columns {
                let cell = &pat.data[self.current_row][col];
                if let (Some(note), Some(inst), Some(vel)) = (cell.note, cell.instrument, cell.velocity) {
                    if note != 255 {
                        events.push((col, note, vel));
                    }
                }
            }
        }

        events
    }

    pub fn play(&mut self) {
        self.playing = true;
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.current_row = 0;
        self.sample_counter = 0.0;
    }

    pub fn toggle_play(&mut self) {
        if self.playing {
            self.stop();
        } else {
            self.play();
        }
    }
}
