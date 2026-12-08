//! The settings of a notebook and the order in which its files layer them.
//!
//! A host reads each settings file into a [`Table`] and hands the layers to
//! [`Config::from_layers`], so the Core knows no file format. A setting takes
//! the value of the last file that sets it: the defaults, the extended files
//! in the order the team's file lists them, the team's file, the local file.
//! A key or a value the format does not take is a [`Message::BadConfig`] and
//! leaves the value before it in force; loading never fails.

use crate::check::Warning;
use crate::message::Message;
use crate::record::{BUILT_IN_FIELDS, Type};
use semver::Version;
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::BTreeMap;

/// The format this build writes.
pub const FORMAT: u32 = 2;

/// A value of a settings file, as the host's parser read it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Value {
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Datetime(String),
    Array(Vec<Value>),
    Table(Table),
}

pub type Table = BTreeMap<String, Value>;

/// The line each top-level key of a settings file stands on, from 1.
pub type KeyLines = BTreeMap<String, usize>;

/// What the host found at the place of one settings file.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Missing,
    Table {
        table: Table,
        lines: KeyLines,
    },
    /// The file is not in the settings syntax; `line` is where the parser
    /// stopped.
    Malformed {
        line: usize,
    },
    /// The file exists and its text could not be read.
    Unreadable,
}

/// One of the files a setting can come from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SettingsFile {
    /// A file named in `extends`, by its path in the repository.
    Extended(String),
    /// `config.toml` of the notebook.
    Team,
    /// `local/config.toml` of the notebook.
    Local,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "problem", rename_all = "kebab-case")]
pub enum ConfigProblem {
    /// `applies` is the value in force after the file: the default, or what
    /// an earlier file set; `None` where the setting has no value.
    BadValue {
        key: String,
        value: Value,
        form: Form,
        applies: Option<Value>,
    },
    NotASetting {
        key: String,
    },
    /// A setting this file may not set: a team setting in the local file, or
    /// `format` and `extends` in an extended file.
    Ignored {
        key: String,
    },
    /// Two extended files declare a field differently; the later one applies.
    Redeclared {
        field: String,
        first: String,
    },
    /// A file named in `extends` does not exist.
    Missing,
    Malformed {
        line: usize,
    },
    Unreadable,
}

