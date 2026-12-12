pub mod calc;
pub mod convert;
pub mod date;
pub mod theme;
pub mod ui;

use calc::*;
use convert::UnitConverter;
use date::DateCalculator;
use eframe::egui::{self, Align, Color32, Pos2, Rect, RichText, Vec2};
use std::sync::Arc;
use theme::*;
use ui::*;

const STANDARD_WIDTH: f32 = 376.0;
const SCIENTIFIC_WIDTH: f32 = 568.0;
const TOOL_WIDTH: f32 = 412.0;
const MIN_WIDTH: f32 = 360.0;
const WINDOW_HEIGHT: f32 = 532.0;

#[cfg(target_os = "android")]
static ANDROID_APP: std::sync::OnceLock<winit::platform::android::activity::AndroidApp> =
    std::sync::OnceLock::new();

#[cfg(target_os = "android")]
fn refresh_android_accent() -> Option<Color32> {
    use jni::{
        objects::{JObject, JValue},
        JavaVM,
    };
    let app = ANDROID_APP.get()?;
    let vm_ptr = app.vm_as_ptr();
    let act_ptr = app.activity_as_ptr();
    if vm_ptr.is_null() || act_ptr.is_null() {
        return None;
    }
    let vm = unsafe { JavaVM::from_raw(vm_ptr.cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let activity = unsafe { JObject::from_raw(act_ptr.cast()) };
    let res = env
        .call_method(&activity, "getColor", "(I)I", &[JValue::Int(0x0106_003e)])
        .ok();
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
        return None;
    }
    let argb = res?.i().ok()? as u32;
    let c = Color32::from_rgb(
        ((argb >> 16) & 0xFF) as u8,
        ((argb >> 8) & 0xFF) as u8,
        (argb & 0xFF) as u8,
    );
    set_dynamic_accent(c);
    Some(c)
}

#[cfg(not(target_os = "android"))]
fn refresh_android_accent() -> Option<Color32> {
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Standard,
    Scientific,
    Date,
    Convert,
}

impl Mode {
    fn width(self) -> f32 {
        match self {
            Self::Standard => STANDARD_WIDTH,
            Self::Scientific => SCIENTIFIC_WIDTH,
            Self::Date | Self::Convert => TOOL_WIDTH,
        }
    }
}

pub struct CalculatorApp {
    calc: Calculator,
    date_calc: DateCalculator,
    converter: UnitConverter,
    mode: Mode,
    settings: Settings,
    show_settings: bool,
    drawer_open: bool,
    drawer_spring: Spring,
    history_open: bool,
    history_spring: Spring,
    arrange_mode: bool,
    drag: Option<DragState>,
    anims: Vec<KeyAnim>,
    mode_spring: Spring,
    mode_anim_active: bool,
    display_bounce: Spring,
    last_display: String,
    last_width: f32,
    copied_timer: f32,
    system_accent: Color32,
    was_focused: bool,
    startup_trim_done: bool,
    pending_trim: bool,
    top_applied: Option<bool>,
    backdrop_applied: Option<(Material, bool, DarkStyle)>,
    backdrop_failed: Option<Material>,
    palette_cache: Option<(PaletteKey, Palette)>,
}

impl Default for CalculatorApp {
    fn default() -> Self {
        let settings = load_settings();
        let mut calc = Calculator::default();
        calc.set_expr_mode(settings.expr_mode);

        let anims = (0..TOTAL_KEYS)
            .map(|i| {
                let init = if i < STD_COUNT {
                    0.84 - 0.015 * i as f32
                } else {
                    1.0
                };
                KeyAnim::at(init)
            })
            .collect();

        Self {
            calc,
            date_calc: DateCalculator::default(),
            converter: UnitConverter::default(),
            mode: Mode::Standard,
            settings,
            show_settings: false,
            drawer_open: false,
            drawer_spring: Spring::at(0.0),
            history_open: settings.history_pinned,
            history_spring: Spring::at(if settings.history_pinned { 1.0 } else { 0.0 }),
            arrange_mode: false,
            drag: None,
            anims,
            mode_spring: Spring::at(STANDARD_WIDTH),
            mode_anim_active: false,
            display_bounce: Spring::at(0.0),
            last_display: "0".into(),
            last_width: STANDARD_WIDTH,
            copied_timer: 0.0,
            system_accent: system_accent().unwrap_or(DEFAULT_ACCENT),
            was_focused: true,
            startup_trim_done: false,
            pending_trim: false,
            top_applied: None,
            backdrop_applied: None,
            backdrop_failed: None,
            palette_cache: None,
        }
    }
}

impl CalculatorApp {
    fn palette_for(&mut self, dark: bool) -> Palette {
        let accent = if self.settings.accent == 0 {
            self.system_accent
        } else {
            ACCENT_PRESETS
                .get(self.settings.accent - 1)
                .copied()
                .unwrap_or(self.system_accent)
        };
        let mat = if cfg!(target_os = "android")
            || self.backdrop_failed == Some(self.settings.material)
        {
            Material::Solid
        } else {
            self.settings.material
        };
        let key = PaletteKey {
            dark,
            style: self.settings.dark_style,
            material: mat,
            accent,
        };
        if let Some((ck, cp)) = self.palette_cache {
            if ck == key {
                return cp;
            }
        }
        let p = Palette::new(dark, key.style, mat, accent);
        self.palette_cache = Some((key, p));
        p
    }

    fn apply_backdrop(&mut self, frame: &eframe::Frame, dark: bool) {
        let wanted = (self.settings.material, dark, self.settings.dark_style);
        if self.backdrop_applied == Some(wanted) {
            return;
        }
        #[cfg(windows)]
        {
            let Some(hwnd) = hwnd_of(frame) else {
                return;
            };
            let ok = backdrop::apply(hwnd, wanted.0, wanted.1, wanted.2);
            self.backdrop_failed = (!ok).then_some(wanted.0);
        }
        #[cfg(not(windows))]
        {
            let _ = frame;
            self.backdrop_failed = (wanted.0 != Material::Solid).then_some(wanted.0);
        }
        self.backdrop_applied = Some(wanted);
    }

    fn switch_mode(&mut self, new_mode: Mode, cur_w: f32) {
        if self.mode == new_mode {
            return;
        }
        if new_mode == Mode::Scientific && !self.settings.performance_mode {
            for (j, a) in self.anims[STD_COUNT..].iter_mut().enumerate() {
                a.scale = Spring::at(0.82 - 0.02 * j as f32);
            }
        }
        if matches!(new_mode, Mode::Date | Mode::Convert) {
            self.arrange_mode = false;
            self.history_open = false;
            self.drag = None;
        }
        self.mode_spring = Spring::at(cur_w.max(MIN_WIDTH));
        self.last_width = cur_w;
        self.mode_anim_active = true;
        self.mode = new_mode;
    }

    fn animate_window_width(&mut self, ui: &egui::Ui, win_h: f32, dt: f32) {
        if cfg!(target_os = "android") || !self.mode_anim_active {
            self.mode_anim_active = false;
            return;
        }
        let target = self.mode.width();
        if self.settings.performance_mode {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(target, win_h)));
            self.last_width = target;
            self.mode_anim_active = false;
            return;
        }

        let moving = self.mode_spring.step(target, dt, 300.0, 32.0);
        let width = self.mode_spring.value.max(MIN_WIDTH);
        if (width - self.last_width).abs() >= 4.0 || !moving {
            let snapped = if moving { width.round() } else { target };
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(snapped, win_h)));
            self.last_width = snapped;
        }
        if moving {
            ui.ctx().request_repaint();
        } else {
            self.mode_anim_active = false;
            self.pending_trim = true;
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs(2));
        }
    }

    fn show_header(&mut self, ui: &mut egui::Ui, p: &Palette) {
        if self.show_settings {
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(RichText::new("Settings").size(20.0).color(p.text))
                        .selectable(false),
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    let h = if cfg!(target_os = "android") { 34.0 } else { 28.0 };
                    let (r, _) =
                        ui.allocate_exact_size(Vec2::new(68.0, h), egui::Sense::hover());
                    if pill_btn(ui, r, "Done", true, false, egui::Id::unique("sdone"), p) {
                        self.show_settings = false;
                        self.pending_trim = true;
                    }
                });
            });
            return;
        }

        ui.horizontal(|ui| {
            let btn_sz = if cfg!(target_os = "android") { 36.0 } else { 28.0 };

            let (mr, _) = ui.allocate_exact_size(Vec2::splat(btn_sz), egui::Sense::hover());
            if icon_button(
                ui,
                mr,
                self.drawer_open,
                HeaderIcon::Menu,
                egui::Id::unique("menu_drawer"),
                "Navigation Menu",
                p,
            ) {
                self.drawer_open = !self.drawer_open;
            }

            ui.add_space(6.0);
            let mode_title = match self.mode {
                Mode::Standard => "Standard",
                Mode::Scientific => "Scientific",
                Mode::Date => "Date Math",
                Mode::Convert => "Unit Converter",
            };
            ui.add(
                egui::Label::new(RichText::new(mode_title).size(17.0).strong().color(p.text))
                    .selectable(false),
            );

            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;

                #[cfg(not(target_os = "android"))]
                {
                    let (pr, _) =
                        ui.allocate_exact_size(Vec2::splat(btn_sz), egui::Sense::hover());
                    if icon_button(
                        ui,
                        pr,
                        self.settings.always_on_top,
                        HeaderIcon::Pin,
                        egui::Id::unique("aot"),
                        "Keep window on top",
                        p,
                    ) {
                        self.settings.always_on_top = !self.settings.always_on_top;
                    }
                }

                #[cfg(target_os = "android")]
                {
                    let (kbr, _) =
                        ui.allocate_exact_size(Vec2::splat(btn_sz), egui::Sense::hover());
                    if icon_button(
                        ui,
                        kbr,
                        false,
                        HeaderIcon::Keyboard,
                        egui::Id::unique("top_kb"),
                        "Keyboard",
                        p,
                    ) {
                        request_soft_keyboard(true);
                    }
                }

                if matches!(self.mode, Mode::Standard | Mode::Scientific) {
                    let (ar, _) =
                        ui.allocate_exact_size(Vec2::splat(btn_sz), egui::Sense::hover());
                    if icon_button(
                        ui,
                        ar,
                        self.arrange_mode,
                        HeaderIcon::Arrange,
                        egui::Id::unique("arr"),
                        "Arrange buttons",
                        p,
                    ) {
                        self.arrange_mode = !self.arrange_mode;
                        self.drag = None;
                    }

                    let (hr, _) =
                        ui.allocate_exact_size(Vec2::splat(btn_sz), egui::Sense::hover());
                    let hist_active = self.history_open || self.settings.history_pinned;
                    let has_items = !self.calc.entries.is_empty();
                    if icon_button(
                        ui,
                        hr,
                        hist_active,
                        HeaderIcon::History(has_items),
                        egui::Id::unique("hbtn"),
                        "History (Ctrl+H)",
                        p,
                    ) {
                        if self.settings.history_pinned {
                            self.settings.history_pinned = false;
                            self.history_open = false;
                        } else {
                            self.history_open = !self.history_open;
                        }
                    }
                }
            });
        });
    }

    fn settings_page(&mut self, ui: &mut egui::Ui, p: &Palette) {
        section_title(ui, "Theme", p);
        if let Some(i) = choice_grid(
            ui,
            "app",
            &["System", "Light", "Dark"],
            self.settings.appearance as usize,
            3,
            p,
        ) {
            self.settings.appearance = Appearance::ALL[i];
        }

        section_title(ui, "Dark theme style", p);
        if let Some(i) = choice_grid(
            ui,
            "ds",
            &["Standard", "Black", "Midnight", "Mocha", "Emerald", "Rosewood"],
            self.settings.dark_style as usize,
            3,
            p,
        ) {
            self.settings.dark_style = DarkStyle::ALL[i];
        }

        #[cfg(not(target_os = "android"))]
        {
            section_title(ui, "Background material", p);
            if let Some(i) = choice_grid(
                ui,
                "mat",
                &["Solid", "Mica", "Mica Alt", "Acrylic", "Clear blur"],
                self.settings.material as usize,
                3,
                p,
            ) {
                self.settings.material = Material::ALL[i];
            }
            if self.backdrop_failed == Some(self.settings.material) {
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            "Not supported on this Windows version. Using solid colours.",
                        )
                        .size(12.0)
                        .color(p.error),
                    )
                    .selectable(false),
                );
            }
        }

        section_title(ui, "Performance & Animations", p);
        if let Some(i) = choice_grid(
            ui,
            "perf_mode",
            &["Fluent & Bouncy", "Lightweight & Fast"],
            usize::from(self.settings.performance_mode),
            2,
            p,
        ) {
            self.settings.performance_mode = i == 1;
        }

        section_title(ui, "Calculation order", p);
        if let Some(i) = choice_grid(
            ui,
            "exprm",
            &["BEDMAS (2+3×4=14)", "Chain (2+3×4=20)"],
            usize::from(!self.settings.expr_mode),
            2,
            p,
        ) {
            self.settings.expr_mode = i == 0;
            self.calc.set_expr_mode(self.settings.expr_mode);
        }

        section_title(ui, "Accent colour (A = wallpaper / system)", p);
        if let Some(i) = accent_swatches(ui, self.settings.accent, self.system_accent, p) {
            self.settings.accent = i;
        }

        if self.settings.key_order != default_key_order() {
            section_title(ui, "Button layout", p);
            let h = if cfg!(target_os = "android") { 36.0 } else { 28.0 };
            if small_btn(
                ui,
                Vec2::new(160.0, h),
                "Reset button positions",
                false,
                egui::Id::unique("rk"),
                p,
            ) {
                self.settings.key_order = default_key_order();
            }
        }
    }
}

