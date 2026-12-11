use crate::calc::*;
use crate::theme::*;
use eframe::egui::{self, Align, Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Stroke, StrokeKind, Vec2};

#[derive(Clone, Copy)] pub enum HeaderIcon { Menu, Arrange, History(bool), Pin }
#[derive(Clone, Copy)] pub struct DragState { pub src_slot: usize, pub offset: Vec2 }

pub fn icon_button(ui: &mut egui::Ui, rect: Rect, active: bool, kind: HeaderIcon, id: egui::Id, tip: &str, p: &Palette) -> bool {
    let resp = ui.interact(rect, id, egui::Sense::click());
    if resp.has_focus() { resp.surrender_focus(); }
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let painter = ui.painter();
    if active || resp.hovered() {
        painter.rect(rect, CornerRadius::same(CORNER_RADIUS), if active { p.accent } else { p.function }, Stroke::new(1.0, if active { p.accent } else { p.border }), StrokeKind::Inside);
    }
    let (fg, c) = (if active { p.on_accent } else { p.text }, rect.center());
    match kind {
        HeaderIcon::Arrange => for dx in [-3.2_f32, 3.2] {
            for dy in [-3.2_f32, 3.2] { painter.rect_filled(Rect::from_center_size(c + Vec2::new(dx, dy), Vec2::splat(4.0)), CornerRadius::same(1), fg); }
        },
        HeaderIcon::Menu => for dy in [-4.0_f32, 0.0, 4.0] {
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, dy), Vec2::new(12.0, 1.8)), CornerRadius::same(1), fg);
        },
        HeaderIcon::History(has_items) => {
            painter.circle_stroke(c, 5.8, Stroke::new(1.5, fg));
            painter.line_segment([c + Vec2::new(0.0, -3.2), c], Stroke::new(1.5, fg));
            painter.line_segment([c, c + Vec2::new(2.5, 1.4)], Stroke::new(1.5, fg));
            if has_items && !active { painter.circle_filled(Pos2::new(rect.right() - 4.5, rect.top() + 4.5), 2.2, p.accent); }
        }
        HeaderIcon::Pin => {
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, -3.5), Vec2::new(6.5, 2.2)), CornerRadius::same(1), fg);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, -0.5), Vec2::new(4.2, 4.0)), CornerRadius::same(1), fg);
            painter.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, 2.0), Vec2::new(9.0, 1.8)), CornerRadius::same(1), fg);
            painter.line_segment([c + Vec2::new(0.0, 2.5), c + Vec2::new(0.0, 6.2)], Stroke::new(1.6, fg));
        }
    }
    resp.on_hover_text(tip).clicked()
}

