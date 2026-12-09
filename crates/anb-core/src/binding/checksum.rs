//! The checksum of a range of lines and the search for a range by its checksum.
//!
//! A line's value is a SHA-256 digest of its indentation step and its text,
//! and a range's checksum is the Karp-Rabin polynomial of its line values,
//! so that a window rolls down a file at a constant cost per line.

use std::collections::HashSet;
use std::hash::BuildHasher;
use std::str::FromStr;

use sha2::{Digest, Sha256};

use super::Lines;

/// The modulus of the polynomial, 2^61 − 1. It is part of the format, as
/// [`base`] is: another modulus gives every range other digits, and every
/// binding written before it would fail.
const MODULUS: u64 = (1 << 61) - 1;

/// Sixteen lowercase hexadecimal digits in a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Checksum(u64);

impl std::fmt::Display for Checksum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

impl serde::Serialize for Checksum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// The text is not sixteen lowercase hexadecimal digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAChecksum;

impl FromStr for Checksum {
    type Err = NotAChecksum;

    fn from_str(digits: &str) -> Result<Self, Self::Err> {
        let lowercase_hex = |byte: &u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte);
        if digits.len() != 16 || !digits.as_bytes().iter().all(lowercase_hex) {
            return Err(NotAChecksum);
        }
        u64::from_str_radix(digits, 16)
            .map(Checksum)
            .map_err(|_| NotAChecksum)
    }
}

/// Why a range of lines has no checksum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChecksumError {
    /// The range ends after the last line of the file.
    BeyondEnd { lines_in_file: usize },
    /// The first or the last line of the range is blank.
    BlankEdge,
}

/// The checksum of `lines` in `text`, the bytes of a file.
///
/// # Errors
/// [`ChecksumError::BeyondEnd`] when the file is shorter than the range, and
/// [`ChecksumError::BlankEdge`] when the range starts or ends on a blank line.
pub fn checksum(text: &[u8], lines: Lines) -> Result<Checksum, ChecksumError> {
    let file = split(text);
    let Some(range) = file.get(lines.first() - 1..lines.last()) else {
        return Err(ChecksumError::BeyondEnd {
            lines_in_file: file.len(),
        });
    };
    let lines: Vec<Line> = range.iter().map(|line| Line::read(line)).collect();
    if lines[0].is_blank() || lines[lines.len() - 1].is_blank() {
        return Err(ChecksumError::BlankEdge);
    }
    let base = base();
    let fingerprint = values(&lines)
        .iter()
        .fold(0, |sum, value| add(multiply(sum, base), value.following));
    Ok(Checksum(fingerprint))
}

/// Every window of `length` lines in `text` whose checksum is one of
/// `wanted`, in the order of their first lines.
///
/// One pass over the file tests every window, whatever `length` is.
#[must_use]
pub fn locate<S: BuildHasher>(
    text: &[u8],
    length: usize,
    wanted: &HashSet<Checksum, S>,
) -> Vec<(Lines, Checksum)> {
    LineValues::of(text).locate(length, wanted)
}

/// The values of every line of a file. Each costs a SHA-256 digest, so a
/// file whose ranges are checked, or searched at several lengths, is worth
/// reading into these once.
pub struct LineValues {
    values: Vec<Value>,
    blank: Vec<bool>,
}

impl LineValues {
    #[must_use]
    pub fn of(text: &[u8]) -> Self {
        let lines: Vec<Line> = split(text).into_iter().map(Line::read).collect();
        Self {
            values: values(&lines),
            blank: lines.iter().map(Line::is_blank).collect(),
        }
    }

    /// The checksum of `lines`, the same as [`checksum`] gives.
    ///
    /// # Errors
    /// The errors of [`checksum`].
    pub fn checksum(&self, lines: Lines) -> Result<Checksum, ChecksumError> {
        let (start, end) = (lines.first() - 1, lines.last() - 1);
        if end >= self.values.len() {
            return Err(ChecksumError::BeyondEnd {
                lines_in_file: self.values.len(),
            });
        }
        if self.blank[start] || self.blank[end] {
            return Err(ChecksumError::BlankEdge);
        }
        let base = base();
        let fingerprint = self.values[start + 1..=end]
            .iter()
            .fold(self.values[start].first, |sum, value| {
                add(multiply(sum, base), value.following)
            });
        Ok(Checksum(fingerprint))
    }

