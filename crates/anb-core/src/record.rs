//! A format 2 record: a frontmatter of fields, then a Markdown body.
//!
//! A record that is printed without a change is the text it was read from,
//! byte for byte.

use crate::binding::Item;
use crate::message::{Form, Message, Span};
use serde::Serialize;
use std::fmt::{self, Write as _};

const FENCE: &str = "---";

/// The four types of record. A record's type is the directory it is filed
/// in, which may differ from the word its name begins with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Type {
    Task,
    Rule,
    Decision,
    Note,
}

impl Type {
    pub const ALL: [Type; 4] = [Type::Task, Type::Rule, Type::Decision, Type::Note];

    /// The word of each type, in the order of [`Type::ALL`].
    pub const WORDS: [&'static str; 4] = [
        Type::Task.word(),
        Type::Rule.word(),
        Type::Decision.word(),
        Type::Note.word(),
    ];

    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Type::Task => "task",
            Type::Rule => "rule",
            Type::Decision => "decision",
            Type::Note => "note",
        }
    }
}

/// The words a name begins with: the four types, and `question`. A notebook
/// of the older format had questions, and `anb migrate` files them as notes
/// that keep their names.
pub const TYPE_WORDS: [&str; 5] = ["task", "rule", "decision", "note", "question"];

/// Whether `text` is one tag: a word of lowercase letters, digits and
/// hyphens.
#[must_use]
pub fn is_tag(text: &str) -> bool {
    is_slug(text)
}

fn is_slug(text: &str) -> bool {
    !text.is_empty()
        && text.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
}

/// A place in a record's file, before the notebook knows where the file
/// is: line and column from 1, column and length in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

impl Position {
    /// The span of this position in `file`, a path from the repository root.
    #[must_use]
    pub fn in_file(self, file: &str) -> Span {
        Span {
            file: file.to_owned(),
            line: self.line,
            column: self.column,
            length: self.length,
        }
    }
}

/// The messages a record's text gives before the notebook knows the file
/// it came from. They are read only by naming that file.
#[derive(Debug, Clone, PartialEq)]
pub struct Unplaced(Vec<Message>);

impl Unplaced {
    /// The messages, each naming `file`, a path from the repository root.
    #[must_use]
    pub fn place(self, file: &str) -> Vec<Message> {
        let mut messages = self.0;
        for message in &mut messages {
            match message {
                Message::BadFrontmatter { at, .. }
                | Message::BadValue { at, .. }
                | Message::UnknownField { at, .. } => file.clone_into(&mut at.file),
                Message::NoFrontmatter { file: unknown, .. }
                | Message::MissingField { file: unknown, .. } => file.clone_into(unknown),
                _ => {}
            }
        }
        messages
    }
}

/// The path a message names until [`Unplaced::place`] names the file.
const UNPLACED: &str = "";

/// The text is not `<word>.<slug>` with one of the words of [`TYPE_WORDS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAName;

/// A record's name: the type it was created as, a dot, and a slug.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct Name(String);

