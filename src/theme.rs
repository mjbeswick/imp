//! Named palettes and the one-line state file that remembers the choice.

use std::path::PathBuf;

/// Colour slots, in the order every theme lists them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    Text,
    User,
    Muted,
    Border,
    Accent,
    Tool,
    Success,
    Error,
    Code,
    Link,
    /// A background, for the highlighted picker row.
    Select,
    /// The window's background: dark for dark themes, white for light ones.
    /// The panel fill is a shade of it, so it is not drawn itself.
    Background,
    /// Caution, such as the reasoning effort. Each theme has its own amber,
    /// darker on a light window so that it reads on the window and the highlight.
    Warning,
}

pub struct Theme {
    pub name: &'static str,
    /// RGB per `Slot`. The 256-colour fallback is computed from it.
    pub rgb: [[u8; 3]; 13],
}

impl Theme {
    pub fn rgb(&self, slot: Slot) -> [u8; 3] {
        self.rgb[slot as usize]
    }

    /// Light themes have a white window; their text is dark.
    pub fn is_light(&self) -> bool {
        let [r, g, b] = self.rgb(Slot::Background);
        r as u32 * 3 + g as u32 * 6 + b as u32 > 1275
    }

    /// The composer and menu fill: a shade of the window, lighter on a dark
    /// window and darker on a light one.
    pub fn panel(&self) -> [u8; 3] {
        // Five per cent of the way from the window to white (dark) or black (light).
        let window = self.rgb(Slot::Background);
        let target = if self.is_light() { 0.0 } else { 255.0 };
        window.map(|c| (c as f32 + (target - c as f32) * 0.05).round() as u8)
    }
}

