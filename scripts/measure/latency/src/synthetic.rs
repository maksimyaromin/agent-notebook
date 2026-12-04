//! A repository with a notebook of any size, in the proportions of a real one.

use anb_core::binding::{Binding, Item, Lines, checksum};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How many records of each kind the working set and the archive of the
/// notebook the proportions come from hold.
const MIX: [(&str, usize, usize); 4] = [
    ("task", 64, 220),
    ("decision", 17, 66),
    ("note", 25, 15),
    ("rule", 19, 7),
];

const MIX_TOTAL: usize = 433;

/// A code file for every ten records, and at least this many.
const MINIMUM_FILES: usize = 10;

const LINES_PER_FILE: usize = 120;

/// Commits that append a line to three files each, after the first one.
const LATER_COMMITS: usize = 30;

const DIRECTORY: &str = ".agent-notebook";

const WORDS: [&str; 40] = [
    "queue", "retry", "export", "session", "token", "cache", "model", "limit", "budget", "schema",
    "record", "stream", "worker", "config", "policy", "report", "prompt", "plugin", "vector",
    "bucket", "gateway", "handler", "context", "pointer", "channel", "service", "adapter",
    "lookup", "digest", "window", "signal", "ledger", "render", "parser", "router", "tenant",
    "metric", "format", "upload", "fanout",
];

/// A deterministic sequence, so two runs build the same repository.
struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap_or(0) % bound
    }

    fn word(&mut self) -> &'static str {
        WORDS[self.below(WORDS.len())]
    }

    fn sentence(&mut self) -> String {
        let words: Vec<&str> = (0..8 + self.below(7)).map(|_| self.word()).collect();
        format!("The {} stays behind the {}.", words.join(" "), self.word())
    }
}

/// A git repository at `root` with `records` records in a notebook and a
/// code tree a tenth as many files large, with the history a team leaves:
/// one commit of everything, thirty that touch the code, and one that
/// deletes a file.
pub fn generate(root: &Path, records: usize) -> io::Result<()> {
    let files = records.div_ceil(10).max(MINIMUM_FILES);
    fs::create_dir_all(root.join("src"))?;
    for index in 0..files {
        fs::write(code_path(root, index), code(index))?;
    }
    fs::write(root.join("src/retired.ts"), code(0))?;
    let notebook = root.join(DIRECTORY);
    fs::create_dir_all(&notebook)?;
    fs::write(notebook.join("config.toml"), "format = 2\n")?;
    write_records(&notebook, records, files)?;
    git(root, &["init", "--quiet"])?;
    git(root, &["add", "--all"])?;
    git(root, &["commit", "--quiet", "--message", "Start"])?;
    for commit in 0..LATER_COMMITS {
        for offset in 0..3 {
            let path = code_path(root, (commit * 3 + offset) % files);
            let mut text = fs::read_to_string(&path)?;
            writeln!(text, "// revision {commit}").map_err(io::Error::other)?;
            fs::write(path, text)?;
        }
        git(root, &["commit", "--quiet", "--all", "--message", "Change"])?;
    }
    git(root, &["rm", "--quiet", "src/retired.ts"])?;
    git(root, &["commit", "--quiet", "--message", "Remove"])
}

fn code_path(root: &Path, index: usize) -> std::path::PathBuf {
    root.join(format!("src/module-{index:04}.ts"))
}

fn code(index: usize) -> String {
    let mut random = Random(index as u64 + 1);
    let mut text = String::new();
    for line in 1..=LINES_PER_FILE {
        let (name, word) = (random.word(), random.word());
        let _ = writeln!(
            text,
            "export const {name}{line} = compute({index}, {line}, \"{word}\");"
        );
    }
    text
}

fn git(root: &Path, args: &[&str]) -> io::Result<()> {
    let status = Command::new("git")
        .current_dir(root)
        .args([
            "-c",
            "user.name=Measure",
            "-c",
            "user.email=measure@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "git {}: {status}",
            args.join(" ")
        )))
    }
}

fn write_records(notebook: &Path, records: usize, files: usize) -> io::Result<()> {
    let mut random = Random(7);
    let mut bound = 0;
    let mut written = 0;
    for (kind, live, archived) in counts(records) {
        for index in 0..live + archived {
            let place = if index < live { "" } else { "archive/" };
            let binding = if index < live && kind != "task" {
                bound += 1;
                binding(kind, bound, files)
            } else {
                String::new()
            };
            written += 1;
            let title = title(kind, written, &mut random);
            let name = format!("{kind}.{}", title.to_lowercase().replace(' ', "-"));
            let directory = notebook.join(format!("{place}{kind}s"));
            fs::create_dir_all(&directory)?;
            let body: String = (0..14).map(|_| random.sentence() + " ").collect();
            let text = format!(
                "---\ntitle: {title}\nauthor: Synthetic Author\ncreated: 2026-11-{:02}\n{binding}---\n\n{body}\n",
                1 + written % 28
            );
            fs::write(directory.join(format!("{name}.md")), text)?;
        }
    }
    Ok(())
}

