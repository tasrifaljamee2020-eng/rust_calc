use crate::calc::{format_number, MAX_DIGITS};
use crate::theme::{card, request_soft_keyboard, segmented_bar, small_btn, Palette, Spring};
use eframe::egui::{self, Align, Color32, RichText, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    Length,
    Mass,
    Temp,
    Data,
}

impl Category {
    const ALL: [Self; 4] = [Self::Length, Self::Mass, Self::Temp, Self::Data];
}

#[derive(Clone, Copy)]
struct Unit {
    label: &'static str,
    factor: f64,
}

const LENGTH: [Unit; 8] = [
    Unit { label: "mm", factor: 0.001 },
    Unit { label: "cm", factor: 0.01 },
    Unit { label: "m", factor: 1.0 },
    Unit { label: "km", factor: 1000.0 },
    Unit { label: "in", factor: 0.0254 },
    Unit { label: "ft", factor: 0.3048 },
    Unit { label: "yd", factor: 0.9144 },
    Unit { label: "mi", factor: 1609.344 },
];

const MASS: [Unit; 6] = [
    Unit { label: "mg", factor: 0.001 },
    Unit { label: "g", factor: 1.0 },
    Unit { label: "kg", factor: 1000.0 },
    Unit { label: "t", factor: 1_000_000.0 },
    Unit { label: "oz", factor: 28.349_523_125 },
    Unit { label: "lb", factor: 453.592_37 },
];

const TEMP: [Unit; 3] = [
    Unit { label: "°C", factor: 0.0 },
    Unit { label: "°F", factor: 1.0 },
    Unit { label: "K", factor: 2.0 },
];

const DATA: [Unit; 8] = [
    Unit { label: "B", factor: 1.0 },
    Unit { label: "KB", factor: 1e3 },
    Unit { label: "MB", factor: 1e6 },
    Unit { label: "GB", factor: 1e9 },
    Unit { label: "TB", factor: 1e12 },
    Unit { label: "KiB", factor: 1024.0 },
    Unit { label: "MiB", factor: 1_048_576.0 },
    Unit { label: "GiB", factor: 1_073_741_824.0 },
];

fn units_for(cat: Category) -> &'static [Unit] {
    match cat {
        Category::Length => &LENGTH,
        Category::Mass => &MASS,
        Category::Temp => &TEMP,
        Category::Data => &DATA,
    }
}

fn convert_value(cat: Category, val: f64, from: usize, to: usize) -> f64 {
    if cat == Category::Temp {
        let c = match from {
            0 => val,
            1 => (val - 32.0) * 5.0 / 9.0,
            _ => val - 273.15,
        };
        return match to {
            0 => c,
            1 => c * 9.0 / 5.0 + 32.0,
            _ => c + 273.15,
        };
    }
    let u = units_for(cat);
    val * u[from].factor / u[to].factor
}

fn fit_font(text: &str) -> f32 {
    let len = text.chars().count();
    if len <= 10 {
        28.0
    } else if len <= 13 {
        24.0
    } else if len <= 16 {
        20.0
    } else {
        16.0
    }
}

pub struct UnitConverter {
    cat: Category,
    from_idx: [usize; 4],
    to_idx: [usize; 4],
    input: String,
    cached_output: String,
    last_key: (u8, usize, usize, String),
    swap_bounce: Spring,
}

impl Default for UnitConverter {
    fn default() -> Self {
        Self {
            cat: Category::Length,
            from_idx: [3, 2, 0, 3],
            to_idx: [7, 5, 1, 7],
            input: "1".into(),
            cached_output: String::new(),
            last_key: (255, 0, 0, String::new()),
            swap_bounce: Spring::at(0.0),
        }
    }
}

impl UnitConverter {
    fn sync_output(&mut self) {
        let ci = self.cat as usize;
        let key = (ci as u8, self.from_idx[ci], self.to_idx[ci], self.input.clone());
        if self.last_key != key {
            let v = self.input.parse::<f64>().unwrap_or(0.0);
            let out = convert_value(self.cat, v, self.from_idx[ci], self.to_idx[ci]);
            self.cached_output = if out.is_finite() {
                format_number(out)
            } else {
                "Error".into()
            };
            self.last_key = key;
        }
    }

