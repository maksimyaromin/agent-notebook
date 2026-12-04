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
    /// Lines whose record a later tool call of the same session named.
    pub opened: usize,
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
                    count.opened += named.iter().filter(|name| opened(later, name)).count();
                    delivered.extend(named);
                }
                Event::Compacted => delivered.clear(),
                Event::ToolCall(_) => {}
            }
        }
    }
    count
}

/// Whether a tool call among `events` names `record`: a read of its file,
/// `anb show` with its name, a search for it. A longer name that begins
/// with this one is another record.
fn opened(events: &[Event], record: &Name) -> bool {
    let name = record.as_str();
    events.iter().any(|event| {
        let Event::ToolCall(input) = event else {
            return false;
        };
        input.match_indices(name).any(|(at, _)| {
            let after = input[at + name.len()..].chars().next();
            !after.is_some_and(|character| {
                character.is_alphanumeric() || matches!(character, '-' | '_')
            })
        })
    })
}
