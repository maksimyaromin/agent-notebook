//! Reads a notebook's settings files as TOML and hands their tables to the
//! Core, which layers them.

use anb_core::config::{Config, Content, KeyLines, SettingsFile, TEAM_FILE, Table, Value};
use anb_core::tree::{Tree, TreeError};
use anb_core::{Storage, StorageError};

const LOCAL_FILE: &str = "local/config.toml";

/// The settings of the notebook behind `notebook`, whose directory from the
/// repository root is `directory`; `global` for the global notebook. An
/// extended file is named by its path in the repository, so it is read
/// from `repository`. A file that cannot be read is reported in
/// [`Config::problems`], never refused: a session start has to work with a
/// broken settings file.
#[must_use]
pub fn load(
    notebook: &impl Storage,
    repository: &impl Tree,
    directory: &str,
    global: bool,
) -> Config {
    Config::from_layers(
        directory,
        global,
        read(notebook, TEAM_FILE),
        read(notebook, LOCAL_FILE),
        |path| extended(repository, path),
    )
}

/// The settings the team's file `team` gives with the files it extends,
/// without this machine's local file.
#[must_use]
pub fn team(team: &str, repository: &impl Tree, directory: &str) -> Config {
    Config::from_layers(directory, false, parse(team), Content::Missing, |path| {
        extended(repository, path)
    })
}

/// The file `path` names in `extends`, read from `repository`.
#[must_use]
pub fn extended(repository: &impl Tree, path: &str) -> Content {
    match repository.read(path) {
        Ok(bytes) => String::from_utf8(bytes).map_or(Content::Unreadable, |text| parse(&text)),
        Err(TreeError::NotFound { .. }) => Content::Missing,
        Err(TreeError::Io { .. } | TreeError::Unlisted { .. }) => Content::Unreadable,
    }
}

/// The format the team's settings file names, when it names one as a
/// whole number.
#[must_use]
pub fn format(notebook: &impl Storage) -> Option<i64> {
    let table = notebook.read(TEAM_FILE).ok()?.parse::<toml::Table>().ok()?;
    table.get("format")?.as_integer()
}

/// The path from the repository root of a settings file of the notebook in
/// `directory`.
#[must_use]
pub fn path(file: &SettingsFile, directory: &str) -> String {
    match file {
        SettingsFile::Extended(path) => path.clone(),
        SettingsFile::Team => format!("{directory}/{TEAM_FILE}"),
        SettingsFile::Local => format!("{directory}/{LOCAL_FILE}"),
    }
}

fn read(storage: &impl Storage, path: &str) -> Content {
    match storage.read(path) {
        Ok(text) => parse(&text),
        Err(StorageError::NotFound { .. }) => Content::Missing,
        Err(_) => Content::Unreadable,
    }
}

fn parse(text: &str) -> Content {
    match text.parse::<toml::Table>() {
        Ok(table) => Content::Table {
            table: convert_table(table),
            lines: key_lines(text),
        },
        Err(error) => Content::Malformed {
            line: error.span().map_or(1, |span| line_of(text, span.start)),
        },
    }
}

/// The line each top-level key of `text`, a valid TOML document, stands
/// on.
fn key_lines(text: &str) -> KeyLines {
    let Ok(document) = toml::de::DeTable::parse(text) else {
        return KeyLines::new();
    };
    document
        .get_ref()
        .keys()
        .map(|key| (key.get_ref().to_string(), line_of(text, key.span().start)))
        .collect()
}

fn line_of(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())].matches('\n').count() + 1
}

fn convert_table(table: toml::Table) -> Table {
    table
        .into_iter()
        .map(|(key, value)| (key, convert(value)))
        .collect()
}

fn convert(value: toml::Value) -> Value {
    match value {
        toml::Value::String(text) => Value::String(text),
        toml::Value::Integer(number) => Value::Integer(number),
        toml::Value::Float(number) => Value::Float(number),
        toml::Value::Boolean(flag) => Value::Boolean(flag),
        toml::Value::Datetime(datetime) => Value::Datetime(datetime.to_string()),
        toml::Value::Array(items) => Value::Array(items.into_iter().map(convert).collect()),
        toml::Value::Table(table) => Value::Table(convert_table(table)),
    }
}
