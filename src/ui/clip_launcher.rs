/// Clip launcher view - the Bitwig/Ableton-like grid.

use egui::{Color32, RichText, Ui, Vec2};
use crate::sequencer::clip::ClipLauncher;

const CELL_WIDTH: f32 = 90.0;
const CELL_HEIGHT: f32 = 40.0;
const TRACK_HEADER_WIDTH: f32 = 80.0;

pub struct ClipLauncherView {
    pub selected_scene: usize,
    pub selected_track: usize,
}

impl ClipLauncherView {
    pub fn new() -> Self {
        ClipLauncherView {
            selected_scene: 0,
            selected_track: 0,
        }
    }

    pub fn show(&mut self, ui: &mut Ui, launcher: &mut ClipLauncher) {
        // Header with track numbers
        ui.horizontal(|ui| {
            ui.add_space(TRACK_HEADER_WIDTH + 4.0);
            for track in 0..launcher.tracks {
                ui.add_sized(
                    [CELL_WIDTH - 2.0, 20.0],
                    egui::Label::new(
                        RichText::new(format!("Track {}", track + 1))
                            .color(Color32::LIGHT_GRAY)
                            .size(10.0),
                    ),
                );
            }
        });

        ui.separator();

        // Scene rows
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (scene_idx, scene) in launcher.scenes.iter().enumerate() {
                    ui.horizontal(|ui| {
                        // Scene name
                        let scene_btn = egui::Button::new(
                            RichText::new(&scene.name).size(9.0),
                        )
                        .fill(Color32::from_rgb(50, 50, 70))
                        .min_size(Vec2::new(TRACK_HEADER_WIDTH, CELL_HEIGHT - 2.0));

                        if ui.add(scene_btn).clicked() {
                            self.selected_scene = scene_idx;
                        }

                        // Clip cells
                        for track in 0..launcher.tracks {
                            let clip_idx = scene.clips[track];
                            let (label, color) = if let Some(idx) = clip_idx {
                                if idx < launcher.clips.len() {
                                    let clip = &launcher.clips[idx];
                                    let c = clip.color;
                                    (
                                        RichText::new(&clip.name).size(9.0),
                                        Color32::from_rgb(c[0], c[1], c[2]),
                                    )
                                } else {
                                    (RichText::new("?").size(9.0), Color32::RED)
                                }
                            } else {
                                (
                                    RichText::new("—").size(9.0).color(Color32::DARK_GRAY),
                                    Color32::from_rgb(35, 35, 45),
                                )
                            };

                            let clip_btn = egui::Button::new(label)
                                .fill(color)
                                .min_size(Vec2::new(CELL_WIDTH - 2.0, CELL_HEIGHT - 2.0));

                            if ui.add(clip_btn).clicked() {
                                self.selected_scene = scene_idx;
                                self.selected_track = track;
                            }
                        }
                    });
                }
            });
    }
}