impl Name {
    /// Reads a name from its text.
    ///
    /// # Errors
    /// [`NotAName`] when the text is not `<word>.<slug>` with one of the
    /// words of [`TYPE_WORDS`] and a slug of lowercase letters, digits and
    /// hyphens.
    pub fn parse(text: &str) -> Result<Self, NotAName> {
        let well_formed = text
            .split_once('.')
            .is_some_and(|(word, slug)| TYPE_WORDS.contains(&word) && is_slug(slug));
        if !well_formed {
            return Err(NotAName);
        }
        Ok(Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Name {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// One entry of a task's log: `- <date> <author>[/<agent>]: <text>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub date: String,
    pub author: String,
    pub agent: Option<String>,
    /// The text, with its continuation lines joined by line breaks.
    pub text: String,
}

/// A task-list item of a body: `- [ ] text` or `- [x] text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub done: bool,
    pub text: String,
}

#[derive(Debug, Clone)]
enum Value {
    Scalar(String),
    List(Vec<(Item, Position)>),
}

#[derive(Debug, Clone)]
struct Field {
    key: String,
    key_at: Position,
    value: Value,
    value_at: Position,
    /// The field's lines as they stand in the file, items included.
    raw: String,
    /// Where each item of a list stands, in the order of its items.
    layout: Vec<ItemLayout>,
}

/// The lines of one item of a list as the file writes them.
#[derive(Debug, Clone)]
struct ItemLayout {
    /// The item's bytes within the field's raw text.
    lines: std::ops::Range<usize>,
    /// The spaces before its `-`.
    indent: usize,
    /// The place of each value: the string, or each value of a mapping.
    values: Vec<Position>,
}

#[derive(Debug, Clone)]
pub struct Record {
    name: Name,
    open_fence: String,
    fields: Vec<Field>,
    close_fence: String,
    body: String,
}

impl Record {
    /// Reads a record from the text of its file.
    ///
    /// # Errors
    /// Every message the text alone gives, to be placed in the record's file.
    pub fn parse(name: Name, text: &str) -> Result<Self, Unplaced> {
        let frontmatter =
            Frontmatter::read(&name, text).map_err(|message| Unplaced(vec![*message]))?;
        let mut messages = frontmatter.messages;
        messages.extend(check_fields(&name, &frontmatter.fields));
        if !messages.is_empty() {
            return Err(Unplaced(messages));
        }
        Ok(Self {
            name,
            open_fence: frontmatter.open_fence,
            fields: frontmatter.fields,
            close_fence: frontmatter.close_fence,
            body: frontmatter.body,
        })
    }

    /// A new record of the three required fields and `body`. The other
    /// fields are set afterwards, each in its place.
    ///
    /// # Errors
    /// The messages the record would give with these values.
    pub fn new(
        name: Name,
        title: &str,
        author: &str,
        created: &str,
        body: &str,
    ) -> Result<Self, Unplaced> {
        let text = format!(
            "{FENCE}\ntitle: {}\nauthor: {}\ncreated: {}\n{FENCE}\n{body}",
            encode(title),
            encode(author),
            encode(created)
        );
        Self::parse(name, &text)
    }

    /// The text of the file.
    #[must_use]
    pub fn print(&self) -> String {
        let mut text = self.open_fence.clone();
        for field in &self.fields {
            text.push_str(&field.raw);
        }
        text.push_str(&self.close_fence);
        text.push_str(&self.body);
        text
    }

    /// Sets a field of one value. Only the lines of that field change.
    ///
    /// # Errors
    /// The messages the record would give with the value, and then the
    /// record is unchanged.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), Unplaced> {
        let line_end = self.line_end();
        self.replace(key, &format!("{key}: {}{line_end}", encode(value)))
    }

    /// Sets a list field, `paths` or `links`. Only the lines of that field
    /// change.
    ///
    /// # Errors
    /// The messages the record would give with the items, and then the
    /// record is unchanged.
    pub fn set_items(&mut self, key: &str, items: &[Item]) -> Result<(), Unplaced> {
        let line_end = self.line_end();
        let mut lines = format!("{key}:{line_end}");
        for item in items {
            lines.push_str(&item_lines(item, 2, line_end));
        }
        self.replace(key, &lines)
    }

    /// Sets the item at `index` of a list field. Only the lines of that
    /// item change, written at the item's own indentation.
    ///
    /// # Errors
    /// The messages the record would give with the item, and then the
    /// record is unchanged.
    ///
    /// # Panics
    /// When the field has no item at `index`.
    pub fn set_item(&mut self, key: &str, index: usize, item: &Item) -> Result<(), Unplaced> {
        let line_end = self.line_end();
        let field = self.field(key).expect("the field holds the item");
        let layout = &field.layout[index];
        let mut lines = field.raw[..layout.lines.start].to_owned();
        lines.push_str(&item_lines(item, layout.indent, line_end));
        lines.push_str(&field.raw[layout.lines.end..]);
        self.replace(key, &lines)
    }

    /// Removes the field `key` and its lines; a record without it is
    /// unchanged.
    ///
    /// # Errors
    /// The messages the record would give without the field, and then the
    /// record is unchanged.
    pub fn remove(&mut self, key: &str) -> Result<(), Unplaced> {
        let mut text = self.open_fence.clone();
        for field in self.fields.iter().filter(|field| field.key != key) {
            text.push_str(&field.raw);
        }
        text.push_str(&self.close_fence);
        text.push_str(&self.body);
        *self = Self::parse(self.name.clone(), &text)?;
        Ok(())
    }

    /// Adds `item` after the last item of a list field, at that item's
    /// indentation. Only the new item's lines are added.
    ///
    /// # Errors
    /// The messages the record would give with the item, and then the
    /// record is unchanged.
    pub fn add_item(&mut self, key: &str, item: &Item) -> Result<(), Unplaced> {
        let line_end = self.line_end();
        let Some((field, last)) = self
            .field(key)
            .and_then(|field| field.layout.last().map(|last| (field, last)))
        else {
            return self.set_items(key, std::slice::from_ref(item));
        };
        let mut lines = field.raw[..last.lines.end].to_owned();
        lines.push_str(&item_lines(item, last.indent, line_end));
        lines.push_str(&field.raw[last.lines.end..]);
        self.replace(key, &lines)
    }

    /// Removes the item at `index` of a list field, and the field with its
    /// last item. Only the item's lines are removed.
    ///
    /// # Errors
    /// The messages the record would give without the item, and then the
    /// record is unchanged.
    ///
    /// # Panics
    /// When the field has no item at `index`.
    pub fn remove_item(&mut self, key: &str, index: usize) -> Result<(), Unplaced> {
        let field = self.field(key).expect("the field holds the item");
        if field.layout.len() == 1 {
            return self.remove(key);
        }
        let layout = &field.layout[index];
        let mut lines = field.raw[..layout.lines.start].to_owned();
        lines.push_str(&field.raw[layout.lines.end..]);
        self.replace(key, &lines)
    }

    /// The place of the value `name` of the mapping at `index` of a list
    /// field; for a string item, the place of the string.
    #[must_use]
    pub fn item_value_at(&self, key: &str, index: usize, name: &str) -> Option<Position> {
        let field = self.field(key)?;
        let layout = field.layout.get(index)?;
        match &self.list(key).get(index)?.0 {
            Item::String(_) => layout.values.first().copied(),
            Item::Mapping(pairs) => {
                let pair = pairs.iter().position(|(pair, _)| pair == name)?;
                layout.values.get(pair).copied()
            }
        }
    }

    /// Puts `lines` in place of the field `key`, or where the field
    /// belongs when the record lacks it, and reads the result.
    fn replace(&mut self, key: &str, lines: &str) -> Result<(), Unplaced> {
        let mut fields = self
            .fields
            .iter()
            .map(|field| (field.key.as_str(), field.raw.as_str()))
            .collect::<Vec<_>>();
        if let Some(index) = fields.iter().position(|(existing, _)| *existing == key) {
            fields[index].1 = lines;
        } else {
            let at = fields
                .iter()
                .rposition(|(existing, _)| rank(existing) <= rank(key))
                .map_or(0, |index| index + 1);
            fields.insert(at, (key, lines));
        }
        let mut text = self.open_fence.clone();
        text.extend(fields.iter().map(|(_, raw)| *raw));
        text.push_str(&self.close_fence);
        text.push_str(&self.body);
        *self = Self::parse(self.name.clone(), &text)?;
        Ok(())
    }

    /// The line ending the frontmatter is written with.
    fn line_end(&self) -> &'static str {
        if self.open_fence.ends_with("\r\n") {
            "\r\n"
        } else {
            "\n"
        }
    }

