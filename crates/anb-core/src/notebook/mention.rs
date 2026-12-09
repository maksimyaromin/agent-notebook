//! The names a body mentions. A name inside a code span or a fenced block
//! is a quotation and mentions nothing.

use crate::record::{Name, TYPE_WORDS};

/// The names `body` mentions, first appearance first, each once with the
/// byte offset of its first appearance. A name
/// stands at an ASCII word boundary on both sides: `subtask.x` and
/// `task.x_y` mention nothing, `(task.x)` and a sentence-final `task.x.`
/// mention `task.x`.
pub(crate) fn mentions(body: &str) -> Vec<(Name, usize)> {
    let bytes = body.as_bytes();
    let mut found: Vec<(Name, usize)> = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'`' {
            at = if opens_fence(bytes, at) {
                after_fence(bytes, at)
            } else {
                after_span_run(bytes, at)
            };
            continue;
        }
        if !starts_word(bytes, at) {
            at += 1;
            continue;
        }
        match name_at(body, at) {
            Some(name) => {
                let start = at;
                at += name.as_str().len();
                if !found.iter().any(|(known, _)| *known == name) {
                    found.push((name, start));
                }
            }
            None => at += 1,
        }
    }
    found
}

/// A fence opens at a line-leading run of three or more backticks.
fn opens_fence(bytes: &[u8], at: usize) -> bool {
    (at == 0 || bytes[at - 1] == b'\n') && backtick_run_len(bytes, at) >= 3
}

/// Where the scan resumes after the fence opening at `at`: past the run of
/// the line-leading closer, which Markdown only asks to be at least as
/// long as the opener, or at the end of the text, since an unclosed fence
/// takes everything after it.
fn after_fence(bytes: &[u8], at: usize) -> usize {
    let opener = backtick_run_len(bytes, at);
    let mut line_start = next_line_start(bytes, at + opener);
    while line_start < bytes.len() {
        if bytes[line_start] == b'`' {
            let closer = backtick_run_len(bytes, line_start);
            if closer >= opener {
                return line_start + closer;
            }
        }
        line_start = next_line_start(bytes, line_start);
    }
    bytes.len()
}

/// Where the scan resumes after the span run at `at`: past the code span
/// the run opens, or past the run alone when none closes it, so that what
/// follows an unpaired run still scans as prose. A span closes on the next
/// run of exactly its length on the same line: a log holds one entry per
/// line, and a pair across entries would let one stray backtick unquote
/// every later entry.
fn after_span_run(bytes: &[u8], at: usize) -> usize {
    let opener = backtick_run_len(bytes, at);
    let mut seek = at + opener;
    while seek < bytes.len() && bytes[seek] != b'\n' {
        if bytes[seek] != b'`' {
            seek += 1;
            continue;
        }
        let closer = backtick_run_len(bytes, seek);
        if closer == opener {
            return seek + closer;
        }
        seek += closer;
    }
    at + opener
}

fn next_line_start(bytes: &[u8], from: usize) -> usize {
    bytes[from..]
        .iter()
        .position(|byte| *byte == b'\n')
        .map_or(bytes.len(), |newline| from + newline + 1)
}

fn backtick_run_len(bytes: &[u8], at: usize) -> usize {
    bytes[at..]
        .iter()
        .position(|byte| *byte != b'`')
        .unwrap_or(bytes.len() - at)
}

/// A word starts at a word byte that no word byte precedes. `.`, `-` and
/// `_` are word bytes, so a dotted or hyphenated compound is one word.
fn starts_word(bytes: &[u8], at: usize) -> bool {
    let in_word = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_');
    in_word(bytes[at]) && (at == 0 || !in_word(bytes[at - 1]))
}

/// The name starting exactly at `at`, if one does: a type word and a
/// dot, then the longest `[a-z0-9-]` run trimmed of trailing hyphens, so
/// `task.x.` and `task.x-` name `task.x`; nothing when the run continues
/// into a longer word.
fn name_at(text: &str, at: usize) -> Option<Name> {
    let rest = &text[at..];
    let prefix = TYPE_WORDS.into_iter().find_map(|word| {
        rest.strip_prefix(word)
            .filter(|after| after.starts_with('.'))
            .map(|_| word.len() + 1)
    })?;
    let run_len = rest[prefix..]
        .bytes()
        .position(|byte| !byte.is_ascii_lowercase() && !byte.is_ascii_digit() && byte != b'-')
        .unwrap_or(rest.len() - prefix);
    let after_run = rest[prefix + run_len..].bytes().next();
    if after_run.is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_') {
        return None;
    }
    let slug = rest[prefix..prefix + run_len].trim_end_matches('-');
    Name::parse(&rest[..prefix + slug.len()]).ok()
}
