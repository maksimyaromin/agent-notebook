//! The write path up to the file: every guard that judges a request
//! before a record is read, the id a draft mints, and the bytes it
//! becomes. The write itself is the verb's, in the parent.

use super::error::NotebookError;
use crate::format1::date;
use crate::format1::encode;
use crate::format1::grammar::{self, RecordFile};
use crate::format1::record::{BINDABLE, Record, RecordType};
use crate::format1::reply::EdgeKind;
use crate::format1::request::{
    CLEARABLE, Draft, Edit, FROM, Link, PRIORITY, REVIEW_BY, TAKEN_BY, TASK, TO,
};
use crate::format1::resolve::{path_stem, record_path, type_of};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn validate_draft(draft: &Draft) -> Result<(), NotebookError> {
    let invalid = |reason: String| Err(NotebookError::InvalidArgument { reason });

    let title = draft.title.trim();
    guard_single_line("title", title)?;
    if title.is_empty() {
        return invalid("title: must not be empty".to_owned());
    }
    for (field, value) in [
        ("by", &draft.by),
        ("via", &draft.via),
        ("kind", &draft.kind),
    ] {
        if let Some(value) = value {
            guard_single_line(field, value)?;
        }
    }

    if let Some(kind) = &draft.kind {
        guard_kind(draft.record_type, kind)?;
    }

    if let Some(priority) = draft.priority {
        if draft.record_type != RecordType::Task {
            return invalid("priority: applies only to a task".to_owned());
        }
        if priority > 4 {
            return invalid(format!("priority: {priority} is outside 0 to 4"));
        }
    }
    if let Some(taken_by) = &draft.taken_by {
        guard_taken_by(draft.record_type, taken_by)?;
    }
    if let Some(to) = &draft.to {
        guard_addressee(draft.record_type, to)?;
    }
    if draft.task.is_some() {
        guard_bindable(draft.record_type, draft.kind.as_deref())?;
    }
    if draft.supersedes.is_some()
        && !matches!(draft.record_type, RecordType::Decision | RecordType::Note)
    {
        return invalid(format!(
            "supersedes: a {} closes through its own lifecycle, not supersession",
            draft.record_type.word()
        ));
    }

    for tag in &draft.tags {
        if !grammar::is_token(tag) {
            return invalid(format!("tags: `{tag}` is not a `[a-z0-9-]+` tag"));
        }
    }
    for link in &draft.links {
        guard_link(link)?;
    }
    Ok(())
}

/// A kind is one word of the record type's own vocabulary, and a type
/// without one takes none.
fn guard_kind(record_type: RecordType, kind: &str) -> Result<(), NotebookError> {
    let invalid = |reason: String| Err(NotebookError::InvalidArgument { reason });
    match record_type.kinds() {
        None => invalid(format!("kind: a {} carries no kind", record_type.word())),
        Some(kinds) if !kinds.contains(&kind) => invalid(format!(
            "kind: `{kind}` is not one of {} for a {}",
            kinds.join(", "),
            record_type.word()
        )),
        Some(_) => Ok(()),
    }
}

/// Who holds a Task is one non-empty line, and only a Task is held; the
/// eraser is `--clear`, not an empty name.
fn guard_taken_by(record_type: RecordType, taken_by: &str) -> Result<(), NotebookError> {
    if record_type != RecordType::Task {
        return Err(NotebookError::InvalidArgument {
            reason: "taken-by: applies only to a task".to_owned(),
        });
    }
    guard_single_line(TAKEN_BY, taken_by)?;
    if taken_by.trim().is_empty() {
        return Err(NotebookError::InvalidArgument {
            reason: "taken-by: must not be empty; --clear taken-by erases it".to_owned(),
        });
    }
    Ok(())
}

/// Only the knowledge and doubts a piece of work produces are bound to it,
/// and never a rule, which applies whatever the work.
pub(super) fn guard_bindable(
    record_type: RecordType,
    kind: Option<&str>,
) -> Result<(), NotebookError> {
    let refused = |reason: &str| {
        Err(NotebookError::InvalidArgument {
            reason: reason.to_owned(),
        })
    };
    if !BINDABLE.contains(&record_type) {
        return refused(
            "task: binds a decision, note or question to a task; relate tasks with --from or block",
        );
    }
    if record_type == RecordType::Decision && kind == Some("rule") {
        return refused(
            "task: a rule applies to any work and is bound to no task; drop --task or pass --clear task",
        );
    }
    Ok(())
}