    #[must_use]
    pub fn name(&self) -> &Name {
        &self.name
    }

    #[must_use]
    pub fn title(&self) -> &str {
        self.scalar("title").unwrap_or_default()
    }

    #[must_use]
    pub fn author(&self) -> &str {
        self.scalar("author").unwrap_or_default()
    }

    #[must_use]
    pub fn agent(&self) -> Option<&str> {
        self.scalar("agent")
    }

    /// The date the record was written, `YYYY-MM-DD`.
    #[must_use]
    pub fn created(&self) -> &str {
        self.scalar("created").unwrap_or_default()
    }

    #[must_use]
    pub fn tags(&self) -> Vec<&str> {
        self.scalar("tags")
            .map(|tags| tags.split(',').map(str::trim).collect())
            .unwrap_or_default()
    }

    /// The task this record came from; on a task, its parent task.
    #[must_use]
    pub fn task(&self) -> Option<Name> {
        self.scalar("task").map(|task| Name(task.to_owned()))
    }

    #[must_use]
    pub fn supersedes(&self) -> Option<Name> {
        self.scalar("supersedes")
            .map(|record| Name(record.to_owned()))
    }

    /// The items of `paths`, each with the place it is written.
    #[must_use]
    pub fn paths(&self) -> &[(Item, Position)] {
        self.list("paths")
    }

