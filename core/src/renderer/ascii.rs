use crate::domain::{BorderStyle, ColorConfig, ColorScope, LayoutConfig, SpacingConfig, Table, TableRenderer};
use crate::renderer::align::{detect_terminal_columns, left_indent, resolve_columns};
use crate::renderer::color::{paint, ColorCodes};
use crate::renderer::layout::{prepare, PreparedTable};
use crate::renderer::width::display_width;

#[derive(Debug, Clone)]
pub struct AsciiRenderer {
    pub columns: Option<u16>,
    pub style: BorderStyle,
}

impl Default for AsciiRenderer {
    fn default() -> Self {
        Self {
            columns: None,
            style: BorderStyle::Single,
        }
    }
}

impl AsciiRenderer {
    pub fn new() -> Self {
        Self::default()
    }
}

struct Glyphs {
    top_left: char,
    top_mid: char,
    top_right: char,
    mid_left: char,
    mid_mid: char,
    mid_right: char,
    bottom_left: char,
    bottom_mid: char,
    bottom_right: char,
    vertical: char,
    horizontal: char,
}

impl Glyphs {
    fn for_style(style: BorderStyle) -> Self {
        match style {
            BorderStyle::Single => Self {
                top_left: '┌',
                top_mid: '┬',
                top_right: '┐',
                mid_left: '├',
                mid_mid: '┼',
                mid_right: '┤',
                bottom_left: '└',
                bottom_mid: '┴',
                bottom_right: '┘',
                vertical: '│',
                horizontal: '─',
            },
            BorderStyle::Double => Self {
                top_left: '╔',
                top_mid: '╦',
                top_right: '╗',
                mid_left: '╠',
                mid_mid: '╬',
                mid_right: '╣',
                bottom_left: '╚',
                bottom_mid: '╩',
                bottom_right: '╝',
                vertical: '║',
                horizontal: '═',
            },
        }
    }
}

impl TableRenderer for AsciiRenderer {
    fn render(&self, table: &Table, layout: &LayoutConfig, colors: &ColorConfig, spacing: &SpacingConfig) -> String {
        let mut table = table.clone();
        table.normalize();

        let (is_tty, detected) = detect_terminal_columns();
        let terminal = resolve_columns(self.columns, detected, is_tty) as usize;
        let prepared = prepare(&table, layout, spacing, terminal);
        if prepared.col_widths.is_empty() {
            return String::new();
        }

        let glyphs = Glyphs::for_style(self.style);
        assemble(&prepared, &glyphs, layout, colors, spacing, terminal)
    }
}

pub fn render_with_style(
    table: &Table,
    style: BorderStyle,
    layout: &LayoutConfig,
    colors: &ColorConfig,
    spacing: &SpacingConfig,
    columns: Option<u16>,
) -> String {
    let mut table = table.clone();
    table.normalize();
    let (is_tty, detected) = detect_terminal_columns();
    let terminal = resolve_columns(columns, detected, is_tty) as usize;
    let prepared = prepare(&table, layout, spacing, terminal);
    if prepared.col_widths.is_empty() {
        return String::new();
    }
    let glyphs = Glyphs::for_style(style);
    assemble(&prepared, &glyphs, layout, colors, spacing, terminal)
}

fn assemble(
    prepared: &PreparedTable,
    glyphs: &Glyphs,
    layout: &LayoutConfig,
    colors: &ColorConfig,
    spacing: &SpacingConfig,
    terminal: usize,
) -> String {
    let padding = spacing.padding_horizontal as usize;
    let codes = ColorCodes::parse(
        colors.frame_fg.as_deref(),
        colors.frame_bg.as_deref(),
        colors.content_fg.as_deref(),
        colors.content_bg.as_deref(),
    );
    let enabled = !colors.no_color;
    let full_line = colors.color_scope == ColorScope::FullLine;
    let indent = left_indent(layout.align, terminal, prepared.table_width, spacing.margin_left as usize);

    let mut lines = Vec::new();
    for _ in 0..spacing.margin_top {
        lines.push(String::new());
    }
    lines.push(paint_rule(
        &horizontal_rule(glyphs.top_left, glyphs.top_mid, glyphs.top_right, glyphs.horizontal, &prepared.col_widths, padding),
        &codes,
        enabled,
        full_line,
        indent,
        terminal,
    ));
    if let Some(header) = &prepared.header {
        lines.extend(body_lines(header, glyphs, &prepared.col_widths, padding, &codes, enabled, full_line, indent, terminal));
        lines.push(paint_rule(
            &horizontal_rule(glyphs.mid_left, glyphs.mid_mid, glyphs.mid_right, glyphs.horizontal, &prepared.col_widths, padding),
            &codes,
            enabled,
            full_line,
            indent,
            terminal,
        ));
    }
    for row in &prepared.rows {
        lines.extend(body_lines(row, glyphs, &prepared.col_widths, padding, &codes, enabled, full_line, indent, terminal));
    }
    lines.push(paint_rule(
        &horizontal_rule(glyphs.bottom_left, glyphs.bottom_mid, glyphs.bottom_right, glyphs.horizontal, &prepared.col_widths, padding),
        &codes,
        enabled,
        full_line,
        indent,
        terminal,
    ));
    for _ in 0..spacing.margin_bottom {
        lines.push(String::new());
    }
    lines.join("\n")
}

