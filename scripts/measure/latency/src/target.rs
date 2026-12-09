//! A repository with a notebook in it, as the measurements use it: what to
//! ask of it, and a copy of it that fails the check.

use anb::fs_storage::FsStorage;
use anb_core::binding::{Binding, Lines, Pattern};
use anb_core::notebook::Notebook;
use anb_core::record::Type;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

const DIRECTORY: &str = ".agent-notebook";

#[derive(Debug)]
pub struct Probe {
    /// A file a record binds, or else the first file git lists: the file
    /// for the first-touch text.
    pub bound: String,
    /// Every file a record binds by lines, or else `bound`: the paths the
    /// check asks git about when every binding fails.
    pub bound_files: Vec<String>,
    /// A title, for the prompt text.
    pub title: String,
    /// A file that git once had and no longer has: the costly case of the
    /// history of a path.
    pub deleted: String,
    /// A commit some way back in the history of the repository: the one a
    /// record cites when it asks what changed since.
    pub since: String,
    /// Every record of the notebook, the archive included.
    pub records: usize,
}

impl Probe {
    pub fn read(root: &Path) -> Result<Self, String> {
        let notebook = load(root)?;
        let bound = bound_file(root, &notebook)?;
        let mut bound_files: Vec<String> = ranges(&notebook).into_keys().collect();
        if bound_files.is_empty() {
            bound_files.push(bound.clone());
        }
        let title = notebook
            .records()
            .iter()
            .find(|file| !file.place.is_archive() && file.record_type != Type::Task)
            .map(|file| file.record.title().to_owned())
            .ok_or("the notebook has no record but tasks")?;
        let deleted = git(
            root,
            &["log", "--diff-filter=D", "--name-only", "--format=", "-1"],
        )?
        .lines()
        .next()
        .map_or_else(|| bound.clone(), str::to_owned);
        let since = git(root, &["rev-list", "--max-count=1", "--skip=10", "HEAD"])?;
        let since = if since.trim().is_empty() {
            git(root, &["rev-list", "--max-parents=0", "HEAD"])?
        } else {
            since
        };
        Ok(Self {
            bound,
            bound_files,
            title,
            deleted,
            since: since.lines().next().unwrap_or_default().to_owned(),
            records: notebook.records().len(),
        })
    }
}

/// A file with a range of lines bound, else one that a pattern of a record
/// matches, else the first file git lists.
fn bound_file(root: &Path, notebook: &Notebook) -> Result<String, String> {
    if let Some(path) = ranges(notebook).into_keys().next() {
        return Ok(path);
    }
    let listed = git(root, &["ls-files"])?;
    let mut files = listed.lines();
    let patterns: Vec<Pattern> = notebook
        .records()
        .iter()
        .filter(|file| !file.place.is_archive())
        .flat_map(|file| file.record.paths())
        .filter_map(|(item, _)| match Binding::parse(item) {
            Ok(Binding::Pattern(pattern)) => Some(pattern),
            _ => None,
        })
        .collect();
    let first = files.clone().next();
    files
        .find(|file| patterns.iter().any(|pattern| pattern.matches(file)))
        .or(first)
        .map(str::to_owned)
        .ok_or_else(|| "the repository has no file".to_owned())
}

fn load(root: &Path) -> Result<Notebook, String> {
    Notebook::load(&FsStorage::new(root.join(DIRECTORY)), DIRECTORY)
        .map_err(|error| format!("{}: {error:?}", root.display()))
}

fn ranges(notebook: &Notebook) -> BTreeMap<String, Lines> {
    let mut ranges = BTreeMap::new();
    for file in notebook
        .records()
        .iter()
        .filter(|file| !file.place.is_archive())
    {
        for (item, _) in file.record.paths() {
            if let Ok(Binding::Lines { path, lines, .. }) = Binding::parse(item) {
                ranges.entry(path).or_insert(lines);
            }
        }
    }
    ranges
}

/// A copy of the repository at `from` at `to`, which must not exist; its
/// parent directories are made.
pub fn copy(from: &Path, to: &Path) -> Result<(), String> {
    if to.exists() {
        return Err(format!("{} exists", to.display()));
    }
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let status = Command::new("cp")
        .arg("-R")
        .arg(from)
        .arg(to)
        .status()
        .map_err(|error| error.to_string())?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("cp {}: {status}", from.display()))
}

