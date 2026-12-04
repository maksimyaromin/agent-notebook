//! Reads a notebook's settings files as TOML and hands their tables to the
//! Core, which layers them.

use anb_core::config::{Config, Content, Table, Value};
use anb_core::{Storage, StorageError};

const TEAM_FILE: &str = "config.toml";
const LOCAL_FILE: &str = "local/config.toml";

/// The settings of the notebook behind `notebook`. An extended file is
/// named by its path in the repository, so it is read through `repository`.
/// A file that cannot be read is reported in [`Config::problems`], never
/// refused: a session start has to work with a broken settings file.
#[must_use]
pub fn load(notebook: &impl Storage, repository: &impl Storage) -> Config {
    Config::from_layers(
        read(notebook, TEAM_FILE),
        read(notebook, LOCAL_FILE),
        |path| read(repository, path),
    )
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
        Ok(table) => Content::Table(convert_table(table)),
        Err(error) => Content::Malformed {
            line: error.span().map_or(1, |span| line_of(text, span.start)),
        },
    }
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