    /// The items of `links`, each with the place it is written.
    #[must_use]
    pub fn links(&self) -> Vec<(&str, Position)> {
        self.list("links")
            .iter()
            .filter_map(|(item, at)| match item {
                Item::String(link) => Some((link.as_str(), *at)),
                Item::Mapping(_) => None,
            })
            .collect()
    }

    #[must_use]
    pub fn assignee(&self) -> Option<&str> {
        self.scalar("assignee")
    }

    #[must_use]
    pub fn branch(&self) -> Option<&str> {
        self.scalar("branch")
    }

    /// The fields that are not built in, in file order: the fields a team
    /// declares in its settings, and any field nobody declared.
    #[must_use]
    pub fn declared_fields(&self) -> Vec<(&str, &str)> {
        self.fields
            .iter()
            .filter(|field| !BUILT_IN_FIELDS.contains(&field.key.as_str()))
            .filter_map(|field| match &field.value {
                Value::Scalar(value) => Some((field.key.as_str(), value.as_str())),
                Value::List(_) => None,
            })
            .collect()
    }

    /// The log: the run of dated list items that ends the body, blank
    /// lines between them allowed.
    #[must_use]
    pub fn log(&self) -> Vec<Entry> {
        let mut log: Vec<Entry> = Vec::new();
        let mut continues = false;
        for line in self.body.lines() {
            if let Some(entry) = read_entry(line) {
                log.push(entry);
                continues = true;
            } else if let (true, Some(continuation), Some(entry)) = (
                continues,
                line.strip_prefix("  ")
                    .filter(|rest| !rest.trim().is_empty()),
                log.last_mut(),
            ) {
                entry.text.push('\n');
                entry.text.push_str(continuation);
            } else if line.trim().is_empty() {
                continues = false;
            } else {
                log.clear();
                continues = false;
            }
        }
        log
    }

    /// The task-list items of the body, in order. An item inside a fenced
    /// code block is a quotation and no step.
    #[must_use]
    pub fn steps(&self) -> Vec<Step> {
        let mut fence: Option<usize> = None;
        let mut steps = Vec::new();
        for line in self.body.lines() {
            let indented = line.trim_start();
            let rest = indented.trim_start_matches('`');
            let run = indented.len() - rest.len();
            match fence {
                Some(opener) if run >= opener && rest.trim().is_empty() => fence = None,
                Some(_) => {}
                None if run >= FENCE_RUN => fence = Some(run),
                None => steps.extend(read_step(line)),
            }
        }
        steps
    }

    /// Everything after the frontmatter, as written.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    /// The line of the file the body begins on.
    #[must_use]
    pub fn body_line(&self) -> usize {
        let frontmatter = self.open_fence.matches('\n').count()
            + self
                .fields
                .iter()
                .map(|field| field.raw.matches('\n').count())
                .sum::<usize>()
            + self.close_fence.matches('\n').count();
        frontmatter + 1
    }

    /// The place of `length` characters at byte `offset` of the body.
    #[must_use]
    pub fn body_position(&self, offset: usize, length: usize) -> Position {
        let before = &self.body[..offset];
        let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
        Position {
            line: self.body_line() + before.matches('\n').count(),
            column: before[line_start..].chars().count() + 1,
            length,
        }
    }

    /// The key of every field, in file order, with the place it is written.
    #[must_use]
    pub fn keys(&self) -> Vec<(&str, Position)> {
        self.fields
            .iter()
            .map(|field| (field.key.as_str(), field.key_at))
            .collect()
    }

    /// The place of the value of the field `key`.
    #[must_use]
    pub fn value_at(&self, key: &str) -> Option<Position> {
        self.field(key).map(|field| field.value_at)
    }

    fn field(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.key == key)
    }

    fn scalar(&self, key: &str) -> Option<&str> {
        match &self.field(key)?.value {
            Value::Scalar(value) => Some(value),
            Value::List(_) => None,
        }
    }

    fn list(&self, key: &str) -> &[(Item, Position)] {
        match self.field(key).map(|field| &field.value) {
            Some(Value::List(items)) => items,
            _ => &[],
        }
    }
}

/// The value of one field of a file [`compose`] writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    /// One line. `written` is the text another file gave the value, kept
    /// when a reader takes it back as the same value.
    Line {
        value: String,
        written: Option<String>,
    },
    /// The items of `paths` or `links`.
    Items(Vec<Item>),
}