/// The form a value must have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Form {
    Boolean,
    /// A whole number of 0 or more.
    Count,
    /// A whole number of 1 or more.
    Format,
    OneOf(&'static [&'static str]),
    /// A list of paths inside the repository.
    Paths,
    /// A list of codes of warnings.
    Warnings(&'static [&'static str]),
    /// `[a-z][a-z0-9-]*`, and not the name of a built-in field.
    FieldName,
    /// A table with `on` and, optionally, `values`.
    Declaration,
    /// A list of record types, at least one.
    Types(&'static [&'static str]),
    /// A list of one-line strings.
    Values,
    /// A version as `anb --version` prints it: three numbers and, for a
    /// pre-release, its suffix.
    Version,
    /// An absolute path, or a path from the home directory that starts
    /// with `~/`.
    Directory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RulesDelivery {
    List,
    Native,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseRecords {
    Keep,
    Archive,
}

/// A field a team or a methodology adds to the built-in ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredField {
    /// The types that may carry the field.
    pub on: Vec<String>,
    /// The values the field may take; `None` takes any one-line value.
    pub values: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivery {
    pub rules: RulesDelivery,
    pub session_start: bool,
    pub first_touch: bool,
    pub prompt: bool,
}

/// The default of `limits.rules`, in characters: the smaller of one percent
/// of the smallest default context window among the supported harnesses
/// (10,832 to 12,696 characters, by an offline count of tokens in real rule
/// lists) and the 10,000 characters Claude Code documents for the text of
/// one hook, past which a session-start text is cut short.
pub const RULES_LIMIT: u32 = 10_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// Characters allowed in the title lines of the rules without paths.
    pub rules: u32,
    pub prompt: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSettings {
    pub branch: bool,
    pub log_entries: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloseSettings {
    pub records: CloseRecords,
    pub outcome: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckSettings {
    pub at_session_start: bool,
    pub allow: Vec<Warning>,
    pub deny: Vec<Warning>,
}

/// The oldest anb that writes the notebook, as the team's file sets it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinVersion {
    pub version: Version,
    /// The line of the team's file that sets it.
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub format: u32,
    pub extends: Vec<String>,
    pub min_version: Option<MinVersion>,
    /// The team's settings file, from the repository root.
    pub team_file: String,
    pub delivery: Delivery,
    pub limits: Limits,
    pub task: TaskSettings,
    pub close: CloseSettings,
    pub check: CheckSettings,
    pub fields: BTreeMap<String, DeclaredField>,
    /// Claude Code's configuration directory as the global notebook's file
    /// names it; `None` for `~/.claude`.
    pub claude_config_dir: Option<String>,
    /// What the files held that the format does not take.
    pub problems: Vec<Message>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            format: FORMAT,
            extends: Vec::new(),
            min_version: None,
            team_file: String::new(),
            delivery: Delivery {
                rules: RulesDelivery::List,
                session_start: true,
                first_touch: true,
                prompt: true,
            },
            limits: Limits {
                rules: RULES_LIMIT,
                prompt: 3,
            },
            task: TaskSettings {
                branch: true,
                log_entries: 1,
            },
            close: CloseSettings {
                records: CloseRecords::Keep,
                outcome: true,
            },
            check: CheckSettings {
                at_session_start: true,
                allow: Vec::new(),
                deny: Vec::new(),
            },
            fields: BTreeMap::new(),
            claude_config_dir: None,
            problems: Vec::new(),
        }
    }
}

impl Config {
    /// Layers the team's file, the files it extends and the local file over
    /// the defaults. `read_extended` is asked for each path of `extends`
    /// that stays inside the repository, in the order they are listed.
    /// `directory` is the notebook's directory from the repository root, as
    /// messages name it; `global` when it is the global notebook, whose own
    /// file alone may set what belongs to the machine.
    #[must_use]
    pub fn from_layers(
        directory: &str,
        global: bool,
        team: Content,
        local: Content,
        mut read_extended: impl FnMut(&str) -> Content,
    ) -> Config {
        let mut layering = Layering {
            directory: directory.to_owned(),
            global,
            ..Layering::default()
        };
        layering.config.team_file = format!("{directory}/{TEAM_FILE}");
        let team = layering.table(&SettingsFile::Team, team);
        let extends = team
            .as_ref()
            .map(|(table, _)| layering.extends(table))
            .unwrap_or_default();
        for path in &extends {
            let file = SettingsFile::Extended(path.clone());
            if let Some((table, lines)) = layering.table(&file, read_extended(path)) {
                layering.apply(&file, &table, &lines);
            }
        }
        if let Some((table, lines)) = team {
            layering.apply(&SettingsFile::Team, &table, &lines);
        }
        if let Some((table, lines)) = layering.table(&SettingsFile::Local, local) {
            layering.apply(&SettingsFile::Local, &table, &lines);
        }
        let mut config = layering.config;
        config.extends = extends;
        config
    }

    /// The `min-version` an anb of version `running` is older than, by
    /// `SemVer` precedence; `None` when it meets the setting or there is none.
    #[must_use]
    pub fn unmet_min_version(&self, running: &Version) -> Option<&MinVersion> {
        self.min_version
            .as_ref()
            .filter(|required| running.cmp_precedence(&required.version) == Ordering::Less)
    }

