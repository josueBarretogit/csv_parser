use std::collections::HashMap;

use crate::{CsvParseError, CsvParser, CsvSeparators};

#[derive(Debug)]
pub struct UntypedCsvParserBuilder {
    separator: Option<CsvSeparators>,
}

impl UntypedCsvParserBuilder {
    #[inline]
    pub fn new() -> Self {
        Self { separator: None }
    }

    #[inline]
    pub fn with_separator(mut self, separator: CsvSeparators) -> Self {
        self.separator = Some(separator);
        self
    }

    #[inline]
    pub fn build(self) -> UntypedCsvParser {
        UntypedCsvParser {
            separator: self.separator.unwrap_or_default(),
        }
    }
}

/// CSV parser
#[derive(Debug)]
pub struct UntypedCsvParser {
    separator: CsvSeparators,
}

impl CsvParser for UntypedCsvParser {
    #[inline]
    fn parse_file(self, raw_file: &str) -> Result<Vec<HashMap<String, String>>, CsvParseError> {
        let columns = self.parse_columns(raw_file)?;

        self.parse_rows(&columns, raw_file)
    }
}

impl UntypedCsvParser {
    pub fn get_separator(&self) -> CsvSeparators {
        self.separator
    }
    /// Extracts the columns
    /// # Errors
    /// Returns `[CsvParseError::MissingColumns]` if no columns were provided
    fn parse_columns(&self, file: &str) -> Result<HashMap<usize, String>, CsvParseError> {
        let first_line = file.lines().nth(0).ok_or(CsvParseError::MissingColumns)?;

        let mut result = HashMap::new();

        for (index, palabra) in first_line.split(self.separator.as_char()).enumerate() {
            result.insert(index, palabra.to_string());
        }

        Ok(result)
    }

    /// Parses the csv rows, and therefore returns the csv file parsed as Hashmap
    fn parse_rows(
        &self,
        columns: &HashMap<usize, String>,
        file: &str,
    ) -> Result<Vec<HashMap<String, String>>, CsvParseError> {
        let mut result: Vec<HashMap<String, String>> = vec![];

        let mut rows = file.lines();

        rows.next();

        for (row_index, row) in rows.enumerate() {
            let lin = row.split(self.separator.as_char()).enumerate();

            let mut item: HashMap<_, _> = HashMap::new();

            for (index, value) in lin {
                let corresponding_col = columns.get(&index).ok_or(
                    CsvParseError::ColumnMismatch(crate::ColumnMismatchLocation {
                        no_column: columns.len(),
                        line_where_parsed_failed: row_index,
                        no_row: index,
                    }),
                )?;

                item.insert(corresponding_col.clone(), value.to_string());
            }

            result.push(item);
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    static EXAMPLE: &str = include_str!("./../tests/simple_csv.csv");

    #[test]
    fn it_parses_columns() {
        let csv_parser = UntypedCsvParserBuilder::new().build();

        let expected = HashMap::from([
            (0, "id".to_string()),
            (1, "name".to_string()),
            (2, "age".to_string()),
            (3, "city".to_string()),
        ]);

        assert_eq!(csv_parser.parse_columns(EXAMPLE).unwrap(), expected);
    }

    #[test]
    fn it_parses_untyped_csv_file() {
        let csv_parser = UntypedCsvParserBuilder::new().build();

        let first_item = HashMap::from([
            ("id".to_string(), "1".to_string()),
            ("name".to_string(), "Alice".to_string()),
            ("age".to_string(), "30".to_string()),
            ("city".to_string(), "New York".to_string()),
        ]);

        let second_item = HashMap::from([
            ("id".to_string(), "2".to_string()),
            ("name".to_string(), "Bob".to_string()),
            ("age".to_string(), "25".to_string()),
            ("city".to_string(), "Los Angeles".to_string()),
        ]);

        let expected = vec![first_item, second_item];

        let result = csv_parser.parse_file(EXAMPLE).unwrap();

        assert_eq!(result[0], expected[0]);
        assert_eq!(result[1], expected[1]);
        assert_eq!(3, result.len());
    }

    #[test]
    fn it_parses_file_depending_on_separator() {
        let semicolon_example = r#"id;name;age;city
1;Alice;30;New York
2;Bob;25;Los Angeles
3;Charlie;35;Chicago
4;Diana;28;Houston"#;

        let csv_parsers = UntypedCsvParser {
            separator: CsvSeparators::Semicolon,
        };
    }
}