/// Fails the check of the repository at `root`: half of the bound ranges of
/// lines by inserting a line above them, which only moves them, and half by
/// changing their first line; and always with a record whose frontmatter
/// cannot be read, so that a notebook with no bindings fails too. Returns
/// the number of files of bound code changed.
pub fn break_bindings(root: &Path) -> Result<usize, String> {
    let ranges = ranges(&load(root)?);
    for (position, (path, lines)) in ranges.iter().enumerate() {
        let file = root.join(path);
        let text = std::fs::read_to_string(&file).map_err(|error| format!("{path}: {error}"))?;
        let changed = if position % 2 == 0 {
            format!("// inserted\n{text}")
        } else {
            text.split_inclusive('\n')
                .enumerate()
                .map(|(index, line)| {
                    if index + 1 == lines.first() {
                        "// edited\n"
                    } else {
                        line
                    }
                })
                .collect()
        };
        std::fs::write(&file, changed).map_err(|error| format!("{path}: {error}"))?;
    }
    let notebook = root.join(DIRECTORY).join("notes");
    std::fs::create_dir_all(&notebook).map_err(|error| error.to_string())?;
    std::fs::write(notebook.join("note.unreadable.md"), "no frontmatter\n")
        .map_err(|error| error.to_string())?;
    Ok(ranges.len())
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!("git {}: {}", args.join(" "), output.status));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{support, synthetic};

    #[test]
    fn the_probe_names_a_bound_file_a_title_and_a_file_git_deleted() {
        let root = tempfile::tempdir().unwrap();
        synthetic::generate(root.path(), 100).unwrap();
        let probe = Probe::read(root.path()).unwrap();
        assert!(root.path().join(&probe.bound).is_file());
        assert!(!probe.title.is_empty());
        assert_eq!(probe.deleted, "src/retired.ts");
        assert_eq!(probe.since.len(), 40);
        assert_eq!(probe.records, 100);
    }

    #[test]
    fn a_notebook_that_binds_no_lines_gives_the_first_file_git_lists_and_still_fails_when_broken() {
        let root = tempfile::tempdir().unwrap();
        let notebook = root.path().join(".agent-notebook/notes");
        std::fs::create_dir_all(&notebook).unwrap();
        std::fs::write(
            root.path().join(".agent-notebook/config.toml"),
            "format = 2\n",
        )
        .unwrap();
        std::fs::write(
            notebook.join("note.plain.md"),
            "---\ntitle: Plain\nauthor: A\ncreated: 2026-11-01\n---\n\nText.\n",
        )
        .unwrap();
        std::fs::write(root.path().join("code.ts"), "let a = 1;\n").unwrap();
        for args in [vec!["init", "--quiet"], vec!["add", "--all"]] {
            assert!(
                Command::new("git")
                    .current_dir(root.path())
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        let commit = [
            "-c",
            "user.name=T",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "x",
        ];
        assert!(
            Command::new("git")
                .current_dir(root.path())
                .args(commit)
                .status()
                .unwrap()
                .success()
        );
        assert_eq!(
            Probe::read(root.path()).unwrap().bound,
            ".agent-notebook/config.toml"
        );
        assert_eq!(support::errors(root.path()), vec![]);
        assert_eq!(break_bindings(root.path()).unwrap(), 0);
        assert_eq!(support::errors(root.path()).len(), 1);
    }

    #[test]
    fn a_pattern_that_matches_a_file_makes_it_the_bound_file() {
        let root = tempfile::tempdir().unwrap();
        let notebook = root.path().join(".agent-notebook/notes");
        std::fs::create_dir_all(&notebook).unwrap();
        std::fs::write(
            notebook.join("note.bound.md"),
            "---\ntitle: Bound\nauthor: A\ncreated: 2026-11-01\npaths:\n  - src/lib.rs\n---\n\nText.\n",
        )
        .unwrap();
        std::fs::create_dir_all(root.path().join("src")).unwrap();
        std::fs::write(root.path().join("a.txt"), "a\n").unwrap();
        std::fs::write(root.path().join("src/lib.rs"), "let a = 1;\n").unwrap();
        for args in [vec!["init", "--quiet"], vec!["add", "--all"]] {
            assert!(
                Command::new("git")
                    .current_dir(root.path())
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        let commit = [
            "-c",
            "user.name=T",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "x",
        ];
        assert!(
            Command::new("git")
                .current_dir(root.path())
                .args(commit)
                .status()
                .unwrap()
                .success()
        );
        assert_eq!(Probe::read(root.path()).unwrap().bound, "src/lib.rs");
    }

    #[test]
    fn a_copy_does_not_go_into_a_directory_that_exists() {
        let from = tempfile::tempdir().unwrap();
        let to = tempfile::tempdir().unwrap();
        assert!(copy(from.path(), to.path()).is_err());
    }

    #[test]
    fn a_copy_is_made_below_directories_that_do_not_exist_yet() {
        let from = tempfile::tempdir().unwrap();
        std::fs::write(from.path().join("file"), "text").unwrap();
        let to = tempfile::tempdir().unwrap().keep().join("a/b/copy");
        copy(from.path(), &to).unwrap();
        assert_eq!(std::fs::read_to_string(to.join("file")).unwrap(), "text");
        std::fs::remove_dir_all(to.ancestors().nth(3).unwrap()).unwrap();
    }

    #[test]
    fn a_copy_with_broken_bindings_fails_the_check_and_the_original_still_passes() {
        let original = tempfile::tempdir().unwrap();
        synthetic::generate(original.path(), 100).unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let broken = scratch.path().join("broken");
        copy(original.path(), &broken).unwrap();
        let files = break_bindings(&broken).unwrap();
        assert!(files > 1);
        assert_eq!(support::errors(&broken).len(), files / 2 + 1);
        assert_eq!(support::errors(original.path()), vec![]);
    }
}
