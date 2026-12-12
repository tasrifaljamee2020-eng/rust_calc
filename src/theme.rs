use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Stroke, StrokeKind, Vec2,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

pub const CORNER_RADIUS: u8 = 12;
pub const TOTAL_KEYS: usize = 34;
pub const DEFAULT_ACCENT: Color32 = Color32::from_rgb(0x00, 0x78, 0xD4);
pub const ACCENT_PRESETS: [Color32; 7] = [
    Color32::from_rgb(0x00, 0x78, 0xD4),
    Color32::from_rgb(0x88, 0x4F, 0xD6),
    Color32::from_rgb(0xE3, 0x00, 0x8C),
    Color32::from_rgb(0xE8, 0x11, 0x23),
    Color32::from_rgb(0xF7, 0x63, 0x0C),
    Color32::from_rgb(0x10, 0x7C, 0x10),
    Color32::from_rgb(0x00, 0x99, 0xBC),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Appearance {
    System,
    Light,
    Dark,
}
impl Appearance {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DarkStyle {
    Standard,
    Black,
    Midnight,
    Mocha,
    Emerald,
    Rosewood,
}

impl DarkStyle {
    pub const ALL: [Self; 6] = [
        Self::Standard,
        Self::Black,
        Self::Midnight,
        Self::Mocha,
        Self::Emerald,
        Self::Rosewood,
    ];

    /// [canvas, basin(card), surface_high(number), card_alt, border, text, muted, tint]
    const fn tokens(self) -> [Color32; 8] {
        let rgb = Color32::from_rgb;
        match self {
            Self::Standard => [
                rgb(0x14, 0x15, 0x19),
                rgb(0x1E, 0x20, 0x26),
                rgb(0x28, 0x2B, 0x33),
                rgb(0x19, 0x1B, 0x20),
                rgb(0x36, 0x3A, 0x45),
                Color32::WHITE,
                rgb(0xA4, 0xAA, 0xB8),
                Color32::WHITE,
            ],
            Self::Black => [
                Color32::BLACK,
                rgb(0x0C, 0x0D, 0x10),
                rgb(0x17, 0x18, 0x1D),
                rgb(0x08, 0x09, 0x0B),
                rgb(0x27, 0x29, 0x32),
                Color32::WHITE,
                rgb(0x9E, 0xA2, 0xAE),
                Color32::WHITE,
            ],
            Self::Midnight => [
                rgb(0x0A, 0x0E, 0x1D),
                rgb(0x12, 0x19, 0x31),
                rgb(0x1B, 0x25, 0x46),
                rgb(0x0D, 0x12, 0x25),
                rgb(0x32, 0x46, 0x7A),
                rgb(0xF2, 0xF6, 0xFF),
                rgb(0x9B, 0xAF, 0xDC),
                rgb(0xB8, 0xCC, 0xFF),
            ],
            Self::Mocha => [
                rgb(0x16, 0x11, 0x0F),
                rgb(0x22, 0x1A, 0x16),
                rgb(0x2E, 0x23, 0x1D),
                rgb(0x1A, 0x14, 0x11),
                rgb(0x4F, 0x3B, 0x31),
                rgb(0xFD, 0xF4, 0xEC),
                rgb(0xC8, 0xB3, 0xA4),
                rgb(0xF5, 0xDC, 0xC8),
            ],
            Self::Emerald => [
                rgb(0x09, 0x14, 0x12),
                rgb(0x10, 0x22, 0x1F),
                rgb(0x18, 0x31, 0x2C),
                rgb(0x0C, 0x19, 0x17),
                rgb(0x2B, 0x56, 0x4D),
                rgb(0xEC, 0xFF, 0xF9),
                rgb(0x96, 0xC6, 0xBB),
                rgb(0xB8, 0xF2, 0xE3),
            ],
            Self::Rosewood => [
                rgb(0x15, 0x0D, 0x16),
                rgb(0x21, 0x15, 0x23),
                rgb(0x2D, 0x1D, 0x30),
                rgb(0x19, 0x10, 0x1B),
                rgb(0x52, 0x34, 0x56),
                rgb(0xFF, 0xF2, 0xFA),
                rgb(0xCC, 0xAA, 0xCF),
                rgb(0xF5, 0xCC, 0xFA),
            ],
        }
    }

    #[cfg_attr(not(windows), allow(dead_code))]
    pub const fn base(self) -> Color32 {
        self.tokens()[0]
    }
    #[cfg_attr(not(windows), allow(dead_code))]
    pub const fn border(self) -> Color32 {
        self.tokens()[4]
    }
    #[cfg_attr(not(windows), allow(dead_code))]
    pub const fn text(self) -> Color32 {
        self.tokens()[5]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Material {
    Solid,
    Mica,
    MicaAlt,
    Acrylic,
    Clear,
}
impl Material {
    pub const ALL: [Self; 5] = [
        Self::Solid,
        Self::Mica,
        Self::MicaAlt,
        Self::Acrylic,
        Self::Clear,
    ];
}

pub const fn default_key_order() -> [usize; TOTAL_KEYS] {
    let mut a = [0; TOTAL_KEYS];
    let mut i = 0;
    while i < TOTAL_KEYS {
        a[i] = i;
        i += 1;
    }
    a
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Settings {
    pub appearance: Appearance,
    pub dark_style: DarkStyle,
    pub material: Material,
    pub accent: usize,
    pub history_pinned: bool,
    pub expr_mode: bool,
    pub always_on_top: bool,
    pub performance_mode: bool,
    pub key_order: [usize; TOTAL_KEYS],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            appearance: Appearance::System,
            dark_style: DarkStyle::Standard,
            material: Material::Solid,
            accent: 0,
            history_pinned: false,
            expr_mode: true,
            always_on_top: false,
            performance_mode: false,
            key_order: default_key_order(),
        }
    }
}

impl Settings {
    pub fn to_text(&self) -> String {
        let mut s = format!(
            "appearance={}\ndark_style={}\nmaterial={}\naccent={}\nhistory_pinned={}\nexpr_mode={}\nalways_on_top={}\nperformance_mode={}\n",
            self.appearance as usize,
            self.dark_style as usize,
            self.material as usize,
            self.accent,
            usize::from(self.history_pinned),
            usize::from(self.expr_mode),
            usize::from(self.always_on_top),
            usize::from(self.performance_mode),
        );
        if self.key_order != default_key_order() {
            let list: Vec<String> = self.key_order.iter().map(ToString::to_string).collect();
            s.push_str(&format!("key_order={}\n", list.join(",")));
        }
        s
    }

    pub fn from_text(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let (k, v) = (k.trim(), v.trim());
            if k == "key_order" {
                if let Some(o) = parse_key_order(v) {
                    s.key_order = o;
                }
                continue;
            }
            let Ok(n) = v.parse::<usize>() else {
                continue;
            };
            match k {
                "appearance" => {
                    if let Some(&x) = Appearance::ALL.get(n) {
                        s.appearance = x;
                    }
                }
                "dark_style" => {
                    if let Some(&x) = DarkStyle::ALL.get(n) {
                        s.dark_style = x;
                    }
                }
                "material" => {
                    if let Some(&x) = Material::ALL.get(n) {
                        s.material = x;
                    }
                }
                "accent" if n <= ACCENT_PRESETS.len() => s.accent = n,
                "history_pinned" => s.history_pinned = n != 0,
                "expr_mode" => s.expr_mode = n != 0,
                "always_on_top" => s.always_on_top = n != 0,
                "performance_mode" => s.performance_mode = n != 0,
                _ => {}
            }
        }
        s
    }
}

fn map_legacy_key(old: usize) -> usize {
    match old {
        0..=15 => old,
        16 => 17,
        17 => 18,
        18..=30 => old + 1,
        31 => 16,
        _ => old,
    }
}

fn parse_key_order(s: &str) -> Option<[usize; TOTAL_KEYS]> {
    let nums: Vec<usize> = s
        .split(',')
        .map(|p| p.trim().parse::<usize>().ok())
        .collect::<Option<Vec<_>>>()?;
    if nums.len() == TOTAL_KEYS {
        let (mut order, mut seen) = ([0; TOTAL_KEYS], [false; TOTAL_KEYS]);
        for (i, &idx) in nums.iter().enumerate() {
            if idx >= TOTAL_KEYS || seen[idx] {
                return None;
            }
            seen[idx] = true;
            order[i] = idx;
        }
        return Some(order);
    }
    if nums.len() == 32 {
        let mut seen_old = [false; 32];
        for &idx in &nums {
            if idx >= 32 || seen_old[idx] {
                return None;
            }
            seen_old[idx] = true;
        }
        let mut order = default_key_order();
        for (old_slot, &old_key) in nums.iter().enumerate() {
            let new_slot = match old_slot {
                0..=15 => old_slot,
                16..=30 => old_slot + 1,
                31 => 16,
                _ => old_slot,
            };
            order[new_slot] = map_legacy_key(old_key);
        }
        return Some(order);
    }
    None
}

fn settings_path() -> Option<PathBuf> {
    let base: PathBuf = if cfg!(windows) {
        std::env::var_os("APPDATA")?.into()
    } else if let Some(d) = std::env::var_os("XDG_CONFIG_HOME") {
        d.into()
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".config")
    };
    Some(base.join("calculator-redesigned").join("settings.txt"))
}

pub fn load_settings() -> Settings {
    settings_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| Settings::from_text(&t))
        .unwrap_or_default()
}

