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
        HeaderIcon::Arrange => for dx in [-3.2, 3.2] { for dy in [-3.2, 3.2] { painter.rect_filled(Rect::from_center_size(c + Vec2::new(dx, dy), Vec2::splat(4.0)), CornerRadius::same(1), fg); } },
        HeaderIcon::Menu => for dy in [-4.0, 0.0, 4.0] { painter.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, dy), Vec2::new(12.0, 1.8)), CornerRadius::same(1), fg); },
        HeaderIcon::History(h) => {
            painter.circle_stroke(c, 5.8, Stroke::new(1.5, fg));
            painter.line_segment([c + Vec2::new(0.0, -3.2), c], Stroke::new(1.5, fg));
            painter.line_segment([c, c + Vec2::new(2.5, 1.4)], Stroke::new(1.5, fg));
            if h && !active { painter.circle_filled(Pos2::new(rect.right() - 4.5, rect.top() + 4.5), 2.2, p.accent); }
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

pub fn show_display(calc: &mut Calculator, settings: &mut Settings, scientific: bool, disp_h: f32, bounce: f32, copied_timer: &mut f32, perf_mode: bool, ui: &mut egui::Ui, p: &Palette) {
    let (mut mode_clk, mut angle_clk, mut ans_clk, mut undo_clk, mut copy_clk) = (false, false, false, false, false);
    let mut tape_recall = None;
    let chip_h = if cfg!(target_os = "android") { 26.0 } else { 20.0 };

    let resp = egui::Frame::new().fill(p.card).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width()); ui.set_min_height(disp_h);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let chip = |ui: &mut egui::Ui, label: &str, w: f32, active: bool, id: &str| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(w, chip_h), egui::Sense::hover());
                    let res = ui.interact(r, egui::Id::unique(id), egui::Sense::click());
                    if res.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                    ui.painter().rect(r, CornerRadius::same(5), if active { p.accent } else if res.hovered() { p.function } else { p.card_alt }, Stroke::new(1.0, if active { p.accent } else { p.border }), StrokeKind::Inside);
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional(12.0), if active { p.on_accent } else if res.hovered() { p.text } else { p.text_muted });
                    res.clicked()
                };
                mode_clk = chip(ui, if settings.expr_mode { "BEDMAS" } else { "Chain" }, 56.0, false, "chip_mode");
                if scientific { angle_clk = chip(ui, if calc.angle == AngleMode::Deg { "DEG" } else { "RAD" }, 38.0, false, "chip_ang"); }
                if calc.last_answer.is_some() { ans_clk = chip(ui, "ANS", 36.0, false, "chip_ans"); }
                if calc.can_undo() { undo_clk = chip(ui, "Undo", 40.0, false, "chip_undo"); }
                if calc.error.is_none() { copy_clk = chip(ui, if *copied_timer > 0.0 { "Copied" } else { "Copy" }, 48.0, *copied_timer > 0.0, "chip_copy"); }
            });
            ui.add_space(2.0);
            if calc.error.is_none() && !calc.entries.is_empty() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for tape_idx in (0..calc.entries.len().min(2)).rev() {
                        if let Some(entry) = calc.entries.get(tape_idx) {
                            let resp = ui.add(egui::Label::new(RichText::new(format!("{} {}", entry.expr, entry.result)).size(11.0).color(p.text_muted.gamma_multiply(0.75))).truncate().selectable(false));
                            if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                            if resp.clicked() { tape_recall = Some(tape_idx); }
                        }
                    }
                });
            }
            ui.with_layout(egui::Layout::top_down(Align::Max), |ui| {
                let (line, col) = match calc.error { Some(m) => (m, p.error), None if calc.history.is_empty() => (" ", p.text_muted), None => (calc.history.as_str(), p.text_muted) };
                ui.add(egui::Label::new(RichText::new(line).size(14.0).color(col)).truncate().selectable(false));
                ui.add_space((1.0 + if perf_mode { 0.0 } else { bounce }).max(0.0));
                let size = ((ui.available_width() / (calc.display.chars().count().max(1) as f32 * 0.56)).clamp(24.0, (disp_h * 0.42).clamp(30.0, 52.0)) / 4.0).floor() * 4.0;
                ui.add(egui::Label::new(RichText::new(&calc.display).size(size.max(24.0)).color(if calc.error.is_some() { p.error } else { p.text })).wrap_mode(egui::TextWrapMode::Extend).selectable(false));
            });
        });
    if !perf_mode { bevel(ui.painter(), resp.response.rect, 10, p); }
    if let Some(idx) = tape_recall { calc.recall_history(idx); }
    else if mode_clk { settings.expr_mode = !settings.expr_mode; calc.set_expr_mode(settings.expr_mode); }
    else if angle_clk { calc.angle = if calc.angle == AngleMode::Deg { AngleMode::Rad } else { AngleMode::Deg }; }
    else if ans_clk { calc.perform(Action::Ans); }
    else if undo_clk { calc.undo(); }
    else if copy_clk && calc.error.is_none() { ui.ctx().copy_text(calc.display.clone()); *copied_timer = 1.1; }
}

