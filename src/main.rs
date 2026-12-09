#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod zahlentippen;

use app::ZahlentippenApp;
use eframe::egui;
use egui::{Key, RichText};
use zahlentippen::Difficulty;

fn main() -> eframe::Result {
    let (puzzle, solution) = zahlentippen::generate(Difficulty::Easy);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820.0, 720.0])
            .with_min_inner_size([620.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Zahlentippen",
        options,
        Box::new(move |_cc| {
            let app = ZahlentippenApp::with_puzzle(puzzle, solution, Difficulty::Easy);
            Ok(Box::new(Frontend { app }))
        }),
    )
}

struct Frontend {
    app: ZahlentippenApp,
}

impl eframe::App for Frontend {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Timer (paused once solved).
        if !self.app.won {
            self.app.elapsed += 0.1;
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }

        self.handle_keyboard(ctx);
        self.toolbar(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            self.board_and_side(ui);
        });
    }
}

impl Frontend {
    // -----------------------------------------------------------------
    // Keyboard
    // -----------------------------------------------------------------
    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        let mut digit: Option<u8> = None;
        let mut move_sel: Option<(isize, isize)> = None;
        let mut erase = false;
        let mut toggle_pencil = false;
        let mut want_hint = false;
        let mut new_game = false;

        ctx.input(|i| {
            for event in &i.events {
                match event {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => {
                        if modifiers.command {
                            continue;
                        }
                        match key {
                            Key::ArrowLeft => move_sel = Some((-1, 0)),
                            Key::ArrowRight => move_sel = Some((1, 0)),
                            Key::ArrowUp => move_sel = Some((0, -1)),
                            Key::ArrowDown => move_sel = Some((0, 1)),
                            Key::Backspace | Key::Delete => erase = true,
                            Key::P => toggle_pencil = true,
                            Key::H => want_hint = true,
                            Key::N => new_game = true,
                            _ => {}
                        }
                    }
                    egui::Event::Text(t) => {
                        if let Some(ch) = t.chars().next() {
                            if ch.is_ascii_digit() && ch != '0' {
                                digit = Some(ch as u8);
                            }
                        }
                    }
                    _ => {}
                }
            }
        });

