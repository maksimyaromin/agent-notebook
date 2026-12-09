//! What the checksum covers: properties over generated ranges of lines.

use std::collections::HashSet;

use anb_core::binding::{Checksum, LineValues, Lines, checksum, locate};
use proptest::prelude::*;

/// A line as written: its indentation and its text, empty on a blank line.
#[derive(Debug, Clone)]
struct Line {
    indentation: String,
    text: String,
}

fn line(indentation: &'static str) -> impl Strategy<Value = Line> {
    (
        indentation,
        prop_oneof![1 => Just(String::new()), 4 => text()],
    )
        .prop_map(|(indentation, text)| Line { indentation, text })
}

fn text() -> impl Strategy<Value = String> {
    "[a-z(){};=.]([a-z(){};=. ]{0,12}[a-z(){};=.])?"
}

/// A range whose first and last lines are not blank.
fn range(indentation: &'static str) -> impl Strategy<Value = Vec<Line>> {
    prop::collection::vec(line(indentation), 1..12).prop_filter("edges are not blank", |lines| {
        !lines[0].text.is_empty() && !lines[lines.len() - 1].text.is_empty()
    })
}

fn file(lines: &[Line], line_end: &str) -> Vec<u8> {
    let mut text = String::new();
    for line in lines {
        text.push_str(&line.indentation);
        text.push_str(&line.text);
        text.push_str(line_end);
    }
    text.into_bytes()
}

fn checksum_of(lines: &[Line]) -> Checksum {
    checksum(&file(lines, "\n"), Lines::new(1, lines.len()).unwrap()).unwrap()
}

fn non_blank(lines: &[Line]) -> Vec<usize> {
    (0..lines.len())
        .filter(|&i| !lines[i].text.is_empty())
        .collect()
}

proptest! {
    #[test]
    fn indenting_the_whole_range_keeps_its_checksum(
        lines in range(" {0,6}"),
        shift in prop_oneof![Just("    "), Just("\t"), Just("  \t")],
    ) {
        let shifted: Vec<Line> = lines
            .iter()
            .map(|line| Line { indentation: format!("{shift}{}", line.indentation), ..line.clone() })
            .collect();
        prop_assert_eq!(checksum_of(&shifted), checksum_of(&lines));
    }

    #[test]
    fn crlf_line_ends_keep_the_checksum(lines in range("[ \t]{0,6}")) {
        let crlf = file(&lines, "\r\n");
        prop_assert_eq!(
            checksum(&crlf, Lines::new(1, lines.len()).unwrap()).unwrap(),
            checksum_of(&lines)
        );
    }

    #[test]
    fn trailing_whitespace_keeps_the_checksum(
        lines in range("[ \t]{0,6}"),
        trailing in prop::collection::vec("[ \t]{0,3}", 12),
    ) {
        let padded: Vec<Line> = lines
            .iter()
            .zip(&trailing)
            .map(|(line, end)| {
                let indentation = if line.text.is_empty() { end.clone() } else { line.indentation.clone() };
                let text = if line.text.is_empty() { String::new() } else { format!("{}{end}", line.text) };
                Line { indentation, text }
            })
            .collect();
        prop_assert_eq!(
            checksum(&file(&padded, "\n"), Lines::new(1, lines.len()).unwrap()).unwrap(),
            checksum_of(&lines)
        );
    }

    #[test]
    fn editing_one_character_of_a_line_changes_the_checksum(
        lines in range("[ \t]{0,6}"),
        which in any::<prop::sample::Index>(),
        position in any::<prop::sample::Index>(),
    ) {
        let candidates = non_blank(&lines);
        let target = candidates[which.index(candidates.len())];
        let mut text: Vec<char> = lines[target].text.chars().collect();
        let at = position.index(text.len());
        if text[at] == ' ' {
            return Ok(());
        }
        text[at] = if text[at] == 'x' { 'y' } else { 'x' };
        let mut edited = lines.clone();
        edited[target].text = text.into_iter().collect();
        prop_assert_ne!(checksum_of(&edited), checksum_of(&lines));
    }

    #[test]
    fn indenting_one_line_of_several_changes_the_checksum(
        lines in range(" {0,8}").prop_filter("two non-blank lines", |lines| non_blank(lines).len() >= 2),
        which in any::<prop::sample::Index>(),
    ) {
        let candidates = non_blank(&lines);
        let target = candidates[which.index(candidates.len())];
        let mut indented = lines.clone();
        indented[target].indentation.push(' ');
        prop_assert_ne!(checksum_of(&indented), checksum_of(&lines));
    }

    #[test]
    fn locating_finds_every_window_with_the_checksum_computed_in_place(
        lines in prop::collection::vec(line("[ \t]{0,4}"), 1..30),
        length in 1_usize..8,
    ) {
        let text = file(&lines, "\n");
        let windows: Vec<(Lines, Checksum)> = (1..=lines.len().saturating_sub(length - 1))
            .filter_map(|first| {
                let range = Lines::new(first, first + length - 1)?;
                checksum(&text, range).ok().map(|found| (range, found))
            })
            .collect();
        let wanted: HashSet<Checksum> = windows.iter().map(|(_, found)| *found).collect();
        prop_assert_eq!(locate(&text, length, &wanted), windows);
    }

    #[test]
    fn the_line_values_of_a_file_give_every_range_the_checksum_of_its_text(
        lines in prop::collection::vec(line("[ \t]{0,4}"), 1..20),
    ) {
        let text = file(&lines, "\n");
        let values = LineValues::of(&text);
        for first in 1..=lines.len() + 1 {
            for last in first..=lines.len() + 1 {
                let range = Lines::new(first, last).unwrap();
                prop_assert_eq!(values.checksum(range), checksum(&text, range));
            }
        }
    }
}
