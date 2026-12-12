use crate::theme::{card, request_soft_keyboard, segmented_bar, small_btn, Palette, Spring};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, RichText, Stroke, StrokeKind, Vec2,
};

const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTHS_FULL: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const WEEKDAYS_FULL: [&str; 7] = [
    "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct SimpleDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

impl SimpleDate {
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        let year = year.clamp(1, 9999);
        let month = month.clamp(1, 12);
        Self {
            year,
            month,
            day: day.clamp(1, days_in_month(year, month)),
        }
    }

    pub fn parse_ymd(s: &str) -> Option<Self> {
        let mut parts = s.trim().split(['-', '/', '.']);
        let y: i32 = parts.next()?.trim().parse().ok()?;
        let m: u32 = parts.next()?.trim().parse().ok()?;
        let d: u32 = parts.next()?.trim().parse().ok()?;
        if parts.next().is_some() || !(1..=9999).contains(&y) || !(1..=12).contains(&m) {
            return None;
        }
        Some(Self::new(y, m, d))
    }

    pub fn today() -> Self {
        #[cfg(windows)]
        {
            #[repr(C)]
            struct SysTime {
                y: u16,
                m: u16,
                _dow: u16,
                d: u16,
                _r: [u16; 4],
            }
            #[link(name = "kernel32")]
            extern "system" {
                fn GetLocalTime(st: *mut SysTime);
            }
            let mut st = std::mem::MaybeUninit::<SysTime>::uninit();
            unsafe {
                GetLocalTime(st.as_mut_ptr());
                let st = st.assume_init();
                return Self::new(st.y as i32, st.m as u32, st.d as u32);
            }
        }
        #[cfg(all(unix, not(windows)))]
        {
            use std::ffi::{c_int, c_long};
            #[repr(C)]
            struct Tm {
                tm_sec: c_int,
                tm_min: c_int,
                tm_hour: c_int,
                tm_mday: c_int,
                tm_mon: c_int,
                tm_year: c_int,
                tm_wday: c_int,
                tm_yday: c_int,
                tm_isdst: c_int,
                tm_gmtoff: c_long,
                tm_zone: *const u8,
            }
            extern "C" {
                fn time(t: *mut c_long) -> c_long;
                fn localtime_r(timep: *const c_long, result: *mut Tm) -> *mut Tm;
            }
            unsafe {
                let t = time(std::ptr::null_mut());
                let mut tm = std::mem::MaybeUninit::<Tm>::uninit();
                if !localtime_r(&t, tm.as_mut_ptr()).is_null() {
                    let tm = tm.assume_init();
                    return Self::new(
                        tm.tm_year + 1900,
                        (tm.tm_mon + 1) as u32,
                        tm.tm_mday as u32,
                    );
                }
            }
        }
        #[allow(unreachable_code)]
        {
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            Self::from_days(secs.div_euclid(86_400))
        }
    }

    pub fn to_days(self) -> i64 {
        let y = self.year as i64 - i64::from(self.month <= 2);
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let m = self.month as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.day as i64 - 1;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
    }

    pub fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        Self::new((yoe + era * 400 + i64::from(m <= 2)) as i32, m as u32, d as u32)
    }

    pub fn weekday(self) -> u32 {
        (self.to_days() + 4).rem_euclid(7) as u32
    }

    pub fn format_short(self) -> String {
        format!(
            "{}, {} {}, {}",
            WEEKDAYS[self.weekday() as usize],
            MONTHS_SHORT[(self.month - 1) as usize],
            self.day,
            self.year
        )
    }

    pub fn format_full(self) -> String {
        format!(
            "{}, {} {}, {}",
            WEEKDAYS_FULL[self.weekday() as usize],
            MONTHS_FULL[(self.month - 1) as usize],
            self.day,
            self.year
        )
    }

    pub fn add_months(self, delta: i32) -> Self {
        let t = self.year * 12 + (self.month as i32 - 1) + delta;
        Self::new(
            t.div_euclid(12).clamp(1, 9999),
            (t.rem_euclid(12) + 1) as u32,
            self.day,
        )
    }

    pub fn add_ymd(self, years: i32, months: i32, days: i64, sub: bool) -> Self {
        let sign = if sub { -1 } else { 1 };
        Self::from_days(self.add_months((years * 12 + months) * sign).to_days() + days * sign as i64)
    }

    pub fn diff_ymd(self, other: Self) -> (i32, i32, i64) {
        let (start, end) = if self <= other { (self, other) } else { (other, self) };
        let mut years = end.year - start.year;
        if years > 0 && start.add_months(years * 12) > end {
            years -= 1;
        }
        let after_y = start.add_months(years * 12);
        let mut months =
            (end.year - after_y.year) * 12 + (end.month as i32 - after_y.month as i32);
        if months > 0 && start.add_months(years * 12 + months) > end {
            months -= 1;
        }
        (
            years,
            months,
            end.to_days() - start.add_months(years * 12 + months).to_days(),
        )
    }

    pub fn weekdays_between(self, other: Self) -> i64 {
        let (start, end) = if self <= other { (self, other) } else { (other, self) };
        let total = end.to_days() - start.to_days();
        let (mut count, wd0) = ((total / 7) * 5, start.weekday());
        for off in 1..=(total % 7) {
            let wd = (wd0 + off as u32) % 7;
            if wd != 0 && wd != 6 {
                count += 1;
            }
        }
        count
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    From,
    To,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct CacheKey {
    from: SimpleDate,
    to: SimpleDate,
    subtract: bool,
    years: i32,
    months: i32,
    days: i32,
}

struct DateCache {
    key: CacheKey,
    from_short: String,
    to_short: String,
    diff_headline: String,
    diff_subline: String,
    diff_copy: String,
    add_result: String,
}

impl DateCache {
    fn build(k: CacheKey) -> Self {
        let total = (k.to.to_days() - k.from.to_days()).abs();
        let (y, m, d) = k.from.diff_ymd(k.to);
        let wds = k.from.weekdays_between(k.to);
        let mut parts = Vec::new();
        if y > 0 {
            parts.push(format!("{y} {}", if y == 1 { "year" } else { "years" }));
        }
        if m > 0 {
            parts.push(format!("{m} {}", if m == 1 { "month" } else { "months" }));
        }
        if d > 0 || parts.is_empty() {
            parts.push(format!("{d} {}", if d == 1 { "day" } else { "days" }));
        }
        let diff_headline = if total == 0 {
            "Same dates".into()
        } else {
            parts.join(", ")
        };
        let diff_subline = format!(
            "{total} {}  •  {}w {}d  •  {wds} weekdays",
            if total == 1 { "day" } else { "days" },
            total / 7,
            total % 7
        );
        Self {
            key: k,
            from_short: k.from.format_short(),
            to_short: k.to.format_short(),
            diff_copy: format!("{diff_headline} ({total} days)"),
            diff_headline,
            diff_subline,
            add_result: k
                .from
                .add_ymd(k.years, k.months, k.days as i64, k.subtract)
                .format_full(),
        }
    }
}

pub struct DateCalculator {
    add_mode: bool,
    from: SimpleDate,
    to: SimpleDate,
    active_date: Target,
    active_field: usize,
    subtract: bool,
    years: i32,
    months: i32,
    days: i32,
    open_cal: Option<Target>,
    last_cal: Target,
    cal_spring: Spring,
    view_year: i32,
    view_month: u32,
    cache: DateCache,
}

impl Default for DateCalculator {
    fn default() -> Self {
        let t = SimpleDate::today();
        let k = CacheKey {
            from: t,
            to: t,
            subtract: false,
            years: 0,
            months: 0,
            days: 0,
        };
        Self {
            add_mode: false,
            from: t,
            to: t,
            active_date: Target::From,
            active_field: 2,
            subtract: false,
            years: 0,
            months: 0,
            days: 0,
            open_cal: None,
            last_cal: Target::From,
            cal_spring: Spring::at(0.0),
            view_year: t.year,
            view_month: t.month,
            cache: DateCache::build(k),
        }
    }
}

impl DateCalculator {
    fn date_mut(&mut self, t: Target) -> &mut SimpleDate {
        if t == Target::From {
            &mut self.from
        } else {
            &mut self.to
        }
    }

    fn sync_cache(&mut self) {
        let k = CacheKey {
            from: self.from,
            to: self.to,
            subtract: self.subtract,
            years: self.years,
            months: self.months,
            days: self.days,
        };
        if self.cache.key != k {
            self.cache = DateCache::build(k);
        }
    }

    fn active_stepper_mut(&mut self) -> &mut i32 {
        match self.active_field {
            0 => &mut self.years,
            1 => &mut self.months,
            _ => &mut self.days,
        }
    }

    fn handle_keyboard(&mut self, ui: &egui::Ui) -> bool {
        let mut copy_req = false;
        ui.input(|input| {
            let mod_held =
                input.modifiers.ctrl || input.modifiers.command || input.modifiers.alt;
            for ev in &input.events {
                match ev {
                    egui::Event::Copy => copy_req = true,
                    egui::Event::Paste(text) => {
                        if let Some(d) = SimpleDate::parse_ymd(text) {
                            *self.date_mut(self.active_date) = d;
                        }
                    }
                    egui::Event::Text(t) | egui::Event::Ime(egui::Ime::Commit(t)) if !mod_held => {
                        for ch in t.chars() {
                            match ch {
                                '0'..='9' if self.add_mode => {
                                    let digit = ch as i32 - '0' as i32;
                                    let f = self.active_stepper_mut();
                                    *f = (*f * 10 + digit).min(9999);
                                }
                                '+' if self.add_mode => self.subtract = false,
                                '-' if self.add_mode => self.subtract = true,
                                '+' => {
                                    let cur = *self.date_mut(self.active_date);
                                    *self.date_mut(self.active_date) =
                                        SimpleDate::from_days(cur.to_days() + 1);
                                }
                                '-' => {
                                    let cur = *self.date_mut(self.active_date);
                                    *self.date_mut(self.active_date) =
                                        SimpleDate::from_days(cur.to_days() - 1);
                                }
                                't' | 'T' => {
                                    *self.date_mut(self.active_date) = SimpleDate::today();
                                }
                                's' | 'S' if !self.add_mode => {
                                    std::mem::swap(&mut self.from, &mut self.to);
                                }
                                'r' | 'R' if self.add_mode => {
                                    self.years = 0;
                                    self.months = 0;
                                    self.days = 0;
                                }
                                _ => {}
                            }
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
                            egui::Key::Tab => {
                                if self.add_mode {
                                    self.active_field = (self.active_field + 1) % 3;
                                } else {
                                    self.active_date = if self.active_date == Target::From {
                                        Target::To
                                    } else {
                                        Target::From
                                    };
                                }
                            }
                            egui::Key::ArrowUp => {
                                if self.add_mode {
                                    let f = self.active_stepper_mut();
                                    *f = (*f + 1).min(9999);
                                } else {
                                    let cur = *self.date_mut(self.active_date);
                                    *self.date_mut(self.active_date) = if modifiers.shift {
                                        cur.add_months(12)
                                    } else {
                                        SimpleDate::from_days(cur.to_days() + 1)
                                    };
                                }
                            }
                            egui::Key::ArrowDown => {
                                if self.add_mode {
                                    let f = self.active_stepper_mut();
                                    *f = (*f - 1).max(0);
                                } else {
                                    let cur = *self.date_mut(self.active_date);
                                    *self.date_mut(self.active_date) = if modifiers.shift {
                                        cur.add_months(-12)
                                    } else {
                                        SimpleDate::from_days(cur.to_days() - 1)
                                    };
                                }
                            }
                            egui::Key::ArrowRight if !self.add_mode => {
                                let cur = *self.date_mut(self.active_date);
                                *self.date_mut(self.active_date) = cur.add_months(1);
                            }
                            egui::Key::ArrowLeft if !self.add_mode => {
                                let cur = *self.date_mut(self.active_date);
                                *self.date_mut(self.active_date) = cur.add_months(-1);
                            }
                            egui::Key::Backspace if self.add_mode => {
                                let f = self.active_stepper_mut();
                                *f /= 10;
                            }
                            egui::Key::Delete | egui::Key::Escape if self.add_mode => {
                                *self.active_stepper_mut() = 0;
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

    fn show_date_card(&mut self, ui: &mut egui::Ui, label: &str, t: Target, p: &Palette) {
        let date = *self.date_mut(t);
        let formatted = if t == Target::From {
            &self.cache.from_short
        } else {
            &self.cache.to_short
        };
        let is_open = self.open_cal == Some(t);
        let is_active = self.active_date == t && !self.add_mode;
        let salt = if t == Target::From { "df" } else { "dt" };
        let btn_h = if cfg!(target_os = "android") { 32.0 } else { 26.0 };
        let mut next = None;
        let ring = if is_open || is_active {
            p.accent
        } else {
            Color32::TRANSPARENT
        };

        card(ui, ring, p, |ui| {
            ui.horizontal(|ui| {
                let left_resp = ui.vertical(|ui| {
                    ui.add(
                        egui::Label::new(RichText::new(label).size(12.0).color(p.text_muted))
                            .selectable(false),
                    );
                    ui.add(
                        egui::Label::new(RichText::new(formatted).size(16.0).color(p.text))
                            .selectable(false),
                    );
                });
                if ui
                    .interact(
                        left_resp.response.rect,
                        egui::Id::unique((salt, "sel")),
                        egui::Sense::click(),
                    )
                    .clicked()
                {
                    self.active_date = t;
                }

                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if small_btn(
                        ui,
                        Vec2::new(52.0, btn_h),
                        if is_open { "Close" } else { "Pick" },
                        is_open,
                        egui::Id::unique((salt, 0)),
                        p,
                    ) {
                        self.active_date = t;
                        if is_open {
                            self.open_cal = None;
                        } else {
                            self.open_cal = Some(t);
                            self.last_cal = t;
                            self.view_year = date.year;
                            self.view_month = date.month;
                        }
                    }
                    if small_btn(
                        ui,
                        Vec2::new(46.0, btn_h),
                        "Today",
                        false,
                        egui::Id::unique((salt, 1)),
                        p,
                    ) {
                        self.active_date = t;
                        let today = SimpleDate::today();
                        next = Some(today);
                        if is_open {
                            self.view_year = today.year;
                            self.view_month = today.month;
                        }
                    }
                    if small_btn(
                        ui,
                        Vec2::new(btn_h, btn_h),
                        "+",
                        false,
                        egui::Id::unique((salt, 2)),
                        p,
                    ) {
                        self.active_date = t;
                        next = Some(SimpleDate::from_days(date.to_days() + 1));
                    }
                    if small_btn(
                        ui,
                        Vec2::new(btn_h, btn_h),
                        "−",
                        false,
                        egui::Id::unique((salt, 3)),
                        p,
                    ) {
                        self.active_date = t;
                        next = Some(SimpleDate::from_days(date.to_days() - 1));
                    }
                });
            });
        });
        if let Some(d) = next {
            *self.date_mut(t) = d;
        }
    }

    fn show_calendar(&mut self, ui: &mut egui::Ui, t: Target, frac: f32, p: &Palette) {
        let (selected, today) = (*self.date_mut(t), SimpleDate::today());
        let cell_h = if cfg!(target_os = "android") { 30.0 } else { 22.0 };
        let nav_h = if cfg!(target_os = "android") { 28.0 } else { 24.0 };
        let first = SimpleDate::new(self.view_year, self.view_month, 1).weekday();
        let total = days_in_month(self.view_year, self.view_month);
        let rows = (first + total).div_ceil(7).clamp(4, 6);
        let full_h = 68.0 + nav_h + rows as f32 * (cell_h + 2.0);

        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), (full_h * frac).max(1.0)),
            egui::Layout::top_down(Align::LEFT),
            |ui| {
                ui.set_clip_rect(ui.max_rect());
                card(ui, p.accent, p, |ui| {
                    ui.horizontal(|ui| {
                        let mut shift = 0;
                        if small_btn(
                            ui,
                            Vec2::new(28.0, nav_h),
                            "«",
                            false,
                            egui::Id::unique("cy-"),
                            p,
                        ) {
                            shift = -12;
                        }
                        if small_btn(
                            ui,
                            Vec2::new(26.0, nav_h),
                            "‹",
                            false,
                            egui::Id::unique("cm-"),
                            p,
                        ) {
                            shift = -1;
                        }
                        let title = format!(
                            "{} {}",
                            MONTHS_FULL[(self.view_month - 1) as usize],
                            self.view_year
                        );
                        let w = (ui.available_width() - 68.0).max(80.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(w, nav_h),
                            egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(title).size(14.0).color(p.text),
                                    )
                                    .selectable(false),
                                );
                            },
                        );
                        if small_btn(
                            ui,
                            Vec2::new(26.0, nav_h),
                            "›",
                            false,
                            egui::Id::unique("cm+"),
                            p,
                        ) {
                            shift = 1;
                        }
                        if small_btn(
                            ui,
                            Vec2::new(28.0, nav_h),
                            "»",
                            false,
                            egui::Id::unique("cy+"),
                            p,
                        ) {
                            shift = 12;
                        }
                        if shift != 0 {
                            let d = SimpleDate::new(self.view_year, self.view_month, 1)
                                .add_months(shift);
                            self.view_year = d.year;
                            self.view_month = d.month;
                        }
                    });
                    ui.add_space(4.0);
                    let gap = 3.0;
                    let cell_w = ((ui.available_width() - gap * 6.0) / 7.0).floor();
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for wd in ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] {
                            let (r, _) = ui.allocate_exact_size(
                                Vec2::new(cell_w, 16.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                wd,
                                FontId::proportional(12.0),
                                p.text_muted,
                            );
                        }
                    });
                    let mut picked = None;
                    for week in 0..rows {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for col in 0..7 {
                                let idx = week * 7 + col;
                                let (r, _) = ui.allocate_exact_size(
                                    Vec2::new(cell_w, cell_h),
                                    egui::Sense::hover(),
                                );
                                if idx >= first && idx - first < total {
                                    let day = idx - first + 1;
                                    let d = SimpleDate::new(self.view_year, self.view_month, day);
                                    let resp = ui.interact(
                                        r,
                                        egui::Id::unique(("cd", day)),
                                        egui::Sense::click(),
                                    );
                                    if resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    let (sel, is_t) = (d == selected, d == today);
                                    let rad = CornerRadius::same((cell_h * 0.45).round() as u8);
                                    if sel {
                                        ui.painter().rect_filled(r, rad, p.accent);
                                    } else if resp.hovered() {
                                        ui.painter().rect_filled(r, rad, p.operator);
                                    }
                                    if is_t && !sel {
                                        ui.painter().rect_stroke(
                                            r,
                                            rad,
                                            Stroke::new(1.5, p.accent),
                                            StrokeKind::Inside,
                                        );
                                    }
                                    ui.painter().text(
                                        r.center(),
                                        Align2::CENTER_CENTER,
                                        day.to_string(),
                                        FontId::proportional(12.0),
                                        if sel { p.on_accent } else { p.text },
                                    );
                                    if resp.clicked() {
                                        picked = Some(d);
                                    }
                                }
                            }
                        });
                    }
                    if let Some(d) = picked {
                        *self.date_mut(t) = d;
                        self.open_cal = None;
                    }
                });
            },
        );
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        perf_mode: bool,
        dt: f32,
        p: &Palette,
    ) -> Option<String> {
        let copy_kb = self.handle_keyboard(ui);
        self.sync_cache();
        let mut copy_out = None;
        if copy_kb {
            copy_out = Some(if self.add_mode {
                self.cache.add_result.clone()
            } else {
                self.cache.diff_copy.clone()
            });
        }

        let cal_target = if self.open_cal.is_some() { 1.0 } else { 0.0 };
        let cal_frac = if perf_mode {
            self.cal_spring.value = cal_target;
            cal_target
        } else {
            if self.cal_spring.step(cal_target, dt, 340.0, 22.0) {
                ui.ctx().request_repaint();
            }
            self.cal_spring.value.clamp(0.0, 1.05)
        };

        let half_w = ((ui.available_width() - 4.0) * 0.5).max(80.0);
        if let Some(i) = segmented_bar(
            ui,
            "dsub",
            ["Difference", "Add / Subtract"],
            usize::from(self.add_mode),
            half_w,
            false,
            p,
        ) {
            self.add_mode = i == 1;
            self.open_cal = None;
        }
        ui.add_space(8.0);

        let act_h = if cfg!(target_os = "android") { 36.0 } else { 28.0 };
        let show_cal_for = self.open_cal.unwrap_or(self.last_cal);

        if !self.add_mode {
            self.show_date_card(ui, "From", Target::From, p);
            if cal_frac > 0.02 && show_cal_for == Target::From {
                ui.add_space(6.0 * cal_frac.min(1.0));
                self.show_calendar(ui, Target::From, cal_frac, p);
            } else {
                ui.add_space(6.0);
                self.show_date_card(ui, "To", Target::To, p);
                if cal_frac > 0.02 && show_cal_for == Target::To {
                    ui.add_space(6.0 * cal_frac.min(1.0));
                    self.show_calendar(ui, Target::To, cal_frac, p);
                }
            }
            ui.add_space(10.0);
            let mut swap = false;
            card(ui, Color32::TRANSPARENT, p, |ui| {
                ui.add(
                    egui::Label::new(RichText::new("Difference").size(12.0).color(p.text_muted))
                        .selectable(false),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(&self.cache.diff_headline)
                            .size(22.0)
                            .strong()
                            .color(p.text),
                    )
                    .selectable(false),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(&self.cache.diff_subline)
                            .size(12.5)
                            .color(p.text_muted),
                    )
                    .selectable(false),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if small_btn(
                        ui,
                        Vec2::new(74.0, act_h),
                        "Swap",
                        false,
                        egui::Id::unique("dswap"),
                        p,
                    ) {
                        swap = true;
                    }
                    if small_btn(
                        ui,
                        Vec2::new(74.0, act_h),
                        "Copy",
                        false,
                        egui::Id::unique("dcopy"),
                        p,
                    ) {
                        copy_out = Some(self.cache.diff_copy.clone());
                    }
                });
            });
            if swap {
                std::mem::swap(&mut self.from, &mut self.to);
            }
        } else {
            self.show_date_card(ui, "From", Target::From, p);
            if cal_frac > 0.02 && show_cal_for == Target::From {
                ui.add_space(6.0 * cal_frac.min(1.0));
                self.show_calendar(ui, Target::From, cal_frac, p);
            } else {
                ui.add_space(8.0);
                if let Some(i) = segmented_bar(
                    ui,
                    "dasdir",
                    ["Add (+)", "Subtract (−)"],
                    usize::from(self.subtract),
                    half_w,
                    false,
                    p,
                ) {
                    self.subtract = i == 1;
                }
                ui.add_space(8.0);
                let col_w = ((ui.available_width() - 12.0) / 3.0).max(60.0);
                let step_h = if cfg!(target_os = "android") { 32.0 } else { 24.0 };
                let card_h = if cfg!(target_os = "android") { 100.0 } else { 88.0 };
                let mut clicked_field = None;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (idx, (label, val)) in [
                        ("Years", &mut self.years),
                        ("Months", &mut self.months),
                        ("Days", &mut self.days),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let ring = if self.active_field == idx {
                            p.accent
                        } else {
                            Color32::TRANSPARENT
                        };
                        ui.allocate_ui(Vec2::new(col_w, card_h), |ui| {
                            card(ui, ring, p, |ui| {
                                let resp = ui.vertical_centered(|ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(label).size(12.0).color(p.text_muted),
                                        )
                                        .selectable(false),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(val.to_string()).size(20.0).color(p.text),
                                        )
                                        .selectable(false),
                                    );
                                    ui.horizontal(|ui| {
                                        let bw = ((ui.available_width() - 4.0) * 0.5).max(20.0);
                                        if small_btn(
                                            ui,
                                            Vec2::new(bw, step_h),
                                            "−",
                                            false,
                                            egui::Id::unique((label, 0)),
                                            p,
                                        ) {
                                            *val = (*val - 1).max(0);
                                            clicked_field = Some(idx);
                                        }
                                        if small_btn(
                                            ui,
                                            Vec2::new(bw, step_h),
                                            "+",
                                            false,
                                            egui::Id::unique((label, 1)),
                                            p,
                                        ) {
                                            *val = (*val + 1).min(9999);
                                            clicked_field = Some(idx);
                                        }
                                    });
                                });
                                if ui
                                    .interact(
                                        resp.response.rect,
                                        egui::Id::unique(("sf", idx)),
                                        egui::Sense::click(),
                                    )
                                    .clicked()
                                {
                                    clicked_field = Some(idx);
                                }
                            });
                        });
                    }
                });
                if let Some(f) = clicked_field {
                    self.active_field = f;
                }
            }
            ui.add_space(10.0);
            let mut reset = false;
            card(ui, Color32::TRANSPARENT, p, |ui| {
                ui.add(
                    egui::Label::new(RichText::new("Date").size(12.0).color(p.text_muted))
                        .selectable(false),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(&self.cache.add_result)
                            .size(20.0)
                            .strong()
                            .color(p.text),
                    )
                    .selectable(false),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if small_btn(
                        ui,
                        Vec2::new(74.0, act_h),
                        "Reset",
                        false,
                        egui::Id::unique("drst"),
                        p,
                    ) {
                        reset = true;
                    }
                    if small_btn(
                        ui,
                        Vec2::new(74.0, act_h),
                        "Copy",
                        false,
                        egui::Id::unique("dcpy2"),
                        p,
                    ) {
                        copy_out = Some(self.cache.add_result.clone());
                    }
                    if cfg!(target_os = "android")
                        && small_btn(
                            ui,
                            Vec2::new(56.0, act_h),
                            "KB",
                            false,
                            egui::Id::unique("dkb"),
                            p,
                        )
                    {
                        request_soft_keyboard(true);
                    }
                });
            });
            if reset {
                self.years = 0;
                self.months = 0;
                self.days = 0;
            }
        }
        self.sync_cache();
        copy_out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn date_math() {
        let a = SimpleDate::new(2024, 2, 29);
        assert_eq!(SimpleDate::from_days(a.to_days()), a);
        assert_eq!(a.add_ymd(1, 0, 0, false), SimpleDate::new(2025, 2, 28));
        assert_eq!(
            SimpleDate::new(2026, 1, 15).diff_ymd(SimpleDate::new(2027, 3, 20)),
            (1, 2, 5)
        );
        assert_eq!(
            SimpleDate::new(2026, 12, 7).weekdays_between(SimpleDate::new(2026, 12, 11)),
            4
        );
    }
}
