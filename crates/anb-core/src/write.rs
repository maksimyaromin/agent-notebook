//! Writing records: a new record, and the bindings of one.
//!
//! A command refuses before it writes: every rule of a binding is checked
//! against the tree first, so that a binding written today can be checked
//! later.

use crate::binding::{BadBinding, Binding, Checksum, Item, Lines, Pattern, checksum, locate};
use crate::check;
use crate::config::Config;
use crate::history::History;
use crate::message::Message;
use crate::notebook::{Notebook, Place, RecordFile};
use crate::record::{Name, Record, Type};
use crate::tree::{Kind, Tree, TreeError, is_text};
use crate::{Storage, StorageError};
use serde::Serialize;
use std::collections::HashSet;

/// What a command wrote, as a program reads it and the catalog words it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "kebab-case")]
pub enum Reply {
    Added {
        record: Name,
        #[serde(rename = "type")]
        record_type: Type,
        file: String,
        author: String,
        author_from: AuthorSource,
        task: Option<Name>,
        bindings: Vec<Written>,
        /// The record the new one supersedes, now in the archive.
        archived: Option<Name>,
    },
    Bound {
        record: Name,
        #[serde(flatten)]
        binding: Written,
        replaced: Option<Replaced>,
    },
    Removed {
        record: Name,
        binding: String,
    },
}

/// Where the author of a new record was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AuthorSource {
    GitUserName,
    AnbAuthor,
}

/// A binding as a record writes it: the path or the pattern, and the
/// checksum of bound lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Written {
    pub path: String,
    pub checksum: Option<Checksum>,
}

/// What a new binding replaced: a binding of other lines or another path,
/// or the checksum of the same lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Replaced {
    Path(String),
    Checksum(Checksum),
}

/// A record to add, as its author gives it.
#[derive(Debug, Clone)]
pub struct Draft {
    pub record_type: Type,
    pub title: String,
    pub body: String,
    /// The slug of the name, when the title's slug is not wanted.
    pub name: Option<String>,
    pub author: String,
    pub author_from: AuthorSource,
    pub agent: Option<String>,
    /// `YYYY-MM-DD`.
    pub created: String,
    pub task: Option<Name>,
    pub supersedes: Option<Name>,
    pub assignee: Option<String>,
    /// Each binding as a command line gives it.
    pub paths: Vec<String>,
    pub links: Vec<String>,
    pub tags: Vec<String>,
    /// Declared fields with their values.
    pub fields: Vec<(String, String)>,
    /// Whether the record goes under `local/`.
    pub local: bool,
}

/// A command stopped before or while it wrote.
pub type Refusal = Box<Message>;

/// Writes the record `draft` describes into `storage`, the notebook's
/// directory, and moves the record it supersedes to the archive.
///
/// # Errors
/// The message of the first rule the record breaks, and the first error of
/// the tree or the storage.
pub fn add(
    storage: &mut impl Storage,
    notebook: &Notebook,
    tree: &impl Tree,
    config: &Config,
    draft: &Draft,
) -> Result<Reply, Refusal> {
    let name = name(draft)?;
    if let Some(file) = notebook.file_of(&name) {
        return Err(Box::new(Message::NameTaken {
            name,
            file: file.to_owned(),
        }));
    }
    if draft.record_type == Type::Task && !draft.paths.is_empty() {
        return Err(Box::new(Message::NoPaths));
    }
    if let Some(task) = &draft.task {
        let found = existing(notebook, task.as_str())?;
        if found.record_type != Type::Task {
            return Err(Box::new(Message::NotATask {
                name: task.clone(),
                record_type: found.record_type,
            }));
        }
    }
    let replaced = draft
        .supersedes
        .as_ref()
        .map(|replaced| writable(notebook, replaced.as_str()))
        .transpose()?;
    for (field, _) in &draft.fields {
        declared(config, field, draft.record_type)?;
    }
    let bindings = draft
        .paths
        .iter()
        .map(|text| resolve(notebook, tree, draft.record_type, text))
        .collect::<Result<Vec<Binding>, Refusal>>()?;
    let file = record_path(notebook, draft, &name);
    let record =
        compose(&name, draft, &bindings, config).map_err(|messages| first(messages, &file))?;
    storage
        .write(storage_path(notebook, &file), &record.print())
        .map_err(|error| unwritable(&error))?;
    if let Some(replaced) = replaced {
        archive(storage, notebook, replaced)?;
    }
    Ok(Reply::Added {
        record: name,
        record_type: draft.record_type,
        file,
        author: draft.author.clone(),
        author_from: draft.author_from,
        task: draft.task.clone(),
        bindings: bindings.iter().map(written).collect(),
        archived: draft.supersedes.clone(),
    })
}

