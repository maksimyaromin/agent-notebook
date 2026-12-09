//! Decides whether two states of a range differ in whitespace only, and how.

use crate::lines::{Line, related};

/// How two states of a range differ when no character other than whitespace does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// Only the number of blank lines differs.
    BlankLines,
    /// Indentation differs and a tab became spaces or the reverse.
    TabsAndSpaces,
    /// Indentation of some lines differs, with the same kind of character.
    Indentation,
    /// Spacing inside a line differs, as when columns are aligned.
    SpacingInLine,
    /// Lines were joined or split.
    Rewrap,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::BlankLines,
        Kind::TabsAndSpaces,
        Kind::Indentation,
        Kind::SpacingInLine,
        Kind::Rewrap,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Kind::BlankLines => "blank lines added or removed",
            Kind::TabsAndSpaces => "a tab turned into spaces, or the reverse",
            Kind::Indentation => "indentation of some lines",
            Kind::SpacingInLine => "spacing inside a line, an alignment",
            Kind::Rewrap => "lines joined or split, a re-wrap",
        }
    }
}

/// The kind of whitespace-only difference between `old` and `new` lines, or
/// `None` when a character other than whitespace differs.
pub fn classify(old: &[Vec<u8>], new: &[Vec<u8>]) -> Option<Kind> {
    if significant(old) != significant(new) {
        return None;
    }
    let (old, new) = (content(old), content(new));
    if old.len() != new.len() {
        return Some(Kind::Rewrap);
    }
    if old.iter().zip(&new).any(|(a, b)| a.text != b.text) {
        return Some(Kind::SpacingInLine);
    }
    let changed: Vec<_> = old
        .iter()
        .zip(&new)
        .filter(|(a, b)| a.indentation != b.indentation)
        .collect();
    if changed.is_empty() {
        return Some(Kind::BlankLines);
    }
    let turned = changed
        .iter()
        .any(|(a, b)| a.indentation.contains(&b'\t') != b.indentation.contains(&b'\t'));
    Some(if turned {
        Kind::TabsAndSpaces
    } else {
        Kind::Indentation
    })
}

/// Every byte of the lines that is not ASCII whitespace.
fn significant(lines: &[Vec<u8>]) -> Vec<u8> {
    lines
        .iter()
        .flatten()
        .copied()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect()
}

fn content(lines: &[Vec<u8>]) -> Vec<Line<'_>> {
    lines
        .iter()
        .map(|line| Line::read(line))
        .filter(|line| !line.is_blank())
        .collect()
}

/// Whether two neighbouring non-blank lines of `lines` have indentations
/// neither of which extends the other.
pub fn has_unrelated_pair(lines: &[Vec<u8>]) -> bool {
    let lines = content(lines);
    lines
        .windows(2)
        .any(|pair| !related(pair[0].indentation, pair[1].indentation))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<Vec<u8>> {
        text.lines().map(|line| line.as_bytes().to_vec()).collect()
    }

    #[test]
    fn a_changed_token_is_not_whitespace_only() {
        assert_eq!(classify(&lines("a = 1\nb"), &lines("a = 2\nb")), None);
    }

    #[test]
    fn a_tab_turned_into_spaces_is_reported_as_such() {
        let old = lines("if x {\n\ty();\n}");
        let new = lines("if x {\n    y();\n}");
        assert_eq!(classify(&old, &new), Some(Kind::TabsAndSpaces));
    }

    #[test]
    fn one_line_indented_further_is_an_indentation_change() {
        let old = lines("f(a,\nb)");
        let new = lines("f(a,\n  b)");
        assert_eq!(classify(&old, &new), Some(Kind::Indentation));
    }

    #[test]
    fn an_inserted_blank_line_is_a_blank_line_change() {
        assert_eq!(
            classify(&lines("a\nb"), &lines("a\n\nb")),
            Some(Kind::BlankLines)
        );
    }

    #[test]
    fn columns_aligned_with_spaces_are_a_spacing_change() {
        let old = lines("let a = 1;\nlet bb = 2;");
        let new = lines("let a  = 1;\nlet bb = 2;");
        assert_eq!(classify(&old, &new), Some(Kind::SpacingInLine));
    }

    #[test]
    fn a_line_split_in_two_is_a_rewrap() {
        let old = lines("call(a, b, c)");
        let new = lines("call(a,\n    b, c)");
        assert_eq!(classify(&old, &new), Some(Kind::Rewrap));
    }

    #[test]
    fn a_tab_beside_spaces_is_an_unrelated_pair() {
        assert!(has_unrelated_pair(&lines("\tfoo\n    bar")));
    }

    #[test]
    fn nested_indentation_and_blank_lines_between_are_related() {
        assert!(!has_unrelated_pair(&lines("a\n  b\n\n    c\n  d")));
    }
}
