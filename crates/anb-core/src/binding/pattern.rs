//! The pattern of a binding: a `.gitignore` line without negation, with
//! brace expansion, relative to the repository root.

use globset::{GlobBuilder, GlobMatcher};

use super::BadBinding;

/// A path or a pattern a record is bound to.
#[derive(Debug, Clone)]
pub struct Pattern {
    text: String,
    matcher: GlobMatcher,
}

impl Pattern {
    /// The pattern written as `text`.
    ///
    /// # Errors
    /// [`BadBinding::TrailingSlash`] for a pattern that ends in a slash,
    /// [`BadBinding::Url`] for a URL, and [`BadBinding::NotABinding`] for an
    /// empty text, a text with a space, or a glob that does not parse.
    pub fn parse(text: &str) -> Result<Self, BadBinding> {
        check_text(text)?;
        let matcher = GlobBuilder::new(&glob(text))
            .literal_separator(true)
            .backslash_escape(true)
            .build()
            .map_err(|_| BadBinding::NotABinding)?
            .compile_matcher();
        Ok(Self {
            text: text.to_owned(),
            matcher,
        })
    }

    /// Whether the pattern matches `path`, a file's path relative to the
    /// repository root with `/` between its parts.
    #[must_use]
    pub fn matches(&self, path: &str) -> bool {
        self.matcher.is_match(path)
    }

    /// The pattern as the record writes it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl PartialEq for Pattern {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for Pattern {}

/// Refuses a text that cannot name a path: a URL, an empty text, a text with
/// a space, which would hold a second value, and a text that ends in a slash.
pub(super) fn check_text(text: &str) -> Result<(), BadBinding> {
    if text.contains("://") {
        return Err(BadBinding::Url);
    }
    if text.is_empty() || text.contains(char::is_whitespace) {
        return Err(BadBinding::NotABinding);
    }
    match text.strip_suffix('/') {
        Some("") => Err(BadBinding::NotABinding),
        Some(directory) => Err(BadBinding::TrailingSlash {
            pattern: format!("{directory}/**"),
        }),
        None => Ok(()),
    }
}

/// The glob that matches what the pattern matches: a leading slash anchors
/// a pattern at the root, as a slash inside it does, and a pattern without
/// a slash matches at any depth.
fn glob(text: &str) -> String {
    if let Some(anchored) = text.strip_prefix('/') {
        return anchored.to_owned();
    }
    if text.contains('/') {
        return text.to_owned();
    }
    format!("**/{text}")
}
