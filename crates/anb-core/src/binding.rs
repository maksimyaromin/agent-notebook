//! Bindings of a record to the code it is about, and the checksum of bound lines.

mod checksum;
mod pattern;

pub use checksum::{Checksum, ChecksumError, LineValues, NotAChecksum, checksum, locate};
pub use pattern::Pattern;

use serde::Serialize;

/// An item of a record's `paths` list as the record holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// A bare string.
    String(String),
    /// A mapping, its keys and values in the order the record writes them.
    Mapping(Vec<(String, String)>),
}

/// What a record is bound to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Binding {
    /// A file, a directory or a pattern.
    Pattern(Pattern),
    /// A range of lines in one file, with their checksum.
    Lines {
        path: String,
        lines: Lines,
        checksum: Checksum,
    },
}

impl Binding {
    /// The binding an item of `paths` holds: a bare string is a path or a
    /// pattern, and a mapping of `path` and `checksum` is a range of lines
    /// whose `path` ends in a GitHub line fragment, `#L29-L35` or `#L29`.
    ///
    /// # Errors
    /// [`BindingError::NoChecksum`] for lines without a checksum, and
    /// [`BindingError::Bad`] for an item of neither form.
    pub fn parse(item: &Item) -> Result<Self, BindingError> {
        match item {
            Item::String(text) => Self::parse_string(text),
            Item::Mapping(entries) => Self::parse_mapping(entries),
        }
    }

    /// The item a record writes for this binding.
    #[must_use]
    pub fn item(&self) -> Item {
        match self {
            Binding::Pattern(pattern) => Item::String(pattern.as_str().to_owned()),
            Binding::Lines {
                path,
                lines,
                checksum,
            } => Item::Mapping(vec![
                ("path".to_owned(), format!("{path}{}", lines.fragment())),
                ("checksum".to_owned(), checksum.to_string()),
            ]),
        }
    }

    fn parse_string(text: &str) -> Result<Self, BindingError> {
        match Location::read(text)? {
            Location::Lines { path, lines } => Err(BindingError::NoChecksum { path, lines }),
            Location::Pattern(pattern) => Ok(Binding::Pattern(pattern)),
        }
    }

    fn parse_mapping(entries: &[(String, String)]) -> Result<Self, BindingError> {
        let value = |key: &str| {
            entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.as_str())
        };
        let keys: Vec<&str> = entries.iter().map(|(key, _)| key.as_str()).collect();
        let named = matches!(
            keys.as_slice(),
            ["path"] | ["path", "checksum"] | ["checksum", "path"]
        );
        let Some(path) = value("path").filter(|_| named) else {
            return Err(BindingError::Bad(BadBinding::NotABinding));
        };
        let Location::Lines { path, lines } = Location::read(path)? else {
            return Err(BindingError::Bad(BadBinding::NotABinding));
        };
        let Some(digits) = value("checksum") else {
            return Err(BindingError::NoChecksum { path, lines });
        };
        let checksum = digits
            .parse()
            .map_err(|_| BindingError::Bad(BadBinding::NotABinding))?;
        Ok(Binding::Lines {
            path,
            lines,
            checksum,
        })
    }
}

/// What the text of a path names: lines of one file, or a pattern.
enum Location {
    Lines { path: String, lines: Lines },
    Pattern(Pattern),
}

impl Location {
    fn read(text: &str) -> Result<Self, BindingError> {
        let pattern = |text: &str| Pattern::parse(text).map_err(BindingError::Bad);
        let Some((path, fragment)) = text.rsplit_once("#L") else {
            return pattern(text).map(Location::Pattern);
        };
        if !fragment.starts_with(|first: char| first.is_ascii_digit()) {
            return pattern(text).map(Location::Pattern);
        }
        let lines = Lines::read(fragment).ok_or(BindingError::Bad(BadBinding::NotABinding))?;
        pattern::check_text(path).map_err(BindingError::Bad)?;
        Ok(Location::Lines {
            path: path.to_owned(),
            lines,
        })
    }
}

/// A range of lines in a file, numbered from 1, both ends included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Lines {
    first: usize,
    last: usize,
}

impl Lines {
    /// The range `first..=last`; `None` when `first` is 0 or after `last`.
    #[must_use]
    pub fn new(first: usize, last: usize) -> Option<Self> {
        (first >= 1 && first <= last).then_some(Self { first, last })
    }

    /// The range from the fragment GitHub writes after `#`, without its
    /// leading `L`: `29-L35` or `29`.
    #[must_use]
    pub fn read(fragment: &str) -> Option<Self> {
        let number = |digits: &str| {
            digits
                .bytes()
                .all(|byte| byte.is_ascii_digit())
                .then(|| digits.parse().ok())
                .flatten()
        };
        match fragment.split_once("-L") {
            Some((first, last)) => Self::new(number(first)?, number(last)?),
            None => Self::new(number(fragment)?, number(fragment)?),
        }
    }

    /// The GitHub fragment of the range: `#L29-L35`, or `#L29` for one line.
    #[must_use]
    pub fn fragment(self) -> String {
        if self.first == self.last {
            format!("#L{}", self.first)
        } else {
            format!("#L{}-L{}", self.first, self.last)
        }
    }

    #[must_use]
    pub fn first(self) -> usize {
        self.first
    }

    #[must_use]
    pub fn last(self) -> usize {
        self.last
    }
}

/// Why an item of a record's `paths` is not a binding in its final form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingError {
    /// The item has neither form of a binding.
    Bad(BadBinding),
    /// The item names lines and carries no checksum for them.
    NoChecksum { path: String, lines: Lines },
}

/// How an item fails to be a binding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "problem", rename_all = "kebab-case")]
pub enum BadBinding {
    /// Neither a path or a pattern, nor a mapping of `path` and `checksum`.
    NotABinding,
    /// A pattern that ends in a slash; `pattern` is the directory written
    /// as `dir/**`.
    TrailingSlash { pattern: String },
    /// A URL, which belongs in a record's links.
    Url,
}
