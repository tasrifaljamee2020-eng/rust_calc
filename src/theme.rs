use eframe::egui::{self, Color32, CornerRadius, Stroke, StrokeKind, Vec2};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

pub const CORNER_RADIUS: u8 = 8;
pub const TOTAL_KEYS: usize = 34;
pub const DEFAULT_ACCENT: Color32 = Color32::from_rgb(0x00, 0x78, 0xD4);
pub const ACCENT_PRESETS: [Color32; 7] = [
    Color32::from_rgb(0x00, 0x78, 0xD4), Color32::from_rgb(0x88, 0x4F, 0xD6),
    Color32::from_rgb(0xE3, 0x00, 0x8C), Color32::from_rgb(0xE8, 0x11, 0x23),
    Color32::from_rgb(0xF7, 0x63, 0x0C), Color32::from_rgb(0x10, 0x7C, 0x10),
    Color32::from_rgb(0x00, 0x99, 0xBC),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Appearance { System, Light, Dark }
impl Appearance { pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark]; }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DarkStyle { Standard, Black, Midnight, Mocha, Emerald, Rosewood }

impl DarkStyle {
    pub const ALL: [Self; 6] = [Self::Standard, Self::Black, Self::Midnight, Self::Mocha, Self::Emerald, Self::Rosewood];

