use crate::fares::FARE_FILE_VERSION;
use std::collections::HashMap;
use std::fs::read_to_string;

pub fn make_toc_name_map() -> HashMap<String, String> {
    let toc_file = read_to_string(format!("data/fares/{FARE_FILE_VERSION}.TOC")).unwrap();

    make_toc_name_map_from_lines(toc_file.lines())
}

fn make_toc_name_map_from_lines<'a>(
    lines: impl IntoIterator<Item = &'a str>,
) -> HashMap<String, String> {
    lines
        .into_iter()
        .filter(|line: &&str| line.starts_with('T') && line.chars().nth(41) == Some('Y'))
        .map(|line: &str| (line[1..3].to_string(), line[3..33].trim().to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::make_toc_name_map_from_lines;
    use std::ops::Range;

    fn record(length: usize, fields: &[(Range<usize>, &str)]) -> String {
        let mut line = vec![b' '; length];

        for (range, value) in fields {
            assert!(range.start + value.len() <= range.end);
            line[range.start..range.start + value.len()].copy_from_slice(value.as_bytes());
        }

        String::from_utf8(line).unwrap()
    }

    #[test]
    fn parses_only_current_toc_records() {
        let current = record(
            42,
            &[
                (0..1, "T"),
                (1..3, "GW"),
                (3..33, "Great Western Railway"),
                (41..42, "Y"),
            ],
        );
        let expired = record(
            42,
            &[
                (0..1, "T"),
                (1..3, "XX"),
                (3..33, "Excluded Operator"),
                (41..42, "N"),
            ],
        );
        let other_record = record(
            42,
            &[
                (0..1, "A"),
                (1..3, "NO"),
                (3..33, "Not A TOC"),
                (41..42, "Y"),
            ],
        );

        let toc_names = make_toc_name_map_from_lines([
            current.as_str(),
            expired.as_str(),
            other_record.as_str(),
        ]);

        assert_eq!(toc_names.len(), 1);
        assert_eq!(
            toc_names.get("GW"),
            Some(&"Great Western Railway".to_string())
        );
    }
}