pub fn save_settings(s: &Settings) {
    if let Some(p) = settings_path() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(p, s.to_text());
    }
}

// ---------------------------------------------------------------------------
// Material 3 Expressive × Fluent 2.0 Palette & App Icon
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PaletteKey {
    pub dark: bool,
    pub style: DarkStyle,
    pub material: Material,
    pub accent: Color32,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub canvas: Color32,
    pub card: Color32,
    pub card_alt: Color32,
    pub number: Color32,
    pub function: Color32,
    pub operator: Color32,
    pub on_function: Color32,
    pub on_operator: Color32,
    pub border: Color32,
    pub highlight: Color32,
    pub shadow: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub error: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
}

fn rgb_to_hsl(c: Color32) -> (f32, f32, f32) {
    let (r, g, b) = (
        c.r() as f32 / 255.0,
        c.g() as f32 / 255.0,
        c.b() as f32 / 255.0,
    );
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((max + min) * 0.5, max - min);
    if d < 1e-6 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let sec = if max == r {
        (g - b) / d
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    ((sec / 6.0).rem_euclid(1.0), s, l)
}

fn hsl_to_color(h: f32, s: f32, l: f32) -> Color32 {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = h.rem_euclid(1.0) * 6.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match (hp as i32).rem_euclid(6) {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c * 0.5;
    let u = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(u(r), u(g), u(b))
}

pub fn readable_on(c: Color32) -> Color32 {
    let lin = |ch: u8| {
        let f = ch as f32 / 255.0;
        if f <= 0.04045 {
            f / 12.92
        } else {
            ((f + 0.055) / 1.055).powf(2.4)
        }
    };
    if 0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b()) > 0.34 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

fn overlay(c: Color32, t: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        c.r(),
        c.g(),
        c.b(),
        (t.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

impl Palette {
    pub fn new(dark: bool, style: DarkStyle, material: Material, accent_base: Color32) -> Self {
        let (h, s, l) = rgb_to_hsl(accent_base);
        let accent = hsl_to_color(
            h,
            s,
            if dark {
                l.clamp(0.62, 0.75)
            } else {
                l.clamp(0.32, 0.48)
            },
        );
        let on_accent = readable_on(accent);

        // Material 3 Expressive secondary (analogous tonal container) & tertiary (complementary hue).
        let sec_color = hsl_to_color(
            h,
            (s * 0.55).clamp(0.18, 0.52),
            if dark { 0.28 } else { 0.87 },
        );
        let tert_color = hsl_to_color(
            (h + 0.14).rem_euclid(1.0),
            (s * 0.45).clamp(0.15, 0.44),
            if dark { 0.24 } else { 0.90 },
        );

        let translucent = material != Material::Solid;
        let alpha: u8 = match material {
            Material::Solid => 255,
            Material::Mica => if dark { 72 } else { 148 },
            Material::MicaAlt => if dark { 56 } else { 136 },
            Material::Acrylic => if dark { 52 } else { 120 },
            Material::Clear => if dark { 44 } else { 96 },
        };
        let boost: f32 = match material {
            Material::Solid => 1.0,
            Material::Mica | Material::MicaAlt => 1.25,
            Material::Acrylic => 1.35,
            Material::Clear => 1.55,
        };

        if dark {
            let [base, mut card, mut number, mut card_alt, border, mut text, mut text_muted, tint] =
                style.tokens();
            let (operator, function, on_operator, on_function) = if translucent {
                number = overlay(tint, (0.070 * boost).min(0.19));
                card = overlay(tint, (0.055 * boost).min(0.14));
                card_alt = overlay(tint, (0.085 * boost).min(0.18));
                text = Color32::WHITE;
                text_muted = Color32::from_rgb(0xDA, 0xDA, 0xE2);
                (
                    overlay(sec_color, 0.46),
                    overlay(tert_color, 0.36),
                    Color32::WHITE,
                    Color32::WHITE,
                )
            } else {
                card = card.lerp_to_gamma(accent, 0.025);
                number = number.lerp_to_gamma(accent, 0.020);
                (
                    sec_color.lerp_to_gamma(base, 0.12),
                    tert_color.lerp_to_gamma(base, 0.20),
                    hsl_to_color(h, (s * 0.40).min(0.45), 0.92),
                    hsl_to_color((h + 0.14).rem_euclid(1.0), 0.38, 0.90),
                )
            };
            Self {
                dark,
                canvas: Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), alpha),
                card,
                card_alt,
                number,
                function,
                operator,
                on_function,
                on_operator,
                border: if translucent {
                    overlay(tint, (0.13 * boost).min(0.25))
                } else {
                    border.lerp_to_gamma(accent, 0.06)
                },
                highlight: overlay(tint, if translucent { 0.16 } else { 0.095 }),
                shadow: overlay(Color32::BLACK, 0.34),
                text,
                text_muted,
                error: Color32::from_rgb(0xFF, 0x99, 0xA4),
                accent,
                on_accent,
            }
        } else {
            let (number, card, card_alt, border, text_muted, operator, function, on_op, on_fn) =
                if translucent {
                    (
                        overlay(Color32::WHITE, (0.78 * boost).min(0.95)),
                        overlay(Color32::WHITE, (0.72 * boost).min(0.92)),
                        overlay(Color32::WHITE, (0.50 * boost).min(0.82)),
                        overlay(Color32::BLACK, 0.10),
                        Color32::from_rgb(0x34, 0x36, 0x3D),
                        overlay(sec_color, 0.78),
                        overlay(tert_color, 0.65),
                        Color32::from_rgb(0x16, 0x18, 0x1D),
                        Color32::from_rgb(0x16, 0x18, 0x1D),
                    )
                } else {
                    (
                        Color32::WHITE,
                        Color32::from_rgb(0xFC, 0xFC, 0xFE),
                        Color32::from_rgb(0xE8, 0xEC, 0xF2),
                        Color32::from_rgb(0xD6, 0xDB, 0xE4),
                        Color32::from_rgb(0x55, 0x5A, 0x65),
                        sec_color,
                        tert_color,
                        hsl_to_color(h, (s * 0.65).min(0.60), 0.18),
                        hsl_to_color((h + 0.14).rem_euclid(1.0), 0.45, 0.20),
                    )
                };
            Self {
                dark,
                canvas: Color32::from_rgba_unmultiplied(0xEF, 0xF2, 0xF7, alpha),
                card,
                card_alt,
                number,
                function,
                operator,
                on_function: on_fn,
                on_operator: on_op,
                border,
                highlight: overlay(Color32::WHITE, 0.94),
                shadow: overlay(Color32::BLACK, 0.12),
                text: Color32::from_rgb(0x16, 0x18, 0x1C),
                text_muted,
                error: Color32::from_rgb(0xC4, 0x2B, 0x1C),
                accent,
                on_accent,
            }
        }
    }
}

pub fn make_app_icon(accent: Color32) -> egui::IconData {
    const N: usize = 32;
    let mut rgba = vec![0u8; N * N * 4];
    let in_round = |x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32| {
        (x - x.clamp(x0 + r, x1 - r)).powi(2) + (y - y.clamp(y0 + r, y1 - r)).powi(2) <= r * r
    };
    for y in 0..N {
        for x in 0..N {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            if !in_round(fx, fy, 1.0, 1.0, 31.0, 31.0, 7.0) {
                continue;
            }
            let mut c = if y == 2 || x == 2 || x == 29 || y == 29 {
                Color32::from_rgb(0x3A, 0x40, 0x4E)
            } else {
                Color32::from_rgb(
                    0x1B + (y / 4) as u8,
                    0x1E + (y / 4) as u8,
                    0x26 + (y / 4) as u8,
                )
            };
            if in_round(fx, fy, 5.0, 5.0, 27.0, 11.0, 2.5) {
                c = if (19..25).contains(&x) && (7..9).contains(&y) {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(0x10, 0x12, 0x17)
                };
            } else {
                for r in 0..3 {
                    for k in 0..3 {
                        let rad = if k == 2 { 1.8 } else { 1.2 };
                        if in_round(
                            fx,
                            fy,
                            5.5 + k as f32 * 7.5,
                            13.5 + r as f32 * 4.8,
                            11.0 + k as f32 * 7.5,
                            16.9 + r as f32 * 4.8,
                            rad,
                        ) {
                            c = if r == 2 && k == 2 {
                                accent
                            } else {
                                Color32::from_rgb(0x45, 0x4A, 0x57)
                            };
                        }
                    }
                }
            }
            let i = (y * N + x) * 4;
            rgba[i..i + 4].copy_from_slice(&[c.r(), c.g(), c.b(), c.a()]);
        }
    }
    egui::IconData {
        rgba,
        width: N as u32,
        height: N as u32,
    }
}

// ---------------------------------------------------------------------------
// Mobile Soft Keyboard Hook, Dynamic Accent, DWM & RAM Trim
// ---------------------------------------------------------------------------

static SOFT_KB_HOOK: OnceLock<fn(bool)> = OnceLock::new();

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn set_soft_keyboard_hook(f: fn(bool)) {
    let _ = SOFT_KB_HOOK.set(f);
}

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn request_soft_keyboard(show: bool) {
    if let Some(f) = SOFT_KB_HOOK.get() {
        f(show);
    }
}

static DYNAMIC_ACCENT: AtomicU32 = AtomicU32::new(0);

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn set_dynamic_accent(c: Color32) {
    let packed = 0xFF00_0000 | ((c.r() as u32) << 16) | ((c.g() as u32) << 8) | (c.b() as u32);
    DYNAMIC_ACCENT.store(packed, Ordering::Relaxed);
}

#[cfg(windows)]
pub fn system_accent() -> Option<Color32> {
    use std::ffi::c_void;
    const HKCU: isize = 0x8000_0001_u32 as i32 as isize;
    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(
            h: isize,
            sub: *const u16,
            val: *const u16,
            f: u32,
            pt: *mut u32,
            d: *mut c_void,
            sz: *mut u32,
        ) -> i32;
    }

    let read_dword = |sub_str: &str, val_str: &str, is_argb: bool| -> Option<Color32> {
        let sub: Vec<u16> = sub_str.encode_utf16().chain(Some(0)).collect();
        let val: Vec<u16> = val_str.encode_utf16().chain(Some(0)).collect();
        let (mut v, mut sz) = (0u32, 4u32);
        let ok = unsafe {
            RegGetValueW(
                HKCU,
                sub.as_ptr(),
                val.as_ptr(),
                0x10,
                std::ptr::null_mut(),
                &mut v as *mut u32 as *mut c_void,
                &mut sz,
            ) == 0
        };
        if !ok {
            return None;
        }
        if is_argb {
            Some(Color32::from_rgb(
                ((v >> 16) & 0xFF) as u8,
                ((v >> 8) & 0xFF) as u8,
                (v & 0xFF) as u8,
            ))
        } else {
            Some(Color32::from_rgb(
                (v & 0xFF) as u8,
                ((v >> 8) & 0xFF) as u8,
                ((v >> 16) & 0xFF) as u8,
            ))
        }
    };

    let read_palette = || -> Option<Color32> {
        let sub: Vec<u16> = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent"
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let val: Vec<u16> = "AccentPalette".encode_utf16().chain(Some(0)).collect();
        let mut buf = [0u8; 32];
        let mut sz = 32u32;
        let ok = unsafe {
            RegGetValueW(
                HKCU,
                sub.as_ptr(),
                val.as_ptr(),
                0x08,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut sz,
            ) == 0
        };
        (ok && sz >= 16).then(|| Color32::from_rgb(buf[12], buf[13], buf[14]))
    };

    read_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent",
        "AccentColorMenu",
        false,
    )
    .or_else(read_palette)
    .or_else(|| read_dword(r"Software\Microsoft\Windows\DWM", "AccentColor", false))
    .or_else(|| {
        read_dword(
            r"Software\Microsoft\Windows\DWM",
            "ColorizationColor",
            true,
        )
    })
}

