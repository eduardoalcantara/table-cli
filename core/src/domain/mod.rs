use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub content: String,
}

impl Cell {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
        }
    }
}

impl From<&str> for Cell {
    fn from(s: &str) -> Self {
        Self::new(s)
    }
}

impl From<String> for Cell {
    fn from(s: String) -> Self {
        Self::new(s)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Row {
    pub cells: Vec<Cell>,
}

impl Row {
    pub fn new(cells: Vec<Cell>) -> Self {
        Self { cells }
    }

    pub fn from_strings<I, S>(items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            cells: items.into_iter().map(Cell::new).collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Table {
    pub header: Option<Row>,
    pub rows: Vec<Row>,
}

impl Table {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_header(header: Row) -> Self {
        Self {
            header: Some(header),
            rows: Vec::new(),
        }
    }

    pub fn add_row(&mut self, row: Row) {
        self.rows.push(row);
    }

    pub fn column_count(&self) -> usize {
        let header_count = self.header.as_ref().map_or(0, Row::len);
        let max_row_count = self.rows.iter().map(Row::len).max().unwrap_or(0);
        header_count.max(max_row_count)
    }

    pub fn normalize(&mut self) {
        let max_cols = self.column_count();
        if max_cols == 0 {
            return;
        }

        if let Some(header) = &mut self.header {
            while header.cells.len() < max_cols {
                header.cells.push(Cell::new(""));
            }
        }

        for row in &mut self.rows {
            while row.cells.len() < max_cols {
                row.cells.push(Cell::new(""));
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.header.as_ref().map_or(true, Row::is_empty)
            && self.rows.iter().all(Row::is_empty)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TableFormat {
    #[default]
    Auto,
    Markdown,
    Csv,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BorderStyle {
    #[default]
    Single,
    Double,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TableAlignment {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ColorScope {
    #[default]
    Table,
    FullLine,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutConfig {
    pub align: TableAlignment,
    pub width: String,
    pub max_col_width: Option<u16>,
    pub wrap: bool,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            align: TableAlignment::default(),
            width: "auto".to_string(),
            max_col_width: None,
            wrap: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ColorConfig {
    pub frame_fg: Option<String>,
    pub frame_bg: Option<String>,
    pub content_fg: Option<String>,
    pub content_bg: Option<String>,
    pub color_scope: ColorScope,
    pub no_color: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpacingConfig {
    pub margin_left: u16,
    pub margin_top: u16,
    pub margin_bottom: u16,
    pub padding_horizontal: u16,
}

impl Default for SpacingConfig {
    fn default() -> Self {
        Self {
            margin_left: 0,
            margin_top: 0,
            margin_bottom: 0,
            padding_horizontal: 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(pub String);

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for ParseError {}

pub trait TableParser {
    fn parse(&self, input: &str) -> Result<Table, ParseError>;
}

pub trait TableRenderer {
    fn render(
        &self,
        table: &Table,
        layout: &LayoutConfig,
        colors: &ColorConfig,
        spacing: &SpacingConfig,
    ) -> String;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_normalization_balances_column_lengths() {
        let mut table = Table::new();
        table.header = Some(Row::from_strings(["Col1", "Col2", "Col3"]));
        table.add_row(Row::from_strings(["A"]));
        table.add_row(Row::from_strings(["B", "C"]));
        table.add_row(Row::from_strings(["D", "E", "F", "Extra"]));

        assert_eq!(table.column_count(), 4);
        table.normalize();

        assert_eq!(table.header.as_ref().unwrap().len(), 4);
        assert_eq!(table.header.as_ref().unwrap().cells[3].content, "");
        assert_eq!(table.rows[0].len(), 4);
        assert_eq!(table.rows[0].cells[0].content, "A");
        assert_eq!(table.rows[0].cells[1].content, "");
        assert_eq!(table.rows[1].len(), 4);
        assert_eq!(table.rows[2].len(), 4);
        assert_eq!(table.rows[2].cells[3].content, "Extra");
    }

    #[test]
    fn cell_and_row_creation_helpers() {
        let cell = Cell::new("test");
        assert_eq!(cell.content, "test");

        let row = Row::from_strings(["1", "2", "3"]);
        assert_eq!(row.len(), 3);
        assert!(!row.is_empty());
    }

    #[test]
    fn default_configs_have_expected_values() {
        let layout = LayoutConfig::default();
        assert_eq!(layout.align, TableAlignment::Left);
        assert_eq!(layout.width, "auto");
        assert_eq!(layout.max_col_width, None);
        assert!(!layout.wrap);

        let spacing = SpacingConfig::default();
        assert_eq!(spacing.margin_left, 0);
        assert_eq!(spacing.padding_horizontal, 1);

        let color = ColorConfig::default();
        assert_eq!(color.color_scope, ColorScope::Table);
        assert!(!color.no_color);
    }
}