    /// # Errors
    /// [`Message::VersionTooOld`] when `running`, the version of this anb,
    /// is older than `min-version`: the team requires a newer one to write.
    /// Else [`Message::NewerFormat`] when the notebook is written in a
    /// format newer than [`FORMAT`]: what this build writes would not be
    /// that format.
    pub fn ensure_writable(&self, running: &Version) -> Result<(), Box<Message>> {
        if let Some(required) = self.unmet_min_version(running) {
            return Err(Box::new(Message::VersionTooOld {
                file: self.team_file.clone(),
                line: required.line,
                required: required.version.clone(),
                version: running.clone(),
                command: None,
            }));
        }
        if self.format > FORMAT {
            return Err(Box::new(Message::NewerFormat {
                format: self.format,
            }));
        }
        Ok(())
    }
}

/// One key of section-and-name form, such as `limits.prompt`.
struct Setting {
    key: &'static str,
    form: Form,
    /// Whether the local file may set it: it changes one person's sessions.
    local: bool,
    /// Whether the global notebook's own file alone may set it: it names a
    /// place on this machine, which no team and no methodology knows.
    global_only: bool,
    /// Sets the value, or returns `false` when it does not have the form.
    set: fn(&mut Config, &Value) -> bool,
    current: fn(&Config) -> Option<Value>,
}

const SETTINGS: &[Setting] = &[
    Setting {
        key: FORMAT_KEY,
        form: Form::Format,
        local: false,
        global_only: false,
        set: |config, value| assign(format(value), &mut config.format),
        current: |config| Some(integer(config.format)),
    },
    Setting {
        key: "delivery.rules",
        form: Form::OneOf(&["list", "native", "off"]),
        local: false,
        global_only: false,
        set: |config, value| assign(rules_delivery(value), &mut config.delivery.rules),
        current: |config| {
            Some(Value::String(
                match config.delivery.rules {
                    RulesDelivery::List => "list",
                    RulesDelivery::Native => "native",
                    RulesDelivery::Off => "off",
                }
                .to_owned(),
            ))
        },
    },
    Setting {
        key: "delivery.session-start",
        form: Form::Boolean,
        local: true,
        global_only: false,
        set: |config, value| assign(boolean(value), &mut config.delivery.session_start),
        current: |config| Some(Value::Boolean(config.delivery.session_start)),
    },
    Setting {
        key: "delivery.first-touch",
        form: Form::Boolean,
        local: true,
        global_only: false,
        set: |config, value| assign(boolean(value), &mut config.delivery.first_touch),
        current: |config| Some(Value::Boolean(config.delivery.first_touch)),
    },
    Setting {
        key: "delivery.prompt",
        form: Form::Boolean,
        local: true,
        global_only: false,
        set: |config, value| assign(boolean(value), &mut config.delivery.prompt),
        current: |config| Some(Value::Boolean(config.delivery.prompt)),
    },
    Setting {
        key: "limits.rules",
        form: Form::Count,
        local: false,
        global_only: false,
        set: |config, value| assign(count(value), &mut config.limits.rules),
        current: |config| Some(integer(config.limits.rules)),
    },
    Setting {
        key: "limits.prompt",
        form: Form::Count,
        local: true,
        global_only: false,
        set: |config, value| assign(count(value), &mut config.limits.prompt),
        current: |config| Some(integer(config.limits.prompt)),
    },
    Setting {
        key: "task.branch",
        form: Form::Boolean,
        local: false,
        global_only: false,
        set: |config, value| assign(boolean(value), &mut config.task.branch),
        current: |config| Some(Value::Boolean(config.task.branch)),
    },
    Setting {
        key: "task.log-entries",
        form: Form::Count,
        local: true,
        global_only: false,
        set: |config, value| assign(count(value), &mut config.task.log_entries),
        current: |config| Some(integer(config.task.log_entries)),
    },
    Setting {
        key: "close.records",
        form: Form::OneOf(&["keep", "archive"]),
        local: false,
        global_only: false,
        set: |config, value| assign(close_records(value), &mut config.close.records),
        current: |config| {
            Some(Value::String(
                match config.close.records {
                    CloseRecords::Keep => "keep",
                    CloseRecords::Archive => "archive",
                }
                .to_owned(),
            ))
        },
    },
    Setting {
        key: "close.outcome",
        form: Form::Boolean,
        local: false,
        global_only: false,
        set: |config, value| assign(boolean(value), &mut config.close.outcome),
        current: |config| Some(Value::Boolean(config.close.outcome)),
    },
    Setting {
        key: "check.at-session-start",
        form: Form::Boolean,
        local: true,
        global_only: false,
        set: |config, value| assign(boolean(value), &mut config.check.at_session_start),
        current: |config| Some(Value::Boolean(config.check.at_session_start)),
    },
    Setting {
        key: "check.allow",
        form: Form::Warnings(&Warning::CODES),
        local: false,
        global_only: false,
        set: |config, value| assign(warnings(value), &mut config.check.allow),
        current: |config| Some(codes(&config.check.allow)),
    },
    Setting {
        key: "check.deny",
        form: Form::Warnings(&Warning::CODES),
        local: false,
        global_only: false,
        set: |config, value| assign(warnings(value), &mut config.check.deny),
        current: |config| Some(codes(&config.check.deny)),
    },
    Setting {
        key: "claude-config-dir",
        form: Form::Directory,
        local: false,
        global_only: true,
        set: |config, value| assign(directory(value).map(Some), &mut config.claude_config_dir),
        current: |config| config.claude_config_dir.clone().map(Value::String),
    },
];