#[cfg(not(windows))]
pub fn system_accent() -> Option<Color32> {
    let packed = DYNAMIC_ACCENT.load(Ordering::Relaxed);
    (packed != 0).then(|| {
        Color32::from_rgb(
            ((packed >> 16) & 0xFF) as u8,
            ((packed >> 8) & 0xFF) as u8,
            (packed & 0xFF) as u8,
        )
    })
}

#[cfg(windows)]
pub fn hwnd_of(frame: &eframe::Frame) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match frame.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

#[cfg(windows)]
pub mod backdrop {
    use super::{Color32, DarkStyle, Material};
    use std::ffi::c_void;

    #[repr(C)]
    struct Margins {
        l: i32,
        r: i32,
        t: i32,
        b: i32,
    }
    #[repr(C)]
    struct AccentPolicy {
        state: u32,
        flags: u32,
        grad: u32,
        anim: u32,
    }
    #[repr(C)]
    struct CompAttr {
        attrib: u32,
        data: *mut c_void,
        size: usize,
    }

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, val: *const c_void, sz: u32) -> i32;
        fn DwmExtendFrameIntoClientArea(hwnd: isize, margins: *const Margins) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn SetWindowPos(
            hwnd: isize,
            after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleA(name: *const u8) -> isize;
        fn GetProcAddress(m: isize, name: *const u8) -> *const c_void;
    }

    const fn colorref(c: Color32) -> u32 {
        (c.r() as u32) | ((c.g() as u32) << 8) | ((c.b() as u32) << 16)
    }
    fn set_attr(hwnd: isize, attr: u32, val: &u32) -> i32 {
        unsafe { DwmSetWindowAttribute(hwnd, attr, val as *const u32 as *const c_void, 4) }
    }
    fn extend(hwnd: isize, all: bool) {
        let m = if all {
            Margins { l: -1, r: -1, t: -1, b: -1 }
        } else {
            Margins { l: 0, r: 0, t: 0, b: 0 }
        };
        unsafe {
            DwmExtendFrameIntoClientArea(hwnd, &m);
        }
    }

    fn set_composition(hwnd: isize, state: u32, grad: u32) -> bool {
        unsafe {
            let u32_mod = GetModuleHandleA(b"user32.dll\0".as_ptr());
            if u32_mod == 0 {
                return false;
            }
            let addr = GetProcAddress(u32_mod, b"SetWindowCompositionAttribute\0".as_ptr());
            if addr.is_null() {
                return false;
            }
            let f: unsafe extern "system" fn(isize, *mut CompAttr) -> i32 =
                std::mem::transmute(addr);
            let mut pol = AccentPolicy {
                state,
                flags: if state == 0 { 0 } else { 2 },
                grad,
                anim: 0,
            };
            let mut data = CompAttr {
                attrib: 19,
                data: &mut pol as *mut _ as *mut c_void,
                size: std::mem::size_of::<AccentPolicy>(),
            };
            f(hwnd, &mut data) != 0
        }
    }

    pub fn apply(hwnd: isize, material: Material, dark: bool, style: DarkStyle) -> bool {
        let dark_val = dark as u32;
        if set_attr(hwnd, 20, &dark_val) != 0 {
            set_attr(hwnd, 19, &dark_val);
        }
        set_attr(hwnd, 33, &2);

        let light_txt = colorref(Color32::from_rgb(0x16, 0x18, 0x1C));
        let apply_solid_caption = || {
            set_attr(
                hwnd,
                35,
                &colorref(if dark {
                    style.base()
                } else {
                    Color32::from_rgb(0xEF, 0xF2, 0xF7)
                }),
            );
            set_attr(
                hwnd,
                34,
                &colorref(if dark {
                    style.border()
                } else {
                    Color32::from_rgb(0xD6, 0xDB, 0xE4)
                }),
            );
            set_attr(
                hwnd,
                36,
                &if dark {
                    colorref(style.text())
                } else {
                    light_txt
                },
            );
        };

        if material == Material::Solid {
            apply_solid_caption();
        } else {
            set_attr(hwnd, 35, &0xFFFF_FFFF);
            set_attr(hwnd, 34, &0xFFFF_FFFF);
            set_attr(
                hwnd,
                36,
                &if dark {
                    colorref(Color32::WHITE)
                } else {
                    light_txt
                },
            );
        }

        extend(hwnd, material != Material::Solid);

        let tint_abgr = |alpha: u32| -> u32 {
            let b = if dark {
                style.base()
            } else {
                Color32::from_rgb(0xEF, 0xF2, 0xF7)
            };
            (alpha << 24) | colorref(b)
        };

        let ok = match material {
            Material::Solid => {
                set_composition(hwnd, 0, 0);
                set_attr(hwnd, 38, &1);
                true
            }
            Material::Mica => {
                set_composition(hwnd, 0, 0);
                set_attr(hwnd, 38, &2) == 0
            }
            Material::MicaAlt => {
                set_composition(hwnd, 0, 0);
                set_attr(hwnd, 38, &4) == 0
            }
            Material::Acrylic => {
                set_composition(hwnd, 0, 0);
                set_attr(hwnd, 38, &3) == 0 || set_composition(hwnd, 4, tint_abgr(0x99))
            }
            Material::Clear => {
                set_attr(hwnd, 38, &0);
                let grad = if dark { 0x1214_1519 } else { 0x1AEF_F2F7 };
                set_composition(hwnd, 4, grad) || set_composition(hwnd, 3, 0)
            }
        };

        if !ok {
            extend(hwnd, false);
            set_composition(hwnd, 0, 0);
            set_attr(hwnd, 38, &1);
            apply_solid_caption();
        }

        unsafe {
            SetWindowPos(hwnd, 0, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0004 | 0x0010 | 0x0020);
        }
        ok
    }
}