/// The text of a record file: `fields` in the order a new field is
/// written, fields of the same place in the order given, then `body`.
#[must_use]
pub fn compose(fields: &[(String, FieldValue)], body: &str) -> String {
    let mut ordered: Vec<&(String, FieldValue)> = fields.iter().collect();
    ordered.sort_by_key(|(key, _)| rank(key));
    let mut text = format!("{FENCE}\n");
    for (key, value) in ordered {
        match value {
            FieldValue::Line { value, written } => {
                let line = written
                    .as_deref()
                    .filter(|written| decoded(written).as_deref() == Some(value))
                    .map_or_else(|| encode(value), str::to_owned);
                let _ = writeln!(text, "{key}: {line}");
            }
            FieldValue::Items(items) => {
                let _ = writeln!(text, "{key}:");
                for item in items {
                    text.push_str(&item_lines(item, 2, "\n"));
                }
            }
        }
    }
    text.push_str(FENCE);
    text.push('\n');
    text.push_str(body);
    text
}

/// The built-in fields in the order a new field is written.
pub const BUILT_IN_FIELDS: [&str; 11] = [
    "title",
    "author",
    "agent",
    "assignee",
    "created",
    "branch",
    "task",
    "supersedes",
    "tags",
    "paths",
    "links",
];

struct Frontmatter {
    open_fence: String,
    fields: Vec<Field>,
    close_fence: String,
    body: String,
    /// What the scan found wrong and read past.
    messages: Vec<Message>,
}

/// One line of the file: its number, its text without the line ending, and
/// its bytes as written.
struct Line<'a> {
    number: usize,
    content: &'a str,
    raw: &'a str,
}

impl Line<'_> {
    /// The span of `part`, a slice of this line's content.
    fn span(&self, part: &str) -> Position {
        let start = part.as_ptr() as usize - self.content.as_ptr() as usize;
        let column = self.content[..start].chars().count() + 1;
        Position {
            line: self.number,
            column,
            length: part.chars().count(),
        }
    }
}

impl Frontmatter {
    fn read(name: &Name, text: &str) -> Result<Self, Box<Message>> {
        let mut lines = text
            .split_inclusive('\n')
            .enumerate()
            .map(|(index, raw)| Line {
                number: index + 1,
                content: raw.trim_end_matches('\n').trim_end_matches('\r'),
                raw,
            })
            .peekable();
        let Some(open) = lines.next().filter(|line| line.content == FENCE) else {
            return Err(Box::new(Message::NoFrontmatter {
                record: name.clone(),
                file: UNPLACED.to_owned(),
            }));
        };
        let mut scan = Scan {
            name,
            messages: Vec::new(),
            offset: open.raw.len(),
        };
        let mut fields = Vec::new();
        while let Some(line) = lines.next() {
            scan.offset += line.raw.len();
            if line.content == FENCE {
                return Ok(Self {
                    open_fence: open.raw.to_owned(),
                    fields,
                    close_fence: line.raw.to_owned(),
                    body: text[scan.offset..].to_owned(),
                    messages: scan.messages,
                });
            }
            let Some((key, value)) = scan.field_line(&line) else {
                return Err(Box::new(scan.bad(line.span(line.content), Form::Field)));
            };
            let mut field = Field {
                key: key.to_owned(),
                key_at: line.span(key),
                value: Value::Scalar(String::new()),
                value_at: line.span(value),
                raw: line.raw.to_owned(),
                layout: Vec::new(),
            };
            if !value.is_empty() {
                field.value = Value::Scalar(scan.decode(&line, value));
            } else if lines
                .peek()
                .is_some_and(|next| split_item(next.content).is_some())
            {
                let (items, layout) = scan.items(&mut lines, &mut field.raw);
                field.value = Value::List(items);
                field.layout = layout;
            } else if LISTS.contains(&key) {
                field.value = Value::List(Vec::new());
            }
            while let Some(next) = lines.next_if(|next| next.content.starts_with([' ', '\t'])) {
                scan.offset += next.raw.len();
                field.raw.push_str(next.raw);
                scan.report(next.span(next.content.trim_start()), Form::OneLine);
            }
            fields.push(field);
        }
        Err(Box::new(scan.bad(
            Position {
                line: 1,
                column: 1,
                length: FENCE.len(),
            },
            Form::Field,
        )))
    }
}