impl eframe::App for CalculatorApp {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let dt = ui.input(|i| i.stable_dt).min(0.033);
        let screen = ui.max_rect();
        let focused = ui.input(|i| i.focused);

        if focused && !self.was_focused {
            if let Some(a) = refresh_android_accent().or_else(system_accent) {
                self.system_accent = a;
            }
            self.backdrop_applied = None;
        }
        if !focused && self.was_focused {
            trim_working_set();
        }
        self.was_focused = focused;

        if !self.startup_trim_done {
            if ui.input(|i| i.time) > 1.5 {
                trim_working_set();
                self.startup_trim_done = true;
            } else {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(1600));
            }
        } else if self.pending_trim {
            trim_working_set();
            self.pending_trim = false;
        }

        if cfg!(not(target_os = "android"))
            && self.top_applied != Some(self.settings.always_on_top)
        {
            let lvl = if self.settings.always_on_top {
                egui::viewport::WindowLevel::AlwaysOnTop
            } else {
                egui::viewport::WindowLevel::Normal
            };
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::WindowLevel(lvl));
            self.top_applied = Some(self.settings.always_on_top);
        }

        let dark = match self.settings.appearance {
            Appearance::System => ui.ctx().theme() == egui::Theme::Dark,
            Appearance::Light => false,
            Appearance::Dark => true,
        };
        self.apply_backdrop(frame, dark);
        if self.backdrop_applied != Some((self.settings.material, dark, self.settings.dark_style)) {
            ui.ctx().request_repaint();
        }
        let p = self.palette_for(dark);

        if self.copied_timer > 0.0 {
            self.copied_timer = (self.copied_timer - dt).max(0.0);
            if self.copied_timer > 0.0 {
                ui.ctx().request_repaint();
            }
        }

        // Global shortcuts (Ctrl+1..4 modes, Ctrl+H history, Ctrl+, settings)
        let mut shortcut_mode = None;
        let mut toggle_hist = false;
        let mut toggle_set = false;
        ui.input(|i| {
            let cmd = i.modifiers.ctrl || i.modifiers.command;
            if cmd {
                if i.key_pressed(egui::Key::Num1) {
                    shortcut_mode = Some(Mode::Standard);
                } else if i.key_pressed(egui::Key::Num2) {
                    shortcut_mode = Some(Mode::Scientific);
                } else if i.key_pressed(egui::Key::Num3) {
                    shortcut_mode = Some(Mode::Date);
                } else if i.key_pressed(egui::Key::Num4) {
                    shortcut_mode = Some(Mode::Convert);
                } else if i.key_pressed(egui::Key::H) {
                    toggle_hist = true;
                } else if i.key_pressed(egui::Key::Comma) {
                    toggle_set = true;
                }
            }
        });
        if let Some(m) = shortcut_mode {
            self.show_settings = false;
            self.drawer_open = false;
            self.switch_mode(m, screen.width());
        } else if toggle_set {
            self.drawer_open = false;
            self.show_settings = !self.show_settings;
        } else if toggle_hist && matches!(self.mode, Mode::Standard | Mode::Scientific) {
            if self.settings.history_pinned {
                self.settings.history_pinned = false;
                self.history_open = false;
            } else {
                self.history_open = !self.history_open;
            }
        }

        if self.show_settings {
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.show_settings = false;
            }
        } else if self.arrange_mode || self.drag.is_some() {
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.arrange_mode = false;
                self.drag = None;
            }
        } else if self.drawer_open {
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.drawer_open = false;
            }
        } else if self.history_open
            && !self.settings.history_pinned
            && ui.input(|i| i.key_pressed(egui::Key::Escape))
        {
            self.history_open = false;
        } else if matches!(self.mode, Mode::Standard | Mode::Scientific) {
            let (actions, copy_req) = self.calc.handle_keyboard(ui);
            let limit = if self.mode == Mode::Scientific {
                TOTAL_KEYS
            } else {
                STD_COUNT
            };
            for a in actions {
                for slot in 0..limit {
                    if ALL_KEYS[self.settings.key_order[slot]].action == a {
                        self.anims[slot].scale = Spring::at(0.86);
                        self.anims[slot].morph = Spring::at(1.0);
                    }
                }
            }
            if copy_req && self.calc.error.is_none() {
                ui.ctx().copy_text(self.calc.display.clone());
                self.copied_timer = 1.1;
            }
        }

        let perf_mode = self.settings.performance_mode;
        if self.calc.display != self.last_display {
            self.last_display.clone_from(&self.calc.display);
            if !perf_mode {
                let bounce_amt = if self.calc.error.is_some() { 14.0 } else { 8.0 };
                self.display_bounce = Spring::at(bounce_amt);
            }
        }
        if !perf_mode && self.display_bounce.step(0.0, dt, 400.0, 20.0) {
            ui.ctx().request_repaint();
        }
        self.animate_window_width(ui, screen.height(), dt);

        let show_history = matches!(self.mode, Mode::Standard | Mode::Scientific)
            && (self.history_open || self.settings.history_pinned);
        let hist_frac = if perf_mode {
            if show_history { 1.0 } else { 0.0 }
        } else {
            let hist_target = if show_history { 1.0 } else { 0.0 };
            if self.history_spring.step(hist_target, dt, 340.0, 22.0) {
                ui.ctx().request_repaint();
            }
            self.history_spring.value.clamp(0.0, 1.06)
        };

        let drawer_frac = if perf_mode {
            if self.drawer_open { 1.0 } else { 0.0 }
        } else {
            let drawer_target = if self.drawer_open { 1.0 } else { 0.0 };
            if self.drawer_spring.step(drawer_target, dt, 380.0, 26.0) {
                ui.ctx().request_repaint();
            }
            self.drawer_spring.value.clamp(0.0, 1.0)
        };

        let before = self.settings;
        let arranging = self.arrange_mode || ui.input(|i| i.modifiers.alt);
        let landscape = screen.width() > screen.height();
        let is_tablet = screen.width() >= 640.0;

        let margin = if cfg!(target_os = "android") {
            if landscape {
                egui::Margin { left: 24, right: 24, top: 22, bottom: 16 }
            } else {
                egui::Margin { left: 14, right: 14, top: 46, bottom: 24 }
            }
        } else {
            egui::Margin::same(12)
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.canvas).inner_margin(margin))
            .show(ui, |ui| {
                let avail = ui.available_rect_before_wrap();

                // Tablet landscape split-studio: left sidebar rail + main workspace
                if is_tablet && landscape && !self.show_settings {
                    let rail_w = (avail.width() * 0.32).clamp(240.0, 320.0);
                    let gap = 12.0;
                    let main_w = avail.width() - rail_w - gap;

                    ui.horizontal(|ui| {
                        ui.allocate_ui(Vec2::new(rail_w, avail.height()), |ui| {
                            show_tablet_rail(
                                ui,
                                &mut self.calc,
                                &mut self.mode,
                                &mut self.show_settings,
                                &mut self.pending_trim,
                                &p,
                            );
                        });

                        ui.add_space(gap);

                        ui.allocate_ui(Vec2::new(main_w, avail.height()), |ui| {
                            self.show_header(ui, &p);
                            ui.add_space(8.0);

                            if self.mode == Mode::Date {
                                egui::ScrollArea::vertical()
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        if let Some(t) =
                                            self.date_calc.show(ui, perf_mode, dt, &p)
                                        {
                                            ui.ctx().copy_text(t);
                                        }
                                    });
                            } else if self.mode == Mode::Convert {
                                egui::ScrollArea::vertical()
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        if let Some(t) =
                                            self.converter.show(ui, perf_mode, dt, &p)
                                        {
                                            ui.ctx().copy_text(t);
                                        }
                                    });
                            } else {
                                let disp_h = (ui.available_height() * 0.28).clamp(88.0, 150.0);
                                show_display(
                                    &mut self.calc,
                                    &mut self.settings,
                                    self.mode == Mode::Scientific,
                                    disp_h,
                                    self.display_bounce.value,
                                    &mut self.copied_timer,
                                    perf_mode,
                                    ui,
                                    &p,
                                );
                                ui.add_space(6.0);
                                show_keypad(
                                    &mut self.calc,
                                    self.mode == Mode::Scientific,
                                    &mut self.anims,
                                    &mut self.settings.key_order,
                                    &mut self.drag,
                                    arranging,
                                    dt,
                                    perf_mode,
                                    ui,
                                    &p,
                                );
                            }
                        });
                    });
                } else {
                    // Universal centered container (phones, portrait tablets, desktop standard)
                    let max_box_w = if landscape {
                        if self.mode == Mode::Scientific { 980.0 } else { 680.0 }
                    } else if self.mode == Mode::Scientific && !self.show_settings {
                        840.0
                    } else {
                        540.0
                    };

                    let content_w = avail.width().min(max_box_w);
                    let pad_x = ((avail.width() - content_w) * 0.5).max(0.0);
                    let content_rect = Rect::from_min_size(
                        Pos2::new(avail.left() + pad_x, avail.top()),
                        Vec2::new(content_w, avail.height()),
                    );

                    ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
                        self.show_header(ui, &p);
                        ui.add_space(8.0);

                        if self.show_settings {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| self.settings_page(ui, &p));
                        } else if self.mode == Mode::Date {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if let Some(txt) =
                                        self.date_calc.show(ui, perf_mode, dt, &p)
                                    {
                                        ui.ctx().copy_text(txt);
                                    }
                                });
                        } else if self.mode == Mode::Convert {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if let Some(txt) =
                                        self.converter.show(ui, perf_mode, dt, &p)
                                    {
                                        ui.ctx().copy_text(txt);
                                    }
                                });
                        } else {
                            if self.arrange_mode {
                                card(ui, p.accent, &p, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new("Drag any button to swap")
                                                    .size(12.0)
                                                    .color(p.text),
                                            )
                                            .selectable(false),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(Align::Center),
                                            |ui| {
                                                let bh = if cfg!(target_os = "android") {
                                                    32.0
                                                } else {
                                                    24.0
                                                };
                                                if small_btn(
                                                    ui,
                                                    Vec2::new(56.0, bh),
                                                    "Done",
                                                    true,
                                                    egui::Id::unique("adone"),
                                                    &p,
                                                ) {
                                                    self.arrange_mode = false;
                                                    self.drag = None;
                                                }
                                                if small_btn(
                                                    ui,
                                                    Vec2::new(56.0, bh),
                                                    "Reset",
                                                    false,
                                                    egui::Id::unique("arst"),
                                                    &p,
                                                ) {
                                                    self.settings.key_order = default_key_order();
                                                    for a in &mut self.anims {
                                                        a.scale = Spring::at(0.88);
                                                    }
                                                }
                                            },
                                        );
                                    });
                                });
                                ui.add_space(6.0);
                            }

                            let disp_ratio = if landscape { 0.28 } else { 0.22 };
                            let disp_h =
                                (ui.available_height() * disp_ratio).clamp(88.0, 168.0);
                            show_display(
                                &mut self.calc,
                                &mut self.settings,
                                self.mode == Mode::Scientific,
                                disp_h,
                                self.display_bounce.value,
                                &mut self.copied_timer,
                                perf_mode,
                                ui,
                                &p,
                            );
                            ui.add_space(6.0);

                            if hist_frac > 0.02 {
                                show_history_panel(
                                    &mut self.calc,
                                    &mut self.settings,
                                    &mut self.history_open,
                                    hist_frac,
                                    perf_mode,
                                    ui,
                                    &p,
                                );
                                ui.add_space(6.0 * hist_frac.min(1.0));
                            }

                            show_keypad(
                                &mut self.calc,
                                self.mode == Mode::Scientific,
                                &mut self.anims,
                                &mut self.settings.key_order,
                                &mut self.drag,
                                arranging,
                                dt,
                                perf_mode,
                                ui,
                                &p,
                            );
                        }
                    });
                }
            });

        // Sliding Command Navigation Drawer
        if drawer_frac > 0.02 {
            let mode_before = self.mode;
            show_navigation_drawer(
                ui,
                &mut self.mode,
                &mut self.drawer_open,
                &mut self.show_settings,
                &mut self.pending_trim,
                drawer_frac,
                &p,
            );
            if self.mode != mode_before {
                let chosen = self.mode;
                self.mode = mode_before;
                self.switch_mode(chosen, screen.width());
            }
        }

        if self.settings != before {
            save_settings(&self.settings);
            ui.ctx().request_repaint();
        }
    }
}