pub fn setup_context(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Some(keep) = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .and_then(|v| v.first())
        .cloned()
    {
        for list in fonts.families.values_mut() {
            *list = vec![keep.clone()];
        }
        fonts.font_data.retain(|n, _| *n == keep);
        ctx.set_fonts(fonts);
    }
    ctx.options_mut(|o| {
        o.max_passes = std::num::NonZeroUsize::MIN;
        o.reduce_texture_memory = true;
        o.repaint_on_widget_change = false;
    });
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
}

#[cfg(windows)]
pub fn trim_working_set() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn SetProcessWorkingSetSize(p: isize, min: usize, max: usize) -> i32;
    }
    unsafe {
        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

#[cfg(not(windows))]
pub fn trim_working_set() {}

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
}

impl Spring {
    pub const fn at(value: f32) -> Self {
        Self { value, velocity: 0.0 }
    }

    pub fn step(&mut self, target: f32, dt: f32, k: f32, d: f32) -> bool {
        if (self.value - target).abs() < 0.002 && self.velocity.abs() < 0.02 {
            let moved = self.value != target || self.velocity != 0.0;
            self.value = target;
            self.velocity = 0.0;
            return moved;
        }
        let h = dt.min(0.033) * 0.5;
        for _ in 0..2 {
            let a = -k * (self.value - target) - d * self.velocity;
            self.velocity += a * h;
            self.value += self.velocity * h;
        }
        true
    }
}

