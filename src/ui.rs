use crate::calc::*;
use crate::theme::*;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Stroke, StrokeKind,
    Vec2,
};

#[derive(Clone, Copy)]
pub enum HeaderIcon {
    Menu,
    Arrange,
    History(bool),
    Pin,
    Keyboard,
}

#[derive(Clone, Copy)]
pub enum NavIcon {
    Standard,
    Scientific,
    Date,
    Convert,
    Settings,
}

#[derive(Clone, Copy)]
pub struct DragState {
    pub src_slot: usize,
    pub offset: Vec2,
}

pub fn icon_button(
    ui: &mut egui::Ui,
    rect: Rect,
    active: bool,
    kind: HeaderIcon,
    id: egui::Id,
    tip: &str,
    p: &Palette,
) -> bool {
    let resp = ui.interact(rect, id, egui::Sense::click());
    if resp.has_focus() {
        resp.surrender_focus();
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let painter = ui.painter();
    let rad = CornerRadius::same((rect.height() * 0.5).round().min(255.0) as u8);
    if active || resp.hovered() {
        let fill = if active { p.accent } else { p.function };
        painter.rect_filled(rect, rad, fill);
    }

    let fg = if active {
        p.on_accent
    } else if resp.hovered() {
        p.on_operator
    } else {
        p.text
    };
    let c = rect.center();
    match kind {
        HeaderIcon::Arrange => {
            for dx in [-3.2_f32, 3.2] {
                for dy in [-3.2_f32, 3.2] {
                    let sq = Rect::from_center_size(c + Vec2::new(dx, dy), Vec2::splat(4.0));
                    painter.rect_filled(sq, CornerRadius::same(1), fg);
                }
            }
        }
        HeaderIcon::Menu => {
            for dy in [-4.0_f32, 0.0, 4.0] {
                let line = Rect::from_center_size(c + Vec2::new(0.0, dy), Vec2::new(13.0, 1.8));
                painter.rect_filled(line, CornerRadius::same(1), fg);
            }
        }
        HeaderIcon::History(has_items) => {
            painter.circle_stroke(c, 5.8, Stroke::new(1.5, fg));
            painter.line_segment([c + Vec2::new(0.0, -3.2), c], Stroke::new(1.5, fg));
            painter.line_segment([c, c + Vec2::new(2.5, 1.4)], Stroke::new(1.5, fg));
            if has_items && !active {
                let dot = Pos2::new(rect.right() - 5.0, rect.top() + 5.0);
                painter.circle_filled(dot, 2.5, p.accent);
            }
        }
        HeaderIcon::Pin => {
            painter.rect_filled(
                Rect::from_center_size(c + Vec2::new(0.0, -3.5), Vec2::new(6.5, 2.2)),
                CornerRadius::same(1),
                fg,
            );
            painter.rect_filled(
                Rect::from_center_size(c + Vec2::new(0.0, -0.5), Vec2::new(4.2, 4.0)),
                CornerRadius::same(1),
                fg,
            );
            painter.rect_filled(
                Rect::from_center_size(c + Vec2::new(0.0, 2.0), Vec2::new(9.0, 1.8)),
                CornerRadius::same(1),
                fg,
            );
            painter.line_segment(
                [c + Vec2::new(0.0, 2.5), c + Vec2::new(0.0, 6.2)],
                Stroke::new(1.6, fg),
            );
        }
        HeaderIcon::Keyboard => {
            let r = Rect::from_center_size(c, Vec2::new(14.0, 9.5));
            painter.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.4, fg), StrokeKind::Inside);
            for dx in [-3.5_f32, 0.0, 3.5] {
                painter.circle_filled(c + Vec2::new(dx, -1.5), 0.9, fg);
            }
            painter.line_segment(
                [c + Vec2::new(-3.5, 2.0), c + Vec2::new(3.5, 2.0)],
                Stroke::new(1.4, fg),
            );
        }
    }

    resp.on_hover_text(tip).clicked()
}

