/// Mixer view - per-channel volume, pan, mute/solo.

use egui::{Color32, RichText, Ui, Vec2, Slider};

pub struct MixerView {
    pub volumes: Vec<f32>,
    pub pans: Vec<f32>,
    pub mutes: Vec<bool>,
    pub solos: Vec<bool>,
    pub peak_meters: Vec<f32>, // simulated peak levels
}

impl MixerView {
    pub fn new(num_channels: usize) -> Self {
        MixerView {
            volumes: vec![0.8; num_channels],
            pans: vec![0.0; num_channels],
            mutes: vec![false; num_channels],
            solos: vec![false; num_channels],
            peak_meters: vec![0.0; num_channels],
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for ch in 0..self.volumes.len() {
                ui.vertical(|ui| {
                    // Channel label
                    ui.label(
                        RichText::new(format!("Ch {}", ch + 1))
                            .size(10.0)
                            .color(Color32::LIGHT_GRAY),
                    );

                    // Peak meter (vertical bar)
                    let meter_height = 100.0;
                    let level = self.peak_meters[ch].clamp(0.0, 1.0);
                    let (rect, _) = ui.allocate_exact_size(
                        Vec2::new(16.0, meter_height),
                        egui::Sense::hover(),
                    );
                    ui.painter().rect_filled(rect, 2.0, Color32::from_gray(30));
                    let fill_height = meter_height * level;
                    let fill_rect = egui::Rect::from_min_size(
                        egui::pos2(rect.min.x, rect.max.y - fill_height),
                        Vec2::new(16.0, fill_height),
                    );
                    let meter_color = if level > 0.9 {
                        Color32::RED
                    } else if level > 0.7 {
                        Color32::YELLOW
                    } else {
                        Color32::GREEN
                    };
                    ui.painter().rect_filled(fill_rect, 2.0, meter_color);

                    // Volume slider
                    ui.add(
                        Slider::new(&mut self.volumes[ch], 0.0..=1.0)
                            .vertical()
                            .show_value(false)
                            .text("Vol"),
                    );

                    // Pan knob (simplified as slider)
                    ui.add(
                        Slider::new(&mut self.pans[ch], -1.0..=1.0)
                            .show_value(false)
                            .text("Pan"),
                    );

                    // Mute button
                    let mute_color = if self.mutes[ch] {
                        Color32::RED
                    } else {
                        Color32::from_gray(60)
                    };
                    if ui
                        .add(
                            egui::Button::new(RichText::new("M").size(10.0))
                                .fill(mute_color)
                                .min_size(Vec2::new(24.0, 20.0)),
                        )
                        .clicked()
                    {
                        self.mutes[ch] = !self.mutes[ch];
                    }

                    // Solo button
                    let solo_color = if self.solos[ch] {
                        Color32::YELLOW
                    } else {
                        Color32::from_gray(60)
                    };
                    if ui
                        .add(
                            egui::Button::new(RichText::new("S").size(10.0))
                                .fill(solo_color)
                                .min_size(Vec2::new(24.0, 20.0)),
                        )
                        .clicked()
                    {
                        self.solos[ch] = !self.solos[ch];
                    }
                });

                ui.separator();
            }
        });
    }
}