pub fn show_history_panel(calc: &mut Calculator, settings: &mut Settings, history_open: &mut bool, frac: f32, perf_mode: bool, ui: &mut egui::Ui, p: &Palette) {
    let count = calc.entries.len().min(MAX_HISTORY);
    let row_h = if cfg!(target_os = "android") { 24.0 } else { 16.0 };
    let full_h = 18.0 + (if cfg!(target_os = "android") { 24.0 } else { 18.0 }) + row_h * 5.0;
    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), (full_h * if perf_mode { 1.0 } else { frac }).max(1.0)), egui::Layout::top_down(Align::LEFT), |ui| {
        ui.set_clip_rect(ui.max_rect());
        let resp = egui::Frame::new().fill(p.card_alt).stroke(Stroke::new(1.0, if settings.history_pinned { p.accent.gamma_multiply(0.8) } else { p.border })).corner_radius(CornerRadius::same(9)).inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(RichText::new(format!("History ({count}/{MAX_HISTORY})")).size(12.0).color(p.text_muted)).selectable(false));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if small_btn(ui, Vec2::new(if settings.history_pinned { 50.0 } else { 36.0 }, 18.0), if settings.history_pinned { "Pinned" } else { "Pin" }, settings.history_pinned, egui::Id::unique("hpin"), p) { settings.history_pinned = !settings.history_pinned; if settings.history_pinned { *history_open = true; } }
                        if count > 0 && small_btn(ui, Vec2::new(42.0, 18.0), "Clear", false, egui::Id::unique("hclr"), p) { calc.clear_history(); }
                    });
                });
                for idx in 0..MAX_HISTORY {
                    if let Some(entry) = calc.entries.get(idx) {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), egui::Sense::hover());
                        let row = ui.interact(r, egui::Id::unique(("hrow", idx)), egui::Sense::click());
                        if row.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); ui.painter().rect_filled(r, CornerRadius::same(4), p.function); }
                        let rr = ui.painter().text(Pos2::new(r.right() - 4.0, r.center().y), Align2::RIGHT_CENTER, &entry.result, FontId::proportional(12.0), p.text);
                        let clip = Rect::from_min_max(Pos2::new(r.left() + 4.0, r.top()), Pos2::new((rr.left() - 6.0).max(r.left() + 40.0), r.bottom()));
                        ui.painter().with_clip_rect(clip).text(Pos2::new(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, &entry.expr, FontId::proportional(12.0), p.text_muted);
                        if row.clicked() { calc.recall_history(idx); if !settings.history_pinned { *history_open = false; } }
                    }
                }
            });
        if !perf_mode { bevel(ui.painter(), resp.response.rect, 9, p); }
    });
}