    fn press_char(&mut self, ch: char) {
        let is_sci = self.input.contains('e') || self.input.contains('E');
        match ch {
            '0'..='9' => {
                if is_sci || self.input == "0" {
                    self.input = ch.to_string();
                } else if self.input == "-0" {
                    self.input = format!("-{ch}");
                } else if self.input.chars().filter(char::is_ascii_digit).count() < MAX_DIGITS {
                    self.input.push(ch);
                }
            }
            '.' | ',' => {
                if is_sci {
                    self.input = "0.".into();
                } else if !self.input.contains('.') {
                    self.input.push('.');
                }
            }
            '-' | '−' => {
                if let Some(rest) = self.input.strip_prefix('-') {
                    self.input = rest.into();
                } else if self.input != "0" {
                    self.input.insert(0, '-');
                }
            }
            '<' => {
                if is_sci {
                    self.input = "0".into();
                } else {
                    self.input.pop();
                    if self.input.is_empty() || self.input == "-" {
                        self.input = "0".into();
                    }
                }
            }
            'c' | 'C' => self.input = "0".into(),
            's' | 'S' => {
                let ci = self.cat as usize;
                std::mem::swap(&mut self.from_idx[ci], &mut self.to_idx[ci]);
                self.swap_bounce = Spring::at(8.0);
            }
            _ => {}
        }
    }

