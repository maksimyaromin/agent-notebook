//! The ranges of a file that a person would bind: blocks of deeper-indented lines.

use crate::lines::{Line, split};

/// A block of lines, numbered from 1, both ends included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    pub first: usize,
    pub last: usize,
    /// How many blocks enclose this one.
    pub depth: usize,
}

/// Every block of `text`.
///
/// A block opens on a non-blank line that is followed by a line indented
/// further. It reaches the last line of the run of lines indented further than
/// the opener, and one line more when the next line is at the opener's
/// indentation and holds only closing punctuation.
pub fn blocks(text: &[u8]) -> Vec<Block> {
    let lines: Vec<Line> = split(text).into_iter().map(Line::read).collect();
    let mut found = Vec::new();
    let mut open_ends: Vec<usize> = Vec::new();
    for (index, opener) in lines.iter().enumerate() {
        if opener.is_blank() {
            continue;
        }
        let Some(last) = block_end(&lines, index) else {
            continue;
        };
        while open_ends.last().is_some_and(|end| *end < index) {
            open_ends.pop();
        }
        found.push(Block {
            first: index + 1,
            last: last + 1,
            depth: open_ends.len(),
        });
        open_ends.push(last);
    }
    found
}

/// The index of the last line of the block that opens at `opener`, if one does.
fn block_end(lines: &[Line], opener: usize) -> Option<usize> {
    let indentation = lines[opener].indentation;
    let mut last = None;
    for (index, line) in lines.iter().enumerate().skip(opener + 1) {
        if line.is_blank() {
            continue;
        }
        if line.is_indented_beyond(indentation) {
            last = Some(index);
            continue;
        }
        let closes =
            line.indentation == indentation && line.text.iter().all(|b| CLOSERS.contains(b));
        return last.map(|last| if closes { index } else { last });
    }
    last
}

/// Punctuation that closes a block on a line of its own.
const CLOSERS: &[u8] = b"}]);,>";

#[cfg(test)]
mod tests {
    use super::*;

    fn block(first: usize, last: usize, depth: usize) -> Block {
        Block { first, last, depth }
    }

    #[test]
    fn a_function_with_a_closing_brace_is_one_block() {
        let text = b"fn f() {\n    a();\n    b();\n}\nfn g() {}\n";
        assert_eq!(blocks(text), vec![block(1, 4, 0)]);
    }

    #[test]
    fn an_inner_block_is_one_level_deeper() {
        let text = b"impl X {\n    fn f() {\n        a();\n    }\n}\n";
        assert_eq!(blocks(text), vec![block(1, 5, 0), block(2, 4, 1)]);
    }

    #[test]
    fn a_block_without_a_closer_ends_on_its_last_deeper_line() {
        let text = b"def f():\n    a()\n\n    b()\n\nx = 1\n";
        assert_eq!(blocks(text), vec![block(1, 4, 0)]);
    }

    #[test]
    fn a_line_at_the_opener_indentation_that_is_not_a_closer_stays_outside() {
        let text = b"a:\n  b: 1\nc: 2\n";
        assert_eq!(blocks(text), vec![block(1, 2, 0)]);
    }

    #[test]
    fn a_tab_line_does_not_extend_a_space_line() {
        let text = b"    a\n\tb\n";
        assert_eq!(blocks(text), Vec::new());
    }
}