pub fn step_towards(val: &mut f32, target: f32, max_delta: f32) -> bool {
    if (*val - target).abs() <= 1e-4 {
        let changed = *val != target;
        *val = target;
        return changed;
    }
    let diff = target - *val;
    if diff.abs() <= max_delta {
        *val = target;
    } else {
        *val += diff.signum() * max_delta;
    }
    true
}

#[derive(Clone, Copy, Debug)]
pub struct KeyAnim {
    pub scale: Spring,
    pub morph: Spring,
    pub hover: f32,
}

impl KeyAnim {
    pub const fn at(scale: f32) -> Self {
        Self {
            scale: Spring::at(scale),
            morph: Spring::at(0.0),
            hover: 0.0,
        }
    }
}

pub fn bevel(painter: &egui::Painter, rect: Rect, radius: u8, p: &Palette) {
    let inset = rect.shrink(1.0);
    let pad = (radius as f32 * 0.65).min(inset.width() * 0.35);
    if inset.width() > pad * 2.0 {
        painter.line_segment(
            [
                Pos2::new(inset.left() + pad, inset.top() + 0.5),
                Pos2::new(inset.right() - pad, inset.top() + 0.5),
            ],
            Stroke::new(1.0, p.highlight),
        );
    }
}

/// Borderless tonal Material 3 surface card with subtle Fluent top sheen.
pub fn card(ui: &mut egui::Ui, accent_ring: Color32, p: &Palette, add: impl FnOnce(&mut egui::Ui)) {
    let stroke = if accent_ring == p.accent {
        Stroke::new(1.5, p.accent)
    } else {
        Stroke::NONE
    };
    let resp = egui::Frame::new()
        .fill(p.card)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    bevel(ui.painter(), resp.response.rect, 16, p);
}