pub const THEMES: &[Theme] = &[
    Theme {
        name: "default",
        rgb: [
            [0xe6, 0xe6, 0xe6],
            [0x8f, 0xbf, 0xff],
            [0x9e, 0x9e, 0x9e],
            [0x3a, 0x3f, 0x47],
            [0xd7, 0xa6, 0x5a],
            [0x7f, 0xc8, 0xa0],
            [0x7f, 0xd6, 0x8f],
            [0xff, 0x74, 0x74],
            [0xc4, 0x9b, 0xff],
            [0x6f, 0xc3, 0xff],
            [0x24, 0x32, 0x4a],
            [0x1a, 0x1c, 0x22],
            [0xe0, 0xaf, 0x68],
        ],
    },
    Theme {
        name: "default-light",
        rgb: [
            [0x1f, 0x23, 0x28],
            [0x0b, 0x5c, 0xad],
            [0x66, 0x6e, 0x78],
            [0xd0, 0xd7, 0xde],
            [0x95, 0x64, 0x00],
            [0x11, 0x63, 0x29],
            [0x17, 0x72, 0x32],
            [0xcf, 0x22, 0x2e],
            [0x72, 0x46, 0xc4],
            [0x09, 0x69, 0xda],
            [0xdd, 0xf4, 0xff],
            [0xff, 0xff, 0xff],
            [0x99, 0x5b, 0x00],
        ],
    },
    Theme {
        name: "solarized-dark",
        rgb: [
            [0x93, 0xa1, 0xa1],
            [0x4d, 0xa0, 0xda],
            [0x8c, 0x9b, 0x9f],
            [0x0e, 0x45, 0x52],
            [0xbc, 0x94, 0x17],
            [0x39, 0xa8, 0x9f],
            [0x8f, 0xa1, 0x14],
            [0xe8, 0x76, 0x74],
            [0xe1, 0x74, 0xa9],
            [0x8f, 0x93, 0xd2],
            [0x07, 0x36, 0x42],
            [0x00, 0x2b, 0x36],
            [0xe0, 0xaf, 0x68],
        ],
    },
    Theme {
        name: "solarized-light",
        rgb: [
            [0x56, 0x6c, 0x73],
            [0x1e, 0x6d, 0xa5],
            [0x61, 0x6a, 0x6a],
            [0xe4, 0xdc, 0xc4],
            [0x72, 0x56, 0x00],
            [0x1e, 0x72, 0x6c],
            [0x60, 0x6e, 0x00],
            [0xc2, 0x2c, 0x29],
            [0xb8, 0x2f, 0x71],
            [0x55, 0x59, 0x9b],
            [0xee, 0xe8, 0xd5],
            [0xff, 0xff, 0xff],
            [0x96, 0x59, 0x00],
        ],
    },
    Theme {
        name: "gruvbox-dark",
        rgb: [
            [0xeb, 0xdb, 0xb2],
            [0x88, 0xa9, 0x9c],
            [0xab, 0xa0, 0x94],
            [0x50, 0x49, 0x45],
            [0xfa, 0xbd, 0x2f],
            [0x8e, 0xc0, 0x7c],
            [0xb8, 0xbb, 0x26],
            [0xfc, 0x7c, 0x6d],
            [0xd6, 0x8d, 0xa1],
            [0x88, 0xa9, 0x9c],
            [0x3c, 0x38, 0x36],
            [0x28, 0x28, 0x28],
            [0xe0, 0xaf, 0x68],
        ],
    },
    Theme {
        name: "gruvbox-light",
        rgb: [
            [0x3c, 0x38, 0x36],
            [0x07, 0x66, 0x78],
            [0x65, 0x5a, 0x51],
            [0xd5, 0xc4, 0xa1],
            [0x72, 0x4a, 0x0d],
            [0x39, 0x6b, 0x4d],
            [0x67, 0x63, 0x0c],
            [0x9d, 0x00, 0x06],
            [0x72, 0x32, 0x5a],
            [0x07, 0x66, 0x78],
            [0xeb, 0xdb, 0xb2],
            [0xff, 0xff, 0xff],
            [0x73, 0x44, 0x00],
        ],
    },
    Theme {
        name: "catppuccin-mocha",
        rgb: [
            [0xcd, 0xd6, 0xf4],
            [0x89, 0xb4, 0xfa],
            [0x96, 0x9a, 0xae],
            [0x45, 0x47, 0x5a],
            [0xf9, 0xe2, 0xaf],
            [0x94, 0xe2, 0xd5],
            [0xa6, 0xe3, 0xa1],
            [0xf3, 0x8b, 0xa8],
            [0xcb, 0xa6, 0xf7],
            [0x89, 0xdc, 0xeb],
            [0x31, 0x32, 0x44],
            [0x1e, 0x1e, 0x2e],
            [0xe0, 0xaf, 0x68],
        ],
    },
    Theme {
        name: "catppuccin-latte",
        rgb: [
            [0x4b, 0x4e, 0x68],
            [0x13, 0x41, 0x9b],
            [0x56, 0x58, 0x63],
            [0xcc, 0xd0, 0xda],
            [0x4c, 0x30, 0x0a],
            [0x10, 0x63, 0x68],
            [0x29, 0x66, 0x1c],
            [0xb2, 0x0d, 0x30],
            [0x71, 0x2f, 0xc6],
            [0x02, 0x60, 0x85],
            [0xcc, 0xd0, 0xda],
            [0xff, 0xff, 0xff],
            [0x4f, 0x2f, 0x00],
        ],
    },
    Theme {
        name: "tokyo-night",
        rgb: [
            [0xc0, 0xca, 0xf5],
            [0x7a, 0xa2, 0xf7],
            [0x98, 0x9e, 0xb7],
            [0x3b, 0x42, 0x61],
            [0xe0, 0xaf, 0x68],
            [0x7d, 0xcf, 0xff],
            [0x9e, 0xce, 0x6a],
            [0xf7, 0x76, 0x8e],
            [0xbc, 0x9c, 0xf7],
            [0x2c, 0xc4, 0xde],
            [0x28, 0x34, 0x57],
            [0x1a, 0x1b, 0x26],
            [0xe0, 0xaf, 0x68],
        ],
    },
    Theme {
        name: "nord",
        rgb: [
            [0xd8, 0xde, 0xe9],
            [0x8f, 0xc4, 0xd3],
            [0xa7, 0xaf, 0xc0],
            [0x4c, 0x56, 0x6a],
            [0xeb, 0xcb, 0x8b],
            [0x9a, 0xc3, 0xc2],
            [0xab, 0xc4, 0x96],
            [0xd8, 0x9f, 0xa4],
            [0xc3, 0xa5, 0xbd],
            [0x9d, 0xb6, 0xcf],
            [0x3b, 0x42, 0x52],
            [0x2e, 0x34, 0x40],
            [0xe0, 0xaf, 0x68],
        ],
    },
    // Colour off; the slots are never read.
    Theme {
        name: "mono",
        rgb: [[0, 0, 0]; 13],
    },
];

