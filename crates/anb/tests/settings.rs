//! The settings a notebook ends with: the defaults, the files it extends,
//! the team's file and one machine's file, read in that order.

use anb::settings;
use anb_core::MemoryStorage;
use anb_core::config::{
    CloseRecords, Config, ConfigProblem, DeclaredField, Form, MinVersion, RulesDelivery,
    SettingsFile, Value,
};
use anb_core::message::Message;
use anb_core::tree::MemoryTree;
use semver::Version;

const ONE_LINE: &str = "format = 2\n";

fn load_with(notebook: &[(&str, &str)], repository: &[(&str, &str)]) -> Config {
    settings::load(
        &MemoryStorage::from_files(notebook.iter().copied()),
        &MemoryTree::from_files(repository.iter().copied()),
        ".agent-notebook",
        false,
    )
}

/// The settings of the global notebook whose files are `notebook`.
fn load_global(notebook: &[(&str, &str)]) -> Config {
    settings::load(
        &MemoryStorage::from_files(notebook.iter().copied()),
        &MemoryTree::new(),
        "~/.agent-notebook",
        true,
    )
}

fn load(team: &str) -> Config {
    load_with(&[("config.toml", team)], &[])
}

fn problems(config: &Config) -> Vec<(SettingsFile, ConfigProblem)> {
    config
        .problems
        .iter()
        .filter_map(|message| match message {
            Message::BadConfig { file, problem, .. } => Some((file.clone(), (**problem).clone())),
            _ => None,
        })
        .collect()
}

