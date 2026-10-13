/// Transport controls - play, stop, BPM, position.

use egui::{Color32, RichText, Ui, Vec2};

pub struct TransportView {
    pub bpm: f64,
    pub playing: bool,
    pub pattern_length: usize,
    pub current_row: usize,
    pub metronome: bool,
    pub recording: bool,
}

impl TransportView {
    pub fn new() -> Self {
        TransportView {
            bpm: 120.0,
            playing: false,
            pattern_length: 64,
            current_row: 0,
            metronome: false,
            recording: false,
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // Play button
            let play_color = if self.playing {
                Color32::from_rgb(0, 180, 0)
            } else {
                Color32::from_rgb(0, 120, 0)
            };
            if ui
                .add(
                    egui::Button::new(RichText::new("▶ Play").size(14.0))
                        .fill(play_color)
                        .min_size(Vec2::new(70.0, 32.0)),
                )
                .clicked()
            {
                self.playing = !self.playing;
            }

            // Stop button
            if ui
                .add(
                    egui::Button::new(RichText::new("■ Stop").size(14.0))
                        .fill(Color32::from_rgb(150, 0, 0))
                        .min_size(Vec2::new(70.0, 32.0)),
                )
                .clicked()
            {
                self.playing = false;
                self.current_row = 0;
            }

            // Record button
            let rec_color = if self.recording {
                Color32::RED
            } else {
                Color32::from_rgb(120, 0, 0)
            };
            if ui
                .add(
                    egui::Button::new(RichText::new("● Rec").size(14.0))
                        .fill(rec_color)
                        .min_size(Vec2::new(60.0, 32.0)),
                )
                .clicked()
            {
                self.recording = !self.recording;
            }

            ui.separator();

            // BPM control
            ui.label(RichText::new("BPM:").size(12.0));
            ui.add(
                egui::DragValue::new(&mut self.bpm)
                    .range(30.0..=300.0)
                    .speed(1.0)
                    .suffix(" bpm"),
            );

            ui.separator();

            // Position display
            ui.label(
                RichText::new(format!("Row: {:02X} / {:02X}", self.current_row, self.pattern_length))
                    .size(12.0)
                    .color(Color32::LIGHT_GRAY),
            );

            ui.separator();

            // Metronome toggle
            if ui
                .add(
                    egui::Button::new(RichText::new("Met").size(10.0))
                        .fill(if self.metronome {
                            Color32::from_rgb(80, 80, 120)
                        } else {
                            Color32::from_gray(50)
                        })
                        .min_size(Vec2::new(40.0, 24.0)),
                )
                .clicked()
            {
                self.metronome = !self.metronome;
            }
        });
    }
}