/// The team's settings file, in the notebook's directory.
pub const TEAM_FILE: &str = "config.toml";
const FORMAT_KEY: &str = "format";
const EXTENDS: &str = "extends";
const FIELDS: &str = "fields";
pub const MIN_VERSION: &str = "min-version";

#[derive(Default)]
struct Layering {
    directory: String,
    global: bool,
    config: Config,
    /// The extended file each declared field came from, while it came from one.
    declared_in: BTreeMap<String, String>,
}

impl Layering {
    fn report(&mut self, file: &SettingsFile, problem: ConfigProblem) {
        self.config.problems.push(Message::BadConfig {
            file: file.clone(),
            directory: self.directory.clone(),
            problem: Box::new(problem),
        });
    }

    fn table(&mut self, file: &SettingsFile, content: Content) -> Option<(Table, KeyLines)> {
        match content {
            Content::Table { table, lines } => return Some((table, lines)),
            Content::Missing if matches!(file, SettingsFile::Extended(_)) => {
                self.report(file, ConfigProblem::Missing);
            }
            Content::Missing => {}
            Content::Malformed { line } => self.report(file, ConfigProblem::Malformed { line }),
            Content::Unreadable => self.report(file, ConfigProblem::Unreadable),
        }
        None
    }

    fn extends(&mut self, team: &Table) -> Vec<String> {
        let Some(value) = team.get(EXTENDS) else {
            return Vec::new();
        };
        let Value::Array(items) = value else {
            self.bad_value(
                &SettingsFile::Team,
                EXTENDS,
                value,
                Form::Paths,
                Some(Value::Array(Vec::new())),
            );
            return Vec::new();
        };
        let mut paths = Vec::new();
        for item in items {
            match item {
                Value::String(path) if inside_repository(path) => paths.push(path.clone()),
                _ => self.bad_value(&SettingsFile::Team, EXTENDS, item, Form::Paths, None),
            }
        }
        paths
    }

    fn apply(&mut self, file: &SettingsFile, table: &Table, lines: &KeyLines) {
        for (key, value) in table {
            match key.as_str() {
                EXTENDS if *file == SettingsFile::Team => {}
                MIN_VERSION if *file == SettingsFile::Team => {
                    let line = lines.get(key).copied().unwrap_or(1);
                    self.require(value, line);
                }
                EXTENDS | MIN_VERSION => self.ignore(file, key),
                FIELDS if *file == SettingsFile::Local => self.ignore(file, key),
                FIELDS => self.declare_fields(file, value),
                _ => self.apply_key(file, key, value),
            }
        }
    }