/// The state of one pass over a frontmatter.
struct Scan<'a> {
    name: &'a Name,
    messages: Vec<Message>,
    /// The byte offset of the first line not yet read.
    offset: usize,
}

impl Scan<'_> {
    fn bad(&self, at: Position, form: Form) -> Message {
        Message::BadFrontmatter {
            record: self.name.clone(),
            at: at.in_file(UNPLACED),
            form,
        }
    }

    fn report(&mut self, at: Position, form: Form) {
        self.messages.push(self.bad(at, form));
    }

    /// `key: value` or `key:`. A key outside the field grammar is reported
    /// and read on, so that the rest of the record is checked too.
    fn field_line<'l>(&mut self, line: &Line<'l>) -> Option<(&'l str, &'l str)> {
        let (key, value) = split_field(line.content)?;
        if !is_field_name(key) {
            let normalized = key.to_ascii_lowercase().replace('_', "-");
            self.messages.push(Message::UnknownField {
                record: self.name.clone(),
                at: line.span(key).in_file(UNPLACED),
                field: key.to_owned(),
                near: BUILT_IN_FIELDS
                    .iter()
                    .find(|field| **field == normalized)
                    .map(|field| (*field).to_owned()),
                settings: None,
            });
        }
        Some((key, value))
    }

    fn items<'l>(
        &mut self,
        lines: &mut std::iter::Peekable<impl Iterator<Item = Line<'l>>>,
        raw: &mut String,
    ) -> (Vec<(Item, Position)>, Vec<ItemLayout>) {
        let mut items = Vec::new();
        let mut layout = Vec::new();
        while let Some(line) = lines.next_if(|next| split_item(next.content).is_some()) {
            let Some((indent, text)) = split_item(line.content) else {
                break;
            };
            self.offset += line.raw.len();
            let start = raw.len();
            raw.push_str(line.raw);
            let at = line.span(text);
            let Some((key, value)) = split_field(text).filter(|(key, _)| is_field_name(key)) else {
                items.push((Item::String(self.decode(&line, text)), at));
                layout.push(ItemLayout {
                    lines: start..raw.len(),
                    indent,
                    values: vec![at],
                });
                continue;
            };
            let mut values = vec![line.span(value)];
            let mut pairs = vec![(key.to_owned(), self.decode(&line, value))];
            let continuation = " ".repeat(indent + 2);
            while let Some(next) = lines.next_if(|next| {
                next.content
                    .strip_prefix(&continuation)
                    .and_then(split_field)
                    .is_some_and(|(key, _)| is_field_name(key))
            }) {
                self.offset += next.raw.len();
                raw.push_str(next.raw);
                if let Some((key, value)) = next
                    .content
                    .strip_prefix(&continuation)
                    .and_then(split_field)
                {
                    values.push(next.span(value));
                    pairs.push((key.to_owned(), self.decode(&next, value)));
                }
            }
            items.push((Item::Mapping(pairs), at));
            layout.push(ItemLayout {
                lines: start..raw.len(),
                indent,
                values,
            });
        }
        (items, layout)
    }

    /// The value a YAML reader takes from `value`. A plain value a YAML
    /// reader would read as something else is reported.
    fn decode(&mut self, line: &Line, value: &str) -> String {
        decoded(value).unwrap_or_else(|| {
            self.report(line.span(value), Form::Quoted);
            value.to_owned()
        })
    }
}

/// The value a YAML reader takes from `written`: a plain scalar, a
/// double-quoted one with escapes, or a single-quoted one; `None` for a
/// plain value a YAML reader would read as something else.
fn decoded(written: &str) -> Option<String> {
    if written.starts_with('"') {
        serde_json::from_str::<String>(written).ok()
    } else if let Some(inner) = written.strip_prefix('\'') {
        inner
            .strip_suffix('\'')
            .filter(|inner| !inner.replace("''", "").contains('\''))
            .map(|inner| inner.replace("''", "'"))
    } else {
        reads_as_written(written).then(|| written.to_owned())
    }
}

/// A fence opens at a line-leading run of this many backticks or more, and
/// closes at a line-leading run at least as long.
const FENCE_RUN: usize = 3;

/// `- [ ] text` or `- [x] text`, at any indentation.
fn read_step(line: &str) -> Option<Step> {
    let item = line.trim_start().strip_prefix("- [")?;
    let (mark, text) = item.split_once("] ")?;
    let done = match mark {
        " " => false,
        "x" | "X" => true,
        _ => return None,
    };
    Some(Step {
        done,
        text: text.to_owned(),
    })
}

