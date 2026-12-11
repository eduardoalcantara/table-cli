use crate::domain::{LayoutConfig, Row, SpacingConfig, Table};
use crate::renderer::width::display_width;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedTable {
    pub col_widths: Vec<usize>,
    pub header: Option<Vec<Vec<String>>>,
    pub rows: Vec<Vec<Vec<String>>>,
    pub table_width: usize,
}

pub fn prepare(table: &Table, layout: &LayoutConfig, spacing: &SpacingConfig, terminal: usize) -> PreparedTable {
    let columns = table.column_count();
    if columns == 0 {
        return PreparedTable {
            col_widths: Vec::new(),
            header: None,
            rows: Vec::new(),
            table_width: 0,
        };
    }

    let padding = spacing.padding_horizontal as usize;
    let natural = natural_widths(table, columns, layout.max_col_width);
    let col_widths = match target_table_width(&layout.width, terminal, spacing.margin_left as usize) {
        Some(target) => fit_columns(&natural, columns, padding, target),
        None => natural,
    };
    let header = table.header.as_ref().map(|row| wrap_row(row, &col_widths));
    let rows = table.rows.iter().map(|row| wrap_row(row, &col_widths)).collect();
    let table_width = rendered_width(&col_widths, padding);

    PreparedTable {
        col_widths,
        header,
        rows,
        table_width,
    }
}

fn natural_widths(table: &Table, columns: usize, max_col_width: Option<u16>) -> Vec<usize> {
    let mut widths = vec![0; columns];
    let mut consider = |row: &Row| {
        for (index, cell) in row.cells.iter().take(columns).enumerate() {
            let widest = cell
                .content
                .split('\n')
                .map(display_width)
                .max()
                .unwrap_or(0);
            let capped = match max_col_width {
                Some(limit) => widest.min(limit as usize),
                None => widest,
            };
            widths[index] = widths[index].max(capped);
        }
    };
    if let Some(header) = &table.header {
        consider(header);
    }
    for row in &table.rows {
        consider(row);
    }
    widths
}

fn target_table_width(spec: &str, terminal: usize, margin_left: usize) -> Option<usize> {
    let spec = spec.trim();
    if spec.eq_ignore_ascii_case("auto") || spec.is_empty() {
        return None;
    }
    if let Some(percent) = spec.strip_suffix('%') {
        let percent: usize = percent.trim().parse().ok()?;
        let raw = terminal.saturating_mul(percent) / 100;
        let visible = terminal.saturating_sub(margin_left);
        return Some(raw.min(visible).max(1));
    }
    spec.parse::<usize>().ok().map(|width| width.max(1))
}

fn fit_columns(natural: &[usize], columns: usize, padding: usize, target: usize) -> Vec<usize> {
    let overhead = columns.saturating_add(1).saturating_add(columns.saturating_mul(padding.saturating_mul(2)));
    let budget = target.saturating_sub(overhead);
    distribute(natural, budget)
}

fn distribute(natural: &[usize], budget: usize) -> Vec<usize> {
    let count = natural.len();
    if count == 0 {
        return Vec::new();
    }
    if budget == 0 {
        return vec![0; count];
    }
    let sum: usize = natural.iter().sum();
    if sum <= budget {
        let extra = budget - sum;
        let mut widths = natural.to_vec();
        let weights: Vec<usize> = natural.iter().map(|width| (*width).max(1)).collect();
        let weight_sum: usize = weights.iter().sum();
        let mut given = 0;
        for index in 0..count.saturating_sub(1) {
            let share = extra * weights[index] / weight_sum;
            widths[index] += share;
            given += share;
        }
        widths[count - 1] += extra - given;
        return widths;
    }

    let floor = usize::from(budget >= count);
    let reserved = floor * count;
    let extra_budget = budget.saturating_sub(reserved);
    let weights: Vec<usize> = natural.iter().map(|width| (*width).max(1)).collect();
    let weight_sum: usize = weights.iter().sum();
    let mut widths = vec![floor; count];
    let mut given = 0;
    for index in 0..count.saturating_sub(1) {
        let share = extra_budget * weights[index] / weight_sum;
        widths[index] += share;
        given += share;
    }
    widths[count - 1] += extra_budget - given;
    widths
}

fn wrap_row(row: &Row, col_widths: &[usize]) -> Vec<Vec<String>> {
    col_widths
        .iter()
        .enumerate()
        .map(|(index, width)| {
            let content = row.cells.get(index).map(|cell| cell.content.as_str()).unwrap_or("");
            wrap_cell(content, *width)
        })
        .collect()
}

fn wrap_cell(content: &str, width: usize) -> Vec<String> {
    if content.is_empty() || width == 0 {
        return vec![String::new()];
    }
    let options = textwrap::Options::new(width).break_words(true);
    let mut lines = Vec::new();
    for paragraph in content.split('\n') {
        if paragraph.is_empty() {
            lines.push(String::new());
            continue;
        }
        let wrapped = textwrap::wrap(paragraph, &options);
        if wrapped.is_empty() {
            lines.push(String::new());
        } else {
            lines.extend(wrapped.into_iter().map(|line| line.into_owned()));
        }
    }
    if lines.is_empty() {
        vec![String::new()]
    } else {
        lines
    }
}

pub fn rendered_width(col_widths: &[usize], padding: usize) -> usize {
    if col_widths.is_empty() {
        return 0;
    }
    let content: usize = col_widths.iter().sum();
    content + col_widths.len() + 1 + col_widths.len() * padding * 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Row, Table};

    #[test]
    fn wraps_a_hundred_chars_at_twenty_columns() {
        let mut table = Table::new();
        table.add_row(Row::from_strings([ "a".repeat(100) ]));
        let layout = LayoutConfig {
            wrap: true,
            max_col_width: Some(20),
            ..LayoutConfig::default()
        };
        let prepared = prepare(&table, &layout, &SpacingConfig::default(), 80);
        assert_eq!(prepared.rows[0][0].len(), 5);
        assert!(prepared.rows[0][0].iter().all(|line| display_width(line) <= 20));
    }

    #[test]
    fn percent_width_fills_target_without_passing_terminal() {
        let mut table = Table::new();
        table.add_row(Row::from_strings(["a", "b"]));
        let layout = LayoutConfig {
            width: "80%".to_string(),
            ..LayoutConfig::default()
        };
        let spacing = SpacingConfig {
            margin_left: 0,
            padding_horizontal: 1,
            ..SpacingConfig::default()
        };
        let prepared = prepare(&table, &layout, &spacing, 100);
        assert_eq!(prepared.table_width, 80);

        let full = LayoutConfig {
            width: "100%".to_string(),
            ..LayoutConfig::default()
        };
        let spacing = SpacingConfig {
            margin_left: 5,
            padding_horizontal: 1,
            ..SpacingConfig::default()
        };
        let prepared = prepare(&table, &full, &spacing, 50);
        assert_eq!(prepared.table_width, 45);
    }
}