/// Whom a record waits on is one non-empty line, and only a Task or a
/// Question waits on anyone; the eraser is `--clear`, not an empty name.
pub(super) fn guard_addressee(record_type: RecordType, to: &str) -> Result<(), NotebookError> {
    if !matches!(record_type, RecordType::Task | RecordType::Question) {
        return Err(NotebookError::InvalidArgument {
            reason: "to: applies only to a task or a question".to_owned(),
        });
    }
    guard_single_line(TO, to)?;
    if to.trim().is_empty() {
        return Err(NotebookError::InvalidArgument {
            reason: "to: must not be empty; --clear to erases it".to_owned(),
        });
    }
    Ok(())
}

/// A link is `<kind> <target>`, and its kind is a word of the notebook's
/// own choosing — any but the ones the graph draws itself, which would
/// make a declared relation read as a dependency, an origin or a mention.
fn guard_link(link: &Link) -> Result<(), NotebookError> {
    guard_link_value(link)?;
    if EdgeKind::DRAWN_WORDS.contains(&link.kind.as_str()) {
        return Err(NotebookError::InvalidArgument {
            reason: format!(
                "link: `{}` is a relation the graph draws itself; choose another kind",
                link.kind
            ),
        });
    }
    Ok(())
}

fn guard_link_value(link: &Link) -> Result<(), NotebookError> {
    guard_single_line("link", &link.target)?;
    if !grammar::is_link(&link.kind, &link.target) {
        let given = format!("{} {}", link.kind, link.target);
        return Err(NotebookError::InvalidArgument {
            reason: format!("link: `{}` is not `<kind> <target>`", given.trim_end()),
        });
    }
    Ok(())
}

/// Judge an [`Edit`] whole and hand back the envelope keys `--clear`
/// named, so the splice never has to re-read the caller's spelling of
/// them: a field is matched against [`CLEARABLE`] exactly once, here.
///
/// # Errors
/// [`NotebookError::InvalidArgument`] on any malformed or contradictory
/// part of the request.
pub(super) fn validate_edit(
    record_type: RecordType,
    edit: &Edit,
) -> Result<Vec<&'static str>, NotebookError> {
    let invalid = |reason: String| Err(NotebookError::InvalidArgument { reason });

    if edit.changes_nothing() {
        return invalid(
            "edit: nothing to change; pass --title, --kind, --body, --tag, --untag, --link, --unlink, --from, --task, --priority, --review-by, --taken-by, --to, or --clear"
                .to_owned(),
        );
    }
    if let Some(title) = &edit.title {
        let title = title.trim();
        guard_single_line("title", title)?;
        if title.is_empty() {
            return invalid("title: must not be empty".to_owned());
        }
    }
    if let Some(kind) = &edit.kind {
        guard_kind(record_type, kind)?;
    }
    for tag in edit.add_tags.iter().chain(&edit.remove_tags) {
        if !grammar::is_token(tag) {
            return invalid(format!("tags: `{tag}` is not a `[a-z0-9-]+` tag"));
        }
    }
    for link in &edit.add_links {
        guard_link(link)?;
    }
    for link in &edit.remove_links {
        guard_link_value(link)?;
    }
    if let Some(priority) = edit.priority {
        if record_type != RecordType::Task {
            return invalid("priority: applies only to a task".to_owned());
        }
        if priority > 4 {
            return invalid(format!("priority: {priority} is outside 0 to 4"));
        }
    }
    if let Some(date) = &edit.review_by
        && let Some(why) = grammar::date_error(date)
    {
        return invalid(format!("review-by: {why}"));
    }
    if let Some(taken_by) = &edit.taken_by {
        guard_taken_by(record_type, taken_by)?;
    }
    if let Some(to) = &edit.to {
        guard_addressee(record_type, to)?;
    }
    if edit.task.is_some() {
        guard_bindable(record_type, None)?;
    }
    let mut cleared = Vec::new();
    for field in &edit.clear {
        let Some(key) = CLEARABLE.into_iter().find(|key| *key == field.as_str()) else {
            return invalid(format!(
                "clear: `{field}` is not an erasable field; {}",
                CLEARABLE.join(", ")
            ));
        };
        if writes(edit, key) {
            return invalid(format!("clear: `{key}` is both written and cleared"));
        }
        cleared.push(key);
    }
    Ok(cleared)
}

