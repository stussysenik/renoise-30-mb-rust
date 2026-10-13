/// Tracker pattern editor view - the Renoise-like note grid.

use egui::{Color32, RichText, Ui, Vec2};
use crate::sequencer::pattern::{Pattern, NoteCell, midi_to_note_name};

const ROW_HEIGHT: f32 = 22.0;
const COL_WIDTH: f32 = 80.0;
const ROW_NUM_WIDTH: f32 = 50.0;
const HEADER_HEIGHT: f32 = 24.0;

pub struct TrackerView {
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub scroll_to_cursor: bool,
}

impl TrackerView {
    pub fn new() -> Self {
        TrackerView {
            cursor_row: 0,
            cursor_col: 0,
            scroll_to_cursor: true,
        }
    }

    pub fn show(&mut self, ui: &mut Ui, pattern: &mut Pattern, current_row: usize) {
        let available_width = ui.available_width();
        let visible_cols = ((available_width - ROW_NUM_WIDTH) / COL_WIDTH).max(1.0) as usize;
        let visible_cols = visible_cols.min(pattern.columns);

        // Header row with column numbers
        ui.horizontal(|ui| {
            ui.add_space(ROW_NUM_WIDTH + 4.0);
            for col in 0..visible_cols {
                ui.add_sized(
                    [COL_WIDTH - 4.0, HEADER_HEIGHT],
                    egui::Label::new(
                        RichText::new(format!("Ch {}", col + 1))
                            .color(Color32::LIGHT_GRAY)
                            .size(11.0),
                    ),
                );
            }
        });

        ui.separator();

        // Pattern grid
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, ROW_HEIGHT, pattern.rows, |ui, row_range| {
                for row in row_range {
                    let is_current = row == current_row;
                    let is_beat = row % 4 == 0;

                    ui.horizontal(|ui| {
                        // Row number
                        let bg = if is_current {
                            Color32::from_rgb(60, 100, 140)
                        } else if is_beat {
                            Color32::from_rgb(40, 40, 50)
                        } else {
                            Color32::from_rgb(30, 30, 35)
                        };

                        let row_label = format!("{:02X}", row);
                        ui.add_sized(
                            [ROW_NUM_WIDTH, ROW_HEIGHT],
                            egui::Label::new(
                                RichText::new(row_label)
                                    .color(if is_current { Color32::WHITE } else { Color32::GRAY })
                                    .size(11.0),
                            ),
                        );

                        // Note cells
                        for col in 0..visible_cols {
                            let cell = &pattern.data[row][col];
                            let cell_text = cell_text(cell);
                            let is_cursor = row == self.cursor_row && col == self.cursor_col;

                            let button = egui::Button::new(
                                RichText::new(&cell_text)
                                    .size(10.0)
                                    .color(if cell.is_empty() {
                                        Color32::DARK_GRAY
                                    } else {
                                        Color32::WHITE
                                    }),
                            )
                            .fill(if is_cursor {
                                Color32::from_rgb(80, 60, 120)
                            } else {
                                bg
                            })
                            .min_size(Vec2::new(COL_WIDTH - 4.0, ROW_HEIGHT - 2.0))
                            .stroke(egui::Stroke::new(
                                if is_cursor { 1.0 } else { 0.5 },
                                if is_cursor {
                                    Color32::LIGHT_BLUE
                                } else {
                                    Color32::from_gray(50)
                                },
                            ));

                            let response = ui.add(button);

                            if response.clicked() {
                                self.cursor_row = row;
                                self.cursor_col = col;
                            }

                            // Double-click to edit
                            if response.double_clicked() {
                                self.cursor_row = row;
                                self.cursor_col = col;
                                // Would open note editor
                            }
                        }
                    });
                }
            });
    }
}

fn cell_text(cell: &NoteCell) -> String {
    if cell.is_empty() {
        return "...".to_string();
    }

    let note_str = match cell.note {
        Some(n) => midi_to_note_name(n),
        None => "...".to_string(),
    };

    let inst_str = match cell.instrument {
        Some(i) => format!("{:02X}", i),
        None => ".".to_string(),
    };

    let vel_str = match cell.velocity {
        Some(v) => format!("{:02X}", v),
        None => ".".to_string(),
    };

    format!("{} {} {}", note_str, inst_str, vel_str)
}