    /// Every window of `length` lines whose checksum is one of `wanted`, in
    /// the order of their first lines, as [`locate`] finds them.
    #[must_use]
    pub fn locate<S: BuildHasher>(
        &self,
        length: usize,
        wanted: &HashSet<Checksum, S>,
    ) -> Vec<(Lines, Checksum)> {
        let values = &self.values;
        if length == 0 || values.len() < length {
            return Vec::new();
        }
        let base = base();
        let top = power(base, length - 1);
        let mut fingerprint = values[..length]
            .iter()
            .fold(0, |sum, value| add(multiply(sum, base), value.following));
        let mut found = Vec::new();
        for start in 0..=values.len() - length {
            let end = start + length - 1;
            if start > 0 {
                let dropped = multiply(values[start - 1].following, top);
                fingerprint = add(
                    multiply(subtract(fingerprint, dropped), base),
                    values[end].following,
                );
            }
            if self.blank[start] || self.blank[end] {
                continue;
            }
            let correction = subtract(values[start].first, values[start].following);
            let window = Checksum(add(fingerprint, multiply(correction, top)));
            if wanted.contains(&window) {
                let lines = Lines {
                    first: start + 1,
                    last: end + 1,
                };
                found.push((lines, window));
            }
        }
        found
    }
}

/// The value of a line inside a window that starts above it, and its value
/// when the window starts on it, where its step is `=`.
struct Value {
    following: u64,
    first: u64,
}

fn values(lines: &[Line]) -> Vec<Value> {
    let mut previous: Option<&[u8]> = None;
    lines
        .iter()
        .map(|line| {
            if line.is_blank() {
                return Value {
                    following: blank_value(),
                    first: blank_value(),
                };
            }
            let step =
                previous.map_or_else(|| b"=".to_vec(), |above| step(line.indentation, above));
            previous = Some(line.indentation);
            Value {
                following: line_value(&step, line.text),
                first: line_value(b"=", line.text),
            }
        })
        .collect()
}

/// A line without its line end and trailing whitespace, split into its
/// indentation and its text.
struct Line<'a> {
    indentation: &'a [u8],
    text: &'a [u8],
}

impl<'a> Line<'a> {
    fn read(line: &'a [u8]) -> Self {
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

    fn is_blank(&self) -> bool {
        self.text.is_empty()
    }
}

/// The lines of a file; a line end after the last line opens no further line.
fn split(text: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = text.split(|byte| *byte == b'\n').collect();
    if lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines
}

/// How `indentation` differs from `above`, the indentation of the previous
/// non-blank line.
fn step(indentation: &[u8], above: &[u8]) -> Vec<u8> {
    if indentation == above {
        return b"=".to_vec();
    }
    if let Some(added) = indentation.strip_prefix(above) {
        return [b">".as_slice(), added].concat();
    }
    if let Some(removed) = above.strip_prefix(indentation) {
        return [b"<".as_slice(), removed].concat();
    }
    [b"!".as_slice(), indentation].concat()
}

fn line_value(step: &[u8], text: &[u8]) -> u64 {
    digest(&[step, &[0], text].concat())
}

fn blank_value() -> u64 {
    digest(b"")
}

/// The constant `B` of the polynomial; the format version is its input.
fn base() -> u64 {
    digest(b"agent-notebook/2")
}

/// The first eight bytes of SHA-256, big-endian, reduced modulo [`MODULUS`].
fn digest(input: &[u8]) -> u64 {
    let hash = Sha256::digest(input);
    let mut head = [0; 8];
    head.copy_from_slice(&hash[..8]);
    u64::from_be_bytes(head) % MODULUS
}

fn multiply(a: u64, b: u64) -> u64 {
    let product = u128::from(a) * u128::from(b) % u128::from(MODULUS);
    u64::try_from(product).expect("a residue is below the modulus")
}

fn add(a: u64, b: u64) -> u64 {
    (a + b) % MODULUS
}

fn subtract(a: u64, b: u64) -> u64 {
    (a + MODULUS - b) % MODULUS
}

fn power(base: u64, exponent: usize) -> u64 {
    (0..exponent).fold(1, |product, _| multiply(product, base))
}
