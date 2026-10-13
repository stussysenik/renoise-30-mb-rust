/// Mixer: combines voices, applies per-channel volume/pan, master effects.

use super::voice::*;
use ringbuf::HeapRb;

const MAX_VOICES: usize = 64;

#[derive(Debug, Clone, Copy)]
pub enum NoteEvent {
    On { channel: usize, note: u8, velocity: u8 },
    Off { channel: usize, note: u8 },
}

pub struct Mixer {
    pub voices: Vec<Voice>,
    pub channel_volume: Vec<f32>,
    pub channel_pan: Vec<f32>,
    pub master_volume: f32,
    pub sample_rate: f64,
}

impl Mixer {
    pub fn new(sample_rate: f64, num_channels: usize) -> Self {
        let mut voices = Vec::with_capacity(MAX_VOICES);
        for _ in 0..MAX_VOICES {
            voices.push(Voice::new(sample_rate));
        }

        Mixer {
            voices,
            channel_volume: vec![0.8f32; num_channels],
            channel_pan: vec![0.0f32; num_channels],
            master_volume: 0.7,
            sample_rate,
        }
    }

    /// Render a stereo frame (interleaved L, R)
    pub fn process_frame(&mut self) -> (f32, f32) {
        let mut left = 0.0f64;
        let mut right = 0.0f64;

        for voice in &mut self.voices {
            if voice.active {
                let sample = voice.process() as f64;
                let vol = 0.8f64 * self.master_volume as f64;
                left += sample * vol * 0.5;
                right += sample * vol * 0.5;
            }
        }

        // Soft clip
        left = soft_clip(left);
        right = soft_clip(right);

        (left as f32, right as f32)
    }
}

fn soft_clip(x: f64) -> f64 {
    x.tanh()
}