pub fn run_desktop() -> eframe::Result {
    let icon = Arc::new(make_app_icon(system_accent().unwrap_or(DEFAULT_ACCENT)));
    let options = eframe::NativeOptions {
        depth_buffer: 0,
        stencil_buffer: 0,
        multisampling: 0,
        dithering: false,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([STANDARD_WIDTH, WINDOW_HEIGHT])
            .with_min_inner_size([MIN_WIDTH, 496.0])
            .with_icon(icon)
            .with_transparent(true),
        ..Default::default()
    };
    eframe::run_native(
        "Calculator (Redesigned)",
        options,
        Box::new(|cc| {
            setup_context(&cc.egui_ctx);
            Ok(Box::new(CalculatorApp::default()))
        }),
    )
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    std::panic::set_hook(Box::new(|info| {
        log::error!("CRASH: {info}");
    }));
    let _ = ANDROID_APP.set(app.clone());
    let _ = set_soft_keyboard_hook(|show| {
        if let Some(app) = ANDROID_APP.get() {
            if show {
                app.show_soft_input(true);
            } else {
                app.hide_soft_input(true);
            }
        }
    });
    refresh_android_accent();
    if let Some(dir) = app.internal_data_path() {
        std::env::set_var("XDG_CONFIG_HOME", dir);
    }
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Calculator (Redesigned)",
        options,
        Box::new(|cc| {
            setup_context(&cc.egui_ctx);
            Ok(Box::new(CalculatorApp::default()))
        }),
    );
}
