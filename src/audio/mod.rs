pub mod mixer;
pub mod voice;

pub use mixer::*;
pub use voice::*;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample};
use ringbuf::{HeapRb, traits::*};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Shared transport state between UI thread and audio thread.
pub struct TransportState {
    pub playing: AtomicBool,
    pub bpm: AtomicU64,
    pub sample_position: AtomicU64,
    pub tick_position: AtomicU64,
}

impl TransportState {
    pub fn new() -> Self {
        TransportState {
            playing: AtomicBool::new(false),
            bpm: AtomicU64::new(120_000),
            sample_position: AtomicU64::new(0),
            tick_position: AtomicU64::new(0),
        }
    }

    pub fn get_bpm(&self) -> f64 {
        self.bpm.load(Ordering::Relaxed) as f64 / 1000.0
    }

    pub fn set_bpm(&self, bpm: f64) {
        self.bpm.store((bpm * 1000.0) as u64, Ordering::Relaxed);
    }

    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }

    pub fn set_playing(&self, p: bool) {
        self.playing.store(p, Ordering::Relaxed);
    }
}

/// The audio engine owns the cpal stream and renders all sound.
pub struct AudioEngine {
    stream: Option<cpal::Stream>,
    pub transport: Arc<TransportState>,
    pub note_ringbuf: Arc<Mutex<HeapRb<NoteEvent>>>,
    running: Arc<AtomicBool>,
}

impl AudioEngine {
    pub fn new() -> Result<Self, String> {
        Ok(AudioEngine {
            stream: None,
            transport: Arc::new(TransportState::new()),
            note_ringbuf: Arc::new(Mutex::new(HeapRb::new(4096))),
            running: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn start(&mut self) -> Result<(), String> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or("No output device")?;
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        let channels = config.channels() as usize;
        let sample_rate = config.sample_rate().0 as f64;

        let transport = self.transport.clone();
        let running = self.running.clone();
        running.store(true, Ordering::SeqCst);

        // Clone the Arc for the audio thread
        let rb = self.note_ringbuf.clone();

        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => self.build_stream::<f32>(&device, &config.into(), channels, sample_rate, transport, rb, running)?,
            cpal::SampleFormat::I16 => self.build_stream::<i16>(&device, &config.into(), channels, sample_rate, transport, rb, running)?,
            cpal::SampleFormat::U16 => self.build_stream::<u16>(&device, &config.into(), channels, sample_rate, transport, rb, running)?,
            _ => return Err("Unsupported sample format".to_string()),
        };

        stream.play().map_err(|e| e.to_string())?;
        self.stream = Some(stream);
        Ok(())
    }

    fn build_stream<T: SizedSample + FromSample<f32>>(
        &self,
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        channels: usize,
        sample_rate: f64,
        transport: Arc<TransportState>,
        rb: Arc<Mutex<HeapRb<NoteEvent>>>,
        _running: Arc<AtomicBool>,
    ) -> Result<cpal::Stream, String> {
        let err_fn = |err| eprintln!("audio stream error: {}", err);

        let mut mixer = Mixer::new(sample_rate, 16);

        let stream = device.build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                // Try to lock and drain events (non-blocking)
                if let Ok(mut ring) = rb.try_lock() {
                    while let Some(event) = ring.try_pop() {
                        match event {
                            NoteEvent::On { channel: _, note, velocity } => {
                                let freq = 440.0 * ((note as f64 - 69.0) / 12.0).exp2();
                                let idx = find_voice_idx(&mut mixer);
                                let voice = &mut mixer.voices[idx];
                                voice.set_waveform(Waveform::Saw);
                                voice.set_adsr(0.005, 0.1, 0.7, 0.15);
                                voice.note_on(freq, velocity);
                            }
                            NoteEvent::Off { channel: _, note: _ } => {}
                        }
                    }
                }

                for frame in data.chunks_mut(channels) {
                    let (l, r) = mixer.process_frame();

                    for (i, s) in frame.iter_mut().enumerate() {
                        let val = if i % 2 == 0 { l } else { r };
                        *s = T::from_sample(val);
                    }
                }
            },
            err_fn,
            None,
        ).map_err(|e| e.to_string())?;

        Ok(stream)
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        self.stream = None;
    }
}

/// Find index of a free voice (or steal the quietest one).
fn find_voice_idx(mixer: &mut Mixer) -> usize {
    for (i, voice) in mixer.voices.iter().enumerate() {
        if !voice.active {
            return i;
        }
    }
    let mut min_lvl = f64::INFINITY;
    let mut idx = 0;
    for (i, v) in mixer.voices.iter().enumerate() {
        if v.env_level < min_lvl {
            min_lvl = v.env_level;
            idx = i;
        }
    }
    idx
}
