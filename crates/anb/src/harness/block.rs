//! The instruction block: anb's lines in a Markdown file that an agent
//! reads as its instructions, between two marker comments. Everything
//! outside the markers belongs to whoever else writes the file.

use super::Edit;
use crate::catalog;
use anb_core::config::Delivery;
use anb_core::message::Message;
use std::fs;
use std::io::ErrorKind;
use std::ops::Range;
use std::path::Path;

pub(crate) const BEGIN: &str = "<!-- agent-notebook:begin -->";
pub(crate) const END: &str = "<!-- agent-notebook:end -->";

/// Writes the block for `delivery` into `file`, a path from the
/// `repository` root: in place of the block there, or after the file's
/// text, or as a new file.
pub(super) fn write(
    repository: &Path,
    file: &str,
    delivery: &Delivery,
) -> Result<Edit, Box<Message>> {
    let path = repository.join(file);
    let block = text(delivery);
    let Some(existing) = read(&path, file)? else {
        fs::write(&path, &block).map_err(|error| unwritable(file, &error))?;
        return Ok(Edit::Wrote);
    };
    let written = match find(&existing, file)? {
        Some(range) if existing[range.clone()] == block => return Ok(Edit::Unchanged),
        Some(range) => format!(
            "{}{block}{}",
            &existing[..range.start],
            &existing[range.end..]
        ),
        None if existing.is_empty() => block,
        None if existing.ends_with('\n') => format!("{existing}\n{block}"),
        None => format!("{existing}\n\n{block}"),
    };
    fs::write(&path, written).map_err(|error| unwritable(file, &error))?;
    Ok(Edit::Wrote)
}

/// Takes the block out of `file`, with the blank line [`write()`] put
/// before a block it added at the end. A file left empty is removed.
pub(super) fn remove(repository: &Path, file: &str) -> Result<Edit, Box<Message>> {
    let path = repository.join(file);
    let Some(existing) = read(&path, file)? else {
        return Ok(Edit::Unchanged);
    };
    let Some(range) = find(&existing, file)? else {
        return Ok(Edit::Unchanged);
    };
    let mut before = &existing[..range.start];
    let after = &existing[range.end..];
    if after.is_empty() && before.ends_with("\n\n") {
        before = &before[..before.len() - 1];
    }
    let left = format!("{before}{after}");
    let removed = if left.is_empty() {
        fs::remove_file(&path)
    } else {
        fs::write(&path, left)
    };
    removed.map_err(|error| unwritable(file, &error))?;
    Ok(Edit::Removed)
}

/// The block with its markers, each line ended.
fn text(delivery: &Delivery) -> String {
    let mut text = format!("{BEGIN}\n");
    for line in catalog::instruction_block(delivery.session_start) {
        text.push_str(&line);
        text.push('\n');
    }
    text.push_str(END);
    text.push('\n');
    text
}

/// Where the block is in `text`: from the start of its first marker's
/// line to the end of its last marker's line.
fn find(text: &str, file: &str) -> Result<Option<Range<usize>>, Box<Message>> {
    let mut start = None;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let marker = line.trim_end();
        match start {
            None if marker == BEGIN => start = Some(offset),
            Some(start) if marker == END => return Ok(Some(start..offset + line.len())),
            _ => {}
        }
        offset += line.len();
    }
    match start {
        Some(_) => Err(Box::new(Message::UnclosedBlock {
            file: file.to_owned(),
        })),
        None => Ok(None),
    }
}

/// The text of the file at `path`; `None` when there is none.
fn read(path: &Path, file: &str) -> Result<Option<String>, Box<Message>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Box::new(Message::Unreadable {
            path: file.to_owned(),
            detail: error.to_string(),
        })),
    }
}

fn unwritable(file: &str, error: &std::io::Error) -> Box<Message> {
    Box::new(Message::Unwritable {
        path: file.to_owned(),
        detail: error.to_string(),
    })
}
