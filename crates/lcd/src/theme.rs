//! Panel colour theme, plus a minimal `.ini` reader.
//!
//! The keys mirror `tools/theme.ini`, the Windows shim's theme file, so its existing
//! tuning transfers unchanged. Colours are `#aarrggbb` — **alpha first**.

use std::collections::HashMap;

/// An RGBA colour, fields in `(r, g, b, a)` order.
///
/// Note this is *not* the order colour strings are written in — `parse_argb` reads
/// `#aarrggbb`, alpha first — but it is the order most drawing code wants (colour, then
/// opacity).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

/// Parses a `#aarrggbb` colour string. Returns `None` for anything else rather than
/// panicking — theme files are user-edited external data.
pub fn parse_argb(s: &str) -> Option<Rgba> {
    let hex = s.strip_prefix('#')?;
    if hex.len() != 8 || !hex.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    let a = byte(0)?;
    let r = byte(2)?;
    let g = byte(4)?;
    let b = byte(6)?;
    Some(Rgba(r, g, b, a))
}

/// Text size for slot labels and the info line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSize {
    Small,
    Medium,
    Large,
}

impl TextSize {
    fn parse(s: &str) -> Option<TextSize> {
        match s.trim().to_ascii_lowercase().as_str() {
            "small" => Some(TextSize::Small),
            "medium" => Some(TextSize::Medium),
            "large" => Some(TextSize::Large),
            _ => None,
        }
    }
}

/// What a tile draws: the icon, the label, or both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconMode {
    IconsAndText,
    TextOnly,
    IconOnly,
}

impl IconMode {
    fn parse(s: &str) -> Option<IconMode> {
        match s.trim().to_ascii_lowercase().as_str() {
            "iconsandtext" => Some(IconMode::IconsAndText),
            "textonly" => Some(IconMode::TextOnly),
            "icononly" => Some(IconMode::IconOnly),
            _ => None,
        }
    }
}

/// Everything the renderer needs to colour and lay out the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub back: Rgba,
    pub fore: Rgba,
    pub button_back: Rgba,
    pub button_fore: Rgba,
    pub button_border: Rgba,
    pub button_press_back: Rgba,
    pub info_back: Rgba,
    pub accent: Rgba,
    pub text_size: TextSize,
    pub icon_mode: IconMode,
    pub posterize: bool,
}

/// Errors from [`Theme::from_ini`].
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ThemeError {
    #[error("theme section [{0}] not found")]
    MissingSection(String),
}

impl Theme {
    /// The built-in dark theme. Also the fallback for any field a parsed theme leaves
    /// unspecified.
    pub fn dark() -> Theme {
        Theme {
            back: Rgba(0x0d, 0x10, 0x17, 0xff),
            fore: Rgba(0xe6, 0xea, 0xf2, 0xff),
            button_back: Rgba(0x1b, 0x1f, 0x27, 0xff),
            button_fore: Rgba(0xe6, 0xea, 0xf2, 0xff),
            button_border: Rgba(0x2a, 0x30, 0x40, 0xff),
            button_press_back: Rgba(0x24, 0x8d, 0xcf, 0xff),
            info_back: Rgba(0x14, 0x18, 0x21, 0xff),
            accent: Rgba(0x5a, 0xbe, 0xff, 0xff),
            text_size: TextSize::Small,
            icon_mode: IconMode::IconsAndText,
            posterize: false,
        }
    }

    /// The built-in light theme.
    pub fn light() -> Theme {
        Theme {
            back: Rgba(0xf2, 0xf4, 0xf8, 0xff),
            fore: Rgba(0x14, 0x17, 0x1d, 0xff),
            button_back: Rgba(0xff, 0xff, 0xff, 0xff),
            button_fore: Rgba(0x14, 0x17, 0x1d, 0xff),
            button_border: Rgba(0xc9, 0xcf, 0xda, 0xff),
            button_press_back: Rgba(0x24, 0x8d, 0xcf, 0xff),
            info_back: Rgba(0xe3, 0xe7, 0xee, 0xff),
            accent: Rgba(0x1c, 0x74, 0xad, 0xff),
            text_size: TextSize::Small,
            icon_mode: IconMode::IconsAndText,
            posterize: false,
        }
    }

