//! Reading an item of a record's `paths` as a binding.

use anb_core::binding::{BadBinding, Binding, BindingError, Item, Lines};

fn string(text: &str) -> Item {
    Item::String(text.to_owned())
}

fn mapping(entries: &[(&str, &str)]) -> Item {
    Item::Mapping(
        entries
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect(),
    )
}

fn lines(first: usize, last: usize) -> Lines {
    Lines::new(first, last).unwrap()
}

#[test]
fn a_bare_path_is_a_pattern_that_matches_its_file() {
    let Ok(Binding::Pattern(pattern)) = Binding::parse(&string("crates/anb/src/git.rs")) else {
        panic!("a bare path is a pattern");
    };
    assert!(pattern.matches("crates/anb/src/git.rs"));
}

#[test]
fn a_mapping_of_a_path_with_lines_and_a_checksum_binds_those_lines() {
    let item = mapping(&[
        ("path", "crates/anb/src/git.rs#L29-L35"),
        ("checksum", "0e574e0c0e6a14d3"),
    ]);
    let Ok(Binding::Lines {
        path,
        lines: bound,
        checksum,
    }) = Binding::parse(&item)
    else {
        panic!("a mapping with lines and a checksum binds lines");
    };
    assert_eq!(path, "crates/anb/src/git.rs");
    assert_eq!(bound, lines(29, 35));
    assert_eq!(checksum.to_string(), "0e574e0c0e6a14d3");
}

#[test]
fn a_fragment_with_one_line_binds_that_line() {
    let item = mapping(&[("path", "src/main.rs#L7"), ("checksum", "0e574e0c0e6a14d3")]);
    let Ok(Binding::Lines { lines: bound, .. }) = Binding::parse(&item) else {
        panic!("a single line is a range");
    };
    assert_eq!(bound, lines(7, 7));
}

#[test]
fn a_bound_item_reads_back_as_the_same_binding() {
    for item in [
        string("web/**/*.{ts,tsx}"),
        mapping(&[("path", "src/main.rs#L7"), ("checksum", "0e574e0c0e6a14d3")]),
        mapping(&[
            ("path", "crates/anb/src/git.rs#L29-L35"),
            ("checksum", "0e574e0c0e6a14d3"),
        ]),
    ] {
        let binding = Binding::parse(&item).unwrap();
        assert_eq!(binding.item(), item);
    }
}

#[test]
fn lines_written_without_a_checksum_lack_their_checksum() {
    let expected = BindingError::NoChecksum {
        path: "crates/anb/src/git.rs".to_owned(),
        lines: lines(29, 35),
    };
    assert_eq!(
        Binding::parse(&string("crates/anb/src/git.rs#L29-L35")),
        Err(expected.clone())
    );
    assert_eq!(
        Binding::parse(&mapping(&[("path", "crates/anb/src/git.rs#L29-L35")])),
        Err(expected)
    );
}

#[test]
fn a_pattern_that_ends_in_a_slash_is_rewritten_as_a_directory_glob() {
    assert_eq!(
        Binding::parse(&string("src/shipping/")),
        Err(BindingError::Bad(BadBinding::TrailingSlash {
            pattern: "src/shipping/**".to_owned()
        }))
    );
}

#[test]
fn a_url_is_not_a_binding() {
    let url = "https://github.com/rust-lang/cargo/blob/master/src/cargo/lib.rs#L10-L20";
    assert_eq!(
        Binding::parse(&string(url)),
        Err(BindingError::Bad(BadBinding::Url))
    );
    assert_eq!(
        Binding::parse(&mapping(&[("path", url), ("checksum", "0e574e0c0e6a14d3")])),
        Err(BindingError::Bad(BadBinding::Url))
    );
}

#[test]
fn items_with_neither_form_are_not_bindings() {
    for item in [
        string("crates/anb/src/git.rs 0e574e0c0e6a14d3"),
        string(""),
        string("crates/anb/src/git.rs#L35-L29"),
        mapping(&[
            ("path", "crates/anb/src/git.rs"),
            ("checksum", "0e574e0c0e6a14d3"),
        ]),
        mapping(&[
            ("path", "crates/anb/src/git.rs#L29-L35"),
            ("checksum", "0e574e0c0e6a14d3"),
            ("note", "the deadline"),
        ]),
        mapping(&[
            ("path", "crates/anb/src/git.rs#L29-L35"),
            ("checksum", "0E574E0C0E6A14D3"),
        ]),
        mapping(&[("checksum", "0e574e0c0e6a14d3")]),
    ] {
        assert_eq!(
            Binding::parse(&item),
            Err(BindingError::Bad(BadBinding::NotABinding)),
            "{item:?}"
        );
    }
}