/// The nearest xterm 256-colour index: the 6×6×6 cube or the grey ramp.
/// A quiet background in a slot's hue: dark on dark themes, pale on light.
/// Light text means a dark theme.
pub fn tint(c: [u8; 3], text: [u8; 3]) -> [u8; 3] {
    tint_by(c, text, 1)
}

/// White on dark themes, black on light: the text for changed words.
pub fn strong_text(text: [u8; 3]) -> [u8; 3] {
    if text.iter().map(|&v| v as u32).sum::<u32>() > 384 { [255; 3] } else { [0; 3] }
}

/// `tint` at `n` times the strength: 2 marks the changed words of a diff.
pub fn tint_by(c: [u8; 3], text: [u8; 3], n: u32) -> [u8; 3] {
    let dark = text.iter().map(|&v| v as u32).sum::<u32>() > 384;
    c.map(|v| if dark { (v as u32 * 22 * n / 100) as u8 } else { (255 - (255 - v as u32) * 12 * n / 100) as u8 })
}

/// `tint_256` one cube step stronger, for changed words, with white or
/// black text: the theme's text colour is too faint on it in some themes.
pub fn tint_256_strong(c: [u8; 3], text: [u8; 3]) -> (u8, u8) {
    let (bg, _) = tint_256(c, text);
    let dark = text.iter().map(|&v| v as u32).sum::<u32>() > 384;
    let i = bg - 16;
    let step = |v: u8| if dark { (v + 1).min(5) } else { v.saturating_sub(1) };
    let (r, g, b) = (i / 36, i / 6 % 6, i % 6);
    // Only the strong channels move, so the hue stays.
    let lift = |v: u8, base: u8| if v != base { step(v) } else { v };
    let base = if dark { 0 } else { 5 };
    let bg = 16 + 36 * lift(r, base) + 6 * lift(g, base) + lift(b, base);
    // A lifted cube colour can be bright even on a dark theme: whichever of
    // white and black reads better on it.
    let on = from_256(bg);
    let fg = if contrast([255; 3], on) >= contrast([0; 3], on) { 231 } else { 16 };
    (bg, fg)
}