/// Writes `bindings`, each as a command line gives it, into the `paths`
/// of the record named `name`. A binding replaces the binding `replace`
/// names, else the one failing binding of the record to the same file,
/// else it is added.
///
/// # Errors
/// The message of the first rule a binding breaks, and the first error of
/// the tree or the storage.
pub fn bind(
    storage: &mut impl Storage,
    notebook: &Notebook,
    tree: &impl Tree,
    history: &impl History,
    name: &str,
    bindings: &[String],
    replace: Option<&str>,
) -> Result<Vec<Reply>, Refusal> {
    let file = writable(notebook, name)?;
    if file.record_type == Type::Task {
        return Err(Box::new(Message::NoPaths));
    }
    let mut failing: Vec<bool> = check::bindings(notebook, tree, history, file)
        .map_err(unreadable)?
        .iter()
        .map(Option::is_some)
        .collect();
    let mut items: Vec<Item> = file
        .record
        .paths()
        .iter()
        .map(|(item, _)| item.clone())
        .collect();
    let mut record = file.record.clone();
    let mut replies = Vec::new();
    for (position, text) in bindings.iter().enumerate() {
        let binding = resolve(notebook, tree, file.record_type, text)?;
        let named = replace.filter(|_| position == 0);
        let index = match named {
            Some(replace) => Some(named_item(file, &items, replace)?),
            None => failing_item(file, &items, &failing, &binding)?,
        };
        let item = binding.item();
        let replaced = index.and_then(|index| replacement(&items[index], &item));
        let changed = match index {
            Some(index) => record.set_item("paths", index, &item),
            None => record.add_item("paths", &item),
        };
        changed.map_err(|unplaced| first(unplaced.place(&file.path), &file.path))?;
        match index {
            Some(index) => {
                items[index] = item;
                if let Some(confirmed) = failing.get_mut(index) {
                    *confirmed = false;
                }
            }
            None => items.push(item),
        }
        replies.push(Reply::Bound {
            record: file.record.name().clone(),
            binding: written(&binding),
            replaced,
        });
    }
    storage
        .write(storage_path(notebook, &file.path), &record.print())
        .map_err(|error| unwritable(&error))?;
    Ok(replies)
}

/// Removes the binding `binding` names from the record named `name`, and
/// the `paths` field with its last item.
///
/// # Errors
/// [`Message::NoBinding`] when the record has no such binding, and the
/// first error of the storage.
pub fn unbind(
    storage: &mut impl Storage,
    notebook: &Notebook,
    name: &str,
    binding: &str,
) -> Result<Reply, Refusal> {
    let file = writable(notebook, name)?;
    let items: Vec<Item> = file
        .record
        .paths()
        .iter()
        .map(|(item, _)| item.clone())
        .collect();
    let index = named_item(file, &items, binding)?;
    let mut record = file.record.clone();
    record
        .remove_item("paths", index)
        .map_err(|unplaced| first(unplaced.place(&file.path), &file.path))?;
    storage
        .write(storage_path(notebook, &file.path), &record.print())
        .map_err(|error| unwritable(&error))?;
    Ok(Reply::Removed {
        record: file.record.name().clone(),
        binding: item_text(&items[index]),
    })
}

/// The record named `text`, wherever it is filed.
///
/// # Errors
/// [`Message::NoRecord`] with the nearest names when no record has it.
pub fn existing<'a>(notebook: &'a Notebook, text: &str) -> Result<&'a RecordFile, Refusal> {
    Name::parse(text)
        .ok()
        .and_then(|name| notebook.find(&name))
        .ok_or_else(|| {
            Box::new(Message::NoRecord {
                name: text.to_owned(),
                nearest: notebook.nearest(text, NEAREST),
            })
        })
}

