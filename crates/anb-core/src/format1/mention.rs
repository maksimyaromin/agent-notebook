//! The Mention scan: id-shaped tokens in body text, found on demand.
//!
//! A scan, not a parse: the one piece of markdown it reads is the backtick
//! run — an id inside a code span or a fenced block is a quotation, not a
//! mention — nothing is stored, no body byte is ever written. A hit is a
//! hint for Debt and the view surfaces, never a validity judgment.

use crate::format1::grammar;
use std::collections::BTreeSet;

const TYPE_PREFIXES: [&str; 4] = ["task.", "decision.", "note.", "question."];

/// The ids cited in `text`, first appearance first, each once.
///
/// A candidate must stand at an ASCII word boundary on both sides:
/// `subtask.x` and `task.fooBar` cite nothing, `(task.x)` and a
/// sentence-final `task.x.` cite `task.x`. Every hit satisfies the id
/// grammar. An id inside a code span is a quotation and never a hit.
pub(crate) fn mentions(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut found: Vec<&str> = Vec::new();
    let mut seen = BTreeSet::new();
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
        match id_at(text, at) {
            Some(id) => {
                if seen.insert(id) {
                    found.push(id);
                }
                at += id.len();
            }
            // Skip the whole word so its tail cannot fake a boundary.
            None => at += word_len(bytes, at),
        }
    }
    found
}

/// The targets of `[[target]]` and `[[target|label]]` references in
/// `text` that are not ids, first appearance first, each once: the wiki
/// form a reader follows by name and the scan above cannot. A reference in
/// code is a quotation, as an id there is, and one never spans lines.
pub(crate) fn wiki_targets(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut found: Vec<&str> = Vec::new();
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
        let Some(inner) = wiki_inner_at(text, at) else {
            at += 1;
            continue;
        };
        let target = inner.split('|').next().unwrap_or_default().trim();
        if !target.is_empty() && grammar::id_error(target).is_some() && !found.contains(&target) {
            found.push(target);
        }
        at += "[[".len() + inner.len() + "]]".len();
    }
    found
}

/// What stands between `[[` at `at` and the `]]` closing it on the same
/// line, if a reference opens there.
fn wiki_inner_at(text: &str, at: usize) -> Option<&str> {
    // `at` walks bytes, so the text is sliced only once it is known to
    // start an ASCII `[[`.
    if !text.as_bytes()[at..].starts_with(b"[[") {
        return None;
    }
    let rest = &text[at + "[[".len()..];
    let line = rest.split('\n').next().unwrap_or_default();
    line.find("]]").map(|close| &rest[..close])
}

/// A fence opens at a line-leading run of three or more backticks.
fn opens_fence(bytes: &[u8], at: usize) -> bool {
    (at == 0 || bytes[at - 1] == b'\n') && backtick_run_len(bytes, at) >= 3
}

/// Where the scan resumes after the fence opening at `at`: past the run of
/// the line-leading closer, which markdown only asks to be at least as
/// long as the opener — or the end of the text, since an unclosed fence
/// swallows everything after it.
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
/// the run opens — closed by the next run of exactly its length on the
/// same line, since the bodies here hold one log entry per line and a pair
/// across entries would let one stray backtick unquote every later one —
/// or past the run alone when none closes it, so what follows an unpaired
/// run still scans as prose.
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

/// A word starts at an id-run byte not preceded by one; `.`, `-`, and `_`
/// block too, so a dotted or hyphenated compound is one word, not two.
fn starts_word(bytes: &[u8], at: usize) -> bool {
    let in_word = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_');
    in_word(bytes[at]) && (at == 0 || !in_word(bytes[at - 1]))
}

/// The run length from `at`, which sits on a word byte.
fn word_len(bytes: &[u8], at: usize) -> usize {
    bytes[at..]
        .iter()
        .position(|byte| !byte.is_ascii_alphanumeric() && !matches!(byte, b'.' | b'-' | b'_'))
        .unwrap_or(bytes.len() - at)
}