/// Whether the same call also writes `key`: the one contradiction a clear
/// can carry, asked of the list that will do the writing.
fn writes(edit: &Edit, key: &str) -> bool {
    edited_fields(edit, &[])
        .iter()
        .any(|(written, _)| *written == key)
}

/// [`guard_today`] plus the day number the clocks subtract from.
pub(super) fn guarded_day(today: &str) -> Result<i64, NotebookError> {
    guard_today(today)?;
    date::day_number(today).ok_or_else(|| NotebookError::InvalidArgument {
        reason: format!("today: `{today}` is not a date"),
    })
}
pub(super) fn guard_today(today: &str) -> Result<(), NotebookError> {
    match grammar::date_error(today) {
        None => Ok(()),
        Some(why) => Err(NotebookError::InvalidArgument {
            reason: format!("today: {why}"),
        }),
    }
}
pub(super) fn guard_single_line(field: &str, value: &str) -> Result<(), NotebookError> {
    if value.contains('\n') {
        return Err(NotebookError::InvalidArgument {
            reason: format!("{field}: must be one line"),
        });
    }
    Ok(())
}

/// One half of a signature — the identity or the acting hand — under the
/// envelope key it would be written as: trimmed, one line, and `None` when
/// nothing was given.
pub(super) fn guarded_name<'a>(
    field: &str,
    name: Option<&'a str>,
) -> Result<Option<&'a str>, NotebookError> {
    let name = name.map(str::trim).filter(|name| !name.is_empty());
    if let Some(name) = name {
        guard_single_line(field, name)?;
    }
    Ok(name)
}

/// The reason a record ends without work, or without a record to close
/// into, refused under `verb`: trimmed, one line, never empty — unreasoned,
/// the ending is where work vanishes without a trace.
pub(super) fn guarded_reason<'a>(verb: &str, reason: &'a str) -> Result<&'a str, NotebookError> {
    let reason = reason.trim();
    guard_single_line(&format!("{verb} reason"), reason)?;
    if reason.is_empty() {
        return Err(NotebookError::InvalidArgument {
            reason: format!("{verb}: the reason must not be empty"),
        });
    }
    Ok(reason)
}

/// One Task-log entry, signed the way a cited record is attributed: the
/// identity, `/` the acting hand. An unsigned one carries `-`, so every
/// entry keeps the same shape.
pub(super) fn log_entry(today: &str, by: Option<&str>, via: Option<&str>, text: &str) -> String {
    let text = text.lines().collect::<Vec<_>>().join("\n  ");
    format!("- {today} {}: {text}", encode::author(by, via))
}
pub(super) fn parsed_type(id: &str) -> Result<RecordType, NotebookError> {
    match grammar::id_error(id) {
        Some(why) => Err(NotebookError::InvalidArgument {
            reason: format!("id: {why}"),
        }),
        None => Ok(type_of(id).expect("a valid id names a type")),
    }
}

/// The draft's id: the caller's, validated and free, or one minted from
/// the title, retried with a two-character suffix on collision, since ids
/// are never reused. A suffixed id comes back with the id its title named
/// first: another record already holds that one, and it may be the same
/// work written twice.
pub(super) fn resolve_draft_id(
    draft: &Draft,
    claims: &BTreeMap<String, String>,
) -> Result<(String, Option<String>), NotebookError> {
    let Some(id) = &draft.id else {
        let base = title_id(draft)?;
        let id = free_id(&base, claims)?;
        let collision = (id != base).then_some(base);
        return Ok((id, collision));
    };
    if let Some(why) = grammar::id_error(id) {
        return Err(NotebookError::InvalidArgument {
            reason: format!("id: {why}"),
        });
    }
    let id_type = parsed_type(id)?;
    if id_type != draft.record_type {
        return Err(NotebookError::InvalidArgument {
            reason: format!(
                "id: `{id}` names a {}, the draft is a {}",
                id_type.word(),
                draft.record_type.word()
            ),
        });
    }
    if let Some(holder) = claims.get(id.as_str()) {
        return Err(NotebookError::DuplicateId {
            id: id.clone(),
            holder: holder.clone(),
        });
    }
    Ok((id.clone(), None))
}

/// The id a draft mints from its title: the type word and the title's
/// slug.
///
/// # Errors
/// [`NotebookError::InvalidArgument`] when the title has no slug in it.
fn title_id(draft: &Draft) -> Result<String, NotebookError> {
    let slug = slugify(&draft.title);
    if slug.is_empty() {
        return Err(NotebookError::InvalidArgument {
            reason: "title: has no ASCII letter or digit to make an id from; pass --id".to_owned(),
        });
    }
    Ok(format!("{}.{slug}", draft.record_type.word()))
}

