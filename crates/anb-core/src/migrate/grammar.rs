//! The frontmatter of a format 1 record, read as 0.10 read it: a flat
//! YAML mapping between two `---` fences, then the body.
//!
//! A key is one lowercase ASCII word that may hold digits and hyphens, and
//! a field without a value followed by indented `- ` lines repeats its
//! key once per line. A value in double quotes is read as a JSON string,
//! one in single quotes with `''` for a quote, and kept as written when
//! it does not decode; any other value is the text after the colon. A line
//! that is no field is skipped.

const FENCE: &str = "---";
const BOM: char = '\u{feff}';

struct Field {
    key: String,
    value: String,
    /// The line of the file the value stands on, counted from 1.
    line: usize,
}

struct Frontmatter {
    fields: Vec<Field>,
    closed: bool,
}

/// The file of a format 1 record: its frontmatter, when the file opens
/// with a fence, and everything after the closing fence.
pub(super) struct Format1Record {
    frontmatter: Option<Frontmatter>,
    body: String,
}

impl Format1Record {
    pub(super) fn parse(input: &str) -> Self {
        let text = input.strip_prefix(BOM).unwrap_or(input);
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        let opens_with_fence = lines
            .first()
            .is_some_and(|first| line_content(first) == FENCE);
        if !opens_with_fence {
            return Format1Record {
                frontmatter: None,
                body: text.to_owned(),
            };
        }
        let mut fields = Vec::new();
        let mut closed = false;
        let mut body_start = lines[0].len();
        let mut sequence: Option<String> = None;
        let rows = &lines[1..];
        for (index, raw) in rows.iter().enumerate() {
            // Line 1 is the opening fence.
            let line = index + 2;
            body_start += raw.len();
            let content = line_content(raw);
            if content == FENCE {
                closed = true;
                break;
            }
            if let Some(value) = sequence_value(content)
                && let Some(key) = &sequence
            {
                fields.push(field(key.clone(), value, line));
                continue;
            }
            sequence = None;
            let Some((key, value)) = parse_field_line(content) else {
                continue;
            };
            let followed_by_sequence = rows
                .get(index + 1)
                .is_some_and(|next| sequence_value(line_content(next)).is_some());
            if value.is_empty() && followed_by_sequence {
                sequence = Some(key);
            } else {
                fields.push(field(key, &value, line));
            }
        }
        Format1Record {
            frontmatter: Some(Frontmatter { fields, closed }),
            body: text[body_start..].to_owned(),
        }
    }

    /// Whether the frontmatter ends in its closing fence. Without one,
    /// every line of the file was read as frontmatter.
    pub(super) fn is_closed(&self) -> bool {
        self.frontmatter
            .as_ref()
            .is_some_and(|frontmatter| frontmatter.closed)
    }

    /// Everything after the closing fence, as written.
    pub(super) fn body(&self) -> &str {
        &self.body
    }

    /// The value of the first field named `key`.
    pub(super) fn field(&self, key: &str) -> Option<&str> {
        self.all()
            .find(|field| field.key == key)
            .map(|field| field.value.as_str())
    }

    /// Every field's key and value, in the order of the file.
    pub(super) fn fields(&self) -> impl Iterator<Item = (&str, &str)> {
        self.all()
            .map(|field| (field.key.as_str(), field.value.as_str()))
    }

    /// The value and the line of every field named `key`, in the order of
    /// the file.
    pub(super) fn field_entries<'a>(
        &'a self,
        key: &'a str,
    ) -> impl Iterator<Item = (&'a str, usize)> {
        self.all()
            .filter(move |field| field.key == key)
            .map(|field| (field.value.as_str(), field.line))
    }

    fn all(&self) -> impl Iterator<Item = &Field> {
        self.frontmatter
            .iter()
            .flat_map(|frontmatter| frontmatter.fields.iter())
    }
}

fn field(key: String, value: &str, line: usize) -> Field {
    Field {
        key,
        value: decode_scalar(value).unwrap_or_else(|()| value.to_owned()),
        line,
    }
}

/// The value of an item of a block sequence: an indented `- ` line.
fn sequence_value(content: &str) -> Option<&str> {
    if !content.starts_with(' ') {
        return None;
    }
    content
        .trim_start_matches(' ')
        .strip_prefix("- ")
        .map(str::trim_end)
}

fn decode_scalar(value: &str) -> Result<String, ()> {
    if value.starts_with('"') {
        return serde_json::from_str(value).map_err(|_| ());
    }
    if let Some(inner) = value.strip_prefix('\'') {
        let inner = inner.strip_suffix('\'').ok_or(())?;
        if inner.replace("''", "").contains('\'') {
            return Err(());
        }
        return Ok(inner.replace("''", "'"));
    }
    Ok(value.to_owned())
}

/// The line without its LF or CRLF.
fn line_content(raw: &str) -> &str {
    let content = raw.strip_suffix('\n').unwrap_or(raw);
    content.strip_suffix('\r').unwrap_or(content)
}

/// Any run of spaces or tabs after the colon is accepted, and the value is
/// trimmed of trailing whitespace.
fn parse_field_line(content: &str) -> Option<(String, String)> {
    let (key, rest) = content.split_once(':')?;
    let key = decode_scalar(key).ok()?;
    let mut chars = key.chars();
    if !chars.next()?.is_ascii_lowercase() {
        return None;
    }
    if !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        return None;
    }
    let value = rest.trim_start_matches([' ', '\t']).trim_end();
    Some((key, value.to_owned()))
}
