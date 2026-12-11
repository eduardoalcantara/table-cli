#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorCodes {
    pub frame_fg: Option<String>,
    pub frame_bg: Option<String>,
    pub content_fg: Option<String>,
    pub content_bg: Option<String>,
}

impl ColorCodes {
    pub fn parse(frame_fg: Option<&str>, frame_bg: Option<&str>, content_fg: Option<&str>, content_bg: Option<&str>) -> Self {
        Self {
            frame_fg: frame_fg.and_then(|value| channel_code(value, true)),
            frame_bg: frame_bg.and_then(|value| channel_code(value, false)),
            content_fg: content_fg.and_then(|value| channel_code(value, true)),
            content_bg: content_bg.and_then(|value| channel_code(value, false)),
        }
    }

    pub fn line_bg(&self) -> Option<&str> {
        self.content_bg.as_deref().or(self.frame_bg.as_deref())
    }
}

pub fn paint(text: &str, fg: Option<&str>, bg: Option<&str>, enabled: bool) -> String {
    if !enabled || text.is_empty() {
        return text.to_string();
    }
    let mut codes = Vec::new();
    if let Some(fg) = fg {
        codes.push(fg);
    }
    if let Some(bg) = bg {
        codes.push(bg);
    }
    if codes.is_empty() {
        return text.to_string();
    }
    format!("\u{1b}[{}m{text}\u{1b}[0m", codes.join(";"))
}

fn channel_code(raw: &str, foreground: bool) -> Option<String> {
    let name = raw.trim();
    if name.is_empty() {
        return None;
    }
    if let Some(hex) = name.strip_prefix('#') {
        return hex_code(hex, foreground);
    }
    named_code(name, foreground)
}

fn hex_code(hex: &str, foreground: bool) -> Option<String> {
    if hex.len() != 6 || !hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    let red = (value >> 16) & 0xff;
    let green = (value >> 8) & 0xff;
    let blue = value & 0xff;
    let channel = if foreground { 38 } else { 48 };
    Some(format!("{channel};2;{red};{green};{blue}"))
}

fn named_code(name: &str, foreground: bool) -> Option<String> {
    let base: u8 = match name.to_ascii_lowercase().as_str() {
        "black" => 0,
        "red" => 1,
        "green" => 2,
        "yellow" => 3,
        "blue" => 4,
        "magenta" => 5,
        "cyan" => 6,
        "white" => 7,
        "gray" | "grey" | "bright-black" => 60,
        "bright-red" => 61,
        "bright-green" => 62,
        "bright-yellow" => 63,
        "bright-blue" => 64,
        "bright-magenta" => 65,
        "bright-cyan" => 66,
        "bright-white" => 67,
        _ => return None,
    };
    let offset = if foreground { 30 } else { 40 };
    Some((offset + base).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_named_and_hex_colors() {
        let codes = ColorCodes::parse(Some("red"), Some("#112233"), Some("blue"), None);
        assert_eq!(codes.frame_fg.as_deref(), Some("31"));
        assert_eq!(codes.frame_bg.as_deref(), Some("48;2;17;34;51"));
        assert_eq!(codes.content_fg.as_deref(), Some("34"));
        assert!(codes.content_bg.is_none());
    }

    #[test]
    fn paint_emits_and_resets_ansi() {
        let painted = paint("a", Some("31"), Some("44"), true);
        assert_eq!(painted, "\u{1b}[31;44ma\u{1b}[0m");
        assert_eq!(paint("a", Some("31"), None, false), "a");
    }
}