fn body_lines(
    row: &[Vec<String>],
    glyphs: &Glyphs,
    col_widths: &[usize],
    padding: usize,
    codes: &ColorCodes,
    enabled: bool,
    full_line: bool,
    indent: usize,
    terminal: usize,
) -> Vec<String> {
    let height = row.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let mut lines = Vec::with_capacity(height);
    for index in 0..height {
        let mut pieces = Vec::new();
        pieces.push(paint(&glyphs.vertical.to_string(), codes.frame_fg.as_deref(), codes.frame_bg.as_deref(), enabled));
        for (column, width) in col_widths.iter().enumerate() {
            let text = row.get(column).and_then(|lines| lines.get(index)).map(String::as_str).unwrap_or("");
            let padded = pad_display(text, *width);
            let interior = format!("{}{padded}{}", " ".repeat(padding), " ".repeat(padding));
            pieces.push(paint(&interior, codes.content_fg.as_deref(), codes.content_bg.as_deref(), enabled));
            pieces.push(paint(&glyphs.vertical.to_string(), codes.frame_fg.as_deref(), codes.frame_bg.as_deref(), enabled));
        }
        lines.push(finish_line(pieces.concat(), indent, codes, enabled, full_line, terminal));
    }
    lines
}

fn paint_rule(rule: &str, codes: &ColorCodes, enabled: bool, full_line: bool, indent: usize, terminal: usize) -> String {
    let painted = paint(rule, codes.frame_fg.as_deref(), codes.frame_bg.as_deref(), enabled);
    finish_line(painted, indent, codes, enabled, full_line, terminal)
}

fn finish_line(table_line: String, indent: usize, codes: &ColorCodes, enabled: bool, full_line: bool, terminal: usize) -> String {
    let line_bg = codes.line_bg();
    let indent_text = if full_line {
        paint(&" ".repeat(indent), None, line_bg, enabled)
    } else {
        " ".repeat(indent)
    };
    let mut line = format!("{indent_text}{table_line}");
    if full_line {
        let used = display_width(&crate::renderer::width::strip_ansi(&line));
        if terminal > used {
            line.push_str(&paint(&" ".repeat(terminal - used), None, line_bg, enabled));
        }
    }
    line
}

fn horizontal_rule(left: char, mid: char, right: char, fill: char, col_widths: &[usize], padding: usize) -> String {
    let mut rule = String::new();
    rule.push(left);
    for (index, width) in col_widths.iter().enumerate() {
        for _ in 0..(width + padding * 2) {
            rule.push(fill);
        }
        if index + 1 == col_widths.len() {
            rule.push(right);
        } else {
            rule.push(mid);
        }
    }
    rule
}