pub fn show_display(
    calc: &mut Calculator, settings: &mut Settings, bounce: f32, copied_timer: &mut f32, ui: &mut egui::Ui, p: &Palette,
) {
    let (mut mode_clk, mut ans_clk, mut undo_clk, mut copy_clk) = (false, false, false, false);
    let resp = egui::Frame::new()
        .fill(p.card).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(98.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let chip = |ui: &mut egui::Ui, label: &str, w: f32, active: bool, id: &str| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 18.0), egui::Sense::hover());
                    let res = ui.interact(r, egui::Id::unique(id), egui::Sense::click());
                    if res.has_focus() { res.surrender_focus(); }
                    if res.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                    let fill = if active { p.accent } else if res.hovered() { p.function } else { p.card_alt };
                    ui.painter().rect(r, CornerRadius::same(4), fill, Stroke::new(1.0, if active { p.accent } else { p.border }), StrokeKind::Inside);
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional(12.0), if active { p.on_accent } else if res.hovered() { p.text } else { p.text_muted });
                    res.clicked()
                };
                mode_clk = chip(ui, if settings.expr_mode { "BEDMAS" } else { "Chain" }, 54.0, false, "chip_mode");
                if calc.last_answer.is_some() { ans_clk = chip(ui, "ANS", 34.0, false, "chip_ans"); }
                if calc.can_undo() { undo_clk = chip(ui, "Undo", 38.0, false, "chip_undo"); }
                if calc.error.is_none() {
                    let copied = *copied_timer > 0.0;
                    copy_clk = chip(ui, if copied { "Copied" } else { "Copy" }, 46.0, copied, "chip_copy");
                }
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    let (line, col) = match calc.error {
                        Some(m) => (m, p.error),
                        None if calc.history.is_empty() => (" ", p.text_muted),
                        None => (calc.history.as_str(), p.text_muted),
                    };
                    ui.add(egui::Label::new(RichText::new(line).size(14.0).color(col)).truncate().selectable(false));
                });
            });
            ui.add_space((4.0 + bounce).max(0.0));
            ui.with_layout(egui::Layout::top_down(Align::Max), |ui| {
                let chars = calc.display.chars().count().max(1) as f32;
                let size = ((ui.available_width() / (chars * 0.58)).clamp(24.0, 40.0) / 4.0).floor() * 4.0;
                ui.add(egui::Label::new(RichText::new(&calc.display).size(size.max(24.0)).color(if calc.error.is_some() { p.error } else { p.text })).wrap_mode(egui::TextWrapMode::Extend).selectable(false));
            });
        });
    bevel(ui.painter(), resp.response.rect, 10, p);

    if mode_clk { settings.expr_mode = !settings.expr_mode; calc.set_expr_mode(settings.expr_mode); }
    else if ans_clk { calc.perform(Action::Ans); }
    else if undo_clk { calc.undo(); }
    else if copy_clk && calc.error.is_none() { ui.ctx().copy_text(calc.display.clone()); *copied_timer = 1.1; }
}

pub fn show_history_panel(
    calc: &mut Calculator, settings: &mut Settings, history_open: &mut bool, frac: f32, ui: &mut egui::Ui, p: &Palette,
) {
    const TITLES: [&str; 6] = ["History", "History (1/5)", "History (2/5)", "History (3/5)", "History (4/5)", "History (5/5)"];
    let (mut recall_idx, mut clear_clicked, mut toggle_pin) = (None, false, false);
    let count = calc.entries.len().min(MAX_HISTORY);
    let pinned = settings.history_pinned;

    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), (104.0 * frac).max(1.0)), egui::Layout::top_down(Align::LEFT), |ui| {
        ui.set_clip_rect(ui.max_rect());
        let resp = egui::Frame::new()
            .fill(p.card_alt).stroke(Stroke::new(1.0, if pinned { p.accent.gamma_multiply(0.8) } else { p.border }))
            .corner_radius(CornerRadius::same(9)).inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(90.0);
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(RichText::new(TITLES[count]).size(12.0).color(p.text_muted)).selectable(false));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if small_btn(ui, Vec2::new(if pinned { 48.0 } else { 34.0 }, 18.0), if pinned { "Pinned" } else { "Pin" }, pinned, egui::Id::unique("hpin"), p) { toggle_pin = true; }
                        if count > 0 && small_btn(ui, Vec2::new(40.0, 18.0), "Clear", false, egui::Id::unique("hclr"), p) { clear_clicked = true; }
                    });
                });
                ui.add_space(2.0);
                if count == 0 {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 66.0), egui::Sense::hover());
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, "No calculations yet", FontId::proportional(12.0), p.text_muted);
                } else {
                    for idx in 0..MAX_HISTORY {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), egui::Sense::hover());
                        let Some(entry) = calc.entries.get(idx) else { continue };
                        let row = ui.interact(r, egui::Id::unique(("hrow", idx)), egui::Sense::click());
                        if row.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); ui.painter().rect_filled(r, CornerRadius::same(4), p.function); }
                        let painter = ui.painter();
                        let rr = painter.text(Pos2::new(r.right() - 4.0, r.center().y), Align2::RIGHT_CENTER, &entry.result, FontId::proportional(12.0), p.text);
                        let clip = Rect::from_min_max(Pos2::new(r.left() + 4.0, r.top()), Pos2::new((rr.left() - 6.0).max(r.left() + 40.0), r.bottom()));
                        painter.with_clip_rect(clip).text(Pos2::new(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, &entry.expr, FontId::proportional(12.0), p.text_muted);
                        if row.clicked() { recall_idx = Some(idx); }
                    }
                }
            });
        bevel(ui.painter(), resp.response.rect, 9, p);
    });

    if toggle_pin { settings.history_pinned = !settings.history_pinned; if settings.history_pinned { *history_open = true; } }
    if clear_clicked { calc.clear_history(); }
    else if let Some(idx) = recall_idx { calc.recall_history(idx); if !settings.history_pinned { *history_open = false; } }
}