pub fn pill_btn(
    ui: &mut egui::Ui,
    rect: Rect,
    label: &str,
    selected: bool,
    accent_bar: bool,
    id: egui::Id,
    p: &Palette,
) -> bool {
    let resp = ui.interact(rect, id, egui::Sense::click());
    if resp.has_focus() {
        resp.surrender_focus();
    }
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let painter = ui.painter();
    let r = CornerRadius::same((rect.height() * 0.5).round().min(255.0) as u8);
    if selected {
        let fill = if accent_bar { p.card_alt } else { p.operator };
        let fg = if accent_bar { p.text } else { p.on_operator };
        painter.rect_filled(rect, r, fill);
        if accent_bar {
            let bar = Rect::from_center_size(
                Pos2::new(rect.center().x, rect.bottom() - 3.0),
                Vec2::new((rect.width() * 0.42).max(16.0), 2.5),
            );
            painter.rect_filled(bar, CornerRadius::same(2), p.accent);
        }
        painter.text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(14.0), fg);
    } else {
        if hovered {
            painter.rect_filled(rect, r, p.number.gamma_multiply(0.75));
        }
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(14.0),
            if hovered { p.text } else { p.text_muted },
        );
    }
    resp.clicked()
}

pub fn segmented_bar<const N: usize>(
    ui: &mut egui::Ui,
    salt: &'static str,
    labels: [&str; N],
    selected: usize,
    w: f32,
    accent_bar: bool,
    p: &Palette,
) -> Option<usize> {
    let h = if cfg!(target_os = "android") { 36.0 } else { 30.0 };
    let mut chosen = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (i, label) in labels.iter().enumerate() {
            let (r, _) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
            if pill_btn(
                ui,
                r,
                label,
                i == selected,
                accent_bar,
                egui::Id::unique((salt, i)),
                p,
            ) && i != selected
            {
                chosen = Some(i);
            }
        }
    });
    chosen
}

