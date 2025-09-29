use std::{
    collections::HashMap,
    sync::Arc,
    thread::{JoinHandle, spawn},
};

use crate::{
    CsvParseError, CsvParser, CsvSeparators,
    csv::{UntypedCsvParser, UntypedCsvParserBuilder},
};

type JobResult = JoinHandle<Result<Vec<HashMap<String, String>>, CsvParseError>>;

#[derive(Debug)]
pub struct MultithreadCsvParserBuilder {
    separator: Option<CsvSeparators>,
    num_threads: Option<usize>,
}

impl MultithreadCsvParserBuilder {
    #[inline]
    pub fn new() -> Self {
        Self {
            separator: None,
            num_threads: None,
        }
    }

    #[inline]
    pub fn with_separator(mut self, separator: CsvSeparators) -> Self {
        self.separator = Some(separator);
        self
    }

    #[inline]
    pub fn with_num_threads(mut self, separator: CsvSeparators) -> Self {
        self.separator = Some(separator);
        self
    }

    #[inline]
    pub fn build(self) -> UntypedMultithreadedCsvParser {
        UntypedMultithreadedCsvParser {
            csv_parsers: Arc::new(
                UntypedCsvParserBuilder::new()
                    .with_separator(self.separator.unwrap_or_default())
                    .build(),
            ),

            num_threads: self.num_threads.unwrap_or(5),
        }
    }
}

fn parse_rows(
    columns: &HashMap<usize, String>,
    rows: &[String],
    separator: CsvSeparators,
) -> Result<Vec<HashMap<String, String>>, CsvParseError> {
    let mut result: Vec<HashMap<String, String>> = vec![];

    for (row_index, row) in rows.into_iter().enumerate() {
        let lin = row.split(separator.as_char()).enumerate();

        let mut item: HashMap<_, _> = HashMap::new();

        for (index, value) in lin {
            let corresponding_col = columns.get(&index).ok_or(CsvParseError::ColumnMismatch(
                crate::ColumnMismatchLocation {
                    no_column: columns.len(),
                    line_where_parsed_failed: row_index,
                    no_row: index,
                },
            ))?;

            item.insert(corresponding_col.clone(), value.to_string());
        }

        result.push(item);
    }

    Ok(result)
}

/// CSV parser
#[derive(Debug)]
pub struct UntypedMultithreadedCsvParser {
    csv_parsers: Arc<UntypedCsvParser>,
    num_threads: usize,
}

impl CsvParser for UntypedMultithreadedCsvParser {
    #[inline]
    fn parse_file(self, raw_file: &str) -> Result<Vec<HashMap<String, String>>, CsvParseError> {
        let columns = self.parse_columns(raw_file)?;

        self.parse_rows(&columns, raw_file)
    }
}

impl UntypedMultithreadedCsvParser {
    /// Extracts the columns
    /// # Errors
    /// Returns `[CsvParseError::MissingColumns]` if no columns were provided
    fn parse_columns(&self, file: &str) -> Result<HashMap<usize, String>, CsvParseError> {
        let first_line = file.lines().nth(0).ok_or(CsvParseError::MissingColumns)?;

        let mut result = HashMap::new();

        for (index, palabra) in first_line
            .split(self.csv_parsers.get_separator().as_char())
            .enumerate()
        {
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
        let mut final_result: Vec<Vec<HashMap<String, String>>> = vec![];

        let mut jobs: Vec<JobResult> = vec![];

        let mut rows = file.lines();

        rows.next();

        let separator = self.csv_parsers.get_separator();

        let lines_split: Vec<String> = rows.map(String::from).collect::<Vec<String>>();

        let lines_split: Vec<Vec<String>> =
            lines_split.chunks(1_000_000).map(|v| v.to_vec()).collect();

        for chunk in lines_split.into_iter().take(2) {
            let columns = columns.clone();

            let handle = spawn(move || parse_rows(&columns, chunk.iter().as_slice(), separator));

            jobs.push(handle);
        }

        for job in jobs {
            let res = job.join().unwrap();

            if let Ok(re) = res {
                final_result.push(re);
            }
        }

        Ok(final_result.iter().flatten().cloned().collect())
    }
}

//#[cfg(test)]
//mod tests {
//    use std::collections::HashMap;
//
//    use super::*;
//
//    static EXAMPLE: &str = include_str!("./../tests/simple_csv.csv");
//
//    #[test]
//    fn it_parses_columns() {
//        let csv_parser = UntypedMultithreadedCsvParserBuilder::new().build();
//
//        let expected = HashMap::from([
//            (0, "id".to_string()),
//            (1, "name".to_string()),
//            (2, "age".to_string()),
//            (3, "city".to_string()),
//        ]);
//
//        assert_eq!(csv_parser.parse_columns(EXAMPLE).unwrap(), expected);
//    }
//
//    #[test]
//    fn it_parses_untyped_csv_file() {
//        let csv_parser = UntypedMultithreadedCsvParserBuilder::new().build();
//
//        let first_item = HashMap::from([
//            ("id".to_string(), "1".to_string()),
//            ("name".to_string(), "Alice".to_string()),
//            ("age".to_string(), "30".to_string()),
//            ("city".to_string(), "New York".to_string()),
//        ]);
//
//        let second_item = HashMap::from([
//            ("id".to_string(), "2".to_string()),
//            ("name".to_string(), "Bob".to_string()),
//            ("age".to_string(), "25".to_string()),
//            ("city".to_string(), "Los Angeles".to_string()),
//        ]);
//
//        let expected = vec![first_item, second_item];
//
//        let result = csv_parser.parse_file(EXAMPLE).unwrap();
//
//        assert_eq!(result[0], expected[0]);
//        assert_eq!(result[1], expected[1]);
//        assert_eq!(3, result.len());
//    }
//
//    #[test]
//    fn it_parses_file_depending_on_separator() {
//        let semicolon_example = r#"id;name;age;city
//1;Alice;30;New York
//2;Bob;25;Los Angeles
//3;Charlie;35;Chicago
//4;Diana;28;Houston"#;
//
//        let csv_parsers = UntypedMultithreadedCsvParser {
//            separator: CsvSeparators::Semicolon,
//        };
//    }
//}