pub fn draw_nav_icon(painter: &egui::Painter, c: Pos2, kind: NavIcon, fg: Color32) {
    let st = Stroke::new(1.6, fg);
    match kind {
        NavIcon::Standard => {
            painter.line_segment([c + Vec2::new(-5.5, -3.5), c + Vec2::new(-1.5, -3.5)], st);
            painter.line_segment([c + Vec2::new(-3.5, -5.5), c + Vec2::new(-3.5, -1.5)], st);
            painter.line_segment([c + Vec2::new(1.5, -3.5), c + Vec2::new(5.5, -3.5)], st);
            painter.line_segment([c + Vec2::new(-5.0, 2.0), c + Vec2::new(-2.0, 5.0)], st);
            painter.line_segment([c + Vec2::new(-2.0, 2.0), c + Vec2::new(-5.0, 5.0)], st);
            painter.line_segment([c + Vec2::new(1.5, 2.4), c + Vec2::new(5.5, 2.4)], st);
            painter.line_segment([c + Vec2::new(1.5, 4.8), c + Vec2::new(5.5, 4.8)], st);
        }
        NavIcon::Scientific => {
            let pts = [
                c + Vec2::new(-6.5, 1.5),
                c + Vec2::new(-4.0, -4.8),
                c + Vec2::new(-1.5, -4.8),
                c + Vec2::new(0.0, 0.0),
                c + Vec2::new(1.5, 4.8),
                c + Vec2::new(4.0, 4.8),
                c + Vec2::new(6.5, -1.5),
            ];
            for w in pts.windows(2) {
                painter.line_segment([w[0], w[1]], Stroke::new(1.7, fg));
            }
        }
        NavIcon::Date => {
            let box_r = Rect::from_center_size(c + Vec2::new(0.0, 0.8), Vec2::new(13.0, 11.5));
            painter.rect_stroke(box_r, CornerRadius::same(2), st, StrokeKind::Inside);
            painter.line_segment([c + Vec2::new(-5.5, -1.5), c + Vec2::new(5.5, -1.5)], st);
            painter.line_segment([c + Vec2::new(-3.2, -6.5), c + Vec2::new(-3.2, -4.2)], st);
            painter.line_segment([c + Vec2::new(3.2, -6.5), c + Vec2::new(3.2, -4.2)], st);
            for dx in [-2.5_f32, 2.5] {
                for dy in [1.5_f32, 4.0] {
                    painter.circle_filled(c + Vec2::new(dx, dy), 1.0, fg);
                }
            }
        }
        NavIcon::Convert => {
            painter.line_segment([c + Vec2::new(-5.5, -2.8), c + Vec2::new(5.5, -2.8)], st);
            painter.line_segment([c + Vec2::new(2.8, -5.2), c + Vec2::new(5.5, -2.8)], st);
            painter.line_segment([c + Vec2::new(2.8, -0.4), c + Vec2::new(5.5, -2.8)], st);
            painter.line_segment([c + Vec2::new(-5.5, 2.8), c + Vec2::new(5.5, 2.8)], st);
            painter.line_segment([c + Vec2::new(-2.8, 0.4), c + Vec2::new(-5.5, 2.8)], st);
            painter.line_segment([c + Vec2::new(-2.8, 5.2), c + Vec2::new(-5.5, 2.8)], st);
        }
        NavIcon::Settings => {
            painter.line_segment([c + Vec2::new(-6.0, -3.0), c + Vec2::new(6.0, -3.0)], st);
            painter.circle_filled(c + Vec2::new(-2.2, -3.0), 2.3, fg);
            painter.line_segment([c + Vec2::new(-6.0, 3.0), c + Vec2::new(6.0, 3.0)], st);
            painter.circle_filled(c + Vec2::new(2.2, 3.0), 2.3, fg);
        }
    }
}

