//! A message as a program reads it: the code and the typed fields, never
//! an English sentence.

use anb_core::binding::BadBinding;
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
        values: Vec::new(),
        settings: None,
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
fn a_bad_binding_serializes_its_problem_beside_its_place() {
    let message = Message::BadBinding {
        record: Name::parse("note.parcel-scale").unwrap(),
        at: Span {
            file: ".agent-notebook/notes/note.parcel-scale.md".to_owned(),
            line: 6,
            column: 5,
            length: 13,
        },
        problem: BadBinding::TrailingSlash {
            pattern: "src/shipping/**".to_owned(),
        },
    };
    assert_eq!(
        serde_json::to_value(&message).unwrap(),
        json!({
            "code": "bad-binding",
            "level": "error",
            "record": "note.parcel-scale",
            "file": ".agent-notebook/notes/note.parcel-scale.md",
            "line": 6,
            "column": 5,
            "length": 13,
            "problem": "trailing-slash",
            "pattern": "src/shipping/**",
        })
    );
}

#[test]
fn a_settings_problem_serializes_to_its_code_its_file_and_its_problem() {
    let message = Message::BadConfig {
        file: SettingsFile::Team,
        directory: ".agent-notebook".to_owned(),
        problem: Box::new(ConfigProblem::NotASetting {
            key: "prompt.max-record".to_owned(),
        }),
    };
    assert_eq!(
        serde_json::to_value(&message).unwrap(),
        json!({
            "code": "bad-config",
            "level": "warning",
            "file": "team",
            "directory": ".agent-notebook",
            "problem": "not-a-setting",
            "key": "prompt.max-record",
        })
    );
}

/// The sample of a moved binding as a program reads it.
#[test]
fn a_renamed_file_serializes_to_the_paths_and_the_commit_of_the_rename() {
    let message = Message::Moved {
        record: Name::parse("decision.price-change-leaves-placed-orders").unwrap(),
        record_type: anb_core::record::Type::Rule,
        at: Span {
            file: ".agent-notebook/rules/decision.price-change-leaves-placed-orders.md".to_owned(),
            line: 7,
            column: 5,
            length: 33,
        },
        from: "src/catalog/price-list.service.ts".to_owned(),
        places: vec![anb_core::message::Location {
            path: "src/pricing/price-catalog.service.ts".to_owned(),
            lines: None,
        }],
        more: 0,
        renamed: Some(anb_core::message::Renamed {
            to: "src/pricing/price-catalog.service.ts".to_owned(),
            commit: anb_core::history::Commit {
                id: "5b1f3c8a2".to_owned(),
                author: "Alice Baker".to_owned(),
                date: "2026-10-26".to_owned(),
                subject: "move prices into pricing".to_owned(),
            },
            similarity: 64,
        }),
    };
    assert_eq!(
        serde_json::to_value(&message).unwrap(),
        json!({"code":"moved","level":"error","record":"decision.price-change-leaves-placed-orders","file":".agent-notebook/rules/decision.price-change-leaves-placed-orders.md","line":7,"column":5,"from":"src/catalog/price-list.service.ts","to":["src/pricing/price-catalog.service.ts"],"by":{"commit":"5b1f3c8a2","author":"Alice Baker","date":"2026-10-26"},"similarity":64})
    );
}