fn free_id(base: &str, claims: &BTreeMap<String, String>) -> Result<String, NotebookError> {
    if !claims.contains_key(base) {
        return Ok(base.to_owned());
    }
    for attempt in 0..SUFFIX_COUNT {
        let candidate = format!("{base}-{}", base36_pair(attempt));
        if !claims.contains_key(&candidate) {
            return Ok(candidate);
        }
    }
    Err(NotebookError::InvalidArgument {
        reason: format!("id: no free id near `{base}`"),
    })
}

/// Every id already claimed, mapped to the file claiming it.
///
/// A read record claims two names: the one on its file, and the one its
/// bytes declare — write-side uniqueness cannot trust the convention whose
/// violation is the very finding it guards against. A filed record claims
/// the name on its file alone, which its listing carries: opening the
/// archive on every create would make minting an id cost the whole of
/// history, and a file whose `id` disagrees with its name is an error
/// `check` names wherever it sits.
pub(super) fn id_claims(
    records: &[Record],
    archived: &BTreeSet<String>,
) -> BTreeMap<String, String> {
    let mut claims = BTreeMap::new();
    for record in records {
        claims
            .entry(path_stem(record.path()).to_owned())
            .or_insert_with(|| record.path().to_owned());
        if let Some(id) = record.id() {
            claims
                .entry(id.to_owned())
                .or_insert_with(|| record.path().to_owned());
        }
    }
    for id in archived {
        let Ok(record_type) = parsed_type(id) else {
            continue;
        };
        claims
            .entry(id.clone())
            .or_insert_with(|| record_path(id, record_type, true));
    }
    claims
}

/// Splice every requested correction into the file, answering the keys
/// that actually moved. `cleared` is [`validate_edit`]'s reading of
/// `--clear`.
pub(super) fn spliced(
    file: &mut RecordFile,
    edit: &Edit,
    cleared: &[&'static str],
) -> Vec<&'static str> {
    let mut changed = Vec::new();
    for (key, value) in edited_fields(edit, cleared) {
        let touched = match value {
            Some(value) => file.set_field(key, &value),
            None => file.remove_field(key),
        };
        if touched {
            changed.push(key);
        }
    }
    if retagged(file, edit) {
        changed.push("tags");
    }
    if relinked(file, edit) {
        changed.push("link");
    }
    if let Some(body) = &edit.body {
        let body = edited_body(body);
        if body != file.body() {
            file.set_body(&body);
            changed.push("body");
        }
    }
    changed
}