/// `- <date> <author>[/<agent>]: <text>`.
fn read_entry(line: &str) -> Option<Entry> {
    let item = line.strip_prefix("- ")?;
    let (date, rest) = item.split_at_checked(10)?;
    let (who, text) = rest.strip_prefix(' ')?.split_once(": ")?;
    if !is_date(date) {
        return None;
    }
    let (author, agent) = match who.rsplit_once('/') {
        Some((author, agent)) => (author, Some(agent.to_owned())),
        None => (who, None),
    };
    (!author.is_empty()).then(|| Entry {
        date: date.to_owned(),
        author: author.to_owned(),
        agent,
        text: text.to_owned(),
    })
}

/// Where a field goes when it is added: built-in fields in the order of
/// [`BUILT_IN_FIELDS`], declared fields after `tags` and before `paths`.
fn rank(key: &str) -> usize {
    let position = |field: &str| {
        BUILT_IN_FIELDS
            .iter()
            .position(|built_in| *built_in == field)
    };
    position(key).map_or_else(
        || position("tags").map_or(0, |tags| tags * 2 + 1),
        |index| index * 2,
    )
}

/// `value` as YAML reads it back: bare when YAML reads it as this text,
/// otherwise in double quotes with every character YAML does not print
/// escaped.
fn encode(value: &str) -> String {
    if !value.is_empty()
        && value.trim() == value
        && reads_as_written(value)
        && !reads_as_typed(value)
    {
        return value.to_owned();
    }
    let mut quoted = String::from('"');
    for character in value.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\t' => quoted.push_str("\\t"),
            _ if character.is_control()
                || matches!(
                    character,
                    '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}'
                ) =>
            {
                let _ = write!(quoted, "\\u{:04x}", u32::from(character));
            }
            _ => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

/// The lines of `item` as a list writes it, its `-` after `indent` spaces.
fn item_lines(item: &Item, indent: usize, line_end: &str) -> String {
    let mark = format!("{}- ", " ".repeat(indent));
    let continuation = " ".repeat(indent + 2);
    let mut lines = String::new();
    match item {
        Item::String(text) => {
            let _ = write!(lines, "{mark}{}{line_end}", encode(text));
        }
        Item::Mapping(pairs) => {
            for (index, (key, value)) in pairs.iter().enumerate() {
                let start = if index == 0 { &mark } else { &continuation };
                let _ = write!(lines, "{start}{key}: {}{line_end}", encode(value));
            }
        }
    }
    lines
}

/// The fields whose value is a list.
const LISTS: [&str; 2] = ["paths", "links"];

/// The fields every record must have.
const REQUIRED: [&str; 3] = ["title", "author", "created"];

fn check_fields(name: &Name, fields: &[Field]) -> Vec<Message> {
    let mut messages = Vec::new();
    for (index, field) in fields.iter().enumerate() {
        if fields[..index]
            .iter()
            .any(|earlier| earlier.key == field.key)
        {
            messages.push(Message::BadFrontmatter {
                record: name.clone(),
                at: field.key_at.in_file(UNPLACED),
                form: Form::UniqueField,
            });
            continue;
        }
        messages.extend(check_shape(name, field));
    }
    for required in REQUIRED {
        if !fields.iter().any(|field| field.key == required) {
            messages.push(Message::MissingField {
                record: name.clone(),
                file: UNPLACED.to_owned(),
                field: required.to_owned(),
            });
        }
    }
    messages
}

/// The message for a field whose value does not have the shape or the form
/// of its key, if any.
fn check_shape(name: &Name, field: &Field) -> Option<Message> {
    let bad_frontmatter = |at: Position, form| Message::BadFrontmatter {
        record: name.clone(),
        at: at.in_file(UNPLACED),
        form,
    };
    match (&field.value, LISTS.contains(&field.key.as_str())) {
        (Value::Scalar(_), true) => Some(bad_frontmatter(field.value_at, Form::List)),
        (Value::List(items), false) => items
            .first()
            .map(|(_, at)| bad_frontmatter(*at, Form::OneLine)),
        (Value::List(items), true) if field.key == "links" => items
            .iter()
            .find(|(item, _)| matches!(item, Item::Mapping(_)))
            .map(|(_, at)| bad_frontmatter(*at, Form::BareString)),
        (Value::List(_), true) => None,
        (Value::Scalar(value), false) => Some(value_form(&field.key, value))
            .filter(|form| !has_form(value, *form))
            .map(|form| Message::BadValue {
                record: name.clone(),
                at: field.value_at.in_file(UNPLACED),
                field: field.key.clone(),
                value: value.clone(),
                form,
                values: Vec::new(),
                settings: None,
            }),
    }
}

/// The form `value` must have under `key`: every value, built in or
/// declared, fits on one line, and a built-in field has a form of its own.
fn value_form(key: &str, value: &str) -> Form {
    if value.contains(['\n', '\r']) {
        return Form::OneLine;
    }
    match key {
        "title" | "author" | "agent" | "assignee" | "branch" => Form::Text,
        "created" => Form::Date,
        "tags" => Form::Tags,
        "task" | "supersedes" => Form::Name,
        _ => Form::OneLine,
    }
}

fn has_form(value: &str, form: Form) -> bool {
    match form {
        Form::OneLine => !value.contains(['\n', '\r']),
        Form::Text => !value.is_empty(),
        Form::Date => is_date(value),
        Form::Tags => value.split(',').map(str::trim).all(is_slug),
        Form::Name => Name::parse(value).is_ok(),
        _ => true,
    }
}

/// `YYYY-MM-DD`, a day the calendar has.
fn is_date(value: &str) -> bool {
    let parts: Vec<&str> = value.split('-').collect();
    let [year, month, day] = parts[..] else {
        return false;
    };
    let digits =
        |part: &str, length| part.len() == length && part.bytes().all(|byte| byte.is_ascii_digit());
    if !(digits(year, 4) && digits(month, 2) && digits(day, 2)) {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<u32>(),
        month.parse::<u32>(),
        day.parse::<u32>(),
    ) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

/// Whether a YAML reader takes this unquoted value as the same text: it
/// does not begin with an indicator, and holds no `: ` and no ` #`.
fn reads_as_written(value: &str) -> bool {
    let indicator = value.starts_with([
        '[', ']', '{', '}', ',', '&', '*', '!', '|', '>', '\'', '"', '%', '@', '`', '#',
    ]) || ["-", "?", ":"].iter().any(|mark| {
        value == *mark
            || value.starts_with(&format!("{mark} "))
            || value.starts_with(&format!("{mark}\t"))
    });
    !indicator
        && !value.contains(": ")
        && !value.contains(":\t")
        && !value.ends_with(':')
        && !value.contains(" #")
        && !value.contains("\t#")
        && !value.chars().any(char::is_control)
}

/// Whether YAML reads this bare value as a null, a boolean or a number
/// rather than as text.
fn reads_as_typed(value: &str) -> bool {
    let lowercase = value.to_ascii_lowercase();
    let unsigned = lowercase.trim_start_matches(['+', '-']);
    matches!(
        lowercase.as_str(),
        "~" | "null" | "true" | "false" | "yes" | "no" | "y" | "n" | "on" | "off"
    ) || [".inf", ".nan", "0x", "0o"]
        .iter()
        .any(|mark| unsigned.starts_with(mark))
        || value.parse::<f64>().is_ok()
}

fn is_field_name(key: &str) -> bool {
    let mut characters = key.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_lowercase())
        && characters.all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
}

/// `key: value` or `key:`: the text before the first colon that a space,
/// a tab or the end of the line follows, and the value after it.
fn split_field(content: &str) -> Option<(&str, &str)> {
    if content.starts_with([' ', '\t', '-', '#']) {
        return None;
    }
    let mut search = 0;
    while let Some(colon) = content[search..].find(':').map(|at| at + search) {
        let rest = &content[colon + 1..];
        if rest.is_empty() || rest.starts_with([' ', '\t']) {
            let key = &content[..colon];
            return (!key.is_empty() && !key.contains(char::is_whitespace))
                .then(|| (key, rest.trim_matches([' ', '\t'])));
        }
        search = colon + 1;
    }
    None
}

/// `  - text`: the item's indentation and its text.
fn split_item(content: &str) -> Option<(usize, &str)> {
    let rest = content.trim_start_matches(' ');
    let indent = content.len() - rest.len();
    rest.strip_prefix("- ")
        .map(|item| (indent, item.trim_end_matches([' ', '\t'])))
}
