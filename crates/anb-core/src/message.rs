//! What the Core reports: one value per diagnostic, with typed fields.
//!
//! The Core never words a message. The command line turns each value into
//! its sentence, and a program reads the same value as JSON.

use crate::config::{ConfigProblem, SettingsFile};
use crate::record::Name;
use serde::{Serialize, Serializer};

/// A message serializes to its code, its level and its typed fields.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(remote = "Self", tag = "code", rename_all = "kebab-case")]
pub enum Message {
    /// A settings file has a key or a value the format does not take; the
    /// value that applied before it stays in force.
    BadConfig {
        file: SettingsFile,
        #[serde(flatten)]
        problem: Box<ConfigProblem>,
    },
    /// The notebook is written in a format newer than this build writes.
    NewerFormat {
        format: u32,
    },
    BadFrontmatter {
        record: Name,
        #[serde(flatten)]
        at: Span,
        form: Form,
    },
    NoFrontmatter {
        record: Name,
        file: String,
    },
    BadName {
        file: String,
    },
    /// `files` are every file of the name, in the order the notebook reads
    /// them.
    DuplicateName {
        name: Name,
        files: Vec<String>,
    },
    /// A committed record refers to `target`, a record or a path that
    /// exists only under `local/`.
    LocalReference {
        record: Name,
        file: String,
        target: String,
    },
    MissingField {
        record: Name,
        file: String,
        field: String,
    },
    BadValue {
        record: Name,
        #[serde(flatten)]
        at: Span,
        field: String,
        value: String,
        form: Form,
    },
    UnknownField {
        record: Name,
        #[serde(flatten)]
        at: Span,
        field: String,
        near: Option<String>,
    },
}

impl Message {
    /// The level a message has when the settings neither silence nor
    /// raise it.
    #[must_use]
    pub fn level(&self) -> Level {
        match self {
            Message::BadConfig { .. } => Level::Warning,
            Message::NewerFormat { .. }
            | Message::BadFrontmatter { .. }
            | Message::NoFrontmatter { .. }
            | Message::BadName { .. }
            | Message::DuplicateName { .. }
            | Message::LocalReference { .. }
            | Message::MissingField { .. }
            | Message::BadValue { .. }
            | Message::UnknownField { .. } => Level::Error,
        }
    }
}

impl Serialize for Message {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        struct Fields<'a>(&'a Message);
        impl Serialize for Fields<'_> {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                Message::serialize(self.0, serializer)
            }
        }
        #[derive(Serialize)]
        struct Leveled<'a> {
            #[serde(flatten)]
            fields: Fields<'a>,
            level: Level,
        }
        Leveled {
            fields: Fields(self),
            level: self.level(),
        }
        .serialize(serializer)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Error,
    Warning,
}

/// The part of a file a diagnostic underlines: the path from the
/// repository root, then line and column from 1. Column and length count
/// characters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Span {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

/// What the format expected where a diagnostic points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Form {
    /// A `name: value` line, or the line of three hyphens that ends the frontmatter.
    Field,
    OneLine,
    Text,
    Quoted,
    List,
    BareString,
    UniqueField,
    Date,
    Tags,
    Name,
}