/// The records of each kind in the working set and in the archive: the
/// proportions of `MIX`, and the records they leave out of a rounding in the
/// archive of tasks, the largest.
fn counts(records: usize) -> [(&'static str, usize, usize); 4] {
    let mut counts = MIX.map(|(kind, live, archived)| {
        (
            kind,
            records * live / MIX_TOTAL,
            records * archived / MIX_TOTAL,
        )
    });
    let placed: usize = counts
        .iter()
        .map(|(_, live, archived)| live + archived)
        .sum();
    counts[0].2 += records - placed;
    counts
}

fn title(kind: &str, number: usize, random: &mut Random) -> String {
    let words = if kind == "rule" { 4 } else { 3 };
    let words: Vec<&str> = (0..words).map(|_| random.word()).collect();
    format!("{} {number:05}", words.join(" "))
}

/// The `paths` of a record that is bound: a range of lines of one file, a
/// file for a rule, which a range may not bind, and none for two rules in
/// five, which the session lists.
fn binding(kind: &str, number: usize, files: usize) -> String {
    let path = format!("src/module-{:04}.ts", number * 7 % files);
    if kind == "rule" {
        return if number % 5 < 3 {
            format!("paths:\n  - {path}\n")
        } else {
            String::new()
        };
    }
    let first = 10 + number % 60;
    let lines = Lines::new(first, first + 4 + number % 12).expect("a range of lines");
    let checksum = checksum(code(number * 7 % files).as_bytes(), lines).expect("a checksum");
    let Item::Mapping(entries) = (Binding::Lines {
        path,
        lines,
        checksum,
    })
    .item() else {
        unreachable!("a range of lines is a mapping")
    };
    let mut text = String::from("paths:\n");
    for (position, (key, value)) in entries.iter().enumerate() {
        let lead = if position == 0 { "  - " } else { "    " };
        let _ = writeln!(text, "{lead}{key}: {value}");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support;
    use std::fs;

    fn count(root: &Path, directory: &str) -> usize {
        fs::read_dir(root.join(".agent-notebook").join(directory)).map_or(0, Iterator::count)
    }

    #[test]
    fn a_notebook_of_the_size_of_the_real_one_has_its_proportions() {
        let root = tempfile::tempdir().unwrap();
        generate(root.path(), 433).unwrap();
        assert_eq!(count(root.path(), "tasks"), 64);
        assert_eq!(count(root.path(), "archive/tasks"), 220);
        assert_eq!(count(root.path(), "decisions"), 17);
        assert_eq!(count(root.path(), "archive/decisions"), 66);
        assert_eq!(count(root.path(), "notes"), 25);
        assert_eq!(count(root.path(), "archive/notes"), 15);
        assert_eq!(count(root.path(), "rules"), 19);
        assert_eq!(count(root.path(), "archive/rules"), 7);
    }

    #[test]
    fn ten_times_the_records_are_ten_times_each_kind() {
        let root = tempfile::tempdir().unwrap();
        generate(root.path(), 4330).unwrap();
        assert_eq!(count(root.path(), "tasks"), 640);
        assert_eq!(count(root.path(), "archive/notes"), 150);
    }

    #[test]
    fn a_count_that_does_not_divide_evenly_still_gives_every_record() {
        let root = tempfile::tempdir().unwrap();
        generate(root.path(), 100).unwrap();
        let total: usize = ["tasks", "decisions", "notes", "rules"]
            .iter()
            .map(|kind| count(root.path(), kind) + count(root.path(), &format!("archive/{kind}")))
            .sum();
        assert_eq!(total, 100);
    }

    #[test]
    fn the_records_a_rounding_leaves_out_go_to_the_archive_of_tasks() {
        let root = tempfile::tempdir().unwrap();
        generate(root.path(), 100).unwrap();
        assert_eq!(count(root.path(), "archive/tasks"), 55);
    }

    #[test]
    fn the_notebook_passes_the_check() {
        let root = tempfile::tempdir().unwrap();
        generate(root.path(), 433).unwrap();
        assert_eq!(support::errors(root.path()), vec![]);
    }
}