pub fn small_btn(
    ui: &mut egui::Ui,
    size: Vec2,
    label: &str,
    active: bool,
    id: egui::Id,
    p: &Palette,
) -> bool {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let resp = ui.interact(rect, id, egui::Sense::click());
    if resp.has_focus() {
        resp.surrender_focus();
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let fill = if active {
        p.accent
    } else if resp.is_pointer_button_down_on() {
        p.card_alt
    } else if resp.hovered() {
        p.operator
    } else {
        p.number
    };
    let text_col = if active {
        p.on_accent
    } else if resp.hovered() {
        p.on_operator
    } else {
        p.text
    };
    let r = CornerRadius::same((size.y * 0.45).round().clamp(6.0, 20.0) as u8);
    ui.painter().rect_filled(rect, r, fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.5),
        text_col,
    );
    resp.clicked()
}

pub fn choice_grid(
    ui: &mut egui::Ui,
    salt: &'static str,
    labels: &[&str],
    selected: usize,
    per_row: usize,
    p: &Palette,
) -> Option<usize> {
    let h = if cfg!(target_os = "android") { 40.0 } else { 32.0 };
    let mut chosen = None;
    let w = (ui.available_width() - 4.0 * (per_row as f32 - 1.0)) / per_row as f32;
    for (r, row) in labels.chunks(per_row).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (c, label) in row.iter().enumerate() {
                let idx = r * per_row + c;
                let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
                if pill_btn(
                    ui,
                    rect,
                    label,
                    idx == selected,
                    false,
                    egui::Id::unique((salt, idx)),
                    p,
                ) && idx != selected
                {
                    chosen = Some(idx);
                }
            }
        });
    }
    chosen
}

