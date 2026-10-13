mod audio;
mod midi;
mod project;
mod sequencer;
mod ui;

use audio::AudioEngine;
use midi::MidiHandler;
use ringbuf::traits::RingBuffer;
use sequencer::Sequencer;
use ui::{ClipLauncherView, MixerView, TrackerView, TransportView};

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Mini DAW - Rust Tracker",
        options,
        Box::new(|cc| {
            let mut app = MiniDawApp::new();
            // Try to start audio
            if let Err(e) = app.audio_engine.start() {
                eprintln!("Audio init failed: {}", e);
            }
            Ok(Box::new(app))
        }),
    )
}

struct MiniDawApp {
    sequencer: Sequencer,
    audio_engine: AudioEngine,
    midi_handler: Option<MidiHandler>,

    // UI views
    tracker: TrackerView,
    clip_launcher: ClipLauncherView,
    mixer: MixerView,
    transport: TransportView,

    // State
    show_tracker: bool,
    show_clip_launcher: bool,
    show_mixer: bool,
    current_tab: Tab,
    octave: u8,
    instrument: u8,
    status_message: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tab {
    Tracker,
    ClipLauncher,
    Mixer,
}

impl MiniDawApp {
    fn new() -> Self {
        let audio_engine = AudioEngine::new().unwrap_or_else(|e| {
            panic!("Failed to create audio engine: {}", e);
        });

        let midi_handler = MidiHandler::new().ok();

        let mut sequencer = Sequencer::new();
        sequencer.calculate_timing(44100.0);

        // Add some demo data
        let pat = sequencer.get_current_pattern_mut();
        // Simple bassline
        pat.set_note(0, 0, 36, 0, 100); // C2
        pat.set_note(4, 0, 43, 0, 100); // G2
        pat.set_note(8, 0, 41, 0, 100); // F2
        pat.set_note(12, 0, 36, 0, 100); // C2
        // Melody
        pat.set_note(2, 1, 60, 1, 90); // C4
        pat.set_note(6, 1, 64, 1, 85); // E4
        pat.set_note(10, 1, 67, 1, 90); // G4
        pat.set_note(14, 1, 72, 1, 80); // C5

        MiniDawApp {
            sequencer,
            audio_engine,
            midi_handler,
            tracker: TrackerView::new(),
            clip_launcher: ClipLauncherView::new(),
            mixer: MixerView::new(8),
            transport: TransportView::new(),
            show_tracker: true,
            show_clip_launcher: true,
            show_mixer: true,
            current_tab: Tab::Tracker,
            octave: 4,
            instrument: 0,
            status_message: "Ready".to_string(),
        }
    }

    fn handle_input(&mut self) {
        // Handle MIDI input
        if let Some(ref midi) = self.midi_handler {
            for msg in midi.poll() {
                match msg {
                    midi::MidiMessage::NoteOn { channel, note, velocity } => {
                        if let Ok(mut rb) = self.audio_engine.note_ringbuf.lock() {
                            rb.push_overwrite(audio::NoteEvent::On { channel: channel as usize, note, velocity });
                        }
                    }
                    midi::MidiMessage::NoteOff { channel, note, .. } => {
                        if let Ok(mut rb) = self.audio_engine.note_ringbuf.lock() {
                            rb.push_overwrite(audio::NoteEvent::Off { channel: channel as usize, note });
                        }
                    }
                    _ => {}
                }
            }
        }

        // Handle keyboard input for tracker
        // (egui keyboard handling would go here)
    }

    fn update_sequencer(&mut self) {
        // Sync transport state
        self.audio_engine.transport.set_playing(self.sequencer.playing);
        self.audio_engine.transport.set_bpm(self.sequencer.bpm);

        // Run sequencer tick and send note events to audio thread
        if self.sequencer.playing {
            let events = self.sequencer.tick(44100.0);
            for (channel, note, velocity) in events {
                if let Ok(mut rb) = self.audio_engine.note_ringbuf.lock() {
                    rb.push_overwrite(audio::NoteEvent::On { channel, note, velocity });
                }
            }
        }
    }
}

impl eframe::App for MiniDawApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_input();
        self.update_sequencer();

