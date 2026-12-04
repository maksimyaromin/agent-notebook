//! The instruction block: anb's lines in a Markdown file that an agent
//! reads as its instructions, between two marker comments. Everything
//! outside the markers belongs to whoever else writes the file.

use super::{After, Change, Edit, Part, read};
use crate::catalog;
use anb_core::config::Delivery;
use anb_core::message::Message;
use std::ops::Range;
use std::path::Path;

pub(crate) const BEGIN: &str = "<!-- agent-notebook:begin -->";
pub(crate) const END: &str = "<!-- agent-notebook:end -->";

/// Writing the block for `delivery` into `file`, a path from the
/// `repository` root: in place of the block there, or after the file's
/// text, or as a new file.
pub(super) fn written(
    repository: &Path,
    file: &str,
    delivery: &Delivery,
) -> Result<Change, Box<Message>> {
    let block = text(delivery);
    let change = |edit, present, after| Change {
        file: file.into(),
        edit,
        present,
        part: Part::Block,
        after,
    };
    let Some(existing) = read(&repository.join(file), file)? else {
        return Ok(change(Edit::Wrote, false, After::Text(block)));
    };
    let found = find(&existing, file)?;
    let text = match found.clone() {
        Some(range) if existing[range.clone()] == block => {
            return Ok(change(Edit::Unchanged, true, After::Same));
        }
        Some(range) => format!(
            "{}{block}{}",
            &existing[..range.start],
            &existing[range.end..]
        ),
        None if existing.is_empty() => block,
        None if existing.ends_with('\n') => format!("{existing}\n{block}"),
        None => format!("{existing}\n\n{block}"),
    };
    Ok(change(Edit::Wrote, found.is_some(), After::Text(text)))
}

/// Taking the block out of `file`, with the blank line [`written()`] put
/// before a block it added at the end. A file left empty is removed.
pub(super) fn removed(repository: &Path, file: &str) -> Result<Change, Box<Message>> {
    let unchanged = Change {
        file: file.into(),
        edit: Edit::Unchanged,
        present: false,
        part: Part::Block,
        after: After::Same,
    };
    let Some(existing) = read(&repository.join(file), file)? else {
        return Ok(unchanged);
    };
    let Some(range) = find(&existing, file)? else {
        return Ok(unchanged);
    };
    let mut before = &existing[..range.start];
    let after = &existing[range.end..];
    if after.is_empty() && before.ends_with("\n\n") {
        before = &before[..before.len() - 1];
    }
    let left = format!("{before}{after}");
    Ok(Change {
        edit: Edit::Removed,
        present: true,
        after: if left.is_empty() {
            After::Deleted
        } else {
            After::Text(left)
        },
        ..unchanged
    })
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
