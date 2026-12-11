use unicode_width::UnicodeWidthStr;

pub fn display_width(text: &str) -> usize {
    UnicodeWidthStr::width(strip_ansi(text).as_str())
}

pub fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_ignores_ansi_and_counts_unicode() {
        assert_eq!(display_width("ação"), 4);
        assert_eq!(display_width("中"), 2);
        assert_eq!(display_width("\u{1b}[31mab\u{1b}[0m"), 2);
        assert_eq!(strip_ansi("\u{1b}[38;2;1;2;3mX\u{1b}[0m"), "X");
    }
}