/// The envelope lines this edit means to write, in splice order: `Some`
/// sets the line, `None` erases it. Written and cleared fields share one
/// list so that what an edit changes and what it may change over cannot
/// drift apart.
fn edited_fields(edit: &Edit, cleared: &[&'static str]) -> Vec<(&'static str, Option<String>)> {
    let mut fields: Vec<(&'static str, Option<String>)> = [
        (
            "title",
            edit.title.as_deref().map(str::trim).map(str::to_owned),
        ),
        ("kind", edit.kind.clone()),
        (FROM, edit.from.clone()),
        (TASK, edit.task.clone()),
        (PRIORITY, edit.priority.map(|priority| priority.to_string())),
        (REVIEW_BY, edit.review_by.clone()),
        (
            TAKEN_BY,
            edit.taken_by.as_deref().map(str::trim).map(str::to_owned),
        ),
        (TO, edit.to.as_deref().map(str::trim).map(str::to_owned)),
    ]
    .into_iter()
    .filter_map(|(key, value)| value.map(|value| (key, Some(value))))
    .collect();
    fields.extend(cleared.iter().map(|key| (*key, None)));
    fields
}

/// Splice the edit's tag additions and removals into the `tags` field;
/// answers whether the set changed. An added tag already present, or a
/// removed one already absent, changes nothing — the replay contract at
/// set granularity.
fn retagged(file: &mut RecordFile, edit: &Edit) -> bool {
    if edit.add_tags.is_empty() && edit.remove_tags.is_empty() {
        return false;
    }
    let mut tags: Vec<String> = file
        .field("tags")
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|tag| !tag.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    tags.retain(|tag| !edit.remove_tags.contains(tag));
    for tag in &edit.add_tags {
        if !tags.contains(tag) {
            tags.push(tag.clone());
        }
    }
    if tags.is_empty() {
        file.remove_field("tags")
    } else {
        file.set_field("tags", &tags.join(", "))
    }
}

/// Take out every `link` line `--unlink` names and add every one `--link`
/// names that is not there; answers whether a line moved. A link already
/// present, or one already absent, changes nothing, as a tag does.
fn relinked(file: &mut RecordFile, edit: &Edit) -> bool {
    let mut moved = false;
    for link in &edit.remove_links {
        let standing: Vec<String> = file
            .field_values("link")
            .filter(|line| link.matches(line))
            .map(str::to_owned)
            .collect();
        for line in standing {
            moved |= file.remove_field_value("link", &line);
        }
    }
    for link in &edit.add_links {
        if file.field_values("link").any(|line| link.matches(line)) {
            continue;
        }
        file.append_field("link", &link.line());
        moved = true;
    }
    moved
}

/// The canonical rendered body: a blank line after the fence, the content,
/// a final newline — and empty content is no body at all. `create` and
/// `edit` both write through it, so a fresh record and an edited one read
/// alike.
pub(super) fn edited_body(content: &str) -> String {
    let content = content.strip_suffix('\n').unwrap_or(content);
    if content.is_empty() {
        String::new()
    } else {
        format!("\n{content}\n")
    }
}

/// Render a draft as a canonical record file, signed `by`. The splice
/// machinery places every field, so the canonical order has one home: the
/// grammar's field table.
pub(super) fn render_draft(draft: &Draft, id: &str, by: Option<&str>, today: &str) -> String {
    let mut file = RecordFile::parse("---\n---\n");
    file.set_field("id", id);
    file.set_field("type", draft.record_type.word());
    file.set_field("state", draft.record_type.initial_state());
    file.set_field("title", draft.title.trim());
    if let Some(by) = by {
        file.set_field("by", by);
    }
    for (key, value) in [
        ("kind", &draft.kind),
        ("via", &draft.via),
        (TAKEN_BY, &draft.taken_by),
        (TO, &draft.to),
        ("from", &draft.from),
        (TASK, &draft.task),
        ("supersedes", &draft.supersedes),
    ] {
        if let Some(value) = value {
            file.set_field(key, value.trim());
        }
    }
    if !draft.tags.is_empty() {
        file.set_field("tags", &draft.tags.join(", "));
    }
    for link in &draft.links {
        file.append_field("link", &link.line());
    }
    if let Some(priority) = draft.priority {
        file.set_field("priority", &priority.to_string());
    }
    file.set_field("created", today);
    file.set_field("updated", today);
    file.set_body(&edited_body(&draft.body));
    file.render()
}

/// How much of a title an id carries: enough for a title of a dozen words
/// to survive whole, while the longest type word, the slug and a collision
/// suffix still fit the id grammar's own limit.
const SLUG_CAP: usize = 64;

const _: () = assert!("question.".len() + SLUG_CAP + "-00".len() <= grammar::ID_CAP);

/// The slug an id takes from a title: ASCII alphanumerics lowercased, every
/// other run a single hyphen, cut to [`SLUG_CAP`] at a word boundary. An
/// apostrophe belongs to its word, so `Decision's` reads `decisions`, not
/// `decision-s`.
///
/// An id is read far more often than it is minted, and a mid-word cut costs
/// its reader more than the characters it saves. A first word longer than
/// the cap offers no boundary to cut at, so it is cut short.
fn slugify(title: &str) -> String {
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
    cut_at_word_boundary(slug.trim_end_matches('-'), SLUG_CAP).to_owned()
}

/// `slug` within `cap` bytes, cut at the last hyphen that fits; a first
/// word longer than the cap offers no boundary and is cut short.
fn cut_at_word_boundary(slug: &str, cap: usize) -> &str {
    if slug.len() <= cap {
        return slug;
    }
    // One past the cap, so a boundary sitting exactly on it still counts.
    match slug[..=cap].rfind('-') {
        Some(boundary) => &slug[..boundary],
        None => &slug[..cap],
    }
}

/// How many suffixed ids one slug can carry: every two-character base36
/// pair.
const SUFFIX_COUNT: usize = 36 * 36;

fn base36_pair(n: usize) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    debug_assert!(n < SUFFIX_COUNT);
    let digit = |place: usize| char::from(DIGITS[place]);
    format!("{}{}", digit(n / DIGITS.len()), digit(n % DIGITS.len()))
}
