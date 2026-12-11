use super::{CsvParser, MarkdownParser};
use crate::domain::{ParseError, Table, TableFormat, TableParser};

pub fn parse_table(input: &str, format: TableFormat, delimiter: Option<char>) -> Result<Table, ParseError> {
    let resolved = match format {
        TableFormat::Auto => detect_format(input),
        other => other,
    };
    match resolved {
        TableFormat::Markdown => MarkdownParser.parse(input),
        TableFormat::Csv | TableFormat::Auto => CsvParser { delimiter }.parse(input),
    }
}

pub fn detect_format(input: &str) -> TableFormat {
    let mut saw_pipe = false;
    let mut saw_separator = false;
    for line in input.lines().take(30) {
        let trimmed = line.trim();
        if !trimmed.contains('|') {
            continue;
        }
        saw_pipe = true;
        if is_markdown_separator(trimmed) {
            saw_separator = true;
            break;
        }
    }
    if saw_pipe && saw_separator {
        TableFormat::Markdown
    } else {
        TableFormat::Csv
    }
}

fn is_markdown_separator(line: &str) -> bool {
    let trimmed = line.trim().trim_matches('|');
    let cells = trimmed.split('|').map(str::trim).filter(|cell| !cell.is_empty());
    let mut any = false;
    for cell in cells {
        any = true;
        if !is_separator_cell(cell) {
            return false;
        }
    }
    any
}

fn is_separator_cell(cell: &str) -> bool {
    let bytes = cell.as_bytes();
    if bytes.len() < 3 {
        return false;
    }
    let start = usize::from(bytes[0] == b':');
    let end = usize::from(bytes[bytes.len() - 1] == b':');
    if start + end > bytes.len() {
        return false;
    }
    let dashes = &bytes[start..bytes.len() - end];
    dashes.len() >= 3 && dashes.iter().all(|byte| *byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_markdown_and_csv() {
        let markdown = "|a|b|\n|---|---|\n|1|2|";
        assert_eq!(detect_format(markdown), TableFormat::Markdown);
        let table = parse_table(markdown, TableFormat::Auto, None).unwrap();
        assert_eq!(table.header.unwrap().cells[0].content, "a");
        assert_eq!(table.rows[0].cells[1].content, "2");

        let csv = "a,b\n1,2";
        assert_eq!(detect_format(csv), TableFormat::Csv);
        let table = parse_table(csv, TableFormat::Auto, None).unwrap();
        assert_eq!(table.rows[0].cells[0].content, "1");
    }
}
