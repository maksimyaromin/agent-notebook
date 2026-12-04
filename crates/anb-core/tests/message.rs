//! A message as a program reads it: the code and the typed fields, never
//! an English sentence.

use anb_core::config::{ConfigProblem, SettingsFile};
use anb_core::message::{Form, Message, Span};
use anb_core::record::Name;
use serde_json::json;

#[test]
fn a_diagnostic_serializes_to_its_code_its_place_and_its_fields() {
    let message = Message::BadValue {
        record: Name::parse("note.guest-checkout-option").unwrap(),
        at: Span {
            file: ".agent-notebook/notes/note.guest-checkout-option.md".to_owned(),
            line: 4,
            column: 10,
            length: 10,
        },
        field: "created".to_owned(),
        value: "03.11.2026".to_owned(),
        form: Form::Date,
    };
    assert_eq!(
        serde_json::to_value(&message).unwrap(),
        json!({
            "code": "bad-value",
            "level": "error",
            "record": "note.guest-checkout-option",
            "file": ".agent-notebook/notes/note.guest-checkout-option.md",
            "line": 4,
            "column": 10,
            "length": 10,
            "field": "created",
            "value": "03.11.2026",
            "form": "date",
        })
    );
}

#[test]
fn a_settings_problem_serializes_to_its_code_its_file_and_its_problem() {
    let message = Message::BadConfig {
        file: SettingsFile::Team,
        problem: Box::new(ConfigProblem::NotASetting {
            key: "limits.rulez".to_owned(),
        }),
    };
    assert_eq!(
        serde_json::to_value(&message).unwrap(),
        json!({
            "code": "bad-config",
            "level": "warning",
            "file": "team",
            "problem": "not-a-setting",
            "key": "limits.rulez",
        })
    );
}
