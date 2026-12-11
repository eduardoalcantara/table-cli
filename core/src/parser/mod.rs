//! Parsers de Markdown e CSV, com detecção automática de formato.
//!
//! Strategy: cada formato implementa `TableParser`. `parse_table` escolhe a estratégia.

mod csv;
mod detector;
mod markdown;

pub use csv::{sniff_delimiter, CsvParser};
pub use detector::{detect_format, parse_table};
pub use markdown::MarkdownParser;