fn pad_display(text: &str, width: usize) -> String {
    let current = display_width(text);
    if current >= width {
        text.to_string()
    } else {
        format!("{text}{}", " ".repeat(width - current))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ColorConfig, ColorScope, LayoutConfig, Row, SpacingConfig, Table, TableAlignment};
    use crate::renderer::width::{display_width, strip_ansi};

    fn plain() -> (LayoutConfig, ColorConfig, SpacingConfig) {
        (LayoutConfig::default(), ColorConfig { no_color: true, ..ColorConfig::default() }, SpacingConfig::default())
    }

    #[test]
    fn renders_single_and_double_borders() {
        let mut table = Table::with_header(Row::from_strings(["a", "b"]));
        table.add_row(Row::from_strings(["1", "2"]));
        let (layout, colors, spacing) = plain();
        let single = render_with_style(&table, BorderStyle::Single, &layout, &colors, &spacing, Some(80));
        assert_eq!(single, "┌───┬───┐\n│ a │ b │\n├───┼───┤\n│ 1 │ 2 │\n└───┴───┘");
        let double = render_with_style(&table, BorderStyle::Double, &layout, &colors, &spacing, Some(80));
        assert_eq!(double, "╔═══╦═══╗\n║ a ║ b ║\n╠═══╬═══╣\n║ 1 ║ 2 ║\n╚═══╩═══╝");
    }

    #[test]
    fn wrap_keeps_vertical_borders_aligned() {
        let mut table = Table::new();
        table.add_row(Row::from_strings(["Item", "Texto muito longo que precisa ser quebrado"]));
        let layout = LayoutConfig {
            wrap: true,
            max_col_width: Some(20),
            ..LayoutConfig::default()
        };
        let colors = ColorConfig { no_color: true, ..ColorConfig::default() };
        let rendered = render_with_style(&table, BorderStyle::Single, &layout, &colors, &SpacingConfig::default(), Some(80));
        let widths: Vec<_> = rendered.lines().map(display_width).collect();
        assert!(widths.windows(2).all(|pair| pair[0] == pair[1]));
        let content_lines: Vec<_> = rendered.lines().filter(|line| line.contains('│')).collect();
        assert!(content_lines.len() > 1);
        assert!(content_lines.iter().all(|line| line.matches('│').count() == 3));
    }

    #[test]
    fn alignment_injects_the_expected_indent() {
        let mut table = Table::with_header(Row::from_strings(["a"]));
        table.add_row(Row::from_strings(["1"]));
        let colors = ColorConfig { no_color: true, ..ColorConfig::default() };
        let spacing = SpacingConfig { padding_horizontal: 1, ..SpacingConfig::default() };
        for (align, indent) in [(TableAlignment::Left, 0), (TableAlignment::Center, 17), (TableAlignment::Right, 35)] {
            let layout = LayoutConfig { align, ..LayoutConfig::default() };
            let rendered = render_with_style(&table, BorderStyle::Single, &layout, &colors, &spacing, Some(40));
            let first = rendered.lines().next().unwrap();
            let spaces = first.chars().take_while(|ch| *ch == ' ').count();
            assert_eq!(spaces, indent, "{align:?} -> {first}");
        }
    }

    #[test]
    fn colors_are_independent_and_can_be_removed() {
        let mut table = Table::with_header(Row::from_strings(["a"]));
        table.add_row(Row::from_strings(["1"]));
        let layout = LayoutConfig::default();
        let spacing = SpacingConfig::default();
        let colors = ColorConfig {
            frame_fg: Some("red".to_string()),
            content_fg: Some("blue".to_string()),
            no_color: false,
            ..ColorConfig::default()
        };
        let rendered = render_with_style(&table, BorderStyle::Single, &layout, &colors, &spacing, Some(40));
        assert!(rendered.contains("\u{1b}[31m"));
        assert!(rendered.contains("\u{1b}[34m"));

        let muted = ColorConfig { no_color: true, ..colors };
        let plain = render_with_style(&table, BorderStyle::Single, &layout, &muted, &spacing, Some(40));
        assert!(!plain.contains('\u{1b}'));
    }

    #[test]
    fn full_line_background_reaches_the_terminal_edge() {
        let mut table = Table::new();
        table.add_row(Row::from_strings(["a"]));
        let colors = ColorConfig {
            content_bg: Some("green".to_string()),
            color_scope: ColorScope::FullLine,
            ..ColorConfig::default()
        };
        let rendered = render_with_style(&table, BorderStyle::Single, &LayoutConfig::default(), &colors, &SpacingConfig::default(), Some(20));
        for line in rendered.lines() {
            assert_eq!(display_width(&strip_ansi(line)), 20);
        }
    }

    #[test]
    fn margins_and_padding_are_applied() {
        let mut table = Table::new();
        table.add_row(Row::from_strings(["a"]));
        let spacing = SpacingConfig {
            margin_left: 2,
            margin_top: 1,
            margin_bottom: 1,
            padding_horizontal: 0,
        };
        let colors = ColorConfig { no_color: true, ..ColorConfig::default() };
        let rendered = render_with_style(&table, BorderStyle::Single, &LayoutConfig::default(), &colors, &spacing, Some(40));
        assert!(rendered.starts_with('\n'));
        assert!(rendered.ends_with('\n'));
        assert!(rendered.lines().any(|line| line == "  │a│"));
    }
}