    pub fn handle_keyboard(&mut self, ui: &egui::Ui) -> bool {
        let mut copy_req = false;
        let ci = self.cat as usize;
        let n_units = units_for(self.cat).len();
        ui.input(|input| {
            let mod_held =
                input.modifiers.ctrl || input.modifiers.command || input.modifiers.alt;
            for ev in &input.events {
                match ev {
                    egui::Event::Copy => copy_req = true,
                    egui::Event::Paste(t) => {
                        let cleaned: String =
                            t.trim().chars().filter(|&c| c != ',' && c != '_').collect();
                        if let Ok(v) = cleaned.parse::<f64>() {
                            if v.is_finite() {
                                self.input = format_number(v);
                            }
                        }
                    }
                    egui::Event::Text(t) | egui::Event::Ime(egui::Ime::Commit(t)) if !mod_held => {
                        for ch in t.chars() {
                            self.press_char(ch);
                        }
                    }
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => {
                        if (modifiers.ctrl || modifiers.command) && *key == egui::Key::C {
                            copy_req = true;
                            continue;
                        }
                        match key {
                            egui::Key::Backspace => self.press_char('<'),
                            egui::Key::Delete | egui::Key::Escape => self.press_char('C'),
                            egui::Key::Enter => self.press_char('S'),
                            egui::Key::Tab => {
                                self.cat = Category::ALL[(ci + 1) % Category::ALL.len()];
                                self.swap_bounce = Spring::at(6.0);
                            }
                            egui::Key::ArrowLeft => {
                                self.from_idx[ci] = (self.from_idx[ci] + n_units - 1) % n_units;
                            }
                            egui::Key::ArrowRight => {
                                self.from_idx[ci] = (self.from_idx[ci] + 1) % n_units;
                            }
                            egui::Key::ArrowUp => {
                                self.to_idx[ci] = (self.to_idx[ci] + n_units - 1) % n_units;
                            }
                            egui::Key::ArrowDown => {
                                self.to_idx[ci] = (self.to_idx[ci] + 1) % n_units;
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        });
        copy_req
    }

    fn unit_grid(
        ui: &mut egui::Ui,
        salt: &str,
        units: &[Unit],
        selected: &mut usize,
        p: &Palette,
    ) {
        let btn_h = if cfg!(target_os = "android") { 34.0 } else { 26.0 };
        let per_row = units.len().min(4);
        let btn_w =
            ((ui.available_width() - 4.0 * (per_row as f32 - 1.0)) / per_row as f32).max(40.0);
        for (r, row) in units.chunks(per_row).enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (c, u) in row.iter().enumerate() {
                    let idx = r * per_row + c;
                    if small_btn(
                        ui,
                        Vec2::new(btn_w, btn_h),
                        u.label,
                        idx == *selected,
                        egui::Id::unique((salt, idx)),
                        p,
                    ) {
                        *selected = idx;
                    }
                }
            });
        }
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        perf_mode: bool,
        dt: f32,
        p: &Palette,
    ) -> Option<String> {
        let mut copy_out = None;
        if self.handle_keyboard(ui) {
            self.sync_output();
            copy_out = Some(self.cached_output.clone());
        }
        self.sync_output();

        let bounce = if perf_mode {
            self.swap_bounce.value = 0.0;
            0.0
        } else {
            if self.swap_bounce.step(0.0, dt, 380.0, 20.0) {
                ui.ctx().request_repaint();
            }
            self.swap_bounce.value.max(0.0)
        };

        let cat_w = ((ui.available_width() - 12.0) / 4.0).max(52.0);
        if let Some(i) = segmented_bar(
            ui,
            "ucat",
            ["Length", "Mass", "Temp", "Data"],
            self.cat as usize,
            cat_w,
            false,
            p,
        ) {
            self.cat = Category::ALL[i];
            self.swap_bounce = Spring::at(6.0);
            self.sync_output();
        }
        ui.add_space(8.0);

        let ci = self.cat as usize;
        let units = units_for(self.cat);
        let from_lbl = units[self.from_idx[ci]].label;
        let to_lbl = units[self.to_idx[ci]].label;
        let chip_h = if cfg!(target_os = "android") { 28.0 } else { 22.0 };

        card(ui, Color32::TRANSPARENT, p, |ui| {
            ui.horizontal(|ui| {
                let hint = if cfg!(target_os = "android") {
                    "From"
                } else {
                    "From  (←/→ unit • S swap)"
                };
                ui.add(
                    egui::Label::new(RichText::new(hint).size(12.0).color(p.text_muted))
                        .selectable(false),
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if small_btn(
                        ui,
                        Vec2::new(48.0, chip_h),
                        "Clear",
                        false,
                        egui::Id::unique("uclr"),
                        p,
                    ) {
                        self.press_char('C');
                    }
                    if small_btn(
                        ui,
                        Vec2::new(36.0, chip_h),
                        "+/-",
                        false,
                        egui::Id::unique("uneg"),
                        p,
                    ) {
                        self.press_char('-');
                    }
                    if cfg!(target_os = "android")
                        && small_btn(
                            ui,
                            Vec2::new(36.0, chip_h),
                            "KB",
                            false,
                            egui::Id::unique("ukb"),
                            p,
                        )
                    {
                        request_soft_keyboard(true);
                    }
                });
            });
            ui.add_space(4.0 + bounce * 0.5);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(&self.input)
                            .size(fit_font(&self.input))
                            .strong()
                            .color(p.text),
                    )
                    .truncate()
                    .selectable(false),
                );
                ui.add(
                    egui::Label::new(RichText::new(from_lbl).size(16.0).color(p.accent))
                        .selectable(false),
                );
            });
            ui.add_space(6.0);
            Self::unit_grid(ui, "ufrom", units, &mut self.from_idx[ci], p);
        });

        ui.add_space(8.0);

        card(ui, Color32::TRANSPARENT, p, |ui| {
            ui.horizontal(|ui| {
                let hint = if cfg!(target_os = "android") {
                    "To"
                } else {
                    "To  (↑/↓ unit • Tab category)"
                };
                ui.add(
                    egui::Label::new(RichText::new(hint).size(12.0).color(p.text_muted))
                        .selectable(false),
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if small_btn(
                        ui,
                        Vec2::new(52.0, chip_h),
                        "Copy",
                        false,
                        egui::Id::unique("ucpy"),
                        p,
                    ) {
                        copy_out = Some(format!("{} {to_lbl}", self.cached_output));
                    }
                    if small_btn(
                        ui,
                        Vec2::new(52.0, chip_h),
                        "Swap",
                        false,
                        egui::Id::unique("uswp"),
                        p,
                    ) {
                        self.press_char('S');
                    }
                });
            });
            ui.add_space(4.0 + bounce);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(&self.cached_output)
                            .size(fit_font(&self.cached_output))
                            .strong()
                            .color(p.text),
                    )
                    .truncate()
                    .selectable(false),
                );
                ui.add(
                    egui::Label::new(RichText::new(to_lbl).size(16.0).color(p.accent))
                        .selectable(false),
                );
            });
            ui.add_space(6.0);
            Self::unit_grid(ui, "uto", units, &mut self.to_idx[ci], p);
        });

        if cfg!(target_os = "android") {
            ui.add_space(8.0);
            let rows = [
                ["7", "8", "9", "C"],
                ["4", "5", "6", "<"],
                ["1", "2", "3", "-"],
                ["0", ".", " ", " "],
            ];
            let bw = ((ui.available_width() - 12.0) / 4.0).max(44.0);
            for (r, row) in rows.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (c, &lbl) in row.iter().enumerate() {
                        if lbl == " " {
                            continue;
                        }
                        let w = if r == 3 { bw * 2.0 + 4.0 } else { bw };
                        let disp = match lbl {
                            "<" => "DEL",
                            "-" => "+/-",
                            _ => lbl,
                        };
                        if small_btn(
                            ui,
                            Vec2::new(w, 44.0),
                            disp,
                            false,
                            egui::Id::unique(("ukey", r, c)),
                            p,
                        ) {
                            if let Some(ch) = lbl.chars().next() {
                                self.press_char(ch);
                            }
                        }
                    }
                });
                ui.add_space(4.0);
            }
        }

        self.sync_output();
        copy_out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_conversions() {
        assert!((convert_value(Category::Temp, 100.0, 0, 1) - 212.0).abs() < 1e-9);
        assert!((convert_value(Category::Temp, -40.0, 0, 1) + 40.0).abs() < 1e-9);
        assert!((convert_value(Category::Length, 1.0, 3, 2) - 1000.0).abs() < 1e-9);
        assert!((convert_value(Category::Data, 1.0, 5, 0) - 1024.0).abs() < 1e-9);
    }
}