pub fn show_navigation_drawer(
    ui: &mut egui::Ui,
    current_mode: &mut crate::Mode,
    drawer_open: &mut bool,
    show_settings: &mut bool,
    pending_trim: &mut bool,
    frac: f32,
    p: &Palette,
) {
    let screen = ui.max_rect();
    let drawer_w = (screen.width() * 0.72).clamp(248.0, 304.0);
    let t = frac.clamp(0.0, 1.0);

    let scrim_resp = ui.interact(screen, egui::Id::unique("nav_scrim"), egui::Sense::click());
    ui.painter().rect_filled(
        screen,
        CornerRadius::ZERO,
        Color32::from_black_alpha((130.0 * t).round() as u8),
    );
    if scrim_resp.clicked() {
        *drawer_open = false;
    }

    let x_start = screen.min.x - drawer_w * (1.0 - t);
    let drawer_rect = Rect::from_min_max(
        Pos2::new(x_start, screen.min.y),
        Pos2::new(x_start + drawer_w, screen.max.y),
    );
    let top_pad = if cfg!(target_os = "android") { 44.0 } else { 20.0 };

    ui.scope_builder(egui::UiBuilder::new().max_rect(drawer_rect), |ui| {
        ui.set_clip_rect(screen);
        let painter = ui.painter();
        painter.rect_filled(drawer_rect, CornerRadius::ZERO, p.card);
        painter.rect_stroke(
            drawer_rect,
            CornerRadius::ZERO,
            Stroke::new(1.0, p.border),
            StrokeKind::Inside,
        );

        ui.add_space(top_pad);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.add(
                egui::Label::new(
                    RichText::new("Calculator (Redesigned)")
                        .size(18.0)
                        .strong()
                        .color(p.text),
                )
                .selectable(false),
            );
        });
        ui.add_space(12.0);
        ui.painter().line_segment(
            [
                Pos2::new(drawer_rect.left() + 16.0, ui.cursor().top()),
                Pos2::new(drawer_rect.right() - 16.0, ui.cursor().top()),
            ],
            Stroke::new(1.0, p.border),
        );
        ui.add_space(8.0);

        let mut nav_item = |ui: &mut egui::Ui,
                            icon: NavIcon,
                            title: &str,
                            mode: Option<crate::Mode>,
                            is_settings: bool| {
            let active = if is_settings {
                *show_settings
            } else {
                !*show_settings && mode == Some(*current_mode)
            };
            let (r, _) = ui.allocate_exact_size(
                Vec2::new(drawer_rect.width() - 24.0, 46.0),
                egui::Sense::hover(),
            );
            let resp = ui.interact(r, egui::Id::unique(("nav", title)), egui::Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let painter = ui.painter();
            let pill = CornerRadius::same(23);
            if active {
                painter.rect_filled(r, pill, p.accent.gamma_multiply(0.25));
                painter.rect_filled(
                    Rect::from_min_size(r.min, Vec2::new(3.5, r.height())),
                    CornerRadius::same(2),
                    p.accent,
                );
            } else if resp.hovered() {
                painter.rect_filled(r, pill, p.function);
            }
            let fg = if active {
                p.accent
            } else if resp.hovered() {
                p.text
            } else {
                p.text_muted
            };

            draw_nav_icon(painter, Pos2::new(r.left() + 26.0, r.center().y), icon, fg);
            painter.text(
                Pos2::new(r.left() + 54.0, r.center().y),
                Align2::LEFT_CENTER,
                title,
                FontId::proportional(14.5),
                if active { p.text } else { fg },
            );
            if resp.clicked() {
                if is_settings {
                    *show_settings = true;
                } else if let Some(m) = mode {
                    *show_settings = false;
                    *current_mode = m;
                }
                *drawer_open = false;
                *pending_trim = true;
            }
            ui.add_space(4.0);
        };

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.add_space(4.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new("CALCULATORS").size(11.0).color(p.text_muted),
                            )
                            .selectable(false),
                        );
                        ui.add_space(4.0);
                        nav_item(
                            ui,
                            NavIcon::Standard,
                            "Standard",
                            Some(crate::Mode::Standard),
                            false,
                        );
                        nav_item(
                            ui,
                            NavIcon::Scientific,
                            "Scientific",
                            Some(crate::Mode::Scientific),
                            false,
                        );
                        ui.add_space(10.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new("CONVERTERS").size(11.0).color(p.text_muted),
                            )
                            .selectable(false),
                        );
                        ui.add_space(4.0);
                        nav_item(
                            ui,
                            NavIcon::Date,
                            "Date Calculation",
                            Some(crate::Mode::Date),
                            false,
                        );
                        nav_item(
                            ui,
                            NavIcon::Convert,
                            "Unit Converter",
                            Some(crate::Mode::Convert),
                            false,
                        );
                        ui.add_space(10.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new("SYSTEM").size(11.0).color(p.text_muted),
                            )
                            .selectable(false),
                        );
                        ui.add_space(4.0);
                        nav_item(ui, NavIcon::Settings, "Settings", None, true);
                        ui.add_space(24.0);
                    });
                });
            });
    });
}

