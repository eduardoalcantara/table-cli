use crate::domain::{ParseError, Row, Table, TableParser};

pub struct CsvParser {
    pub delimiter: Option<char>,
}

impl Default for CsvParser {
    fn default() -> Self {
        Self { delimiter: None }
    }
}

impl TableParser for CsvParser {
    fn parse(&self, input: &str) -> Result<Table, ParseError> {
        if input.trim().is_empty() {
            return Ok(Table::new());
        }
        let delimiter = self.delimiter.unwrap_or_else(|| sniff_delimiter(input));
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(delimiter as u8)
            .has_headers(false)
            .flexible(true)
            .from_reader(input.as_bytes());

        let mut records = Vec::new();
        for record in reader.records() {
            let record = record.map_err(|err| ParseError(err.to_string()))?;
            records.push(Row::from_strings(record.iter().map(str::trim)));
        }

        let mut table = Table::new();
        if records.len() >= 2 {
            table.header = Some(records.remove(0));
            table.rows = records;
        } else {
            table.rows = records;
        }
        table.normalize();
        Ok(table)
    }
}

pub fn sniff_delimiter(input: &str) -> char {
    let sample: String = input.lines().take(10).collect::<Vec<_>>().join("\n");
    let mut best = ',';
    let mut best_count = 0;
    for delimiter in [',', ';', '\t'] {
        let count = sample.matches(delimiter).count();
        if count > best_count {
            best = delimiter;
            best_count = count;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_comma_semicolon_and_tab() {
        let comma = CsvParser { delimiter: Some(',') }.parse("nome,cidade\nAna,Belém").unwrap();
        assert_eq!(comma.header.unwrap().cells[1].content, "cidade");
        assert_eq!(comma.rows[0].cells[1].content, "Belém");

        let semi = CsvParser { delimiter: Some(';') }.parse("nome;cidade\nAna;Belém").unwrap();
        assert_eq!(semi.rows[0].cells[0].content, "Ana");

        let tab = CsvParser { delimiter: Some('\t') }.parse("nome\tcidade\nAna\tBelém").unwrap();
        assert_eq!(tab.rows[0].cells[1].content, "Belém");
    }

    #[test]
    fn parses_quoted_fields_and_single_row_without_header() {
        let quoted = CsvParser::default().parse("\"a,b\",c\n1,2").unwrap();
        assert_eq!(quoted.header.unwrap().cells[0].content, "a,b");
        assert_eq!(quoted.rows[0].cells[1].content, "2");

        let single = CsvParser::default().parse("só uma linha").unwrap();
        assert!(single.header.is_none());
        assert_eq!(single.rows[0].cells[0].content, "só uma linha");
    }

    #[test]
    fn sniffs_semicolon_when_it_dominates() {
        assert_eq!(sniff_delimiter("a;b;c\n1;2;3"), ';');
        assert_eq!(sniff_delimiter("a\tb\n1\t2"), '\t');
    }
}
