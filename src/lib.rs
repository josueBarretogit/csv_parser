use std::{collections::HashMap, error::Error, fmt::Display};

pub mod csv;
pub mod multithreaded_csv;

#[derive(Debug, Default, Clone, Copy)]
pub enum CsvSeparators {
    #[default]
    Coma,
    Semicolon,
    Other(char),
}

impl CsvSeparators {
    #[inline]
    pub fn as_char(&self) -> char {
        match self {
            Self::Coma => ',',
            Self::Semicolon => ';',
            Self::Other(user_provided_separator) => *user_provided_separator,
        }
    }
}

#[derive(Debug)]
pub struct ColumnMismatchLocation {
    pub line_where_parsed_failed: usize,
    pub no_column: usize,
    pub no_row: usize,
}

#[derive(Debug)]
pub enum CsvParseError {
    MissingColumns,
    ColumnMismatch(ColumnMismatchLocation),
}

impl Display for CsvParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingColumns => write!(
                f,
                "Missing columns, the file provided is either empty or wrongly formatted"
            ),
            Self::ColumnMismatch(col) => {
                write!(
                    f,
                    "Columns and row length mismatch at line: {}, expected {} columns, got",
                    col.line_where_parsed_failed, col.no_column
                )
            }
        }
    }
}

impl Error for CsvParseError {}

pub trait CsvParser {
    fn parse_file(self, raw_file: &str) -> Result<Vec<HashMap<String, String>>, CsvParseError>;
}