pub fn show_tablet_rail(
    ui: &mut egui::Ui,
    calc: &mut Calculator,
    current_mode: &mut crate::Mode,
    show_settings: &mut bool,
    pending_trim: &mut bool,
    p: &Palette,
) {
    card(ui, Color32::TRANSPARENT, p, |ui| {
        ui.set_min_height(ui.available_height());
        ui.add(
            egui::Label::new(RichText::new("Workspace").size(12.0).color(p.text_muted))
                .selectable(false),
        );
        ui.add_space(8.0);

        let items = [
            (NavIcon::Standard, "Standard", Some(crate::Mode::Standard), false),
            (NavIcon::Scientific, "Scientific", Some(crate::Mode::Scientific), false),
            (NavIcon::Date, "Date Math", Some(crate::Mode::Date), false),
            (NavIcon::Convert, "Unit Converter", Some(crate::Mode::Convert), false),
            (NavIcon::Settings, "Settings", None, true),
        ];

        for (icon, label, mode, is_set) in items {
            let active = if is_set {
                *show_settings
            } else {
                !*show_settings && mode == Some(*current_mode)
            };
            let (r, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), egui::Sense::hover());
            let resp = ui.interact(r, egui::Id::unique(("rail", label)), egui::Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let painter = ui.painter();
            if active {
                painter.rect_filled(r, CornerRadius::same(10), p.operator);
            } else if resp.hovered() {
                painter.rect_filled(r, CornerRadius::same(10), p.number.gamma_multiply(0.7));
            }
            let fg = if active {
                p.on_operator
            } else if resp.hovered() {
                p.text
            } else {
                p.text_muted
            };
            draw_nav_icon(painter, Pos2::new(r.left() + 20.0, r.center().y), icon, fg);
            painter.text(
                Pos2::new(r.left() + 44.0, r.center().y),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(13.5),
                fg,
            );
            if resp.clicked() {
                if is_set {
                    *show_settings = true;
                } else if let Some(m) = mode {
                    *show_settings = false;
                    *current_mode = m;
                }
                *pending_trim = true;
            }
            ui.add_space(2.0);
        }

        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::Label::new(RichText::new("Live Tape").size(12.0).color(p.text_muted))
                    .selectable(false),
            );
            if !calc.entries.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if small_btn(
                        ui,
                        Vec2::new(46.0, 20.0),
                        "Clear",
                        false,
                        egui::Id::unique("rail_clr"),
                        p,
                    ) {
                        calc.clear_history();
                    }
                });
            }
        });
        ui.add_space(6.0);

        if calc.entries.is_empty() {
            ui.add(
                egui::Label::new(
                    RichText::new("Calculations appear here.\nTap any entry to recall.")
                        .size(12.0)
                        .color(p.text_muted.gamma_multiply(0.7)),
                )
                .selectable(false),
            );
        } else {
            let mut recall = None;
            for idx in 0..calc.entries.len().min(MAX_HISTORY) {
                let entry = &calc.entries[idx];
                let (r, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 42.0),
                    egui::Sense::hover(),
                );
                let resp = ui.interact(r, egui::Id::unique(("rtape", idx)), egui::Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let bg = if resp.hovered() { p.number } else { p.card_alt };
                ui.painter().rect_filled(r, CornerRadius::same(10), bg);
                ui.painter().text(
                    Pos2::new(r.right() - 8.0, r.top() + 11.0),
                    Align2::RIGHT_CENTER,
                    &entry.expr,
                    FontId::proportional(11.0),
                    p.text_muted,
                );
                ui.painter().text(
                    Pos2::new(r.right() - 8.0, r.bottom() - 12.0),
                    Align2::RIGHT_CENTER,
                    &entry.result,
                    FontId::proportional(15.0),
                    p.text,
                );
                if resp.clicked() {
                    recall = Some(idx);
                }
                ui.add_space(4.0);
            }
            if let Some(idx) = recall {
                calc.recall_history(idx);
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
pub fn show_display(
    calc: &mut Calculator,
    settings: &mut Settings,
    scientific: bool,
    disp_h: f32,
    bounce: f32,
    copied_timer: &mut f32,
    perf_mode: bool,
    ui: &mut egui::Ui,
    p: &Palette,
) {
    let mut mode_clk = false;
    let mut angle_clk = false;
    let mut ans_clk = false;
    let mut undo_clk = false;
    let mut tape_recall = None;
    let chip_h = if cfg!(target_os = "android") { 26.0 } else { 20.0 };

    let resp = egui::Frame::new()
        .fill(p.card)
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(disp_h);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let chip = |ui: &mut egui::Ui, label: &str, w: f32, active: bool, id: &str| {
                    let (r, _) =
                        ui.allocate_exact_size(Vec2::new(w, chip_h), egui::Sense::hover());
                    let res = ui.interact(r, egui::Id::unique(id), egui::Sense::click());
                    if res.has_focus() {
                        res.surrender_focus();
                    }
                    if res.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let fill = if active {
                        p.accent
                    } else if res.hovered() {
                        p.operator
                    } else {
                        p.card_alt
                    };
                    let text_col = if active {
                        p.on_accent
                    } else if res.hovered() {
                        p.on_operator
                    } else {
                        p.text_muted
                    };
                    ui.painter().rect_filled(
                        r,
                        CornerRadius::same((chip_h * 0.5) as u8),
                        fill,
                    );
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        label,
                        FontId::proportional(11.5),
                        text_col,
                    );
                    res.clicked()
                };

                let mode_lbl = if settings.expr_mode { "BEDMAS" } else { "Chain" };
                mode_clk = chip(ui, mode_lbl, 56.0, false, "chip_mode");
                if scientific {
                    let ang_lbl = if calc.angle == AngleMode::Deg { "DEG" } else { "RAD" };
                    angle_clk = chip(ui, ang_lbl, 38.0, false, "chip_ang");
                }
                if calc.last_answer.is_some() {
                    ans_clk = chip(ui, "ANS", 36.0, false, "chip_ans");
                }
                if calc.can_undo() {
                    undo_clk = chip(ui, "Undo", 40.0, false, "chip_undo");
                }
                if *copied_timer > 0.0 {
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        let (r, _) =
                            ui.allocate_exact_size(Vec2::new(56.0, chip_h), egui::Sense::hover());
                        ui.painter().rect_filled(
                            r,
                            CornerRadius::same((chip_h * 0.5) as u8),
                            p.accent,
                        );
                        ui.painter().text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            "Copied",
                            FontId::proportional(11.5),
                            p.on_accent,
                        );
                    });
                }
            });

            ui.add_space(2.0);

            if calc.error.is_none() && !calc.entries.is_empty() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let show_count = calc.entries.len().min(2);
                    for tape_idx in (0..show_count).rev() {
                        if let Some(entry) = calc.entries.get(tape_idx) {
                            let text = format!("{} {}", entry.expr, entry.result);
                            let resp = ui.add(
                                egui::Label::new(
                                    RichText::new(text)
                                        .size(11.0)
                                        .color(p.text_muted.gamma_multiply(0.75)),
                                )
                                .truncate()
                                .sense(egui::Sense::click())
                                .selectable(false),
                            );
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() {
                                tape_recall = Some(tape_idx);
                            }
                        }
                    }
                });
            }

            ui.with_layout(egui::Layout::top_down(Align::Max), |ui| {
                let (line, col) = match calc.error {
                    Some(m) => (m, p.error),
                    None if calc.history.is_empty() => (" ", p.text_muted),
                    None => (calc.history.as_str(), p.text_muted),
                };
                ui.add(
                    egui::Label::new(RichText::new(line).size(14.0).color(col))
                        .truncate()
                        .selectable(false),
                );
                let b_val = if perf_mode { 0.0 } else { bounce };
                ui.add_space((1.0 + b_val).max(0.0));
                let max_num = (disp_h * 0.44).clamp(32.0, 56.0);
                let chars = calc.display.chars().count().max(1) as f32;
                let size = ((ui.available_width() / (chars * 0.56)).clamp(24.0, max_num) / 4.0)
                    .floor()
                    * 4.0;
                let main_col = if calc.error.is_some() { p.error } else { p.text };
                let num_resp = ui.add(
                    egui::Label::new(
                        RichText::new(&calc.display)
                            .size(size.max(24.0))
                            .strong()
                            .color(main_col),
                    )
                    .wrap_mode(egui::TextWrapMode::Extend)
                    .sense(egui::Sense::click())
                    .selectable(false),
                );
                if calc.error.is_none() {
                    if num_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if num_resp.clicked() {
                        ui.ctx().copy_text(calc.display.clone());
                        *copied_timer = 1.1;
                    }
                }
            });
        });

    if !perf_mode {
        bevel(ui.painter(), resp.response.rect, 16, p);
    }

    if let Some(idx) = tape_recall {
        calc.recall_history(idx);
    } else if mode_clk {
        settings.expr_mode = !settings.expr_mode;
        calc.set_expr_mode(settings.expr_mode);
    } else if angle_clk {
        calc.angle = if calc.angle == AngleMode::Deg {
            AngleMode::Rad
        } else {
            AngleMode::Deg
        };
    } else if ans_clk {
        calc.perform(Action::Ans);
    } else if undo_clk {
        calc.undo();
    }
}