    fn apply_key(&mut self, file: &SettingsFile, key: &str, value: &Value) {
        let Some(setting) = SETTINGS.iter().find(|setting| setting.key == key) else {
            match value {
                Value::Table(table) => {
                    for (name, inner) in table {
                        self.apply_key(file, &format!("{key}.{name}"), inner);
                    }
                }
                _ => self.report(
                    file,
                    ConfigProblem::NotASetting {
                        key: key.to_owned(),
                    },
                ),
            }
            return;
        };
        let allowed = match file {
            SettingsFile::Local => setting.local,
            SettingsFile::Extended(_) => setting.key != FORMAT_KEY && !setting.global_only,
            SettingsFile::Team => self.global || !setting.global_only,
        };
        if !allowed {
            self.ignore(file, key);
        } else if !(setting.set)(&mut self.config, value) {
            let applies = (setting.current)(&self.config);
            self.bad_value(file, key, value, setting.form, applies);
        }
    }

    /// Sets `min-version` from `value`, written at `line` of the team's
    /// file. A version with build metadata is refused: precedence ignores
    /// it, so it would name a version that no comparison can tell apart.
    fn require(&mut self, value: &Value, line: usize) {
        let version = word(value)
            .and_then(|text| Version::parse(text).ok())
            .filter(|version| version.build.is_empty());
        match version {
            Some(version) => self.config.min_version = Some(MinVersion { version, line }),
            None => self.bad_value(&SettingsFile::Team, MIN_VERSION, value, Form::Version, None),
        }
    }

    fn declare_fields(&mut self, file: &SettingsFile, fields: &Value) {
        let Value::Table(fields) = fields else {
            self.bad_value(file, FIELDS, fields, Form::Declaration, None);
            return;
        };
        for (name, declaration) in fields {
            if !field_name(name) {
                self.bad_value(
                    file,
                    FIELDS,
                    &Value::String(name.clone()),
                    Form::FieldName,
                    None,
                );
            } else if let Some(field) = self.declaration(file, name, declaration) {
                self.declare(file, name, field);
            }
        }
    }

    fn declaration(
        &mut self,
        file: &SettingsFile,
        name: &str,
        declaration: &Value,
    ) -> Option<DeclaredField> {
        let key = format!("{FIELDS}.{name}");
        let Value::Table(table) = declaration else {
            self.bad_value(file, &key, declaration, Form::Declaration, None);
            return None;
        };
        let mut valid = true;
        for unknown in table
            .keys()
            .filter(|inner| !matches!(inner.as_str(), "on" | "values"))
        {
            self.report(
                file,
                ConfigProblem::NotASetting {
                    key: format!("{key}.{unknown}"),
                },
            );
            valid = false;
        }
        let Some(on) = table.get("on") else {
            self.bad_value(file, &key, declaration, Form::Declaration, None);
            return None;
        };
        let on = types(on).or_else(|| {
            self.bad_value(
                file,
                &format!("{key}.on"),
                on,
                Form::Types(&Type::WORDS),
                None,
            );
            None
        });
        let values = match table.get("values") {
            None => Some(None),
            Some(values) => one_line_strings(values).map(Some).or_else(|| {
                self.bad_value(file, &format!("{key}.values"), values, Form::Values, None);
                None
            }),
        };
        match (on, values) {
            (Some(on), Some(values)) if valid => Some(DeclaredField { on, values }),
            _ => None,
        }
    }

    fn declare(&mut self, file: &SettingsFile, name: &str, field: DeclaredField) {
        if let SettingsFile::Extended(path) = file {
            let differs = self
                .config
                .fields
                .get(name)
                .is_some_and(|earlier| *earlier != field);
            match self.declared_in.get(name) {
                Some(first) if differs => {
                    let first = first.clone();
                    self.report(
                        file,
                        ConfigProblem::Redeclared {
                            field: name.to_owned(),
                            first,
                        },
                    );
                }
                _ => {}
            }
            self.declared_in.insert(name.to_owned(), path.clone());
        } else {
            self.declared_in.remove(name);
        }
        self.config.fields.insert(name.to_owned(), field);
    }