fn paint_key(
    painter: &egui::Painter, body: Rect, spec: &KeySpec, hover_t: f32,
    pressed: bool, active: bool, target: bool, floating: bool, p: &Palette,
) {
    let (base, text_color) = spec.kind.colors(p);
    let is_eq = matches!(spec.kind, KeyKind::Equals);
    let mut fill = base.lerp_to_gamma(if is_eq || !p.dark { Color32::BLACK } else { Color32::WHITE }, 0.085 * hover_t);
    if pressed { fill = fill.lerp_to_gamma(Color32::BLACK, if p.dark { 0.22 } else { 0.11 }); }
    let border = if floating || target || active { p.accent } else if is_eq { base.lerp_to_gamma(Color32::BLACK, 0.14) } else { p.border };

    if floating { painter.rect_filled(body.translate(Vec2::new(0.0, 5.0)).expand(2.0), CornerRadius::same(CORNER_RADIUS + 2), p.shadow); }
    let glow = if target { 0.42 } else if active { 0.30 } else { 0.16 * hover_t };
    if glow > 0.01 { painter.rect_filled(body.expand(2.5), CornerRadius::same(CORNER_RADIUS + 2), p.accent.gamma_multiply(glow)); }
    painter.rect(body, CornerRadius::same(CORNER_RADIUS), fill, Stroke::new(if floating || target || active { 1.5 } else { 1.0 }, border), StrokeKind::Inside);
    if !is_eq && !pressed { bevel(painter, body, CORNER_RADIUS, p); }
    painter.text(body.center(), Align2::CENTER_CENTER, spec.label, FontId::proportional(if spec.label.chars().count() > 1 { 16.0 } else { 20.0 }), text_color);
}

