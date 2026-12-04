//! The conformance vectors of patterns, read from `tests/vectors/patterns.tsv`.

use anb_core::binding::Pattern;

#[test]
fn every_pattern_of_the_vectors_matches_exactly_its_paths() {
    let table = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/vectors/patterns.tsv"
    ))
    .unwrap();
    for row in table.lines().filter(|row| !row.starts_with('#')) {
        let columns: Vec<&str> = row.split('\t').collect();
        let pattern = Pattern::parse(columns[0]).unwrap();
        assert_eq!(
            pattern.matches(columns[1]),
            columns[2] == "yes",
            "{} against {}",
            columns[0],
            columns[1]
        );
    }
}
