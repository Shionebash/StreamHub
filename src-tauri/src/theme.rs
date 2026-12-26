//! Pure Rust color palettes and CSS token serialization for Broadcast Timetable
//! and legacy StreamHub themes (zero egui dependency).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    BroadcastDark,
    BroadcastLight,
    CozyDark,
    CozyLight,
    #[serde(alias = "light")]
    Postknight,
    #[serde(alias = "dark")]
    Night,
    Forest,
    Ocean,
    Sakura,
}

impl Theme {
    pub const ALL: [Theme; 9] = [
        Theme::BroadcastDark,
        Theme::BroadcastLight,
        Theme::CozyDark,
        Theme::CozyLight,
        Theme::Postknight,
        Theme::Night,
        Theme::Forest,
        Theme::Ocean,
        Theme::Sakura,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::BroadcastDark => "broadcastdark",
            Self::BroadcastLight => "broadcastlight",
            Self::CozyDark => "cozydark",
            Self::CozyLight => "cozylight",
            Self::Postknight => "postknight",
            Self::Night => "night",
            Self::Forest => "forest",
            Self::Ocean => "ocean",
            Self::Sakura => "sakura",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::BroadcastDark => "Broadcast Dark",
            Self::BroadcastLight => "Broadcast Light",
            Self::CozyDark => "Cozy Café",
            Self::CozyLight => "Cozy Milk",
            Self::Postknight => "Postknight",
            Self::Night => "Night",
            Self::Forest => "Forest",
            Self::Ocean => "Ocean",
            Self::Sakura => "Sakura",
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(self, Self::BroadcastDark | Self::CozyDark | Self::Night)
    }

