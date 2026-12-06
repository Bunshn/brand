//! Bunshn brand: colours, fonts, radii and logo. The one source for every Bunshn repo.
//!
//! Rust code depends on this crate; the web links `tokens.css`, which is generated from this
//! file by [`css`] (`BLESS=1 cargo test` rewrites it, `cargo test` fails when it is stale).

use std::fmt::Write as _;

/// UI font family.
pub const SANS: &str = "Inter";
/// Code font family.
pub const MONO: &str = "JetBrains Mono";

/// The bundled fonts (OFL, `fonts/*-OFL.txt`): Inter then JetBrains Mono, each Regular, Medium,
/// SemiBold.
pub const FONTS: [&[u8]; 6] = [
    include_bytes!("../fonts/Inter-Regular.ttf"),
    include_bytes!("../fonts/Inter-Medium.ttf"),
    include_bytes!("../fonts/Inter-SemiBold.ttf"),
    include_bytes!("../fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../fonts/JetBrainsMono-Medium.ttf"),
    include_bytes!("../fonts/JetBrainsMono-SemiBold.ttf"),
];

/// The mark: a prompt chevron and its two clones.
pub const LOGO: &[u8] = include_bytes!("../logo/bunshn.svg");
/// The 16-24 px cut of [`LOGO`].
pub const LOGO_SMALL: &[u8] = include_bytes!("../logo/bunshn-small.svg");

/// Brand orange as `(on light, on dark)`: links and calls to action on the web.
pub const BRAND: (u32, u32) = (0xB9331A, 0xFF6B47);

/// Corner radii (px).
pub mod radius {
    pub const SM: f32 = 4.;
    pub const MD: f32 = 6.;
    pub const LG: f32 = 8.;
    pub const XL: f32 = 12.;
    pub const XXL: f32 = 16.;
}