    /// Returns [base, card, card_alt, number, function, border, text, muted, tint]
    pub const fn tokens(self) -> [Color32; 9] {
        let rgb = Color32::from_rgb;
        match self {
            Self::Standard => [rgb(0x1E,0x1F,0x23), rgb(0x27,0x29,0x2F), rgb(0x17,0x18,0x1C), rgb(0x2E,0x30,0x37), rgb(0x38,0x3B,0x44), rgb(0x47,0x4B,0x56), Color32::WHITE, rgb(0xA8,0xAE,0xBC), Color32::WHITE],
            Self::Black    => [Color32::BLACK,      rgb(0x0C,0x0C,0x0E), rgb(0x06,0x06,0x08), rgb(0x15,0x16,0x1A), rgb(0x20,0x22,0x28), rgb(0x31,0x34,0x3E), Color32::WHITE, rgb(0x9E,0x9E,0x9E), Color32::WHITE],
            Self::Midnight => [rgb(0x0B,0x10,0x22), rgb(0x12,0x1A,0x36), rgb(0x08,0x0C,0x1A), rgb(0x1A,0x25,0x4B), rgb(0x23,0x33,0x64), rgb(0x3C,0x56,0x99), rgb(0xF2,0xF6,0xFF), rgb(0x9C,0xAD,0xD4), rgb(0xB8,0xCC,0xFF)],
            Self::Mocha    => [rgb(0x1C,0x15,0x12), rgb(0x27,0x1D,0x18), rgb(0x14,0x0F,0x0D), rgb(0x33,0x26,0x20), rgb(0x42,0x31,0x29), rgb(0x61,0x48,0x3C), rgb(0xFD,0xF4,0xEC), rgb(0xC9,0xB4,0xA6), rgb(0xF5,0xDC,0xC8)],
            Self::Emerald  => [rgb(0x0C,0x1B,0x18), rgb(0x12,0x27,0x23), rgb(0x08,0x13,0x11), rgb(0x19,0x35,0x2F), rgb(0x21,0x46,0x3E), rgb(0x34,0x6B,0x5F), rgb(0xEC,0xFF,0xF9), rgb(0x9A,0xC9,0xBE), rgb(0xB8,0xF2,0xE3)],
            Self::Rosewood => [rgb(0x1B,0x11,0x1C), rgb(0x26,0x18,0x28), rgb(0x13,0x0C,0x14), rgb(0x32,0x20,0x35), rgb(0x42,0x2A,0x45), rgb(0x63,0x40,0x68), rgb(0xFF,0xF2,0xFA), rgb(0xCE,0xAC,0xD1), rgb(0xF5,0xCC,0xFA)],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Material { Solid, Mica, MicaAlt, Acrylic, Clear }
impl Material { pub const ALL: [Self; 5] = [Self::Solid, Self::Mica, Self::MicaAlt, Self::Acrylic, Self::Clear]; }

pub const fn default_key_order() -> [usize; TOTAL_KEYS] {
    let mut a = [0; TOTAL_KEYS];
    let mut i = 0;
    while i < TOTAL_KEYS { a[i] = i; i += 1; }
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

pub fn save_settings(s: &Settings) {
    if let Some(p) = settings_path() {
        if let Some(dir) = p.parent() { let _ = std::fs::create_dir_all(dir); }
        let _ = std::fs::write(p, s.to_text());
    }
}

pub fn load_settings() -> Settings {
    settings_path().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| Settings::from_text(&t)).unwrap_or_default()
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

impl Settings {
    pub fn to_text(&self) -> String {
        let mut s = format!("appearance={}\ndark_style={}\nmaterial={}\naccent={}\nhistory_pinned={}\nexpr_mode={}\nalways_on_top={}\nperformance_mode={}\n",
            self.appearance as usize, self.dark_style as usize, self.material as usize,
            self.accent, usize::from(self.history_pinned), usize::from(self.expr_mode), usize::from(self.always_on_top), usize::from(self.performance_mode));
        let list: Vec<String> = self.key_order.iter().map(ToString::to_string).collect();
        s.push_str(&format!("key_order={}\n", list.join(",")));
        s
    }

    pub fn from_text(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            if k == "key_order" { if let Some(o) = parse_key_order(v) { s.key_order = o; } }
            else if let Ok(n) = v.parse::<usize>() {
                match k {
                    "appearance" => if let Some(&x) = Appearance::ALL.get(n) { s.appearance = x; },
                    "dark_style" => if let Some(&x) = DarkStyle::ALL.get(n) { s.dark_style = x; },
                    "material" => if let Some(&x) = Material::ALL.get(n) { s.material = x; },
                    "accent" if n <= ACCENT_PRESETS.len() => s.accent = n,
                    "history_pinned" => s.history_pinned = n != 0,
                    "expr_mode" => s.expr_mode = n != 0,
                    "always_on_top" => s.always_on_top = n != 0,
                    "performance_mode" => s.performance_mode = n != 0,
                    _ => {}
                }
            }
        }
        s
    }
}

fn parse_key_order(s: &str) -> Option<[usize; TOTAL_KEYS]> {
    let nums: Vec<usize> = s.split(',').map(|p| p.trim().parse::<usize>().ok()).collect::<Option<Vec<_>>>()?;
    if nums.len() == TOTAL_KEYS {
        let (mut order, mut seen) = ([0; TOTAL_KEYS], [false; TOTAL_KEYS]);
        for (i, &idx) in nums.iter().enumerate() {
            if idx >= TOTAL_KEYS || seen[idx] { return None; }
            seen[idx] = true;
            order[i] = idx;
        }
        return Some(order);
    }
    None
}

static DYNAMIC_ACCENT: AtomicU32 = AtomicU32::new(0);
pub fn set_dynamic_accent(c: Color32) {
    let packed = 0xFF00_0000 | ((c.r() as u32) << 16) | ((c.g() as u32) << 8) | (c.b() as u32);
    DYNAMIC_ACCENT.store(packed, Ordering::Relaxed);
}

#[cfg(windows)]
pub fn system_accent() -> Option<Color32> {
    use std::ffi::c_void;
    const HKCU: isize = 0x8000_0001_u32 as i32 as isize;
    #[link(name = "advapi32")]
    extern "system" { fn RegGetValueW(h: isize, sub: *const u16, val: *const u16, f: u32, pt: *mut u32, d: *mut c_void, sz: *mut u32) -> i32; }
    let read_dword = |sub_str: &str, val_str: &str, argb: bool| -> Option<Color32> {
        let sub: Vec<u16> = sub_str.encode_utf16().chain(Some(0)).collect();
        let val: Vec<u16> = val_str.encode_utf16().chain(Some(0)).collect();
        let (mut v, mut sz) = (0u32, 4u32);
        let ok = unsafe { RegGetValueW(HKCU, sub.as_ptr(), val.as_ptr(), 0x10, std::ptr::null_mut(), &mut v as *mut u32 as *mut c_void, &mut sz) == 0 };
        ok.then(|| if argb { Color32::from_rgb(((v>>16)&0xFF) as u8, ((v>>8)&0xFF) as u8, (v&0xFF) as u8) } 
                   else { Color32::from_rgb((v&0xFF) as u8, ((v>>8)&0xFF) as u8, ((v>>16)&0xFF) as u8) })
    };
    read_dword(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent", "AccentColorMenu", false)
        .or_else(|| read_dword(r"Software\Microsoft\Windows\DWM", "ColorizationColor", true))
}

#[cfg(not(windows))]
pub fn system_accent() -> Option<Color32> {
    let packed = DYNAMIC_ACCENT.load(Ordering::Relaxed);
    (packed != 0).then(|| Color32::from_rgb(((packed>>16)&0xFF) as u8, ((packed>>8)&0xFF) as u8, (packed&0xFF) as u8))
}

pub fn setup_context(ctx: &egui::Context) {
    ctx.options_mut(|o| { o.max_passes = std::num::NonZeroUsize::MIN; o.reduce_texture_memory = true; o.repaint_on_widget_change = false; });
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
}