pub fn accent_swatches(
    ui: &mut egui::Ui,
    selected: usize,
    system: Color32,
    p: &Palette,
) -> Option<usize> {
    let sz = if cfg!(target_os = "android") { 36.0 } else { 30.0 };
    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(8.0);
        for idx in 0..=ACCENT_PRESETS.len() {
            let color = if idx == 0 {
                system
            } else {
                ACCENT_PRESETS[idx - 1]
            };
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(sz), egui::Sense::hover());
            let resp = ui.interact(rect, egui::Id::unique(("swatch", idx)), egui::Sense::click());
            if resp.has_focus() {
                resp.surrender_focus();
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let painter = ui.painter();
            let rad = (sz * 0.5) as u8;
            if idx == selected {
                painter.circle_stroke(rect.center(), sz * 0.5 + 3.0, Stroke::new(2.0, p.text));
            } else if resp.hovered() {
                painter.circle_stroke(
                    rect.center(),
                    sz * 0.5 + 2.0,
                    Stroke::new(1.5, p.text_muted),
                );
            }
            painter.rect_filled(rect, CornerRadius::same(rad), color);
            if idx == 0 {
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    "A",
                    FontId::proportional(14.0),
                    readable_on(color),
                );
            }
            if resp.clicked() {
                chosen = Some(idx);
            }
        }
    });
    chosen
}

pub fn section_title(ui: &mut egui::Ui, text: &str, p: &Palette) {
    ui.add_space(10.0);
    ui.add(
        egui::Label::new(RichText::new(text).size(12.0).color(p.text_muted)).selectable(false),
    );
    ui.add_space(4.0);
}