fn extended(path: &str) -> SettingsFile {
    SettingsFile::Extended(path.to_owned())
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

mod a_notebook_created_today {
    use super::*;

    #[test]
    fn has_every_default_of_the_format() {
        let config = load(ONE_LINE);
        assert_eq!(config.format, 2);
        assert!(config.extends.is_empty());
        assert_eq!(config.delivery.rules, RulesDelivery::List);
        assert!(config.delivery.session_start);
        assert!(config.delivery.first_touch);
        assert!(!config.delivery.prompt);
        assert_eq!(config.delivery.deadline_ms, 1000);
        assert_eq!(config.session_start.log_entries, 1);
        assert!(config.session_start.run_check);
        assert_eq!(config.prompt.max_records, 3);
        assert_eq!(config.session.forget_after_days, 30);
        assert_eq!(config.messages.max_items, 3);
        assert_eq!(config.messages.max_nearest_names, 3);
        assert_eq!(config.add.slug_max_bytes, 64);
        assert!(config.start.record_branch);
        assert_eq!(config.close.records, CloseRecords::Keep);
        assert!(config.close.require_outcome);
        assert!(config.check.allow.is_empty());
        assert!(config.check.deny.is_empty());
        assert!(config.fields.is_empty());
        assert!(config.problems.is_empty());
    }

    #[test]
    fn holds_the_rules_to_ten_thousand_characters_until_a_file_sets_another_limit() {
        let rules = |team: &str| load(team).session_start.rules_max_characters;
        assert_eq!(rules(ONE_LINE), 10_000);
        assert_eq!(
            rules("[session-start]\nrules-max-characters = 4000\n"),
            4000
        );
        assert_eq!(
            rules("[session-start]\nrules-max-characters = 20000\n"),
            20_000
        );
    }

    #[test]
    fn behaves_as_a_file_that_states_every_default() {
        let every_default = r#"
format = 2
extends = []

[delivery]
rules = "list"
session-start = true
first-touch = true
prompt = false
deadline-ms = 1000

[session-start]
rules-max-characters = 10000
log-entries = 1
run-check = true

[prompt]
max-records = 3

[session]
forget-after-days = 30

[messages]
max-items = 3
max-nearest-names = 3

[add]
slug-max-bytes = 64

[start]
record-branch = true

[close]
records = "keep"
require-outcome = true

[check]
allow = []
deny = []
"#;
        assert_eq!(load(every_default), load(ONE_LINE));
    }

    #[test]
    fn without_a_settings_file_has_the_defaults() {
        assert_eq!(load_with(&[], &[]), load(ONE_LINE));
    }
}

mod layers {
    use super::*;

    const METHOD: &str = r#"
[close]
records = "archive"

[session-start]
log-entries = 3

[prompt]
max-records = 5
"#;

    const TEAM: &str = r#"
format = 2
extends = [".claude/skills/our-method/anb.toml"]

[prompt]
max-records = 4

[delivery]
first-touch = false
"#;

    fn layered(local: &str) -> Config {
        load_with(
            &[("config.toml", TEAM), ("local/config.toml", local)],
            &[(".claude/skills/our-method/anb.toml", METHOD)],
        )
    }

    #[test]
    fn a_key_takes_the_value_of_the_last_file_that_sets_it() {
        let config = layered("[prompt]\nmax-records = 1\n");
        assert_eq!(
            config.close.records,
            CloseRecords::Archive,
            "set by the extended file alone"
        );
        assert_eq!(
            config.session_start.log_entries, 3,
            "set by the extended file alone"
        );
        assert!(!config.delivery.first_touch, "set by the team alone");
        assert_eq!(
            config.prompt.max_records, 1,
            "set by all three, the local file last"
        );
        assert!(!config.delivery.prompt, "set by none");
        assert!(problems(&config).is_empty());
    }

    #[test]
    fn the_team_file_overrides_the_extended_file() {
        assert_eq!(layered("").prompt.max_records, 4);
    }

    #[test]
    fn extended_files_apply_in_the_order_they_are_listed() {
        let repository = [
            ("a.toml", "[session-start]\nlog-entries = 2\n"),
            ("b.toml", "[session-start]\nlog-entries = 5\n"),
        ];
        let a_then_b = load_with(
            &[("config.toml", "extends = [\"a.toml\", \"b.toml\"]\n")],
            &repository,
        );
        let b_then_a = load_with(
            &[("config.toml", "extends = [\"b.toml\", \"a.toml\"]\n")],
            &repository,
        );
        assert_eq!(a_then_b.session_start.log_entries, 5);
        assert_eq!(b_then_a.session_start.log_entries, 2);
        assert_eq!(a_then_b.extends, strings(&["a.toml", "b.toml"]));
    }
}

mod the_local_file {
    use super::*;

    fn with_local(local: &str) -> Config {
        load_with(
            &[("config.toml", ONE_LINE), ("local/config.toml", local)],
            &[],
        )
    }

    #[test]
    fn sets_the_ten_keys_of_one_persons_sessions() {
        let config = with_local(
            r"
[delivery]
session-start = false
first-touch = false
prompt = true
deadline-ms = 1500

[session-start]
log-entries = 0
run-check = false

[prompt]
max-records = 1

[session]
forget-after-days = 40

[messages]
max-items = 5
max-nearest-names = 0
",
        );
        assert!(!config.delivery.session_start);
        assert!(!config.delivery.first_touch);
        assert!(config.delivery.prompt);
        assert_eq!(config.delivery.deadline_ms, 1500);
        assert_eq!(config.session_start.log_entries, 0);
        assert!(!config.session_start.run_check);
        assert_eq!(config.prompt.max_records, 1);
        assert_eq!(config.session.forget_after_days, 40);
        assert_eq!(config.messages.max_items, 5);
        assert_eq!(config.messages.max_nearest_names, 0);
        assert!(problems(&config).is_empty());
    }

    #[test]
    fn ignores_the_longest_slug_a_team_sets() {
        let config = with_local("[add]\nslug-max-bytes = 10\n");
        assert_eq!(config.add.slug_max_bytes, 64);
        assert_eq!(
            problems(&config),
            vec![(
                SettingsFile::Local,
                ConfigProblem::Ignored {
                    key: "add.slug-max-bytes".to_owned()
                }
            )]
        );
    }

    #[test]
    fn ignores_the_limit_of_the_rule_titles_a_team_sets() {
        let config = with_local("[session-start]\nrules-max-characters = 20000\n");
        assert_eq!(config.session_start.rules_max_characters, 10_000);
        assert_eq!(
            problems(&config),
            vec![(
                SettingsFile::Local,
                ConfigProblem::Ignored {
                    key: "session-start.rules-max-characters".to_owned()
                }
            )]
        );
    }

    #[test]
    fn reports_a_team_key_as_bad_config_and_ignores_it() {
        let config = with_local("[close]\nrecords = \"archive\"\n");
        assert_eq!(config.close.records, CloseRecords::Keep);
        assert_eq!(
            problems(&config),
            vec![(
                SettingsFile::Local,
                ConfigProblem::Ignored {
                    key: "close.records".to_owned()
                }
            )]
        );
    }

    #[test]
    fn cannot_declare_a_field() {
        let config = with_local("[fields.priority]\non = [\"task\"]\n");
        assert!(config.fields.is_empty());
        assert!(matches!(
            problems(&config)[..],
            [(SettingsFile::Local, ConfigProblem::Ignored { .. })]
        ));
    }
}

mod declared_fields {
    use super::*;

    #[test]
    fn a_field_with_on_and_values_is_declared_for_those_types() {
        let config = load(
            r#"
[fields.priority]
on = ["task"]
values = ["0", "1", "2", "3", "4"]

[fields.review-by]
on = ["rule", "decision"]
"#,
        );
        assert_eq!(
            config.fields.get("priority"),
            Some(&DeclaredField {
                on: strings(&["task"]),
                values: Some(strings(&["0", "1", "2", "3", "4"]))
            })
        );
        assert_eq!(
            config.fields.get("review-by"),
            Some(&DeclaredField {
                on: strings(&["rule", "decision"]),
                values: None
            })
        );
        assert!(problems(&config).is_empty());
    }

    #[test]
    fn a_skill_brings_its_fields_through_extends() {
        let config = load_with(
            &[(
                "config.toml",
                "format = 2\nextends = [\".claude/skills/our-method/anb.toml\"]\n",
            )],
            &[(
                ".claude/skills/our-method/anb.toml",
                "[fields.priority]\non = [\"task\"]\nvalues = [\"p0\", \"p1\"]\n",
            )],
        );
        assert_eq!(
            config.fields["priority"].values,
            Some(strings(&["p0", "p1"]))
        );
    }

    #[test]
    fn two_extended_files_that_declare_a_field_differently_are_reported_and_the_later_applies() {
        let config = load_with(
            &[("config.toml", "extends = [\"a.toml\", \"b.toml\"]\n")],
            &[
                ("a.toml", "[fields.priority]\non = [\"task\"]\n"),
                ("b.toml", "[fields.priority]\non = [\"task\", \"note\"]\n"),
            ],
        );
        assert_eq!(config.fields["priority"].on, strings(&["task", "note"]));
        assert_eq!(
            problems(&config),
            vec![(
                extended("b.toml"),
                ConfigProblem::Redeclared {
                    field: "priority".to_owned(),
                    first: "a.toml".to_owned()
                }
            )]
        );
    }

    #[test]
    fn the_team_redeclares_a_field_of_an_extended_file_without_a_report() {
        let config = load_with(
            &[(
                "config.toml",
                "extends = [\"a.toml\"]\n[fields.priority]\non = [\"task\", \"note\"]\n",
            )],
            &[("a.toml", "[fields.priority]\non = [\"task\"]\n")],
        );
        assert_eq!(config.fields["priority"].on, strings(&["task", "note"]));
        assert!(problems(&config).is_empty());
    }

    #[test]
    fn a_field_cannot_take_the_name_of_a_built_in_field() {
        let config = load("[fields.title]\non = [\"task\"]\n");
        assert!(config.fields.is_empty());
        assert!(
            matches!(&problems(&config)[..], [(SettingsFile::Team, ConfigProblem::BadValue { key, .. })] if key == "fields")
        );
    }

    #[test]
    fn a_field_without_on_is_not_declared() {
        let config = load("[fields.priority]\nvalues = [\"0\"]\n");
        assert!(config.fields.is_empty());
        assert!(
            matches!(&problems(&config)[..], [(SettingsFile::Team, ConfigProblem::BadValue { key, .. })] if key == "fields.priority")
        );
    }

    #[test]
    fn a_field_on_a_type_that_does_not_exist_is_not_declared() {
        let config = load("[fields.priority]\non = [\"question\"]\n");
        assert!(config.fields.is_empty());
        assert!(
            matches!(&problems(&config)[..], [(SettingsFile::Team, ConfigProblem::BadValue { key, .. })] if key == "fields.priority.on")
        );
    }
}

mod bad_config {
    use super::*;

    #[test]
    fn a_key_that_is_not_a_setting_is_reported() {
        let config = load("[delivery]\npromt = false\n");
        assert_eq!(
            problems(&config),
            vec![(
                SettingsFile::Team,
                ConfigProblem::NotASetting {
                    key: "delivery.promt".to_owned()
                }
            )]
        );
    }

    #[test]
    fn a_bad_value_is_reported_and_the_value_before_it_applies() {
        let config = load("[prompt]\nmax-records = \"three\"\n");
        assert_eq!(config.prompt.max_records, 3);
        assert!(
            matches!(&problems(&config)[..], [(SettingsFile::Team, ConfigProblem::BadValue { key, .. })] if key == "prompt.max-records")
        );
    }

    #[test]
    fn a_word_outside_its_choices_is_a_bad_value() {
        let config = load("[delivery]\nrules = \"all\"\n");
        assert_eq!(config.delivery.rules, RulesDelivery::List);
        assert_eq!(problems(&config).len(), 1);
    }

    #[test]
    fn an_error_code_cannot_be_allowed() {
        let config = load("[check]\nallow = [\"missing-link\", \"moved\"]\n");
        assert!(config.check.allow.is_empty());
        assert!(
            matches!(&problems(&config)[..], [(SettingsFile::Team, ConfigProblem::BadValue { key, .. })] if key == "check.allow")
        );
    }

    #[test]
    fn a_missing_extended_file_is_reported_and_skipped() {
        let config = load_with(
            &[("config.toml", "extends = [\"gone.toml\", \"b.toml\"]\n")],
            &[("b.toml", "[session-start]\nlog-entries = 5\n")],
        );
        assert_eq!(config.session_start.log_entries, 5);
        assert_eq!(
            problems(&config),
            vec![(extended("gone.toml"), ConfigProblem::Missing)]
        );
    }

    #[test]
    fn an_extended_file_outside_the_repository_is_not_read() {
        let config = load_with(
            &[(
                "config.toml",
                "extends = [\"../elsewhere.toml\", \"/etc/anb.toml\"]\n",
            )],
            &[
                ("../elsewhere.toml", "[session-start]\nlog-entries = 5\n"),
                ("/etc/anb.toml", "[session-start]\nlog-entries = 5\n"),
            ],
        );
        assert_eq!(config.session_start.log_entries, 1);
        assert!(config.extends.is_empty());
        assert_eq!(problems(&config).len(), 2);
    }

    #[test]
    fn an_extended_file_cannot_set_format_or_extends() {
        let config = load_with(
            &[("config.toml", "extends = [\"a.toml\"]\n")],
            &[
                ("a.toml", "format = 3\nextends = [\"b.toml\"]\n"),
                ("b.toml", "[session-start]\nlog-entries = 5\n"),
            ],
        );
        assert_eq!(config.format, 2);
        assert_eq!(config.session_start.log_entries, 1);
        assert_eq!(
            problems(&config),
            vec![
                (
                    extended("a.toml"),
                    ConfigProblem::Ignored {
                        key: "extends".to_owned()
                    }
                ),
                (
                    extended("a.toml"),
                    ConfigProblem::Ignored {
                        key: "format".to_owned()
                    }
                ),
            ]
        );
    }

    #[test]
    fn a_file_that_is_not_toml_is_reported_and_its_settings_are_the_defaults() {
        let config = load("format = 2\n[delivery\nprompt = true\n");
        assert!(!config.delivery.prompt);
        assert!(matches!(
            &problems(&config)[..],
            [(SettingsFile::Team, ConfigProblem::Malformed { line: 2 })]
        ));
    }
}

/// The settings of a team's file that sets `key`, a key of a group, to
/// `value` as TOML writes it.
fn set(key: &str, value: &str) -> Config {
    let (group, name) = key.split_once('.').expect("a key of a group");
    load(&format!("format = 2\n\n[{group}]\n{name} = {value}\n"))
}

fn not_a_setting(key: &str) -> Vec<(SettingsFile, ConfigProblem)> {
    vec![(
        SettingsFile::Team,
        ConfigProblem::NotASetting {
            key: key.to_owned(),
        },
    )]
}

/// A key that reads like a setting read under another name is reported as
/// any key that is not a setting, and the setting keeps its value.
mod a_renamed_setting {
    use super::*;

    #[test]
    fn session_start_rules_max_characters_replaces_limits_rules() {
        let config = set("session-start.rules-max-characters", "4000");
        assert_eq!(config.session_start.rules_max_characters, 4000);
        let config = set("limits.rules", "4000");
        assert_eq!(config.session_start.rules_max_characters, 10_000);
        assert_eq!(problems(&config), not_a_setting("limits.rules"));
    }

    #[test]
    fn prompt_max_records_replaces_limits_prompt() {
        assert_eq!(set("prompt.max-records", "1").prompt.max_records, 1);
        let config = set("limits.prompt", "1");
        assert_eq!(config.prompt.max_records, 3);
        assert_eq!(problems(&config), not_a_setting("limits.prompt"));
    }

    #[test]
    fn start_record_branch_replaces_task_branch() {
        assert!(!set("start.record-branch", "false").start.record_branch);
        let config = set("task.branch", "false");
        assert!(config.start.record_branch);
        assert_eq!(problems(&config), not_a_setting("task.branch"));
    }

    #[test]
    fn session_start_log_entries_replaces_task_log_entries() {
        let config = set("session-start.log-entries", "3");
        assert_eq!(config.session_start.log_entries, 3);
        let config = set("task.log-entries", "3");
        assert_eq!(config.session_start.log_entries, 1);
        assert_eq!(problems(&config), not_a_setting("task.log-entries"));
    }

    #[test]
    fn close_require_outcome_replaces_close_outcome() {
        assert!(!set("close.require-outcome", "false").close.require_outcome);
        let config = set("close.outcome", "false");
        assert!(config.close.require_outcome);
        assert_eq!(problems(&config), not_a_setting("close.outcome"));
    }

    #[test]
    fn session_start_run_check_replaces_check_at_session_start() {
        assert!(
            !set("session-start.run-check", "false")
                .session_start
                .run_check
        );
        let config = set("check.at-session-start", "false");
        assert!(config.session_start.run_check);
        assert_eq!(problems(&config), not_a_setting("check.at-session-start"));
    }
}

/// A number under its bound is reported as a bad value, and the value
/// before it stays in force.
fn under_its_bound(key: &str, value: i64, min: u32, applies: i64) {
    let config = set(key, &value.to_string());
    assert_eq!(
        problems(&config),
        vec![(
            SettingsFile::Team,
            ConfigProblem::BadValue {
                key: key.to_owned(),
                value: Value::Integer(value),
                form: Form::Count { min },
                applies: Some(Value::Integer(applies)),
            }
        )]
    );
}

mod the_hook_s_deadline {
    use super::*;

    #[test]
    fn is_the_milliseconds_a_file_sets() {
        assert_eq!(
            set("delivery.deadline-ms", "1500").delivery.deadline_ms,
            1500
        );
    }

    #[test]
    fn is_at_least_one_millisecond() {
        under_its_bound("delivery.deadline-ms", 0, 1, 1000);
        assert_eq!(set("delivery.deadline-ms", "0").delivery.deadline_ms, 1000);
    }
}

mod the_days_a_session_is_remembered {
    use super::*;

    #[test]
    fn are_the_days_a_file_sets() {
        let config = set("session.forget-after-days", "40");
        assert_eq!(config.session.forget_after_days, 40);
    }

    #[test]
    fn are_at_least_one() {
        under_its_bound("session.forget-after-days", 0, 1, 30);
    }
}

mod the_items_a_diagnostic_lists {
    use super::*;

    #[test]
    fn are_as_many_as_a_file_sets() {
        assert_eq!(set("messages.max-items", "5").messages.max_items, 5);
    }

    #[test]
    fn are_at_least_one() {
        under_its_bound("messages.max-items", 0, 1, 3);
    }
}

mod the_nearest_names_a_refusal_offers {
    use super::*;

    #[test]
    fn are_as_many_as_a_file_sets_none_included() {
        let config = set("messages.max-nearest-names", "0");
        assert_eq!(config.messages.max_nearest_names, 0);
        assert!(problems(&config).is_empty());
    }

    #[test]
    fn are_never_fewer_than_none() {
        under_its_bound("messages.max-nearest-names", -1, 0, 3);
    }
}

mod the_longest_slug {
    use super::*;

    #[test]
    fn is_the_bytes_a_file_sets() {
        assert_eq!(set("add.slug-max-bytes", "10").add.slug_max_bytes, 10);
    }

    #[test]
    fn is_at_least_one_byte() {
        under_its_bound("add.slug-max-bytes", 0, 1, 64);
    }
}

fn version(text: &str) -> Version {
    Version::parse(text).unwrap()
}

mod the_format {
    use super::*;

    #[test]
    fn a_notebook_of_this_format_can_be_written() {
        assert_eq!(load(ONE_LINE).ensure_writable(&version("0.11.4")), Ok(()));
    }

    #[test]
    fn a_newer_format_is_refused_for_writing() {
        assert_eq!(
            load("format = 3\n").ensure_writable(&version("0.11.4")),
            Err(Box::new(Message::NewerFormat { format: 3 }))
        );
    }
}

mod the_required_version {
    use super::*;

    const REQUIRED: &str = "format = 2\nmin-version = \"0.12.0\"\n";

    fn refusal(required: &str, running: &str) -> Message {
        Message::VersionTooOld {
            file: ".agent-notebook/config.toml".to_owned(),
            line: 2,
            required: version(required),
            version: version(running),
            command: None,
        }
    }

    #[test]
    fn is_read_with_the_line_that_sets_it() {
        assert_eq!(
            load(REQUIRED).min_version,
            Some(MinVersion {
                version: version("0.12.0"),
                line: 2,
            })
        );
        assert!(load(REQUIRED).problems.is_empty());
    }

    #[test]
    fn is_none_when_the_file_does_not_set_it() {
        assert_eq!(load(ONE_LINE).min_version, None);
    }

    #[test]
    fn may_name_a_pre_release() {
        let config = load("min-version = \"0.12.0-rc.1\"\n");
        assert_eq!(
            config.min_version.map(|required| required.version),
            Some(version("0.12.0-rc.1"))
        );
    }

    #[test]
    fn in_any_other_form_is_reported_and_requires_nothing() {
        let forms = [
            Value::String("0.12".to_owned()),
            Value::String(">=0.12.0".to_owned()),
            Value::String("v0.12.0".to_owned()),
            Value::String("0.12.0+build.7".to_owned()),
            Value::Integer(12),
        ];
        for value in forms {
            let written = match &value {
                Value::String(text) => format!("\"{text}\""),
                Value::Integer(number) => number.to_string(),
                _ => unreachable!(),
            };
            let config = load(&format!("format = 2\nmin-version = {written}\n"));
            assert_eq!(config.min_version, None, "{written}");
            assert_eq!(
                problems(&config),
                vec![(
                    SettingsFile::Team,
                    ConfigProblem::BadValue {
                        key: "min-version".to_owned(),
                        value,
                        form: Form::Version,
                        applies: None,
                    }
                )],
                "{written}"
            );
        }
    }

    #[test]
    fn set_in_the_local_file_is_ignored() {
        let config = load_with(
            &[
                ("config.toml", ONE_LINE),
                ("local/config.toml", "min-version = \"0.12.0\"\n"),
            ],
            &[],
        );
        assert_eq!(config.min_version, None);
        assert_eq!(
            problems(&config),
            vec![(
                SettingsFile::Local,
                ConfigProblem::Ignored {
                    key: "min-version".to_owned()
                }
            )]
        );
    }

    #[test]
    fn set_in_an_extended_file_is_ignored() {
        let config = load_with(
            &[("config.toml", "extends = [\"a.toml\"]\n")],
            &[("a.toml", "min-version = \"0.12.0\"\n")],
        );
        assert_eq!(config.min_version, None);
        assert_eq!(
            problems(&config),
            vec![(
                extended("a.toml"),
                ConfigProblem::Ignored {
                    key: "min-version".to_owned()
                }
            )]
        );
    }

    #[test]
    fn refuses_writing_to_an_older_anb_at_the_line_that_sets_it() {
        assert_eq!(
            load(REQUIRED).ensure_writable(&version("0.11.4")),
            Err(Box::new(refusal("0.12.0", "0.11.4")))
        );
    }

    #[test]
    fn refuses_a_pre_release_of_the_required_version() {
        assert_eq!(
            load(REQUIRED).ensure_writable(&version("0.12.0-rc.1")),
            Err(Box::new(refusal("0.12.0", "0.12.0-rc.1")))
        );
    }

    #[test]
    fn lets_the_required_version_and_every_newer_one_write() {
        for running in ["0.12.0", "0.12.1", "1.0.0"] {
            assert_eq!(
                load(REQUIRED).ensure_writable(&version(running)),
                Ok(()),
                "{running}"
            );
        }
    }

    #[test]
    fn is_the_refusal_of_a_notebook_of_a_newer_format_as_well() {
        assert_eq!(
            load("format = 3\nmin-version = \"0.12.0\"\n").ensure_writable(&version("0.11.4")),
            Err(Box::new(refusal("0.12.0", "0.11.4")))
        );
    }
}

mod claude_s_configuration_directory {
    use super::*;

    #[test]
    fn is_read_from_the_global_notebook_s_file() {
        for written in ["~/.claude-team", "/opt/claude"] {
            let config = load_global(&[(
                "config.toml",
                &format!("format = 2\nclaude-config-dir = \"{written}\"\n"),
            )]);
            assert_eq!(config.claude_config_dir.as_deref(), Some(written));
            assert!(config.problems.is_empty(), "{:?}", config.problems);
        }
    }

    #[test]
    fn is_none_when_the_global_notebook_s_file_does_not_set_it() {
        assert_eq!(
            load_global(&[("config.toml", ONE_LINE)]).claude_config_dir,
            None
        );
    }

    #[test]
    fn in_any_form_but_an_absolute_path_or_one_from_the_home_directory_is_reported() {
        for written in ["claude-team", "./claude-team", "~claude", ""] {
            let config = load_global(&[(
                "config.toml",
                &format!("claude-config-dir = \"{written}\"\n"),
            )]);
            assert_eq!(config.claude_config_dir, None, "{written}");
            assert_eq!(
                problems(&config),
                vec![(
                    SettingsFile::Team,
                    ConfigProblem::BadValue {
                        key: "claude-config-dir".to_owned(),
                        value: Value::String(written.to_owned()),
                        form: Form::Directory,
                        applies: None,
                    }
                )],
                "{written}"
            );
        }
    }

    #[test]
    fn set_in_a_project_s_file_is_ignored() {
        let config = load("format = 2\nclaude-config-dir = \"~/.claude-team\"\n");
        assert_eq!(config.claude_config_dir, None);
        assert_eq!(
            problems(&config),
            vec![(
                SettingsFile::Team,
                ConfigProblem::GlobalOnly {
                    key: "claude-config-dir".to_owned()
                }
            )]
        );
    }

    #[test]
    fn set_in_the_global_notebook_s_local_file_is_ignored() {
        let config = load_global(&[
            ("config.toml", ONE_LINE),
            (
                "local/config.toml",
                "claude-config-dir = \"~/.claude-team\"\n",
            ),
        ]);
        assert_eq!(config.claude_config_dir, None);
        assert_eq!(
            problems(&config),
            vec![(
                SettingsFile::Local,
                ConfigProblem::GlobalOnly {
                    key: "claude-config-dir".to_owned()
                }
            )]
        );
    }

    #[test]
    fn set_in_an_extended_file_is_ignored() {
        let config = load_with(
            &[("config.toml", "extends = [\"a.toml\"]\n")],
            &[("a.toml", "claude-config-dir = \"~/.claude-team\"\n")],
        );
        assert_eq!(config.claude_config_dir, None);
        assert_eq!(
            problems(&config),
            vec![(
                extended("a.toml"),
                ConfigProblem::GlobalOnly {
                    key: "claude-config-dir".to_owned()
                }
            )]
        );
    }
}