pub fn show_keypad(calc: &mut Calculator, sci: bool, anims: &mut [KeyAnim], key_order: &mut [usize; TOTAL_KEYS], drag: &mut Option<DragState>, arr: bool, dt: f32, perf: bool, ui: &mut egui::Ui, p: &Palette) {
    let (area, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
    let gap = if cfg!(target_os = "android") { 6.0 } else { 5.0 };
    let (cw, ch); let mut rects = [Rect::NOTHING; TOTAL_KEYS];
    if sci && area.width() < 500.0 {
        let (sci_h, cw_sci, ch_sci) = ((area.height() * 0.35).max(88.0), ((area.width()-gap*4.0)/5.0).max(24.0), ((area.height()*0.35 - gap*2.0)/3.0).max(24.0));
        for j in 0..SCI_COUNT { let (c, r) = (j % 5, j / 5); rects[STD_COUNT + j] = Rect::from_min_size(Pos2::new(area.min.x + c as f32*(cw_sci+gap), area.min.y + r as f32*(ch_sci+gap)), Vec2::new(cw_sci, ch_sci)); }
        let std_y0 = area.min.y + sci_h + 8.0; cw = ((area.width() - gap * 3.0) / 4.0).max(24.0); ch = (((area.max.y - std_y0).max(120.0) - gap * 4.0) / 5.0).max(22.0);
        for (i, &g) in STD_SLOTS.iter().enumerate() { rects[i] = Rect::from_min_max(Pos2::new(area.min.x + g.col as f32*(cw+gap), std_y0 + g.row as f32*(ch+gap)), Pos2::new(area.min.x + (g.col+g.col_span-1) as f32*(cw+gap) + cw, std_y0 + (g.row+g.row_span-1) as f32*(ch+gap) + ch)); }
    } else {
        let (sec, cols) = (if sci { 12.0 } else { 0.0 }, if sci { SCI_COLS + STD_COLS } else { STD_COLS });
        cw = ((area.width() - gap * (cols as f32 - 1.0) - sec) / cols as f32).max(24.0);
        ch = ((area.height() - gap * (GRID_ROWS as f32 - 1.0)) / GRID_ROWS as f32).max(22.0);
        let x_of = |c: usize| c as f32 * (cw + gap) + if sci && c >= SCI_COLS { sec } else { 0.0 };
        for (i, &g) in STD_SLOTS.iter().enumerate() { rects[i] = Rect::from_min_max(area.min + Vec2::new(x_of(g.col + if sci {SCI_COLS} else {0}), g.row as f32 * (ch + gap)), area.min + Vec2::new(x_of(g.col + if sci {SCI_COLS} else {0} + g.col_span - 1) + cw, (g.row + g.row_span - 1) as f32 * (ch + gap) + ch)); }
        if sci { for (j, &g) in SCI_SLOTS.iter().enumerate() { rects[STD_COUNT + j] = Rect::from_min_max(area.min + Vec2::new(x_of(g.col), g.row as f32 * (ch + gap)), area.min + Vec2::new(x_of(g.col + g.col_span - 1) + cw, (g.row + g.row_span - 1) as f32 * (ch + gap) + ch)); } }
    }
    let (flg, fsm) = (((cw.min(ch) * 0.36).clamp(16.0, 32.0) / 4.0).floor() * 4.0, ((cw.min(ch) * 0.26).clamp(12.0, 20.0) / 4.0).floor() * 4.0);
    let (mut clicked, mut started, ptr) = (None, None, ui.input(|i| i.pointer.interact_pos()));
    let hover_slot = drag.and_then(|d| ptr.and_then(|pos| (0..if sci {TOTAL_KEYS} else {STD_COUNT}).find(|&s| s != d.src_slot && rects[s].contains(pos))));
    for slot in 0..if sci {TOTAL_KEYS} else {STD_COUNT} {
        let spec = &ALL_KEYS[key_order[slot]]; let (is_src, is_dst) = (drag.is_some_and(|d| d.src_slot == slot), hover_slot == Some(slot));
        let resp = ui.interact(rects[slot], egui::Id::unique(("ck", slot)), if arr { egui::Sense::click_and_drag() } else { egui::Sense::click() });
        if resp.hovered() { ui.ctx().set_cursor_icon(if arr { egui::CursorIcon::Grab } else { egui::CursorIcon::PointingHand }); }
        let (ht, st) = (if resp.hovered() { 1.0 } else { 0.0 }, if is_dst { 0.94 } else if resp.is_pointer_button_down_on() { 0.89 } else { 1.0 + 0.025 * anims[slot].hover });
        if perf { anims[slot].hover = ht; anims[slot].scale.value = st; }
        else { step_towards(&mut anims[slot].hover, ht, dt * 8.5); anims[slot].scale.step(st, dt, 560.0, 20.0); }
        if is_src { ui.painter().rect(rects[slot].shrink(2.0), CornerRadius::same(CORNER_RADIUS), p.card_alt, Stroke::new(1.2, p.accent.gamma_multiply(0.6)), StrokeKind::Inside); }
        else if anims[slot].scale.value > 0.04 { paint_key(ui.painter(), Rect::from_center_size(rects[slot].center(), rects[slot].size() * anims[slot].scale.value.clamp(0.0, 1.35)), spec, anims[slot].hover, resp.is_pointer_button_down_on(), matches!(spec.action, Action::Operator(op) if Some(op) == calc.op && calc.awaiting && calc.error.is_none()), is_dst, false, perf, flg, fsm, p); }
        if !arr && resp.clicked() { if !perf { anims[slot].scale.velocity += 2.0; } clicked = Some(spec.action); }
        if arr && resp.drag_started() { started = Some(DragState { src_slot: slot, offset: ptr.map_or(Vec2::ZERO, |pos| pos - rects[slot].center()) }); }
    }
    if let Some(d) = started { *drag = Some(d); ui.ctx().request_repaint(); }
    if let Some(d) = *drag {
        if ui.input(|i| i.pointer.any_down()) {
            if let Some(pos) = ptr {
                let lift = if cfg!(target_os = "android") { Vec2::new(0.0, -18.0) } else { Vec2::ZERO };
                paint_key(ui.painter(), Rect::from_center_size(pos - d.offset + lift, rects[d.src_slot].size() * 1.06), &ALL_KEYS[key_order[d.src_slot]], 1.0, false, false, true, true, perf, flg, fsm, p);
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing); ui.ctx().request_repaint();
            }
        } else {
            if let Some(dst) = hover_slot { key_order.swap(d.src_slot, dst); for idx in [d.src_slot, dst] { anims[idx] = KeyAnim::at(0.86); if !perf { anims[idx].scale.velocity = 2.4; } } }
            *drag = None; ui.ctx().request_repaint();
        }
    }
    if let Some(a) = clicked { calc.perform(a); }
}