    fn ignore(&mut self, file: &SettingsFile, key: &str) {
        self.report(
            file,
            ConfigProblem::Ignored {
                key: key.to_owned(),
            },
        );
    }

    fn bad_value(
        &mut self,
        file: &SettingsFile,
        key: &str,
        value: &Value,
        form: Form,
        applies: Option<Value>,
    ) {
        self.report(
            file,
            ConfigProblem::BadValue {
                key: key.to_owned(),
                value: value.clone(),
                form,
                applies,
            },
        );
    }
}

fn assign<T>(parsed: Option<T>, place: &mut T) -> bool {
    let Some(parsed) = parsed else {
        return false;
    };
    *place = parsed;
    true
}

fn boolean(value: &Value) -> Option<bool> {
    match value {
        Value::Boolean(flag) => Some(*flag),
        _ => None,
    }
}

fn count(value: &Value) -> Option<u32> {
    match value {
        Value::Integer(number) => u32::try_from(*number).ok(),
        _ => None,
    }
}

fn format(value: &Value) -> Option<u32> {
    count(value).filter(|number| *number >= 1)
}

fn word(value: &Value) -> Option<&str> {
    match value {
        Value::String(text) => Some(text),
        _ => None,
    }
}

fn directory(value: &Value) -> Option<String> {
    word(value)
        .filter(|text| text.starts_with("~/") || std::path::Path::new(text).is_absolute())
        .map(str::to_owned)
}

fn rules_delivery(value: &Value) -> Option<RulesDelivery> {
    match word(value)? {
        "list" => Some(RulesDelivery::List),
        "native" => Some(RulesDelivery::Native),
        "off" => Some(RulesDelivery::Off),
        _ => None,
    }
}

fn close_records(value: &Value) -> Option<CloseRecords> {
    match word(value)? {
        "keep" => Some(CloseRecords::Keep),
        "archive" => Some(CloseRecords::Archive),
        _ => None,
    }
}

fn words_of(value: &Value, accepts: impl Fn(&str) -> bool) -> Option<Vec<String>> {
    let Value::Array(items) = value else {
        return None;
    };
    items
        .iter()
        .map(|item| word(item).filter(|text| accepts(text)).map(str::to_owned))
        .collect()
}

fn warnings(value: &Value) -> Option<Vec<Warning>> {
    let Value::Array(items) = value else {
        return None;
    };
    items
        .iter()
        .map(|item| word(item).and_then(Warning::parse))
        .collect()
}

fn types(value: &Value) -> Option<Vec<String>> {
    words_of(value, |name| Type::WORDS.contains(&name)).filter(|types| !types.is_empty())
}

fn one_line_strings(value: &Value) -> Option<Vec<String>> {
    words_of(value, |text| !text.contains(['\n', '\r']))
}

fn integer(number: u32) -> Value {
    Value::Integer(i64::from(number))
}

fn codes(warnings: &[Warning]) -> Value {
    Value::Array(
        warnings
            .iter()
            .map(|warning| Value::String(warning.code().to_owned()))
            .collect(),
    )
}

fn field_name(name: &str) -> bool {
    let mut characters = name.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_lowercase())
        && characters.all(|rest| rest.is_ascii_lowercase() || rest.is_ascii_digit() || rest == '-')
        && !BUILT_IN_FIELDS.contains(&name)
}

/// A relative path of plain components: a path that leaves the repository,
/// or names it by an absolute path, is not read.
fn inside_repository(path: &str) -> bool {
    !path.starts_with('/')
        && !path.contains('\\')
        && path
            .split('/')
            .all(|component| !matches!(component, "" | "." | ".."))
}