    pub fn default_accent(self) -> &'static str {
        match self {
            Self::BroadcastDark => "#3b82f6",
            Self::BroadcastLight => "#1d4ed8",
            Self::CozyDark => "#ff8fab",
            Self::CozyLight => "#f06a8e",
            Self::Postknight => "#e0553a",
            Self::Night => "#9d78f5",
            Self::Forest => "#2eb86a",
            Self::Ocean => "#1e6fd0",
            Self::Sakura => "#d0407a",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomColors {
    pub bg: Option<String>,
    pub surface: Option<String>,
    pub accent: Option<String>,
    pub live: Option<String>,
    pub secondary: Option<String>,
    pub text: Option<String>,
}

impl CustomColors {
    pub fn is_empty(&self) -> bool {
        self.bg.is_none()
            && self.surface.is_none()
            && self.accent.is_none()
            && self.live.is_none()
            && self.secondary.is_none()
            && self.text.is_none()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8, pub u8);

impl Rgb {
    pub const WHITE: Self = Self(255, 255, 255, 255);
    pub const BLACK: Self = Self(0, 0, 0, 255);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self(r, g, b, 255)
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self(r, g, b, a)
    }

    pub fn to_css(self) -> String {
        if self.3 == 255 {
            format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
        } else {
            let alpha = (self.3 as f32 / 255.0).clamp(0.0, 1.0);
            format!("rgba({}, {}, {}, {:.3})", self.0, self.1, self.2, alpha)
        }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Rgb,
    pub surface: Rgb,
    pub surface2: Rgb,
    pub surface3: Rgb,
    pub border: Rgb,
    pub border2: Rgb,
    pub text: Rgb,
    pub muted: Rgb,
    pub dim: Rgb,
    pub accent: Rgb,
    pub accent_weak: Rgb,
    pub accent_mid: Rgb,
    pub on_accent: Rgb,
    pub green: Rgb,
    pub red: Rgb,
    pub gold: Rgb,
    pub blue: Rgb,
    pub rail_bg: Rgb,
    pub rail_surface: Rgb,
    pub rail_border: Rgb,
    pub rail_text: Rgb,
    pub rail_muted: Rgb,
    pub rail_dim: Rgb,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeTokens {
    pub theme_id: String,
    pub label: String,
    pub is_dark: bool,
    pub bg: String,
    pub surface: String,
    pub surface2: String,
    pub surface3: String,
    pub border: String,
    pub border2: String,
    pub text: String,
    pub muted: String,
    pub dim: String,
    pub accent: String,
    pub accent_weak: String,
    pub accent_mid: String,
    pub on_accent: String,
    pub green: String,
    pub red: String,
    pub gold: String,
    pub blue: String,
    pub rail_bg: String,
    pub rail_surface: String,
    pub rail_border: String,
    pub rail_text: String,
    pub rail_muted: String,
    pub rail_dim: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemePreview {
    pub id: String,
    pub label: String,
    pub is_dark: bool,
    pub default_accent: String,
    pub rail_bg: String,
    pub bg: String,
    pub surface: String,
    pub accent: String,
    pub red: String,
}

pub fn palette(theme: Theme, accent: Rgb) -> Palette {
    let (r, g, b) = (accent.0, accent.1, accent.2);
    let on_accent = readable_on(accent);
    let alpha = |value: u8, a: u8| Rgb::rgba(value, value, value, a);
    match theme {
        Theme::BroadcastDark => Palette {
            bg: Rgb::rgb(12, 16, 24),
            surface: Rgb::rgb(20, 27, 38),
            surface2: Rgb::rgb(28, 37, 53),
            surface3: Rgb::rgb(37, 49, 71),
            border: Rgb::rgb(37, 50, 72),
            border2: Rgb::rgb(55, 73, 102),
            text: Rgb::rgb(241, 245, 249),
            muted: Rgb::rgb(163, 179, 201),
            dim: Rgb::rgb(117, 135, 161),
            accent,
            accent_weak: Rgb::rgba(r, g, b, 32),
            accent_mid: Rgb::rgba(r, g, b, 64),
            on_accent,
            green: Rgb::rgb(52, 211, 153),
            red: Rgb::rgb(232, 69, 44),
            gold: Rgb::rgb(251, 191, 36),
            blue: Rgb::rgb(96, 165, 250),
            rail_bg: Rgb::rgb(16, 27, 46),
            rail_surface: Rgb::rgb(24, 39, 66),
            rail_border: Rgb::rgb(30, 47, 76),
            rail_text: Rgb::rgb(241, 245, 249),
            rail_muted: Rgb::rgb(159, 179, 206),
            rail_dim: Rgb::rgb(107, 130, 163),
        },
        Theme::BroadcastLight => Palette {
            bg: Rgb::rgb(244, 242, 236),
            surface: Rgb::WHITE,
            surface2: Rgb::rgb(234, 230, 221),
            surface3: Rgb::rgb(221, 216, 204),
            border: Rgb::rgb(212, 206, 193),
            border2: Rgb::rgb(189, 182, 166),
            text: Rgb::rgb(20, 25, 35),
            muted: Rgb::rgb(78, 86, 102),
            dim: Rgb::rgb(107, 114, 128),
            accent,
            accent_weak: Rgb::rgba(r, g, b, 24),
            accent_mid: Rgb::rgba(r, g, b, 48),
            on_accent,
            green: Rgb::rgb(15, 118, 110),
            red: Rgb::rgb(200, 50, 28),
            gold: Rgb::rgb(180, 83, 9),
            blue: Rgb::rgb(29, 78, 216),
            rail_bg: Rgb::rgb(20, 32, 56),
            rail_surface: Rgb::rgb(30, 47, 80),
            rail_border: Rgb::rgb(36, 52, 82),
            rail_text: Rgb::rgb(248, 250, 252),
            rail_muted: Rgb::rgb(179, 195, 220),
            rail_dim: Rgb::rgb(127, 149, 184),
        },
        Theme::CozyDark => Palette {
            bg: Rgb::rgb(23, 19, 30),
            surface: Rgb::rgb(34, 28, 43),
            surface2: Rgb::rgb(45, 37, 56),
            surface3: Rgb::rgb(57, 47, 71),
            border: Rgb::rgba(255, 214, 232, 24),
            border2: Rgb::rgba(255, 214, 232, 48),
            text: Rgb::rgb(248, 241, 247),
            muted: Rgb::rgb(188, 171, 192),
            dim: Rgb::rgb(138, 122, 146),
            accent,
            accent_weak: Rgb::rgba(r, g, b, 34),
            accent_mid: Rgb::rgba(r, g, b, 68),
            on_accent,
            green: Rgb::rgb(124, 232, 196),
            red: Rgb::rgb(255, 122, 158),
            gold: Rgb::rgb(255, 209, 102),
            blue: Rgb::rgb(156, 200, 255),
            rail_bg: Rgb::rgb(21, 17, 30),
            rail_surface: Rgb::rgb(37, 30, 50),
            rail_border: Rgb::rgb(52, 42, 68),
            rail_text: Rgb::rgb(248, 241, 247),
            rail_muted: Rgb::rgb(188, 171, 192),
            rail_dim: Rgb::rgb(138, 122, 146),
        },
        Theme::CozyLight => Palette {
            bg: Rgb::rgb(255, 249, 245),
            surface: Rgb::WHITE,
            surface2: Rgb::rgb(252, 239, 244),
            surface3: Rgb::rgb(245, 226, 235),
            border: Rgb::rgba(186, 118, 148, 34),
            border2: Rgb::rgba(186, 118, 148, 62),
            text: Rgb::rgb(54, 37, 48),
            muted: Rgb::rgb(134, 102, 118),
            dim: Rgb::rgb(182, 154, 168),
            accent,
            accent_weak: Rgb::rgba(r, g, b, 28),
            accent_mid: Rgb::rgba(r, g, b, 52),
            on_accent,
            green: Rgb::rgb(47, 184, 138),
            red: Rgb::rgb(232, 85, 122),
            gold: Rgb::rgb(228, 168, 64),
            blue: Rgb::rgb(92, 148, 236),
            rail_bg: Rgb::rgb(38, 28, 40),
            rail_surface: Rgb::rgb(56, 42, 58),
            rail_border: Rgb::rgb(72, 54, 74),
            rail_text: Rgb::rgb(252, 245, 248),
            rail_muted: Rgb::rgb(206, 182, 194),
            rail_dim: Rgb::rgb(158, 132, 146),
        },
        Theme::Postknight => Palette {
            bg: Rgb::rgb(250, 246, 238),
            surface: Rgb::WHITE,
            surface2: Rgb::rgb(244, 240, 230),
            surface3: Rgb::rgb(237, 232, 220),
            border: Rgb::rgba(140, 110, 80, 31),
            border2: Rgb::rgba(140, 110, 80, 56),
            text: Rgb::rgb(42, 34, 24),
            muted: Rgb::rgb(122, 110, 94),
            dim: Rgb::rgb(191, 176, 154),
            accent,
            accent_weak: Rgb::rgba(r, g, b, 24),
            accent_mid: Rgb::rgba(r, g, b, 44),
            on_accent,
            green: Rgb::rgb(63, 184, 90),
            red: Rgb::rgb(224, 85, 58),
            gold: Rgb::rgb(240, 168, 48),
            blue: Rgb::rgb(58, 138, 240),
            rail_bg: Rgb::rgb(32, 28, 26),
            rail_surface: Rgb::rgb(48, 42, 38),
            rail_border: Rgb::rgb(66, 56, 50),
            rail_text: Rgb::rgb(248, 244, 236),
            rail_muted: Rgb::rgb(196, 184, 168),
            rail_dim: Rgb::rgb(148, 136, 120),
        },
        Theme::Night => Palette {
            bg: Rgb::rgb(13, 15, 24),
            surface: Rgb::rgb(19, 22, 37),
            surface2: Rgb::rgb(26, 29, 48),
            surface3: Rgb::rgb(34, 38, 60),
            border: alpha(255, 18),
            border2: alpha(255, 36),
            text: Rgb::rgb(232, 232, 245),
            muted: Rgb::rgb(122, 125, 154),
            dim: Rgb::rgb(58, 61, 88),
            accent,
            accent_weak: Rgb::rgba(r, g, b, 22),
            accent_mid: Rgb::rgba(r, g, b, 48),
            on_accent,
            green: Rgb::rgb(74, 222, 123),
            red: Rgb::rgb(245, 101, 101),
            gold: Rgb::rgb(240, 192, 64),
            blue: Rgb::rgb(96, 165, 250),
            rail_bg: Rgb::rgb(16, 19, 32),
            rail_surface: Rgb::rgb(26, 30, 50),
            rail_border: Rgb::rgb(38, 44, 70),
            rail_text: Rgb::rgb(232, 232, 245),
            rail_muted: Rgb::rgb(162, 166, 196),
            rail_dim: Rgb::rgb(112, 116, 146),
        },
        Theme::Forest => Palette {
            bg: Rgb::rgb(240, 245, 238),
            surface: Rgb::WHITE,
            surface2: Rgb::rgb(232, 240, 229),
            surface3: Rgb::rgb(221, 232, 216),
            border: Rgb::rgba(60, 110, 60, 31),
            border2: Rgb::rgba(60, 110, 60, 56),
            text: Rgb::rgb(26, 40, 24),
            muted: Rgb::rgb(90, 112, 88),
            dim: Rgb::rgb(152, 176, 150),
            accent,
            accent_weak: Rgb::rgba(r, g, b, 24),
            accent_mid: Rgb::rgba(r, g, b, 44),
            on_accent,
            green: Rgb::rgb(46, 184, 106),
            red: Rgb::rgb(224, 85, 58),
            gold: Rgb::rgb(212, 160, 32),
            blue: Rgb::rgb(58, 138, 240),
            rail_bg: Rgb::rgb(20, 36, 26),
            rail_surface: Rgb::rgb(30, 52, 38),
            rail_border: Rgb::rgb(42, 68, 52),
            rail_text: Rgb::rgb(240, 248, 242),
            rail_muted: Rgb::rgb(174, 200, 180),
            rail_dim: Rgb::rgb(122, 150, 128),
        },
        Theme::Ocean => Palette {
            bg: Rgb::rgb(238, 244, 251),
            surface: Rgb::WHITE,
            surface2: Rgb::rgb(228, 238, 248),
            surface3: Rgb::rgb(216, 232, 244),
            border: Rgb::rgba(40, 90, 150, 31),
            border2: Rgb::rgba(40, 90, 150, 56),
            text: Rgb::rgb(14, 30, 53),
            muted: Rgb::rgb(74, 104, 136),
            dim: Rgb::rgb(154, 184, 216),
            accent,
            accent_weak: Rgb::rgba(r, g, b, 24),
            accent_mid: Rgb::rgba(r, g, b, 44),
            on_accent,
            green: Rgb::rgb(42, 184, 122),
            red: Rgb::rgb(224, 85, 58),
            gold: Rgb::rgb(224, 152, 32),
            blue: Rgb::rgb(30, 111, 208),
            rail_bg: Rgb::rgb(16, 30, 52),
            rail_surface: Rgb::rgb(24, 44, 76),
            rail_border: Rgb::rgb(34, 58, 96),
            rail_text: Rgb::rgb(240, 246, 252),
            rail_muted: Rgb::rgb(172, 194, 220),
            rail_dim: Rgb::rgb(120, 148, 182),
        },
        Theme::Sakura => Palette {
            bg: Rgb::rgb(253, 245, 247),
            surface: Rgb::WHITE,
            surface2: Rgb::rgb(248, 238, 242),
            surface3: Rgb::rgb(240, 224, 232),
            border: Rgb::rgba(180, 80, 120, 31),
            border2: Rgb::rgba(180, 80, 120, 56),
            text: Rgb::rgb(42, 21, 32),
            muted: Rgb::rgb(138, 88, 112),
            dim: Rgb::rgb(200, 160, 184),
            accent,
            accent_weak: Rgb::rgba(r, g, b, 24),
            accent_mid: Rgb::rgba(r, g, b, 44),
            on_accent,
            green: Rgb::rgb(80, 184, 112),
            red: Rgb::rgb(224, 85, 58),
            gold: Rgb::rgb(224, 152, 48),
            blue: Rgb::rgb(72, 120, 224),
            rail_bg: Rgb::rgb(40, 22, 34),
            rail_surface: Rgb::rgb(58, 34, 50),
            rail_border: Rgb::rgb(78, 46, 66),
            rail_text: Rgb::rgb(252, 242, 246),
            rail_muted: Rgb::rgb(212, 178, 194),
            rail_dim: Rgb::rgb(164, 128, 146),
        },
    }
}

pub fn palette_with_overrides(theme: Theme, accent_hex: &str, overrides: &CustomColors) -> Palette {
    let base_accent = parse_rgb(accent_hex).unwrap_or(Rgb::rgb(59, 130, 246));
    let effective_accent = overrides
        .accent
        .as_deref()
        .and_then(parse_rgb)
        .unwrap_or(base_accent);
    let mut p = palette(theme, effective_accent);

    if let Some(bg) = overrides.bg.as_deref().and_then(parse_rgb) {
        p.bg = bg;
        if is_color_dark(bg) {
            p.rail_bg = lerp_color(bg, Rgb::rgb(16, 27, 46), 0.55);
            p.rail_surface = lerp_color(p.rail_bg, Rgb::WHITE, 0.08);
            p.rail_border = lerp_color(p.rail_bg, Rgb::WHITE, 0.14);
            p.rail_text = Rgb::rgb(241, 245, 249);
            p.rail_muted = Rgb::rgb(159, 179, 206);
            p.rail_dim = Rgb::rgb(107, 130, 163);
        }
    }
    if let Some(surface) = overrides.surface.as_deref().and_then(parse_rgb) {
        let dark_surface = is_color_dark(surface);
        let shift = if dark_surface { Rgb::WHITE } else { Rgb::BLACK };
        p.surface = surface;
        p.surface2 = lerp_color(surface, shift, if dark_surface { 0.06 } else { 0.04 });
        p.surface3 = lerp_color(surface, shift, if dark_surface { 0.13 } else { 0.09 });
        p.border = with_alpha(shift, if dark_surface { 0.10 } else { 0.12 });
        p.border2 = with_alpha(shift, if dark_surface { 0.20 } else { 0.22 });
    }
    if let Some(text) = overrides.text.as_deref().and_then(parse_rgb) {
        p.text = text;
        p.muted = lerp_color(text, p.bg, 0.34);
        p.dim = lerp_color(text, p.bg, 0.56);
    }
    if let Some(live) = overrides.live.as_deref().and_then(parse_rgb) {
        p.red = live;
    }
    if let Some(secondary) = overrides.secondary.as_deref().and_then(parse_rgb) {
        p.green = secondary;
    }
    p
}

pub fn tokens_for(theme: Theme, accent_hex: &str, overrides: &CustomColors) -> ThemeTokens {
    let p = palette_with_overrides(theme, accent_hex, overrides);
    ThemeTokens {
        theme_id: theme.id().to_string(),
        label: theme.label().to_string(),
        is_dark: is_color_dark(p.bg),
        bg: p.bg.to_css(),
        surface: p.surface.to_css(),
        surface2: p.surface2.to_css(),
        surface3: p.surface3.to_css(),
        border: p.border.to_css(),
        border2: p.border2.to_css(),
        text: p.text.to_css(),
        muted: p.muted.to_css(),
        dim: p.dim.to_css(),
        accent: p.accent.to_css(),
        accent_weak: p.accent_weak.to_css(),
        accent_mid: p.accent_mid.to_css(),
        on_accent: p.on_accent.to_css(),
        green: p.green.to_css(),
        red: p.red.to_css(),
        gold: p.gold.to_css(),
        blue: p.blue.to_css(),
        rail_bg: p.rail_bg.to_css(),
        rail_surface: p.rail_surface.to_css(),
        rail_border: p.rail_border.to_css(),
        rail_text: p.rail_text.to_css(),
        rail_muted: p.rail_muted.to_css(),
        rail_dim: p.rail_dim.to_css(),
    }
}

pub fn all_theme_previews() -> Vec<ThemePreview> {
    Theme::ALL
        .iter()
        .map(|&theme| {
            let accent = parse_rgb(theme.default_accent()).unwrap_or(Rgb::rgb(59, 130, 246));
            let p = palette(theme, accent);
            ThemePreview {
                id: theme.id().to_string(),
                label: theme.label().to_string(),
                is_dark: theme.is_dark(),
                default_accent: theme.default_accent().to_string(),
                rail_bg: p.rail_bg.to_hex(),
                bg: p.bg.to_hex(),
                surface: p.surface.to_hex(),
                accent: p.accent.to_hex(),
                red: p.red.to_hex(),
            }
        })
        .collect()
}

pub fn parse_rgb(hex: &str) -> Option<Rgb> {
    crate::config::parse_hex_rgb(hex).map(|[r, g, b]| Rgb::rgb(r, g, b))
}

pub fn is_color_dark(c: Rgb) -> bool {
    let luma = (0.2126 * c.0 as f32 + 0.7152 * c.1 as f32 + 0.0722 * c.2 as f32) / 255.0;
    luma < 0.45
}

pub fn readable_on(color: Rgb) -> Rgb {
    let luminance =
        (0.2126 * color.0 as f32 + 0.7152 * color.1 as f32 + 0.0722 * color.2 as f32) / 255.0;
    if luminance > 0.58 {
        Rgb::rgb(17, 17, 20)
    } else {
        Rgb::WHITE
    }
}

pub fn with_alpha(color: Rgb, alpha: f32) -> Rgb {
    Rgb::rgba(
        color.0,
        color.1,
        color.2,
        (color.3 as f32 * alpha.clamp(0.0, 1.0)).round() as u8,
    )
}

pub fn lerp_color(from: Rgb, to: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Rgb::rgba(
        mix(from.0, to.0),
        mix(from.1, to.1),
        mix(from.2, to.2),
        mix(from.3, to.3),
    )
}