#[allow(clippy::too_many_arguments)]
pub fn show_keypad(
    calc: &mut Calculator, scientific: bool, anims: &mut [KeyAnim], key_order: &mut [usize; TOTAL_KEYS],
    drag: &mut Option<DragState>, arranging: bool, dt: f32, ui: &mut egui::Ui, p: &Palette,
) {
    let (gap, sec_gap, cols) = (5.0, if scientific { 12.0 } else { 0.0 }, if scientific { SCI_COLS + STD_COLS } else { STD_COLS });
    let (area, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
    let cw = ((area.width() - gap * (cols as f32 - 1.0) - sec_gap) / cols as f32).max(24.0);
    let ch = ((area.height() - gap * (GRID_ROWS as f32 - 1.0)) / GRID_ROWS as f32).max(34.0);
    let x_of = |col: usize| col as f32 * (cw + gap) + if scientific && col >= SCI_COLS { sec_gap } else { 0.0 };
    let srect = |g: SlotGeom, off: usize| {
        let c0 = g.col + off;
        Rect::from_min_max(area.min + Vec2::new(x_of(c0), g.row as f32 * (ch + gap)), area.min + Vec2::new(x_of(c0 + g.col_span - 1) + cw, (g.row + g.row_span - 1) as f32 * (ch + gap) + ch))
    };

    let active_slots = if scientific { TOTAL_KEYS } else { STD_COUNT };
    let mut rects = [Rect::NOTHING; TOTAL_KEYS];
    for (i, &g) in STD_SLOTS.iter().enumerate() { rects[i] = srect(g, if scientific { SCI_COLS } else { 0 }); }
    if scientific { for (j, &g) in SCI_SLOTS.iter().enumerate() { rects[STD_COUNT + j] = srect(g, 0); } }

    let ptr = ui.input(|i| i.pointer.interact_pos());
    let hover_slot = drag.and_then(|d| ptr.and_then(|pos| (0..active_slots).find(|&s| s != d.src_slot && rects[s].contains(pos))));
    let (mut clicked, mut started) = (None, None);

    for slot in 0..active_slots {
        let spec = &ALL_KEYS[key_order[slot]];
        let active = matches!(spec.action, Action::Operator(op) if Some(op) == calc.op && calc.awaiting && calc.error.is_none());
        let (is_src, is_dst) = (drag.is_some_and(|d| d.src_slot == slot), hover_slot == Some(slot));
        let resp = ui.interact(rects[slot], egui::Id::unique(("ck", slot)), if arranging { egui::Sense::click_and_drag() } else { egui::Sense::click() });
        if resp.has_focus() { resp.surrender_focus(); }
        let (hovered, pressed) = (resp.hovered(), resp.is_pointer_button_down_on());
        if hovered { ui.ctx().set_cursor_icon(if arranging { egui::CursorIcon::Grab } else { egui::CursorIcon::PointingHand }); }
        if step_towards(&mut anims[slot].hover, if hovered { 1.0 } else { 0.0 }, dt * 8.5) { ui.ctx().request_repaint(); }
        let target = if is_dst { 0.94 } else if pressed { 0.89 } else if arranging { 0.97 + 0.03 * anims[slot].hover } else { 1.0 + 0.025 * anims[slot].hover };
        if anims[slot].scale.step(target, dt, 520.0, 17.0) { ui.ctx().request_repaint(); }

        if is_src {
            ui.painter().rect(rects[slot].shrink(2.0), CornerRadius::same(CORNER_RADIUS), p.card_alt, Stroke::new(1.2, p.accent.gamma_multiply(0.6)), StrokeKind::Inside);
        } else if anims[slot].scale.value > 0.04 {
            let body = Rect::from_center_size(rects[slot].center(), rects[slot].size() * anims[slot].scale.value.clamp(0.0, 1.35));
            paint_key(ui.painter(), body, spec, anims[slot].hover, pressed, active, is_dst, false, p);
        }
        if !arranging && resp.clicked() { anims[slot].scale.velocity += 2.2; clicked = Some(spec.action); }
        if arranging && resp.drag_started() { started = Some(DragState { src_slot: slot, offset: ptr.map_or(Vec2::ZERO, |pos| pos - rects[slot].center()) }); }
    }

    if let Some(d) = started { *drag = Some(d); ui.ctx().request_repaint(); }
    if let Some(d) = *drag {
        if ui.input(|i| i.pointer.any_down()) {
            if let Some(pos) = ptr {
                let fr = Rect::from_center_size(pos - d.offset, rects[d.src_slot].size() * 1.06);
                paint_key(ui.painter(), fr, &ALL_KEYS[key_order[d.src_slot]], 1.0, false, false, true, true, p);
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                ui.ctx().request_repaint();
            }
        } else {
            if let Some(dst) = hover_slot {
                key_order.swap(d.src_slot, dst);
                for idx in [d.src_slot, dst] { anims[idx] = KeyAnim::at(0.84); anims[idx].scale.velocity = 2.4; }
            }
            *drag = None;
            ui.ctx().request_repaint();
        }
    }
    if let Some(a) = clicked { calc.perform(a); }
}