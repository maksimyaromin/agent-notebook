//! A file as lines, each split into indentation and text.

/// A line without its line end and trailing whitespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line<'a> {
    pub indentation: &'a [u8],
    pub text: &'a [u8],
}

impl<'a> Line<'a> {
    pub fn read(line: &'a [u8]) -> Self {
        let end = line
            .iter()
            .rposition(|byte| !matches!(byte, b' ' | b'\t' | b'\r'))
            .map_or(0, |last| last + 1);
        let line = &line[..end];
        let start = line
            .iter()
            .position(|byte| !matches!(byte, b' ' | b'\t'))
            .unwrap_or(line.len());
        Self {
            indentation: &line[..start],
            text: &line[start..],
        }
    }

    pub fn is_blank(&self) -> bool {
        self.text.is_empty()
    }

    /// Whether this line's indentation is longer than `other` and starts with it.
    pub fn is_indented_beyond(&self, other: &[u8]) -> bool {
        self.indentation.len() > other.len() && self.indentation.starts_with(other)
    }
}

/// The lines of a file; a line end after the last line opens no further line.
pub fn split(text: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = text.split(|byte| *byte == b'\n').collect();
    if lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines
}

/// Whether two indentations are related: one is the other with characters added.
pub fn related(a: &[u8], b: &[u8]) -> bool {
    a.starts_with(b) || b.starts_with(a)
}