/// One palette as `(role, 0xRRGGBB)`; every palette lists the same roles in the same order.
pub type Roles = [(&'static str, u32); 23];

/// Catppuccin Latte: the default light palette.
pub const LATTE: Roles = [
    ("background", 0xEFF1F5),
    ("foreground", 0x4C4F69),
    ("card", 0xE6E9EF),
    ("popover", 0xE6E9EF),
    ("primary", 0x1E66F5),
    ("primary-fg", 0xEFF1F5),
    ("muted", 0xE6E9EF),
    ("muted-fg", 0x6C6F85),
    ("accent", 0xCCD0DA),
    ("border", 0xCCD0DA),
    ("input", 0xBCC0CC),
    ("sidebar", 0xE6E9EF),
    ("message-surface", 0xCCD0DA),
    ("code-bg", 0xDCE0E8),
    ("error", 0xD20F39),
    ("error-fg", 0xD20F39),
    ("success", 0x40A02B),
    ("success-fg", 0x40A02B),
    ("warning", 0xDF8E1D),
    ("warning-fg", 0xFE640B),
    ("info", 0x209FB5),
    ("info-fg", 0x1E66F5),
    ("terminal-cursor", 0xDC8A78),
];

/// Catppuccin Mocha: the default dark palette.
pub const MOCHA: Roles = [
    ("background", 0x1E1E2E),
    ("foreground", 0xCDD6F4),
    ("card", 0x181825),
    ("popover", 0x181825),
    ("primary", 0x89B4FA),
    ("primary-fg", 0x11111B),
    ("muted", 0x181825),
    ("muted-fg", 0xA6ADC8),
    ("accent", 0x313244),
    ("border", 0x313244),
    ("input", 0x45475A),
    ("sidebar", 0x181825),
    ("message-surface", 0x313244),
    ("code-bg", 0x11111B),
    ("error", 0xF38BA8),
    ("error-fg", 0xF38BA8),
    ("success", 0xA6E3A1),
    ("success-fg", 0xA6E3A1),
    ("warning", 0xF9E2AF),
    ("warning-fg", 0xFAB387),
    ("info", 0x74C7EC),
    ("info-fg", 0x89B4FA),
    ("terminal-cursor", 0xF5E0DC),
];

/// Neutral light: zinc greys with a blue accent.
pub const NEUTRAL_LIGHT: Roles = [
    ("background", 0xFFFFFF),
    ("foreground", 0x09090B),
    ("card", 0xFAFAFA),
    ("popover", 0xFFFFFF),
    ("primary", 0x2563EB),
    ("primary-fg", 0xFFFFFF),
    ("muted", 0xF4F4F5),
    ("muted-fg", 0x71717A),
    ("accent", 0xF4F4F5),
    ("border", 0xE4E4E7),
    ("input", 0xD4D4D8),
    ("sidebar", 0xFAFAFA),
    ("message-surface", 0xF4F4F5),
    ("code-bg", 0xF4F4F5),
    ("error", 0xDC2626),
    ("error-fg", 0xDC2626),
    ("success", 0x16A34A),
    ("success-fg", 0x16A34A),
    ("warning", 0xCA8A04),
    ("warning-fg", 0xEA580C),
    ("info", 0x0891B2),
    ("info-fg", 0x2563EB),
    ("terminal-cursor", 0x27272A),
];

/// Neutral dark.
pub const NEUTRAL_DARK: Roles = [
    ("background", 0x09090B),
    ("foreground", 0xFAFAFA),
    ("card", 0x0F0F12),
    ("popover", 0x111114),
    ("primary", 0x3B82F6),
    ("primary-fg", 0xFAFAFA),
    ("muted", 0x18181B),
    ("muted-fg", 0xA1A1AA),
    ("accent", 0x27272A),
    ("border", 0x27272A),
    ("input", 0x3F3F46),
    ("sidebar", 0x0F0F12),
    ("message-surface", 0x27272A),
    ("code-bg", 0x111114),
    ("error", 0xF87171),
    ("error-fg", 0xF87171),
    ("success", 0x4ADE80),
    ("success-fg", 0x4ADE80),
    ("warning", 0xFACC15),
    ("warning-fg", 0xFB923C),
    ("info", 0x38BDF8),
    ("info-fg", 0x60A5FA),
    ("terminal-cursor", 0xE4E4E7),
];

/// `tokens.css`: `@font-face` for the bundled fonts and every token as a `--bunshn-*` custom
/// property. Colours are Latte and Mocha through `light-dark()`, so they follow `color-scheme`.
pub fn css() -> String {
    let mut s =
        String::from("/* Generated from src/lib.rs by `BLESS=1 cargo test`. Do not edit. */\n");
    for (family, file) in [(SANS, "Inter"), (MONO, "JetBrainsMono")] {
        for (weight, style) in [(400, "Regular"), (500, "Medium"), (600, "SemiBold")] {
            let _ = writeln!(
                s,
                "@font-face {{ font-family: \"{family}\"; font-weight: {weight}; font-display: swap; src: url(fonts/{file}-{style}.ttf) format(\"truetype\"); }}"
            );
        }
    }
    s.push_str(":root {\n  color-scheme: light dark;\n");
    for ((role, light), (_, dark)) in LATTE.iter().zip(MOCHA) {
        let _ = writeln!(
            s,
            "  --bunshn-{role}: light-dark(#{light:06X}, #{dark:06X});"
        );
    }
    let _ = writeln!(
        s,
        "  --bunshn-brand: light-dark(#{:06X}, #{:06X});",
        BRAND.0, BRAND.1
    );
    let _ = writeln!(
        s,
        "  --bunshn-font-sans: \"{SANS}\", system-ui, sans-serif;"
    );
    let _ = writeln!(
        s,
        "  --bunshn-font-mono: \"{MONO}\", ui-monospace, monospace;"
    );
    for (name, px) in [
        ("sm", radius::SM),
        ("md", radius::MD),
        ("lg", radius::LG),
        ("xl", radius::XL),
        ("2xl", radius::XXL),
    ] {
        let _ = writeln!(s, "  --bunshn-radius-{name}: {px}px;");
    }
    s.push_str("}\n");
    s
}