/// A refusal names this many names nearest the one no record has.
const NEAREST: usize = 3;

/// The record named `text` outside the archive.
fn writable<'a>(notebook: &'a Notebook, text: &str) -> Result<&'a RecordFile, Refusal> {
    let file = existing(notebook, text)?;
    if file.place == Place::Archive {
        return Err(Box::new(Message::Archived {
            name: file.record.name().clone(),
            file: file.path.clone(),
        }));
    }
    Ok(file)
}

/// The binding a command line gives, under the rules a binding must meet
/// to be checked later.
fn resolve(
    notebook: &Notebook,
    tree: &impl Tree,
    record_type: Type,
    text: &str,
) -> Result<Binding, Refusal> {
    let (path, fragment) = match text.rsplit_once("#L") {
        Some((path, fragment)) if fragment.starts_with(|first: char| first.is_ascii_digit()) => {
            (path, Some(fragment))
        }
        _ => (text, None),
    };
    let path = inside(notebook, text, path)?;
    let Some(fragment) = fragment else {
        return pattern(tree, text, path);
    };
    if record_type == Type::Rule {
        return Err(Box::new(Message::LinesOnRule {
            binding: text.to_owned(),
        }));
    }
    let lines =
        Lines::read(fragment).ok_or_else(|| not_a_binding(text, BadBinding::NotABinding))?;
    bound_lines(tree, path, lines)
}

/// `path` relative to the repository root, without a leading `./`.
///
/// # Errors
/// [`Message::Outside`] for a path outside the repository or inside the
/// notebook's directory.
fn inside<'a>(notebook: &Notebook, text: &str, path: &'a str) -> Result<&'a str, Refusal> {
    let path = path.strip_prefix("./").unwrap_or(path);
    let outside = path.starts_with('/') || path.split('/').any(|part| part == "..");
    if outside {
        return Err(Box::new(Message::Outside {
            path: text.to_owned(),
            notebook: None,
        }));
    }
    let directory = notebook.directory();
    if path == directory || path.starts_with(&format!("{directory}/")) {
        return Err(Box::new(Message::Outside {
            path: text.to_owned(),
            notebook: Some(format!("{directory}/")),
        }));
    }
    Ok(path)
}

/// The pattern of a path or a pattern: a directory is written with `/**`,
/// and a file or a directory whose path holds glob characters is written
/// escaped, so that the pattern matches it.
fn pattern(tree: &impl Tree, text: &str, path: &str) -> Result<Binding, Refusal> {
    let path = match path.strip_suffix('/') {
        Some(directory) if !directory.is_empty() => directory,
        _ => path,
    };
    let written = match tree.kind(path) {
        Kind::File => escape(path),
        Kind::Directory => format!("{}/**", escape(path)),
        Kind::Missing if !is_glob(path) => {
            return Err(Box::new(Message::NoPath {
                path: path.to_owned(),
            }));
        }
        Kind::Missing => path.to_owned(),
    };
    let pattern = Pattern::parse(&written).map_err(|problem| not_a_binding(text, problem))?;
    let files = tree.files().map_err(unreadable)?;
    if !files.iter().any(|file| pattern.matches(file)) {
        return Err(Box::new(Message::NoMatch { pattern: written }));
    }
    Ok(Binding::Pattern(pattern))
}

/// The characters a pattern reads as syntax.
const GLOB: [char; 7] = ['*', '?', '[', ']', '{', '}', '\\'];

fn is_glob(path: &str) -> bool {
    path.contains(GLOB)
}