        if let Some((dr, dc)) = move_sel {
            let (r, c) = self.app.selected.unwrap_or((4, 4));
            let r = (r as isize + dr).clamp(0, 8) as usize;
            let c = (c as isize + dc).clamp(0, 8) as usize;
            self.app.selected = Some((r, c));
        }
        if let Some(d) = digit {
            if d == 0 {
                self.app.erase_cell();
            } else {
                self.app.input_digit(d);
            }
        }
        if erase {
            self.app.erase_cell();
        }
        if toggle_pencil {
            self.app.pencil_mode = !self.app.pencil_mode;
        }
        if want_hint {
            self.app.show_hint();
        }
        if new_game {
            let d = self.app.difficulty;
            self.app.new_game(d);
        }
    }

    // -----------------------------------------------------------------
    // Toolbar
    // -----------------------------------------------------------------
    fn toolbar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("Zahlentippen");
                ui.separator();

                let mut new_difficulty = None;
                egui::ComboBox::from_id_salt("difficulty")
                    .selected_text(self.app.difficulty.label())
                    .show_ui(ui, |ui| {
                        for d in Difficulty::ALL {
                            if ui
                                .selectable_value(&mut self.app.difficulty, d, d.label())
                                .changed()
                            {
                                new_difficulty = Some(d);
                            }
                        }
                    });
                if let Some(d) = new_difficulty {
                    self.app.new_game(d);
                }

                if ui.button("New Game").clicked() {
                    let d = self.app.difficulty;
                    self.app.new_game(d);
                }

                ui.separator();

                ui.toggle_value(&mut self.app.pencil_mode, "Pencil mode (P)");
                ui.toggle_value(&mut self.app.highlight_same_number, "Highlight matches");

                if ui.button("Hint (H)").clicked() {
                    self.app.show_hint();
                }

                ui.menu_button("Pencils", |ui| {
                    if ui.button("Auto-fill").clicked() {
                        self.app.auto_fill_pencils();
                        ui.close_menu();
                    }
                    if ui.button("Clear all").clicked() {
                        self.app.clear_all_pencils();
                        ui.close_menu();
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let wrong = self.app.wrong_count();
                    if self.app.won {
                        ui.colored_label(egui::Color32::from_rgb(50, 170, 90), "SOLVED");
                    }
                    if wrong > 0 {
                        ui.colored_label(
                            egui::Color32::from_rgb(220, 60, 60),
                            format!("{wrong} incorrect"),
                        );
                    }
                    ui.monospace(format!(
                        "{:.0?}",
                        std::time::Duration::from_secs_f32(self.app.elapsed)
                    ));
                });
            });
        });
    }

    // -----------------------------------------------------------------
    // Board + keypad
    // -----------------------------------------------------------------
    fn board_and_side(&mut self, ui: &mut egui::Ui) {
        let avail = ui.available_size();
        let side = avail.x.min(avail.y - 8.0).clamp(280.0, 640.0);
        let cell = side / 9.0;

        ui.horizontal_top(|ui| {
            let (resp, painter) =
                ui.allocate_painter(egui::vec2(side, side), egui::Sense::click());
            self.paint_board(&painter, resp.rect, cell);
            if resp.clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let p = pos - resp.rect.min.to_vec2();
                    let (c, r) = ((p.x / cell) as usize, (p.y / cell) as usize);
                    if r < 9 && c < 9 {
                        self.app.selected = Some((r, c));
                    }
                }
            }

            ui.add_space(14.0);

            ui.vertical(|ui| {
                ui.add_space(2.0);
                self.keypad(ui);
                ui.add_space(6.0);
                ui.separator();
                ui.colored_label(
                    egui::Color32::from_gray(120),
                    self.app.hint_message.clone(),
                );
                if let Some(ref h) = self.app.hint {
                    ui.colored_label(
                        egui::Color32::from_rgb(160, 120, 0),
                        format!("Place {} at R{} C{}", h.value, h.row + 1, h.col + 1),
                    );
                }
                ui.add_space(4.0);
                ui.separator();
                ui.weak("Keys: arrows move, 1-9 place, P pencil,");
                ui.weak("Del/0 erase, H hint, N new game");
            });
        });
    }

    fn paint_board(&self, painter: &egui::Painter, rect: egui::Rect, cell: f32) {
        let bg = egui::Color32::from_rgb(252, 252, 254);
        let alt_bg = egui::Color32::from_rgb(242, 244, 248);
        let thin = egui::Color32::from_rgb(200, 203, 210);
        let thick = egui::Color32::from_rgb(70, 73, 80);
        let selected_bg = egui::Color32::from_rgb(178, 210, 250);
        let same_bg = egui::Color32::from_rgb(208, 227, 250);
        let hint_bg = egui::Color32::from_rgb(255, 235, 160);
        let conflict_bg = egui::Color32::from_rgb(255, 200, 200);
        let given_color = egui::Color32::from_rgb(25, 27, 35);
        let user_color = egui::Color32::from_rgb(25, 85, 200);
        let conflict_color = egui::Color32::from_rgb(200, 30, 30);
        let pencil_color = egui::Color32::from_rgb(125, 130, 140);

        let sel_value = self
            .app
            .selected
            .map(|(r, c)| self.app.current.get(r, c))
            .filter(|&v| v != 0);

        for r in 0..9 {
            for c in 0..9 {
                let origin =
                    egui::pos2(rect.min.x + c as f32 * cell, rect.min.y + r as f32 * cell);
                let cell_rect = egui::Rect::from_min_size(origin, egui::vec2(cell, cell));
                let v = self.app.current.get(r, c);

                let is_selected = self.app.selected == Some((r, c));
                let wrong = v != 0 && v != self.app.solution.get(r, c);
                let is_hinted = self
                    .app
                    .hint
                    .as_ref()
                    .map(|h| (h.row, h.col) == (r, c))
                    .unwrap_or(false);

                let fill = if is_selected {
                    selected_bg
                } else if is_hinted {
                    hint_bg
                } else if self.app.has_conflict(r, c) {
                    conflict_bg
                } else if self.app.highlight_same_number && sel_value == Some(v) && v != 0 {
                    same_bg
                } else if (r / 3 + c / 3) % 2 == 0 {
                    alt_bg
                } else {
                    bg
                };
                painter.rect_filled(cell_rect, 0.0, fill);

                if v != 0 {
                    let color = if self.app.is_given(r, c) {
                        given_color
                    } else if wrong {
                        conflict_color
                    } else {
                        user_color
                    };
                    painter.text(
                        cell_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        v.to_string(),
                        egui::FontId::proportional(cell * 0.5),
                        color,
                    );
                } else if self.app.pencils[r][c] != 0 {
                    let fs = cell * 0.21;
                    for pv in 1..=9u8 {
                        if self.app.pencils[r][c] & (1 << pv) != 0 {
                            let pr = ((pv - 1) / 3) as f32;
                            let pc = ((pv - 1) % 3) as f32;
                            painter.text(
                                egui::pos2(
                                    cell_rect.min.x + cell * (0.18 + pc * 0.29),
                                    cell_rect.min.y + cell * (0.13 + pr * 0.3),
                                ),
                                egui::Align2::LEFT_TOP,
                                pv.to_string(),
                                egui::FontId::proportional(fs),
                                if is_hinted {
                                    egui::Color32::from_rgb(150, 110, 0)
                                } else {
                                    pencil_color
                                },
                            );
                        }
                    }
                }
            }
        }

        for i in 0..=9 {
            let is_thick = i % 3 == 0;
            let stroke = egui::Stroke::new(
                if is_thick { 2.5_f32 } else { 1.0_f32 },
                if is_thick { thick } else { thin },
            );
            let x = rect.min.x + i as f32 * cell;
            let y = rect.min.y + i as f32 * cell;
            painter.line_segment(
                [egui::pos2(x, rect.min.y), egui::pos2(x, rect.max.y)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
                stroke,
            );
        }
    }

    fn keypad(&mut self, ui: &mut egui::Ui) {
        for row in 0..3 {
            ui.horizontal(|ui| {
                for col in 0..3 {
                    let digit = (row * 3 + col + 1) as u8;
                    // Grey out digits already placed 9 times.
                    let count = (0..9)
                        .flat_map(|r| (0..9).map(move |c| (r, c)))
                        .filter(|&(r, c)| self.app.current.get(r, c) == digit)
                        .count();
                    let done = count >= 9;
                    let text = RichText::new(digit.to_string())
                        .size(20.0)
                        .color(if done {
                            egui::Color32::from_gray(170)
                        } else {
                            egui::Color32::BLACK
                        });
                    if ui
                        .add(
                            egui::Button::new(text)
                                .min_size(egui::vec2(46.0, 40.0)),
                        )
                        .clicked()
                    {
                        self.app.input_digit(digit);
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            if ui
                .add(
                    egui::Button::new(RichText::new("Erase").size(15.0))
                        .min_size(egui::vec2(150.0, 32.0)),
                )
                .clicked()
            {
                self.app.erase_cell();
            }
        });
    }
}