        // Top menu bar
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New Project").clicked() {
                        self.sequencer = Sequencer::new();
                        self.sequencer.calculate_timing(44100.0);
                        self.status_message = "New project created".to_string();
                    }
                    if ui.button("Save").clicked() {
                        let path = std::path::Path::new("project.json");
                        let project = project::Project {
                            name: "Untitled".to_string(),
                            sequencer: self.sequencer.clone(),
                            sample_rate: 44100.0,
                        };
                        match project.save(path) {
                            Ok(_) => self.status_message = "Project saved".to_string(),
                            Err(e) => self.status_message = format!("Save failed: {}", e),
                        }
                    }
                    if ui.button("Load").clicked() {
                        let path = std::path::Path::new("project.json");
                        match project::Project::load(path) {
                            Ok(proj) => {
                                self.sequencer = proj.sequencer;
                                self.sequencer.calculate_timing(44100.0);
                                self.status_message = "Project loaded".to_string();
                            }
                            Err(e) => self.status_message = format!("Load failed: {}", e),
                        }
                    }
                });

                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut self.show_tracker, "Tracker");
                    ui.checkbox(&mut self.show_clip_launcher, "Clip Launcher");
                    ui.checkbox(&mut self.show_mixer, "Mixer");
                });

                ui.menu_button("MIDI", |ui| {
                    if let Some(ref midi) = self.midi_handler {
                        for (i, name) in midi.device_names.iter().enumerate() {
                            if ui.button(name).clicked() {
                                // Would connect to device
                                self.status_message = format!("Selected: {}", name);
                            }
                        }
                    } else {
                        ui.label("No MIDI devices found");
                    }
                });
            });
        });

        // Transport bar
        egui::TopBottomPanel::top("transport").show(ctx, |ui| {
            self.transport.bpm = self.sequencer.bpm;
            self.transport.playing = self.sequencer.playing;
            self.transport.current_row = self.sequencer.current_row;
            self.transport.pattern_length = self.sequencer.get_current_pattern().rows;
            self.transport.show(ui);

            // Sync back
            self.sequencer.bpm = self.transport.bpm;
            if self.transport.playing && !self.sequencer.playing {
                self.sequencer.play();
            } else if !self.transport.playing && self.sequencer.playing {
                self.sequencer.stop();
            }
        });

        // Status bar
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(&self.status_message)
                        .size(11.0)
                        .color(egui::Color32::GRAY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "Pattern: {} | Row: {:02X} | Oct: {}",
                            self.sequencer.current_pattern,
                            self.sequencer.current_row,
                            self.octave
                        ))
                        .size(10.0)
                        .color(egui::Color32::DARK_GRAY),
                    );
                });
            });
        });

        // Main content area
        egui::CentralPanel::default().show(ctx, |ui| {
            // Tab bar
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(self.current_tab == Tab::Tracker, "Tracker")
                    .clicked()
                {
                    self.current_tab = Tab::Tracker;
                }
                if ui
                    .selectable_label(self.current_tab == Tab::ClipLauncher, "Clip Launcher")
                    .clicked()
                {
                    self.current_tab = Tab::ClipLauncher;
                }
                if ui
                    .selectable_label(self.current_tab == Tab::Mixer, "Mixer")
                    .clicked()
                {
                    self.current_tab = Tab::Mixer;
                }
            });

            ui.separator();

            match self.current_tab {
                Tab::Tracker => {
                    let row = self.sequencer.current_row;
                    let pattern = self.sequencer.get_current_pattern_mut();
                    self.tracker.show(ui, pattern, row);
                }
                Tab::ClipLauncher => {
                    self.clip_launcher
                        .show(ui, &mut self.sequencer.clip_launcher);
                }
                Tab::Mixer => {
                    self.mixer.show(ui);
                }
            }
        });

        // Request continuous updates for animation/playback
        if self.sequencer.playing {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
    }
}
