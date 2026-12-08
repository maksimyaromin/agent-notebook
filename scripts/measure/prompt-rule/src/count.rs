//! The conditions under which the prompt rule names a record, each run over
//! the messages of every session.

use crate::transcript::{Event, Session};
use anb_core::context::{Match, Vocabulary};
use anb_core::record::Name;
use std::collections::BTreeSet;

/// What a match must have for the prompt rule to name its record. The
/// shipped rule names a record on [`Condition::TwoWords`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    OneWord,
    TwoWords,
    /// Two words, and at least a third of the record's words that are not
    /// common.
    TwoWordsAndAThird,
}

impl Condition {
    pub const ALL: [Condition; 3] = [
        Condition::OneWord,
        Condition::TwoWords,
        Condition::TwoWordsAndAThird,
    ];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Condition::OneWord => "one word",
            Condition::TwoWords => "two words",
            Condition::TwoWordsAndAThird => "two words, and at least a third of the record's words",
        }
    }

    fn admits(self, found: &Match) -> bool {
        match self {
            Condition::OneWord => found.shared >= 1,
            Condition::TwoWords => found.shared >= 2,
            Condition::TwoWordsAndAThird => found.shared >= 2 && 3 * found.shared >= found.words,
        }
    }
}

/// What one condition did over the sessions.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Count {
    /// Messages that got at least one line.
    pub messages: usize,
    pub lines: usize,
    /// Lines whose record a later tool call of the same session opened.
    pub opened: usize,
    /// Opened lines whose record a hook's text named earlier in the session,
    /// so that the session may have opened it for that text and not for the
    /// line.
    pub named_by_hook: usize,
}

/// Runs `condition` over every message a person typed, as the prompt hook
/// would: at most `limit` lines a message, and a record named once in a
/// session not named again until the session is compacted.
#[must_use]
pub fn count(
    condition: Condition,
    vocabulary: &Vocabulary,
    sessions: &[Session],
    limit: usize,
) -> Count {
    let mut count = Count::default();
    for session in sessions {
        let mut delivered = BTreeSet::new();
        for (index, event) in session.events.iter().enumerate() {
            match event {
                Event::Typed(message) => {
                    let named: Vec<Name> = vocabulary
                        .matches(message)
                        .into_iter()
                        .filter(|found| {
                            condition.admits(found) && !delivered.contains(&found.record.name)
                        })
                        .take(limit)
                        .map(|found| found.record.name)
                        .collect();
                    let later = &session.events[index + 1..];
                    count.messages += usize::from(!named.is_empty());
                    count.lines += named.len();
                    let earlier = &session.events[..index];
                    for name in named.iter().filter(|name| opened(later, name)) {
                        count.opened += 1;
                        count.named_by_hook += usize::from(named_by_hook(earlier, name));
                    }
                    delivered.extend(named);
                }
                Event::Compacted => delivered.clear(),
                Event::ToolCall(_) | Event::Hook(_) => {}
            }
        }
    }
    count
}

/// Whether a tool call among `events` opens `record`: its input names the
/// record's file, `<name>.md`, in any tool (a read, a search of the file,
/// an edit), or runs `show` with its name. A call that only mentions the name, such as a commit message
/// or a prompt handed to another agent, does not open it.
fn opened(events: &[Event], record: &Name) -> bool {
    let name = record.as_str();
    events.iter().any(|event| {
        let Event::ToolCall(input) = event else {
            return false;
        };
        input.match_indices(name).any(|(at, _)| {
            let (before, after) = (&input[..at], &input[at + name.len()..]);
            let file = after.starts_with(".md") && !before.ends_with(name_character);
            file || (ends_the_name(after) && shows(before))
        })
    })
}

fn named_by_hook(events: &[Event], record: &Name) -> bool {
    let name = record.as_str();
    events.iter().any(|event| {
        let Event::Hook(text) = event else {
            return false;
        };
        text.match_indices(name).any(|(at, _)| {
            !text[..at].ends_with(name_character) && ends_the_name(&text[at + name.len()..])
        })
    })
}

/// A character of a record's name or of the path before it; a name that
/// follows one is the end of a longer name.
fn name_character(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '-' | '_' | '.')
}

/// A longer name that begins with this one is another record.
fn ends_the_name(after: &str) -> bool {
    !after
        .chars()
        .next()
        .is_some_and(|character| character.is_alphanumeric() || matches!(character, '-' | '_'))
}

/// Whether `before` ends with the word `show` and its options, so that the
/// name after it is the record `show` prints. Quotes around the name may be
/// escaped, since a tool call's input is JSON text.
fn shows(before: &str) -> bool {
    let mut words = before
        .trim_end_matches(['\'', '"', '\\'])
        .split_whitespace()
        .rev()
        .skip_while(|word| word.starts_with('-'));
    words.next() == Some("show") && before.ends_with(|character: char| !character.is_alphanumeric())
}