    /// Parses a `[section]` out of a minimal `.ini` document: `[section]` headers,
    /// `Key = Value` lines, `;` or `#` comments (whole-line, or trailing after
    /// whitespace so `#aarrggbb` values are never mistaken for a comment).
    ///
    /// Any key absent from the section falls back to [`Theme::dark`]'s value for that
    /// field. An unrecognised `TextSize`/`IconMode` value falls back the same way rather
    /// than erroring, since a theme file is user-edited and a typo should not blank the
    /// panel. The only hard error is a missing section.
    pub fn from_ini(s: &str, section: &str) -> Result<Theme, ThemeError> {
        let mut kv: HashMap<String, String> = HashMap::new();
        let mut in_section = false;
        let mut section_seen = false;

        for raw_line in s.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(inner) = line.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                let name = inner.trim();
                in_section = name == section;
                if in_section {
                    section_seen = true;
                }
                continue;
            }
            if !in_section {
                continue;
            }
            if let Some((key, value)) = line.split_once('=') {
                kv.insert(
                    key.trim().to_string(),
                    strip_inline_comment(value.trim()).to_string(),
                );
            }
        }

        if !section_seen {
            return Err(ThemeError::MissingSection(section.to_string()));
        }

        let base = Theme::dark();
        let color = |key: &str, default: Rgba| -> Rgba {
            kv.get(key)
                .and_then(|v| parse_argb(v))
                .unwrap_or(default)
        };

        Ok(Theme {
            back: color("BackColor", base.back),
            fore: color("ForeColor", base.fore),
            button_back: color("ButtonBackColor", base.button_back),
            button_fore: color("ButtonForeColor", base.button_fore),
            button_border: color("ButtonBorderColor", base.button_border),
            button_press_back: color("ButtonPressBackColor", base.button_press_back),
            info_back: color("InfoLineBackColor", base.info_back),
            accent: color("AccentColor", base.accent),
            text_size: kv
                .get("TextSize")
                .and_then(|v| TextSize::parse(v))
                .unwrap_or(base.text_size),
            icon_mode: kv
                .get("IconMode")
                .and_then(|v| IconMode::parse(v))
                .unwrap_or(base.icon_mode),
            posterize: kv
                .get("Posterize")
                .and_then(|v| parse_bool_like(v))
                .unwrap_or(base.posterize),
        })
    }
}

/// Strips a trailing `; comment` or `# comment`, but only when the marker is preceded by
/// whitespace — so a `#aarrggbb` colour value (which starts with `#`) is never truncated.
fn strip_inline_comment(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if (b == b';' || b == b'#') && i > 0 && bytes[i - 1].is_ascii_whitespace() {
            return s[..i].trim_end();
        }
    }
    s
}

/// Accepts `1`/`0`/`true`/`false`, case-insensitively for the words.
fn parse_bool_like(v: &str) -> Option<bool> {
    match v.trim() {
        "1" => Some(true),
        "0" => Some(false),
        s if s.eq_ignore_ascii_case("true") => Some(true),
        s if s.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_argb_with_alpha_first() {
        let c = parse_argb("#ff1b1f27").unwrap();
        assert_eq!((c.0, c.1, c.2, c.3), (0x1b, 0x1f, 0x27, 0xff), "channel order wrong");
        assert_eq!(parse_argb("#cb484848").unwrap().3, 0xcb, "alpha not read");
    }

    #[test]
    fn rejects_malformed_colours_without_panicking() {
        for s in ["", "#", "#fff", "ff1b1f27", "#gg1b1f27", "#ff1b1f2"] {
            assert!(parse_argb(s).is_none(), "accepted {s:?}");
        }
    }

    #[test]
    fn the_shipped_themes_differ_and_dark_is_dark() {
        let d = Theme::dark();
        let l = Theme::light();
        assert_ne!((d.back.0, d.back.1, d.back.2), (l.back.0, l.back.1, l.back.2));
        let lum = |c: &Rgba| c.0 as u32 + c.1 as u32 + c.2 as u32;
        assert!(lum(&d.back) < lum(&l.back), "dark theme is not darker than light");
        assert!(lum(&d.fore) > lum(&d.back), "dark theme text would be invisible");
    }

    #[test]
    fn parses_the_shims_own_theme_ini_section() {
        let ini = "[dark]\nBackColor = #ff0d1017\nForeColor = #ffe6eaf2\n\
                   ButtonBackColor = #ff1b1f27\nButtonPressBackColor = #ff248dcf\n\
                   TextSize = Small\nIconMode = IconsAndText\nPosterize = 1\n";
        let t = Theme::from_ini(ini, "dark").expect("parse");
        assert_eq!((t.back.0, t.back.1, t.back.2), (0x0d, 0x10, 0x17));
        assert_eq!(
            (t.button_press_back.0, t.button_press_back.1, t.button_press_back.2),
            (0x24, 0x8d, 0xcf)
        );
        assert!(matches!(t.icon_mode, IconMode::IconsAndText));
        assert!(t.posterize);
    }

    #[test]
    fn an_unknown_key_is_ignored_not_fatal() {
        let ini = "[dark]\nBackColor = #ff000000\nWhatIsThis = 42\n";
        assert!(Theme::from_ini(ini, "dark").is_ok(), "unknown key should not be fatal");
    }

    #[test]
    fn a_missing_section_is_an_error() {
        assert!(Theme::from_ini("[dark]\nBackColor = #ff000000\n", "amber").is_err());
    }
}