pub fn show_history_panel(
    calc: &mut Calculator,
    settings: &mut Settings,
    history_open: &mut bool,
    frac: f32,
    perf_mode: bool,
    ui: &mut egui::Ui,
    p: &Palette,
) {
    const TITLES: [&str; 6] = [
        "History",
        "History (1/5)",
        "History (2/5)",
        "History (3/5)",
        "History (4/5)",
        "History (5/5)",
    ];
    let mut recall_idx = None;
    let mut clear_clicked = false;
    let mut toggle_pin = false;
    let count = calc.entries.len().min(MAX_HISTORY);
    let pinned = settings.history_pinned;
    let row_h = if cfg!(target_os = "android") { 24.0 } else { 16.0 };
    let hdr_h = if cfg!(target_os = "android") { 24.0 } else { 18.0 };
    let full_h = 18.0 + hdr_h + row_h * 5.0;
    let render_frac = if perf_mode { 1.0 } else { frac };

    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), (full_h * render_frac).max(1.0)),
        egui::Layout::top_down(Align::LEFT),
        |ui| {
            ui.set_clip_rect(ui.max_rect());
            let stroke = if pinned {
                Stroke::new(1.5, p.accent)
            } else {
                Stroke::NONE
            };
            let resp = egui::Frame::new()
                .fill(p.card_alt)
                .stroke(stroke)
                .corner_radius(CornerRadius::same(14))
                .inner_margin(egui::Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(full_h - 14.0);
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(TITLES[count]).size(12.0).color(p.text_muted),
                            )
                            .selectable(false),
                        );
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            let pin_w = if pinned { 50.0 } else { 36.0 };
                            let pin_lbl = if pinned { "Pinned" } else { "Pin" };
                            if small_btn(
                                ui,
                                Vec2::new(pin_w, hdr_h),
                                pin_lbl,
                                pinned,
                                egui::Id::unique("hpin"),
                                p,
                            ) {
                                toggle_pin = true;
                            }
                            if count > 0
                                && small_btn(
                                    ui,
                                    Vec2::new(42.0, hdr_h),
                                    "Clear",
                                    false,
                                    egui::Id::unique("hclr"),
                                    p,
                                )
                            {
                                clear_clicked = true;
                            }
                        });
                    });
                    ui.add_space(2.0);
                    if count == 0 {
                        let (r, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), row_h * 4.5),
                            egui::Sense::hover(),
                        );
                        ui.painter().text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            "No calculations yet",
                            FontId::proportional(12.0),
                            p.text_muted,
                        );
                    } else {
                        for idx in 0..MAX_HISTORY {
                            let (r, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), row_h),
                                egui::Sense::hover(),
                            );
                            let Some(entry) = calc.entries.get(idx) else {
                                continue;
                            };
                            let row = ui.interact(
                                r,
                                egui::Id::unique(("hrow", idx)),
                                egui::Sense::click(),
                            );
                            if row.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                ui.painter()
                                    .rect_filled(r, CornerRadius::same(6), p.function);
                            }
                            let painter = ui.painter();
                            let rr = painter.text(
                                Pos2::new(r.right() - 4.0, r.center().y),
                                Align2::RIGHT_CENTER,
                                &entry.result,
                                FontId::proportional(12.0),
                                p.text,
                            );
                            let clip = Rect::from_min_max(
                                Pos2::new(r.left() + 4.0, r.top()),
                                Pos2::new((rr.left() - 6.0).max(r.left() + 40.0), r.bottom()),
                            );
                            painter.with_clip_rect(clip).text(
                                Pos2::new(r.left() + 4.0, r.center().y),
                                Align2::LEFT_CENTER,
                                &entry.expr,
                                FontId::proportional(12.0),
                                p.text_muted,
                            );
                            if row.clicked() {
                                recall_idx = Some(idx);
                            }
                        }
                    }
                });
            if !perf_mode {
                bevel(ui.painter(), resp.response.rect, 14, p);
            }
        },
    );

    if toggle_pin {
        settings.history_pinned = !settings.history_pinned;
        if settings.history_pinned {
            *history_open = true;
        }
    }
    if clear_clicked {
        calc.clear_history();
    } else if let Some(idx) = recall_idx {
        calc.recall_history(idx);
        if !settings.history_pinned {
            *history_open = false;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_key(
    painter: &egui::Painter,
    body: Rect,
    spec: &KeySpec,
    hover_t: f32,
    morph_t: f32,
    pressed: bool,
    active: bool,
    target: bool,
    floating: bool,
    perf_mode: bool,
    font_lg: f32,
    font_sm: f32,
    p: &Palette,
) {
    let (base, text_color) = spec.kind.colors(p);
    let is_eq = matches!(spec.kind, KeyKind::Equals);
    let is_pill_role = !matches!(spec.kind, KeyKind::Number) || is_eq;
    let hover_tint = if is_eq || !p.dark {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    let mut fill = base.lerp_to_gamma(hover_tint, 0.085 * hover_t);
    if pressed {
        let press_amt = if p.dark { 0.22 } else { 0.11 };
        fill = fill.lerp_to_gamma(Color32::BLACK, press_amt);
    }

    let border = if floating || target || active {
        p.accent
    } else {
        Color32::TRANSPARENT
    };

    let min_dim = body.width().min(body.height());
    // Google Calculator style: single-cell operators/functions are TRUE CIRCLES (width == height == min_dim)
    let is_single_circle = is_pill_role && spec.col_span == 1 && spec.row_span == 1;

    let draw_body = if is_single_circle {
        Rect::from_center_size(body.center(), Vec2::splat(min_dim))
    } else {
        body
    };

    let rad = if is_single_circle {
        CornerRadius::same((min_dim * 0.5).round() as u8) // Perfect circle
    } else {
        let rest_r = (min_dim * 0.28).clamp(10.0, 18.0);
        let active_r = (min_dim * 0.20).clamp(8.0, 13.0);
        let r_f = rest_r + (active_r - rest_r) * morph_t.clamp(0.0, 1.0);
        CornerRadius::same(r_f.round().clamp(4.0, 255.0) as u8)
    };

    if floating && !perf_mode {
        painter.rect_filled(
            draw_body.translate(Vec2::new(0.0, 4.0)).expand(2.0),
            rad,
            p.shadow,
        );
    }

    if !perf_mode || active || target {
        let glow = if target { 0.40 } else { 0.28 };
        if glow > 0.01 {
            painter.rect_filled(
                draw_body.expand(2.5),
                rad,
                p.accent.gamma_multiply(glow),
            );
        }
    }

    if floating || target || active {
        painter.rect(
            draw_body,
            rad,
            fill,
            Stroke::new(1.5, p.accent),
            StrokeKind::Inside,
        );
    } else {
        painter.rect_filled(draw_body, rad, fill);
    }

    if !pressed && !perf_mode {
        bevel(painter, draw_body, rad.nw, p);
    }

    let fs = if spec.label.chars().count() > 1 {
        font_sm
    } else {
        font_lg
    };
    painter.text(
        draw_body.center(),
        Align2::CENTER_CENTER,
        spec.label,
        FontId::proportional(fs),
        text_color,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn show_keypad(
    calc: &mut Calculator,
    scientific: bool,
    anims: &mut [KeyAnim],
    key_order: &mut [usize; TOTAL_KEYS],
    drag: &mut Option<DragState>,
    arranging: bool,
    dt: f32,
    perf_mode: bool,
    ui: &mut egui::Ui,
    p: &Palette,
) {
    let (area, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
    let gap = if cfg!(target_os = "android") { 6.0 } else { 5.0 };
    let stacked = scientific && area.width() < 500.0;
    let active_slots = if scientific { TOTAL_KEYS } else { STD_COUNT };
    let mut rects = [Rect::NOTHING; TOTAL_KEYS];
    let cw;
    let ch;

    if stacked {
        let sci_h = (area.height() * 0.35).max(88.0);
        let cw_sci = ((area.width() - gap * 4.0) / 5.0).max(24.0);
        let ch_sci = ((sci_h - gap * 2.0) / 3.0).max(24.0);
        for j in 0..SCI_COUNT {
            let (c, r) = (j % 5, j / 5);
            let x = area.min.x + c as f32 * (cw_sci + gap);
            let y = area.min.y + r as f32 * (ch_sci + gap);
            rects[STD_COUNT + j] =
                Rect::from_min_size(Pos2::new(x, y), Vec2::new(cw_sci, ch_sci));
        }

        let std_y0 = area.min.y + sci_h + 8.0;
        let std_h = (area.max.y - std_y0).max(120.0);
        cw = ((area.width() - gap * 3.0) / 4.0).max(24.0);
        ch = ((std_h - gap * 4.0) / 5.0).max(22.0);
        for (i, &g) in STD_SLOTS.iter().enumerate() {
            let x0 = area.min.x + g.col as f32 * (cw + gap);
            let y0 = std_y0 + g.row as f32 * (ch + gap);
            let x1 = area.min.x + (g.col + g.col_span - 1) as f32 * (cw + gap) + cw;
            let y1 = std_y0 + (g.row + g.row_span - 1) as f32 * (ch + gap) + ch;
            rects[i] = Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1));
        }
    } else {
        let sec_gap = if scientific { 12.0 } else { 0.0 };
        let cols = if scientific {
            SCI_COLS + STD_COLS
        } else {
            STD_COLS
        };
        cw = ((area.width() - gap * (cols as f32 - 1.0) - sec_gap) / cols as f32).max(24.0);
        ch = ((area.height() - gap * (GRID_ROWS as f32 - 1.0)) / GRID_ROWS as f32).max(22.0);

        let x_of = |col: usize| {
            let extra = if scientific && col >= SCI_COLS {
                sec_gap
            } else {
                0.0
            };
            col as f32 * (cw + gap) + extra
        };
        let srect = |g: SlotGeom, off: usize| {
            let c0 = g.col + off;
            let c1 = c0 + g.col_span - 1;
            let r1 = g.row + g.row_span - 1;
            Rect::from_min_max(
                area.min + Vec2::new(x_of(c0), g.row as f32 * (ch + gap)),
                area.min + Vec2::new(x_of(c1) + cw, r1 as f32 * (ch + gap) + ch),
            )
        };

        for (i, &g) in STD_SLOTS.iter().enumerate() {
            rects[i] = srect(g, if scientific { SCI_COLS } else { 0 });
        }
        if scientific {
            for (j, &g) in SCI_SLOTS.iter().enumerate() {
                rects[STD_COUNT + j] = srect(g, 0);
            }
        }
    }

    let dim = cw.min(ch);
    let font_lg = ((dim * 0.36).clamp(16.0, 32.0) / 4.0).floor() * 4.0;
    let font_sm = ((dim * 0.26).clamp(12.0, 20.0) / 4.0).floor() * 4.0;

    let ptr = ui.input(|i| i.pointer.interact_pos());
    let hover_slot = drag.and_then(|d| {
        ptr.and_then(|pos| {
            (0..active_slots).find(|&s| s != d.src_slot && rects[s].contains(pos))
        })
    });
    let mut clicked = None;
    let mut started = None;

    for slot in 0..active_slots {
        let spec = &ALL_KEYS[key_order[slot]];
        let active = matches!(
            spec.action,
            Action::Operator(op) if Some(op) == calc.op && calc.awaiting && calc.error.is_none()
        );
        let is_src = drag.is_some_and(|d| d.src_slot == slot);
        let is_dst = hover_slot == Some(slot);
        let sense = if arranging {
            egui::Sense::click_and_drag()
        } else {
            egui::Sense::click()
        };
        let resp = ui.interact(rects[slot], egui::Id::unique(("ck", slot)), sense);
        if resp.has_focus() {
            resp.surrender_focus();
        }
        let hovered = resp.hovered();
        let pressed = resp.is_pointer_button_down_on();
        if hovered {
            let icon = if arranging {
                egui::CursorIcon::Grab
            } else {
                egui::CursorIcon::PointingHand
            };
            ui.ctx().set_cursor_icon(icon);
        }

        let hover_target = if hovered { 1.0 } else { 0.0 };
        let morph_target = if pressed || active {
            1.0
        } else if hovered {
            0.35
        } else {
            0.0
        };
        let scale_target = if is_dst {
            0.94
        } else if pressed {
            0.89
        } else if arranging {
            0.97 + 0.03 * anims[slot].hover
        } else {
            1.0 + 0.025 * anims[slot].hover
        };

        if perf_mode {
            anims[slot].hover = hover_target;
            anims[slot].morph.value = morph_target;
            anims[slot].scale.value = scale_target;
        } else {
            if step_towards(&mut anims[slot].hover, hover_target, dt * 8.5) {
                ui.ctx().request_repaint();
            }
            if anims[slot].morph.step(morph_target, dt, 480.0, 22.0) {
                ui.ctx().request_repaint();
            }
            if anims[slot].scale.step(scale_target, dt, 560.0, 20.0) {
                ui.ctx().request_repaint();
            }
        }

        if is_src {
            ui.painter().rect(
                rects[slot].shrink(2.0),
                CornerRadius::same(CORNER_RADIUS),
                p.card_alt,
                Stroke::new(1.2, p.accent.gamma_multiply(0.6)),
                StrokeKind::Inside,
            );
        } else if anims[slot].scale.value > 0.04 {
            let scale = anims[slot].scale.value.clamp(0.0, 1.35);
            let body = Rect::from_center_size(rects[slot].center(), rects[slot].size() * scale);
            paint_key(
                ui.painter(),
                body,
                spec,
                anims[slot].hover,
                anims[slot].morph.value,
                pressed,
                active,
                is_dst,
                false,
                perf_mode,
                font_lg,
                font_sm,
                p,
            );
        }

        if !arranging && resp.clicked() {
            if !perf_mode {
                anims[slot].scale.velocity += 2.0;
                anims[slot].morph.velocity += 3.5;
            }
            clicked = Some(spec.action);
        }
        if arranging && resp.drag_started() {
            let offset = ptr.map_or(Vec2::ZERO, |pos| pos - rects[slot].center());
            started = Some(DragState {
                src_slot: slot,
                offset,
            });
        }
    }

    if let Some(d) = started {
        *drag = Some(d);
        ui.ctx().request_repaint();
    }
    if let Some(d) = *drag {
        if ui.input(|i| i.pointer.any_down()) {
            if let Some(pos) = ptr {
                let lift = if cfg!(target_os = "android") {
                    Vec2::new(0.0, -18.0)
                } else {
                    Vec2::ZERO
                };
                let fr = Rect::from_center_size(
                    pos - d.offset + lift,
                    rects[d.src_slot].size() * 1.06,
                );
                paint_key(
                    ui.painter(),
                    fr,
                    &ALL_KEYS[key_order[d.src_slot]],
                    1.0,
                    0.8,
                    false,
                    false,
                    true,
                    true,
                    perf_mode,
                    font_lg,
                    font_sm,
                    p,
                );
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                ui.ctx().request_repaint();
            }
        } else {
            if let Some(dst) = hover_slot {
                key_order.swap(d.src_slot, dst);
                for idx in [d.src_slot, dst] {
                    anims[idx] = KeyAnim::at(0.86);
                    if !perf_mode {
                        anims[idx].scale.velocity = 2.4;
                    }
                }
            }
            *drag = None;
            ui.ctx().request_repaint();
        }
    }
    if let Some(a) = clicked {
        calc.perform(a);
    }
}
