//! The record's promises as properties: a record prints back to the text
//! it was read from, and a value it writes reads back the same, in anb and
//! in a YAML reader.

use anb_core::binding::Item;
use anb_core::record::{Name, Record};
use proptest::prelude::*;
use std::fmt::Write as _;
use yaml_rust2::{Yaml, YamlLoader};

#[derive(Debug, Clone)]
struct Generated {
    text: String,
    title: String,
    tags: Vec<String>,
    paths: Vec<Item>,
    body: String,
}

/// A value as the test writes it: bare when it is letters, digits and
/// inner spaces, otherwise as a JSON string, which YAML reads as a
/// double-quoted scalar.
fn written(value: &str) -> String {
    let bare = !value.is_empty()
        && value.trim() == value
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == ' ');
    if bare {
        value.to_owned()
    } else {
        serde_json::to_string(value).unwrap()
    }
}

fn one_line() -> impl Strategy<Value = String> {
    prop_oneof![
        "[A-Za-z0-9][A-Za-z0-9 ]{0,30}[A-Za-z0-9]",
        "[^\\n\\r]{1,40}"
    ]
    .prop_filter("a value with text", |value: &String| {
        !value.trim().is_empty()
    })
}

fn slug() -> impl Strategy<Value = String> {
    "[a-z0-9][a-z0-9-]{0,12}"
}

fn item() -> impl Strategy<Value = Item> {
    prop_oneof![
        "[a-z][a-z0-9/._*-]{0,30}".prop_map(Item::String),
        ("[a-z][a-z0-9/._-]{0,30}", 1..500u32, "[0-9a-f]{16}").prop_map(
            |(path, first, checksum)| {
                Item::Mapping(vec![
                    ("path".to_owned(), format!("{path}#L{first}-L{}", first + 6)),
                    ("checksum".to_owned(), checksum),
                ])
            }
        ),
    ]
}

fn generated_record() -> impl Strategy<Value = Generated> {
    (
        one_line(),
        one_line(),
        (2000..2100u32, 1..=12u32, 1..=28u32),
        prop::collection::vec(slug(), 0..4),
        prop::collection::vec(item(), 0..4),
        prop::option::of(("x[a-z0-9-]{0,8}", one_line())),
        "(\\PC|\\n){0,200}",
    )
        .prop_map(
            |(title, author, (year, month, day), tags, paths, declared, body)| {
                let mut text = format!(
                    "---\ntitle: {}\nauthor: {}\ncreated: {year}-{month:02}-{day:02}\n",
                    written(&title),
                    written(&author)
                );
                if !tags.is_empty() {
                    let _ = writeln!(text, "tags: {}", tags.join(", "));
                }
                if let Some((key, value)) = &declared {
                    let _ = writeln!(text, "{key}: {}", written(value));
                }
                if !paths.is_empty() {
                    text.push_str("paths:\n");
                    for path in &paths {
                        let _ = match path {
                            Item::String(pattern) => writeln!(text, "  - {}", written(pattern)),
                            Item::Mapping(pairs) => writeln!(
                                text,
                                "  - path: {}\n    checksum: {}",
                                written(&pairs[0].1),
                                pairs[1].1
                            ),
                        };
                    }
                }
                text.push_str("---\n");
                text.push_str(&body);
                Generated {
                    text,
                    title,
                    tags,
                    paths,
                    body,
                }
            },
        )
}

fn frontmatter_as_yaml(text: &str) -> Yaml {
    let frontmatter = text
        .strip_prefix("---\n")
        .unwrap()
        .split_once("\n---\n")
        .unwrap()
        .0;
    YamlLoader::load_from_str(frontmatter)
        .expect("the frontmatter is YAML")
        .remove(0)
}

fn name() -> Name {
    Name::parse("note.generated").unwrap()
}

proptest! {
    #[test]
    fn a_record_prints_back_to_the_text_it_was_read_from(generated in generated_record()) {
        let record = Record::parse(name(), &generated.text).expect("a generated record parses");
        prop_assert_eq!(record.print(), generated.text);
        prop_assert_eq!(record.title(), generated.title.as_str());
        prop_assert_eq!(record.tags(), generated.tags.iter().map(String::as_str).collect::<Vec<_>>());
        let paths: Vec<Item> = record.paths().iter().map(|(item, _)| item.clone()).collect();
        prop_assert_eq!(paths, generated.paths);
        prop_assert_eq!(record.body(), generated.body.as_str());
    }

    #[test]
    fn a_title_that_is_set_reads_back_the_same_in_anb_and_in_yaml(
        generated in generated_record(),
        title in one_line(),
    ) {
        let mut record = Record::parse(name(), &generated.text).unwrap();
        record.set("title", &title).expect("a one-line title is accepted");
        let printed = record.print();
        let reread = Record::parse(name(), &printed).unwrap();
        prop_assert_eq!(reread.title(), title.as_str());
        let yaml = frontmatter_as_yaml(&printed);
        prop_assert_eq!(yaml["title"].as_str(), Some(title.as_str()));
        let others = |text: &str| -> Vec<String> {
            text.lines().filter(|line| !line.starts_with("title: ")).map(str::to_owned).collect()
        };
        prop_assert_eq!(others(&printed), others(&generated.text));
    }

    #[test]
    fn items_that_are_set_read_back_the_same_in_anb_and_in_yaml(
        generated in generated_record(),
        items in prop::collection::vec(item(), 1..4),
    ) {
        let mut record = Record::parse(name(), &generated.text).unwrap();
        record.set_items("paths", &items).expect("the items are accepted");
        let printed = record.print();
        let read: Vec<Item> = Record::parse(name(), &printed).unwrap().paths().iter().map(|(item, _)| item.clone()).collect();
        prop_assert_eq!(&read, &items);
        let yaml = frontmatter_as_yaml(&printed);
        for (index, item) in items.iter().enumerate() {
            match item {
                Item::String(pattern) => prop_assert_eq!(yaml["paths"][index].as_str(), Some(pattern.as_str())),
                Item::Mapping(pairs) => prop_assert_eq!(yaml["paths"][index]["path"].as_str(), Some(pairs[0].1.as_str())),
            }
        }
    }

    #[test]
    fn any_text_either_parses_and_prints_back_or_gives_messages(text in "(---\\n)?((\\PC|\\n|\\r){0,80}\\n){0,8}(---\\n)?(\\PC|\\n){0,40}") {
        if let Ok(record) = Record::parse(name(), &text) {
            prop_assert_eq!(record.print(), text);
        }
    }
}