/// WCAG contrast ratio between two colours.
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let lum = |c: [u8; 3]| {
        let f = |v: u8| {
            let v = v as f64 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The 256-colour cube or grey ramp entry as RGB.
pub fn from_256(i: u8) -> [u8; 3] {
    const STEPS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    if i >= 232 {
        [8 + 10 * (i - 232); 3]
    } else if i >= 16 {
        let i = i - 16;
        [STEPS[(i / 36) as usize], STEPS[(i / 6 % 6) as usize], STEPS[(i % 6) as usize]]
    } else {
        [0x80; 3]
    }
}

/// `tint` for 256 colours, as (background, text). The nearest entry turns
/// every tint grey, so the hue is kept by lifting the slot's strong channels
/// one cube step. That step is bright on dark themes, so the text goes white.
pub fn tint_256(c: [u8; 3], text: [u8; 3]) -> (u8, u8) {
    let dark = text.iter().map(|&v| v as u32).sum::<u32>() > 384;
    let max = *c.iter().max().unwrap_or(&0) as u32;
    let [r, g, b] = c.map(|v| {
        let strong = v as u32 * 10 >= max * 8;
        match (dark, strong) {
            (true, true) => 1,
            (true, false) => 0,
            (false, true) => 5,
            (false, false) => 4,
        }
    });
    (16 + 36 * r + 6 * g + b, if dark { 231 } else { to_256(text) })
}

pub fn to_256([r, g, b]: [u8; 3]) -> u8 {
    const STEPS: [i32; 6] = [0, 95, 135, 175, 215, 255];
    let near = |v: u8| {
        (0..6)
            .min_by_key(|&i| (STEPS[i] - v as i32).abs())
            .unwrap_or(0)
    };
    let (ri, gi, bi) = (near(r), near(g), near(b));
    let dist = |c: [i32; 3]| {
        (c[0] - r as i32).pow(2) + (c[1] - g as i32).pow(2) + (c[2] - b as i32).pow(2)
    };
    let cube = dist([STEPS[ri], STEPS[gi], STEPS[bi]]);
    let mean = (r as i32 + g as i32 + b as i32) / 3;
    let step = ((mean - 8).max(0) / 10).min(23);
    let grey = 8 + 10 * step;
    if dist([grey; 3]) < cube {
        232 + step as u8
    } else {
        16 + 36 * ri as u8 + 6 * gi as u8 + bi as u8
    }
}

fn state_path() -> PathBuf {
    crate::config::dirs_state().join("imp").join("theme")
}

/// The terminal background, once guessed. Light when true.
static LIGHT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Record what the chat learned from the terminal itself.
pub fn set_light(light: bool) {
    let _ = LIGHT.set(light);
}

/// The saved theme name, if it names a real theme.
pub fn saved() -> Option<&'static Theme> {
    let name = std::fs::read_to_string(state_path()).unwrap_or_default();
    by_name(name.trim())
}

pub fn load() -> &'static Theme {
    let light = LIGHT.get().copied().or_else(|| {
        std::env::var("COLORFGBG").ok().and_then(|v| light_from_colorfgbg(&v))
    });
    pick(saved(), light.unwrap_or(false))
}

/// A saved choice wins; otherwise the default that suits the background.
fn pick(saved: Option<&'static Theme>, light: bool) -> &'static Theme {
    saved.unwrap_or_else(|| {
        let name = if light { "default-light" } else { "default" };
        by_name(name).unwrap_or(&THEMES[0])
    })
}

/// `COLORFGBG` is `fg;bg`; background 7 or 15 is a light terminal.
pub fn light_from_colorfgbg(value: &str) -> Option<bool> {
    let bg: u8 = value.rsplit(';').next()?.trim().parse().ok()?;
    Some(matches!(bg, 7 | 15))
}

/// An OSC 11 reply, `ESC ] 11 ; rgb:RRRR/GGGG/BBBB`, as light or dark.
pub fn light_from_osc(reply: &[u8]) -> Option<bool> {
    let text = String::from_utf8_lossy(reply);
    let rgb = text.split("rgb:").nth(1)?;
    let mut parts = rgb.split('/');
    let mut channel = || {
        let hex: String = parts.next()?.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        let max = 16f64.powi(hex.len() as i32) - 1.0;
        Some(u32::from_str_radix(&hex, 16).ok()? as f64 / max)
    };
    let (r, g, b) = (channel()?, channel()?, channel()?);
    Some(0.2126 * r + 0.7152 * g + 0.0722 * b > 0.5)
}

pub fn by_name(name: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|t| t.name == name)
}

pub fn names() -> Vec<&'static str> {
    THEMES.iter().map(|t| t.name).collect()
}