/// The id starting exactly at `at`, if one does: a type prefix, then the
/// longest `[a-z0-9-]` run trimmed of trailing hyphens — so `task.x.` and
/// `task.x-` cite `task.x` — rejected whole when the run continues into a
/// longer word or fails the id grammar.
fn id_at(text: &str, at: usize) -> Option<&str> {
    let rest = &text[at..];
    let prefix = TYPE_PREFIXES
        .into_iter()
        .find(|prefix| rest.starts_with(prefix))?;
    let run_len = rest[prefix.len()..]
        .bytes()
        .position(|byte| !byte.is_ascii_lowercase() && !byte.is_ascii_digit() && byte != b'-')
        .unwrap_or(rest.len() - prefix.len());
    let after_run = rest[prefix.len() + run_len..].bytes().next();
    if after_run.is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_') {
        return None;
    }
    let slug = rest[prefix.len()..prefix.len() + run_len].trim_end_matches('-');
    let id = &rest[..prefix.len() + slug.len()];
    grammar::id_error(id).is_none().then_some(id)
}

#[cfg(test)]
mod tests {
    use super::mentions;

    /// The scan's rules, each as a text carrying it and the ids that text
    /// cites, in order of first appearance.
    const CITATIONS: &[(&str, &str, &[&str])] = &[
        (
            "a candidate stands at a word boundary on both sides",
            "The subtask.gone helper and task.goneBar are prose, not citations.",
            &[],
        ),
        (
            "a sentence-final id cites without its stop",
            "Blocked by task.gone.",
            &["task.gone"],
        ),
        (
            "a trailing hyphen falls off",
            "See task.gone- for why.",
            &["task.gone"],
        ),
        (
            "a dotted chain cites up to its first stop",
            "See task.foo.bar here.",
            &["task.foo"],
        ),
        (
            "an underscore joins the word, so what follows is a symbol",
            "The _task.gone symbol is code.",
            &[],
        ),
        (
            "an underscore runs the id on into a symbol, which cites nothing",
            "The task.gone_bar handle is code.",
            &[],
        ),
        (
            "an id cited twice is one hit, and hits keep their order",
            "task.gone above, decision.rule between, task.gone again.",
            &["task.gone", "decision.rule"],
        ),
        (
            "an id in a code span is a quotation; a bare one beside it still cites",
            "The corpus case `task.quoted` waits on task.gone.",
            &["task.gone"],
        ),
        (
            "a fenced block is a quotation, and the scan resumes after it",
            "```\nanb view task.gone\n```\nthen task.after cites.",
            &["task.after"],
        ),
        (
            "a fence closes on a run at least as long as its opener",
            "```\nanb view task.gone\n````\nthen task.after cites.",
            &["task.after"],
        ),
        (
            "an unclosed fence quotes to the end",
            "```\nanb view task.gone\nand task.after too.",
            &[],
        ),
        (
            "span backticks pair within one line, never across log entries",
            "- 2026-08-26 -: the ` character is special\n- 2026-08-27 -: renamed the `task.ghost` case\n",
            &[],
        ),
        (
            "an unpaired run quotes nothing, so what follows it still cites",
            "A stray ` backtick, then task.gone.",
            &["task.gone"],
        ),
        (
            "a span closes only on a run of its own length",
            "``a `task.inner` chain`` beside task.gone.",
            &["task.gone"],
        ),
        (
            "multi-byte neighbors leave the scan intact",
            "A café note — task.gone cites, «`task.quoted`» does not.",
            &["task.gone"],
        ),
    ];

    #[test]
    fn a_text_cites_the_ids_the_scan_s_rules_leave_standing() {
        let broken: Vec<String> = CITATIONS
            .iter()
            .filter(|(_, text, cited)| mentions(text) != *cited)
            .map(|(rule, text, cited)| {
                format!("{rule}: {text:?} cites {:?}, not {cited:?}", mentions(text))
            })
            .collect();
        assert!(broken.is_empty(), "{}", broken.join("\n"));
    }

    #[test]
    fn an_id_longer_than_the_grammar_allows_is_not_a_mention() {
        let past_the_cap = format!("See task.{} maybe.", "a".repeat(100));
        assert_eq!(mentions(&past_the_cap), Vec::<&str>::new());
    }
}
