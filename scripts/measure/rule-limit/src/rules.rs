//! The lines of a notebook's rules, and their size.

use anb::fs_storage::FsStorage;
use anb::settings;
use anb::working_tree::WorkingTree;
use anb_core::context::{CurrentTask, session};
use anb_core::notebook::Notebook;
use std::fmt::Write as _;
use std::path::Path;

const DIRECTORY: &str = ".agent-notebook";

/// The lines of the shared rules that name no path, one for each, as the
/// session-start text carries them.
pub fn lines(root: &Path) -> Result<String, String> {
    let storage = FsStorage::new(root.join(DIRECTORY));
    let tree = WorkingTree::open(root.to_path_buf());
    let config = settings::load(&storage, &tree, DIRECTORY, false);
    let notebook = Notebook::load(&storage, DIRECTORY)
        .map_err(|error| format!("{}: {error:?}", root.display()))?;
    let session = session(&notebook, None, &tree, &CurrentTask::None, None, &config)
        .map_err(|error| format!("{}: {error:?}", root.display()))?;
    let mut lines = String::new();
    for title in &session.rules {
        let _ = writeln!(lines, "  {title}");
    }
    Ok(lines)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Counted {
    pub characters: usize,
    pub tokens: usize,
}

impl Counted {
    #[must_use]
    pub fn of(text: &str) -> Self {
        Self {
            characters: text.chars().count(),
            tokens: tiktoken_rs::o200k_base_singleton()
                .encode_ordinary(text)
                .len(),
        }
    }

    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        reason = "a count of characters far below 2^52"
    )]
    pub fn characters_per_token(&self) -> f64 {
        self.characters as f64 / self.tokens as f64
    }

    /// The characters one percent of a window of `window` tokens holds, at
    /// this text's characters a token, rounded down.
    #[must_use]
    pub fn characters_in_one_percent(&self, window: u64) -> u64 {
        let wide = |count: usize| u64::try_from(count).unwrap_or(u64::MAX);
        window * wide(self.characters) / (100 * wide(self.tokens))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn rule(root: &Path, directory: &str, name: &str, title: &str, paths: &str) {
        let directory = root.join(DIRECTORY).join(directory);
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            directory.join(format!("{name}.md")),
            format!("---\ntitle: {title}\nauthor: A\ncreated: 2026-11-01\n{paths}---\n\nWhy.\n"),
        )
        .unwrap();
    }

    #[test]
    fn the_lines_are_the_titles_of_the_live_rules_that_name_no_path() {
        let root = tempfile::tempdir().unwrap();
        rule(root.path(), "rules", "decision.first", "Keep it small", "");
        rule(root.path(), "rules", "decision.second", "Say why", "");
        rule(
            root.path(),
            "rules",
            "decision.bound",
            "Bound",
            "paths:\n  - src/lib.rs\n",
        );
        rule(root.path(), "archive/rules", "decision.old", "Old", "");
        let lines = lines(root.path()).unwrap();
        assert_eq!(lines, "  Keep it small\n  Say why\n");
    }

    #[test]
    fn a_text_of_two_words_is_two_tokens() {
        assert_eq!(
            Counted::of("hello world"),
            Counted {
                characters: 11,
                tokens: 2
            }
        );
    }

    #[test]
    fn one_percent_of_a_window_is_the_characters_that_many_tokens_hold() {
        let counted = Counted {
            characters: 1000,
            tokens: 250,
        };
        assert!((counted.characters_per_token() - 4.0).abs() < f64::EPSILON);
        assert_eq!(counted.characters_in_one_percent(200_000), 8_000);
        assert_eq!(counted.characters_in_one_percent(1_000_000), 40_000);
    }
}