pub fn save(name: &str) -> Result<(), String> {
    // Tests must never change the user's saved theme.
    if cfg!(test) {
        return Ok(());
    }
    let path = state_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, name).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_text_reads_on_its_tint() {
        for t in THEMES {
            let fg = t.rgb(Slot::Text);
            for slot in [Slot::Success, Slot::Error] {
                let bg = tint(t.rgb(slot), fg);
                let true_c = contrast(fg, bg);
                let (b256, f256) = tint_256(t.rgb(slot), fg);
                let bg256 = from_256(b256);
                let fb_c = contrast(from_256(f256), bg256);
                assert!(true_c >= 4.5 && fb_c >= 4.5, "{} {slot:?}", t.name);
            }
            // Added and removed must still differ where only 256 colours exist.
            let (add, del) = (tint_256(t.rgb(Slot::Success), fg).0, tint_256(t.rgb(Slot::Error), fg).0);
            if t.rgb(Slot::Success) != t.rgb(Slot::Error) {
                assert_ne!(add, del, "{}: + and - share a 256 background", t.name);
            }
        }
    }

    #[test]
    fn inline_code_reads_on_its_tint() {
        for t in THEMES.iter().filter(|t| t.name != "mono") {
            let (code, fg) = (t.rgb(Slot::Code), t.rgb(Slot::Text));
            let (b256, f256) = tint_256(code, fg);
            let true_c = contrast(fg, tint(code, fg));
            let fb_c = contrast(from_256(f256), from_256(b256));
            assert!(true_c >= 4.5 && fb_c >= 4.5, "{}: {true_c:.1} {fb_c:.1}", t.name);
        }
    }

    #[test]
    fn every_panel_is_a_shade_of_its_window() {
        let sum = |c: [u8; 3]| c.iter().map(|&v| v as u32).sum::<u32>();
        for t in THEMES.iter().filter(|t| t.name != "mono") {
            let light = t.name.ends_with("-light") || t.name == "catppuccin-latte";
            assert_eq!(t.is_light(), light, "{}: window is not its theme's light or dark", t.name);
            let (window, panel) = (t.rgb(Slot::Background), t.panel());
            assert_ne!(panel, window, "{}: the panel is the window", t.name);
            if light {
                assert!(sum(panel) < sum(window), "{}: the light panel is not darker", t.name);
            } else {
                assert!(sum(panel) > sum(window), "{}: the dark panel is not lighter", t.name);
            }
        }
    }

    #[test]
    fn every_text_colour_reads_on_the_window_and_the_highlight() {
        let text = [Slot::Text, Slot::User, Slot::Muted, Slot::Accent, Slot::Tool, Slot::Success, Slot::Error, Slot::Code, Slot::Link];
        let mut failures = Vec::new();
        for t in THEMES.iter().filter(|t| t.name != "mono") {
            for (on, bg) in [("window", t.rgb(Slot::Background)), ("select", t.rgb(Slot::Select))] {
                for slot in text {
                    let fg = t.rgb(slot);
                    let true_c = contrast(fg, bg);
                    let fb_c = contrast(from_256(to_256(fg)), from_256(to_256(bg)));
                    if true_c < 4.5 || fb_c < 4.5 {
                        failures.push(format!("{} {slot:?} on {on}: {true_c:.2} / 256 {fb_c:.2}", t.name));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "below 4.5:1:\n{}", failures.join("\n"));
    }

    #[test]
    fn every_warning_colour_reads_on_the_window_and_the_highlight() {
        let mut failures = Vec::new();
        for t in THEMES.iter().filter(|t| t.name != "mono") {
            let warn = t.rgb(Slot::Warning);
            for (on, bg) in [("window", t.rgb(Slot::Background)), ("select", t.rgb(Slot::Select))] {
                let c = contrast(warn, bg);
                if c < 4.5 {
                    failures.push(format!("{} warning on {on}: {c:.2}", t.name));
                }
            }
        }
        assert!(failures.is_empty(), "below 4.5:1:\n{}", failures.join("\n"));
    }

    #[test]
    fn every_warning_colour_is_amber() {
        for t in THEMES.iter().filter(|t| t.name != "mono") {
            let [r, g, b] = t.rgb(Slot::Warning).map(|v| v as f64);
            assert!(r > g && g > b, "{}: warning {r} {g} {b} is not amber", t.name);
            let hue = 60.0 * (g - b) / (r - b);
            assert!((30.0..=42.0).contains(&hue), "{}: warning hue {hue:.1} is not amber", t.name);
        }
    }

    #[test]
    fn changed_words_read_on_the_stronger_tint() {
        for t in THEMES.iter().filter(|t| t.name != "mono") {
            let fg = t.rgb(Slot::Text);
            for slot in [Slot::Success, Slot::Error] {
                let true_c = contrast(strong_text(fg), tint_by(t.rgb(slot), fg, 2));
                let (b, f) = tint_256_strong(t.rgb(slot), fg);
                let fb_c = contrast(from_256(f), from_256(b));
                assert!(true_c >= 4.5 && fb_c >= 4.5, "{} {slot:?}: {true_c:.1} {fb_c:.1}", t.name);
            }
        }
    }

    #[test]
    fn tint_is_dark_on_dark_and_pale_on_light() {
        let green = [0x7f, 0xd6, 0x8f];
        assert!(tint(green, [0xe6; 3]).iter().all(|&v| v < 0x40));
        assert!(tint(green, [0x1f; 3]).iter().all(|&v| v > 0xd0));
    }

    #[test]
    fn names_are_stable() {
        assert_eq!(
            names(),
            vec![
                "default",
                "default-light",
                "solarized-dark",
                "solarized-light",
                "gruvbox-dark",
                "gruvbox-light",
                "catppuccin-mocha",
                "catppuccin-latte",
                "tokyo-night",
                "nord",
                "mono",
            ]
        );
        assert!(by_name("neon").is_none());
    }

    #[test]
    fn every_theme_keeps_its_roles_apart() {
        for t in THEMES.iter().filter(|t| t.name != "mono") {
            let text = t.rgb(Slot::Text);
            for slot in [Slot::User, Slot::Muted, Slot::Border, Slot::Select] {
                assert_ne!(t.rgb(slot), text, "{} {slot:?} matches text", t.name);
            }
            assert_ne!(t.rgb(Slot::Success), t.rgb(Slot::Error), "{}", t.name);
            // Light themes use dark text, dark themes light text.
            let luma = |[r, g, b]: [u8; 3]| r as u32 * 3 + g as u32 * 6 + b as u32;
            let light = t.name.ends_with("-light") || t.name == "catppuccin-latte";
            assert_eq!(luma(text) < 1280, light, "{} text vs its name", t.name);
        }
    }

    #[test]
    fn the_background_picks_the_default() {
        assert_eq!(pick(None, true).name, "default-light");
        assert_eq!(pick(None, false).name, "default");
        assert_eq!(pick(by_name("nord"), true).name, "nord");
        assert_eq!(light_from_colorfgbg("0;15"), Some(true));
        assert_eq!(light_from_colorfgbg("15;0"), Some(false));
        assert_eq!(light_from_colorfgbg("15;default;7"), Some(true));
        assert_eq!(light_from_colorfgbg("junk"), None);
        assert_eq!(light_from_osc(b"\x1b]11;rgb:ffff/ffff/ffff\x07"), Some(true));
        assert_eq!(light_from_osc(b"\x1b]11;rgb:1e1e/1e1e/2e2e\x1b\\"), Some(false));
        assert_eq!(light_from_osc(b"\x1b]11;rgb:fd/f6/e3\x07"), Some(true));
        assert_eq!(light_from_osc(b"\x1b]11;rgb:ff"), None);
    }

    #[test]
    fn fallbacks_land_on_the_cube_or_the_ramp() {
        assert_eq!(to_256([255, 0, 0]), 196);
        assert_eq!(to_256([0, 0, 255]), 21);
        assert_eq!(to_256([255, 255, 255]), 231);
        assert_eq!(to_256([0x80, 0x80, 0x80]), 244);
        assert_eq!(to_256([0x26, 0x8b, 0xd2]), 32);
    }
}