/// `path` as a pattern that matches exactly it.
fn escape(path: &str) -> String {
    let mut escaped = String::with_capacity(path.len());
    for character in path.chars() {
        if GLOB.contains(&character) {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

/// The binding of `lines` of the file at `path`, trimmed to its first and
/// last lines with text.
fn bound_lines(tree: &impl Tree, path: &str, lines: Lines) -> Result<Binding, Refusal> {
    let text = match tree.read(path) {
        Ok(text) => text,
        Err(TreeError::NotFound { .. }) => {
            return Err(Box::new(Message::NoPath {
                path: path.to_owned(),
            }));
        }
        Err(error) => return Err(unreadable(error)),
    };
    if !is_text(&text) {
        return Err(Box::new(Message::NotText {
            path: path.to_owned(),
        }));
    }
    let file: Vec<&[u8]> = file_lines(&text);
    if lines.last() > file.len() {
        return Err(Box::new(Message::BadRange {
            path: path.to_owned(),
            lines_in_file: file.len(),
            lines,
        }));
    }
    let blank = |number: &usize| {
        file[number - 1]
            .iter()
            .all(|byte| matches!(byte, b' ' | b'\t' | b'\r'))
    };
    let mut numbers = lines.first()..=lines.last();
    let (Some(first), Some(last)) = (
        numbers.clone().find(|number| !blank(number)),
        numbers.rfind(|number| !blank(number)),
    ) else {
        return Err(Box::new(Message::BlankRange {
            path: path.to_owned(),
            lines,
        }));
    };
    let lines = Lines::new(first, last).expect("the first line with text is not after the last");
    let checksum = checksum(&text, lines).expect("a trimmed range inside the file has a checksum");
    let count = locate(&text, last - first + 1, &HashSet::from([checksum])).len();
    if count > 1 {
        return Err(Box::new(Message::AmbiguousLines {
            path: path.to_owned(),
            lines,
            count,
        }));
    }
    Ok(Binding::Lines {
        path: path.to_owned(),
        lines,
        checksum,
    })
}

/// The lines of a file; a line end after the last line opens no further line.
fn file_lines(text: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = text.split(|byte| *byte == b'\n').collect();
    if lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines
}

/// The index of the item that `replace` names: the item written exactly
/// so, else the one item of that path.
fn named_item(file: &RecordFile, items: &[Item], replace: &str) -> Result<usize, Refusal> {
    if let Some(index) = items.iter().position(|item| item_text(item) == replace) {
        return Ok(index);
    }
    let of_path: Vec<usize> = (0..items.len())
        .filter(|index| item_path(&items[*index]) == replace)
        .collect();
    match of_path[..] {
        [index] => Ok(index),
        [] => Err(Box::new(Message::NoBinding {
            record: file.record.name().clone(),
            binding: replace.to_owned(),
            bindings: items.iter().map(item_text).collect(),
        })),
        _ => Err(Box::new(Message::AmbiguousBinding {
            record: file.record.name().clone(),
            path: replace.to_owned(),
            bindings: of_path
                .iter()
                .map(|index| item_text(&items[*index]))
                .collect(),
            failing: false,
        })),
    }
}

/// The index of the item a new binding replaces without `--replace`: the
/// one failing item of the same file, else an item written exactly as the
/// new one; `None` adds the binding.
fn failing_item(
    file: &RecordFile,
    items: &[Item],
    failing: &[bool],
    binding: &Binding,
) -> Result<Option<usize>, Refusal> {
    let new = binding.item();
    let path = item_path(&new);
    let same_file: Vec<usize> = (0..items.len())
        .filter(|index| failing.get(*index) == Some(&true) && item_path(&items[*index]) == path)
        .collect();
    match same_file[..] {
        [index] => Ok(Some(index)),
        [] => Ok(items
            .iter()
            .position(|item| item_text(item) == item_text(&new))),
        _ => Err(Box::new(Message::AmbiguousBinding {
            record: file.record.name().clone(),
            path,
            bindings: same_file
                .iter()
                .map(|index| item_text(&items[*index]))
                .collect(),
            failing: true,
        })),
    }
}

/// What the reply says `new` replaced in `old`: its path with its lines
/// when they differ, else the checksum when it differs.
fn replacement(old: &Item, new: &Item) -> Option<Replaced> {
    if item_text(old) != item_text(new) {
        return Some(Replaced::Path(item_text(old)));
    }
    let checksum = |item: &Item| match Binding::parse(item) {
        Ok(Binding::Lines { checksum, .. }) => Some(checksum),
        _ => None,
    };
    match (checksum(old), checksum(new)) {
        (Some(old), Some(new)) if old != new => Some(Replaced::Checksum(old)),
        _ => None,
    }
}

/// What an item names: the string, or the `path` of a mapping with its lines.
fn item_text(item: &Item) -> String {
    match item {
        Item::String(text) => text.clone(),
        Item::Mapping(entries) => entries
            .iter()
            .find(|(key, _)| key == "path")
            .map(|(_, path)| path.clone())
            .unwrap_or_default(),
    }
}

/// The path an item names, without its lines.
fn item_path(item: &Item) -> String {
    let text = item_text(item);
    match text.rsplit_once("#L") {
        Some((path, _)) => path.to_owned(),
        None => text,
    }
}

fn written(binding: &Binding) -> Written {
    match binding {
        Binding::Pattern(pattern) => Written {
            path: pattern.as_str().to_owned(),
            checksum: None,
        },
        Binding::Lines {
            path,
            lines,
            checksum,
        } => Written {
            path: format!("{path}{}", lines.fragment()),
            checksum: Some(*checksum),
        },
    }
}

/// The name of the new record: its type and the slug of `--name` or of
/// the title.
fn name(draft: &Draft) -> Result<Name, Refusal> {
    let slug = match &draft.name {
        Some(name) => name.clone(),
        None => slug(&draft.title),
    };
    Name::parse(&format!("{}.{slug}", draft.record_type.word())).map_err(|_| {
        Box::new(Message::NoSlug {
            text: draft.name.clone().unwrap_or_else(|| draft.title.clone()),
        })
    })
}

/// How much of a title a name carries. Format 1 cut its names here, and a
/// title gives the name it gave there.
const SLUG_CAP: usize = 64;

/// The slug of a title: ASCII letters and digits lowercased, every other
/// run one hyphen, cut at the last word that fits [`SLUG_CAP`]. An
/// apostrophe belongs to its word.
fn slug(title: &str) -> String {
    let mut slug = String::new();
    for character in title
        .chars()
        .filter(|character| !matches!(character, '\'' | '’'))
    {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-');
    if slug.len() <= SLUG_CAP {
        return slug.to_owned();
    }
    match slug[..=SLUG_CAP].rfind('-') {
        Some(boundary) => slug[..boundary].to_owned(),
        None => slug[..SLUG_CAP].to_owned(),
    }
}

/// The field `field` as `config` declares it for `record_type`.
fn declared(config: &Config, field: &str, record_type: Type) -> Result<(), Refusal> {
    let on_type = |declaration: &crate::config::DeclaredField| {
        declaration.on.iter().any(|word| word == record_type.word())
    };
    if config.fields.get(field).is_some_and(on_type) {
        return Ok(());
    }
    Err(Box::new(Message::UndeclaredField {
        field: field.to_owned(),
        record_type,
        declared: config
            .fields
            .iter()
            .filter(|(_, declaration)| on_type(declaration))
            .map(|(name, _)| name.clone())
            .collect(),
    }))
}

/// The record of `draft`, every field in its place. A field that its type
/// may not carry or a value its declaration does not take is reported in
/// the record's file.
fn compose(
    name: &Name,
    draft: &Draft,
    bindings: &[Binding],
    config: &Config,
) -> Result<Record, Vec<Message>> {
    let unplaced = |unplaced: crate::record::Unplaced| unplaced.place("");
    let mut body = draft.body.clone();
    if !body.is_empty() && !body.ends_with('\n') {
        body.push('\n');
    }
    let mut record = Record::new(
        name.clone(),
        &draft.title,
        &draft.author,
        &draft.created,
        &body,
    )
    .map_err(unplaced)?;
    let scalars = [
        ("agent", draft.agent.clone()),
        ("assignee", draft.assignee.clone()),
        ("task", draft.task.as_ref().map(ToString::to_string)),
        (
            "supersedes",
            draft.supersedes.as_ref().map(ToString::to_string),
        ),
        (
            "tags",
            (!draft.tags.is_empty()).then(|| draft.tags.join(", ")),
        ),
    ];
    for (key, value) in scalars {
        if let Some(value) = value {
            record.set(key, &value).map_err(unplaced)?;
        }
    }
    for (field, value) in &draft.fields {
        record.set(field, value).map_err(unplaced)?;
    }
    let items: Vec<Item> = bindings.iter().map(Binding::item).collect();
    if !items.is_empty() {
        record.set_items("paths", &items).map_err(unplaced)?;
    }
    let links: Vec<Item> = draft.links.iter().cloned().map(Item::String).collect();
    if !links.is_empty() {
        record.set_items("links", &links).map_err(unplaced)?;
    }
    let misplaced = misplaced(&record, draft.record_type, config);
    if misplaced.is_empty() {
        Ok(record)
    } else {
        Err(misplaced)
    }
}

/// The fields of a new record that its type may not carry, and the declared
/// values out of their declaration.
fn misplaced(record: &Record, record_type: Type, config: &Config) -> Vec<Message> {
    let mut messages = Vec::new();
    let for_task = [("supersedes", false), ("assignee", true)];
    for (key, task_only) in for_task {
        if let Some(at) = record.value_at(key)
            && (record_type == Type::Task) != task_only
        {
            messages.push(Message::MisplacedField {
                record: record.name().clone(),
                at: at.in_file(""),
                field: key.to_owned(),
                record_type,
                declared_on: None,
            });
        }
    }
    for (key, value) in record.declared_fields() {
        let values = config
            .fields
            .get(key)
            .and_then(|declaration| declaration.values.as_ref());
        if let (Some(values), Some(at)) = (values, record.value_at(key))
            && !values.iter().any(|allowed| allowed == value)
        {
            messages.push(Message::BadValue {
                record: record.name().clone(),
                at: at.in_file(""),
                field: key.to_owned(),
                value: value.to_owned(),
                form: crate::message::Form::OneOf,
                values: values.clone(),
            });
        }
    }
    messages
}

/// The first of `messages`, naming `file` where it names the record's file.
fn first(messages: Vec<Message>, file: &str) -> Refusal {
    let Some(mut message) = messages.into_iter().next() else {
        return Box::new(Message::Unwritable {
            path: file.to_owned(),
            detail: String::new(),
        });
    };
    match &mut message {
        Message::BadFrontmatter { at, .. }
        | Message::BadValue { at, .. }
        | Message::UnknownField { at, .. }
        | Message::MisplacedField { at, .. } => file.clone_into(&mut at.file),
        Message::NoFrontmatter { file: unknown, .. }
        | Message::MissingField { file: unknown, .. } => file.clone_into(unknown),
        _ => {}
    }
    Box::new(message)
}

/// The file of the new record from the repository root.
fn record_path(notebook: &Notebook, draft: &Draft, name: &Name) -> String {
    let local = if draft.local { "local/" } else { "" };
    format!(
        "{}/{local}{}/{name}.md",
        notebook.directory(),
        crate::notebook::type_directory(draft.record_type)
    )
}

/// The path of a file inside the notebook's directory.
fn storage_path<'a>(notebook: &Notebook, file: &'a str) -> &'a str {
    file.strip_prefix(notebook.directory())
        .and_then(|path| path.strip_prefix('/'))
        .unwrap_or(file)
}

/// Moves a record's file, unchanged, to the same directory under `archive/`.
fn archive(
    storage: &mut impl Storage,
    notebook: &Notebook,
    file: &RecordFile,
) -> Result<(), Refusal> {
    let from = storage_path(notebook, &file.path);
    let to = format!("archive/{}", from.strip_prefix("local/").unwrap_or(from));
    let moved = storage
        .read(from)
        .and_then(|text| storage.write(&to, &text))
        .and_then(|()| storage.remove(from));
    moved.map_err(|error| unwritable(&error))
}

fn not_a_binding(text: &str, problem: BadBinding) -> Refusal {
    Box::new(Message::NotABinding {
        binding: text.to_owned(),
        problem,
    })
}

fn unreadable(error: TreeError) -> Refusal {
    let (path, detail) = match error {
        TreeError::NotFound { path } => (path, "not found".to_owned()),
        TreeError::Io { path, detail } => (path, detail),
    };
    Box::new(Message::Unreadable { path, detail })
}

fn unwritable(error: &StorageError) -> Refusal {
    let (path, detail) = match error {
        StorageError::NotFound { path } => (path.clone(), "not found".to_owned()),
        StorageError::NotUtf8 { path } => (path.clone(), "not UTF-8".to_owned()),
        StorageError::Io { path, detail } => (path.clone(), detail.clone()),
    };
    Box::new(Message::Unwritable { path, detail })
}
