use crate::domain::TableAlignment;

pub const FALLBACK_COLUMNS: u16 = 80;

pub fn resolve_columns(configured: Option<u16>, detected: Option<u16>, is_tty: bool) -> u16 {
    if let Some(columns) = configured {
        return columns.max(1);
    }
    if is_tty {
        detected.unwrap_or(FALLBACK_COLUMNS).max(1)
    } else {
        FALLBACK_COLUMNS
    }
}

pub fn detect_terminal_columns() -> (bool, Option<u16>) {
    use std::io::IsTerminal;
    if !std::io::stdout().is_terminal() {
        return (false, None);
    }
    let detected = crossterm::terminal::size().ok().map(|(width, _)| width);
    (true, detected)
}

pub fn left_indent(align: TableAlignment, terminal: usize, table_width: usize, margin_left: usize) -> usize {
    let gap = terminal.saturating_sub(table_width);
    match align {
        TableAlignment::Left => margin_left,
        TableAlignment::Center => {
            if table_width + margin_left > terminal {
                margin_left
            } else {
                margin_left + gap.saturating_sub(margin_left) / 2
            }
        }
        TableAlignment::Right => {
            if table_width > terminal {
                margin_left
            } else {
                gap
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_is_80_without_tty() {
        assert_eq!(resolve_columns(None, None, false), 80);
        assert_eq!(resolve_columns(None, Some(120), true), 120);
        assert_eq!(resolve_columns(Some(40), Some(120), true), 40);
    }

    #[test]
    fn indent_follows_alignment() {
        assert_eq!(left_indent(TableAlignment::Left, 40, 10, 2), 2);
        assert_eq!(left_indent(TableAlignment::Center, 40, 10, 0), 15);
        assert_eq!(left_indent(TableAlignment::Right, 40, 10, 0), 30);
    }
}
