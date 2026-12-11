use crate::domain::{Cell, ParseError, Row, Table, TableParser};

pub struct MarkdownParser;

impl TableParser for MarkdownParser {
    fn parse(&self, input: &str) -> Result<Table, ParseError> {
        let mut before_separator = Vec::new();
        let mut after_separator = Vec::new();
        let mut saw_separator = false;

        for line in input.lines() {
            let Some(cells) = split_pipe_row(line) else {
                continue;
            };
            if is_separator(&cells) {
                saw_separator = true;
                continue;
            }
            let row = Row::new(cells.into_iter().map(Cell::new).collect());
            if saw_separator {
                after_separator.push(row);
            } else {
                before_separator.push(row);
            }
        }

        let mut table = Table::new();
        if saw_separator {
            if let Some(header) = before_separator.first().cloned() {
                table.header = Some(header);
                table.rows.extend(before_separator.into_iter().skip(1));
            }
            table.rows.extend(after_separator);
        } else {
            table.rows = before_separator;
        }
        table.normalize();
        Ok(table)
    }
}

fn split_pipe_row(line: &str) -> Option<Vec<String>> {
    let trimmed = line.trim();
    if !trimmed.contains('|') {
        return None;
    }
    let starts = trimmed.starts_with('|');
    let ends = trimmed.ends_with('|');
    let mut parts: Vec<&str> = trimmed.split('|').collect();
    if starts && !parts.is_empty() {
        parts.remove(0);
    }
    if ends && !parts.is_empty() {
        parts.pop();
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.into_iter().map(|cell| cell.trim().to_string()).collect())
}

fn is_separator(cells: &[String]) -> bool {
    !cells.is_empty() && cells.iter().all(|cell| is_separator_cell(cell))
}

fn is_separator_cell(cell: &str) -> bool {
    let bytes = cell.as_bytes();
    if bytes.len() < 3 {
        return false;
    }
    let start = usize::from(bytes[0] == b':');
    let end = usize::from(bytes[bytes.len() - 1] == b':');
    let dashes = &bytes[start..bytes.len() - end];
    dashes.len() >= 3 && dashes.iter().all(|byte| *byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_unaligned_markdown_and_drops_separator() {
        let input = "\
| Nome | Cidade |
| --- | :---: |
| Ana | Belém |
| João  |  São Paulo|";
        let table = MarkdownParser.parse(input).unwrap();
        assert_eq!(table.header.unwrap().cells[0].content, "Nome");
        assert_eq!(table.rows.len(), 2);
        assert_eq!(table.rows[0].cells[1].content, "Belém");
        assert_eq!(table.rows[1].cells[0].content, "João");
        assert_eq!(table.rows[1].cells[1].content, "São Paulo");
        assert!(table.rows.iter().all(|row| !row.cells.iter().any(|cell| cell.content.contains("---"))));
    }

    #[test]
    fn tolerates_missing_outer_pipes_and_uneven_rows() {
        let input = "\
Item | Qtd
---|---
café |
chá | 2 | extra";
        let table = MarkdownParser.parse(input).unwrap();
        assert_eq!(table.header.as_ref().unwrap().len(), 3);
        assert_eq!(table.rows[0].cells[0].content, "café");
        assert_eq!(table.rows[0].cells[1].content, "");
        assert_eq!(table.rows[1].cells[2].content, "extra");
    }
}
