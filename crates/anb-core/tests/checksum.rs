//! The conformance vectors of the checksum, read from `tests/vectors/`.

use std::collections::HashSet;
use std::path::Path;

use anb_core::binding::{Checksum, ChecksumError, Lines, checksum, locate};

fn vectors(table: &str) -> Vec<(String, Vec<String>)> {
    let text = std::fs::read_to_string(directory().join(table)).unwrap();
    text.lines()
        .filter(|row| !row.starts_with('#'))
        .map(|row| {
            let mut columns = row.split('\t').map(str::to_owned);
            let file = columns.next().unwrap();
            (file, columns.collect())
        })
        .collect()
}

fn directory() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vectors"))
}

fn bytes(file: &str) -> Vec<u8> {
    std::fs::read(directory().join(file)).unwrap()
}

fn number(column: &str) -> usize {
    column.parse().unwrap()
}

#[test]
fn every_range_of_the_vectors_has_its_checksum() {
    for (file, columns) in vectors("checksums.tsv") {
        let lines = Lines::new(number(&columns[0]), number(&columns[1])).unwrap();
        let found = checksum(&bytes(&file), lines).unwrap();
        assert_eq!(found.to_string(), columns[2], "{file}");
    }
}

#[test]
fn every_window_with_a_wanted_checksum_is_located() {
    for (file, columns) in vectors("locations.tsv") {
        let text = bytes(&file);
        let wanted: Checksum = columns[1].parse().unwrap();
        let starts: Vec<usize> = locate(&text, number(&columns[0]), &HashSet::from([wanted]))
            .into_iter()
            .map(|(lines, _)| lines.first())
            .collect();
        let expected: Vec<usize> = columns[2..].iter().map(|start| number(start)).collect();
        assert_eq!(starts, expected, "{file}");
    }
}

#[test]
fn a_range_past_the_last_line_has_no_checksum() {
    let text = b"fn main() {}\n";
    assert_eq!(
        checksum(text, Lines::new(1, 2).unwrap()),
        Err(ChecksumError::BeyondEnd { lines_in_file: 1 })
    );
}

#[test]
fn a_range_that_starts_or_ends_on_a_blank_line_has_no_checksum() {
    let text = b"fn main() {\n\n    run();\n   \n}\n";
    assert_eq!(
        checksum(text, Lines::new(2, 3).unwrap()),
        Err(ChecksumError::BlankEdge)
    );
    assert_eq!(
        checksum(text, Lines::new(3, 4).unwrap()),
        Err(ChecksumError::BlankEdge)
    );
}
