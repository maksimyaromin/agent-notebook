//! The repository's files as git sees them: the production adapter of the
//! Tree seam.

use crate::git::answered;
use anb_core::tree::{Kind, Tree, TreeError};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The files of the repository at `root`: those git lists, tracked or not
/// and not ignored, or every file below `root` where there is no git.
#[derive(Debug, Clone)]
pub struct WorkingTree {
    root: PathBuf,
    git: bool,
}

impl WorkingTree {
    #[must_use]
    pub fn open(root: PathBuf) -> Self {
        let git = answered(
            Command::new("git")
                .current_dir(&root)
                .args(["rev-parse", "--is-inside-work-tree"]),
            String::new(),
        )
        .is_some_and(|answer| answer.starts_with(b"true"));
        WorkingTree { root, git }
    }

    fn listed(&self) -> Result<Vec<String>, TreeError> {
        let answer = answered(
            Command::new("git").current_dir(&self.root).args([
                "ls-files",
                "-z",
                "--cached",
                "--others",
                "--exclude-standard",
                "--deduplicate",
            ]),
            String::new(),
        )
        .ok_or_else(|| TreeError::Io {
            path: ".".to_owned(),
            detail: "git ls-files".to_owned(),
        })?;
        let text = String::from_utf8_lossy(&answer);
        Ok(text
            .split('\0')
            .filter(|path| !path.is_empty())
            .filter(|path| self.root.join(path).is_file())
            .map(str::to_owned)
            .collect())
    }

    fn walked(&self) -> Result<Vec<String>, TreeError> {
        let mut files = Vec::new();
        let mut directories = vec![self.root.clone()];
        while let Some(directory) = directories.pop() {
            let entries = fs::read_dir(&directory).map_err(|error| failed(&directory, &error))?;
            for entry in entries {
                let entry = entry.map_err(|error| failed(&directory, &error))?;
                let kind = entry
                    .file_type()
                    .map_err(|error| failed(&entry.path(), &error))?;
                if kind.is_dir() {
                    directories.push(entry.path());
                } else if kind.is_file()
                    && let Ok(relative) = entry.path().strip_prefix(&self.root)
                {
                    files.push(slashed(relative));
                }
            }
        }
        Ok(files)
    }
}

impl Tree for WorkingTree {
    fn files(&self) -> Result<Vec<String>, TreeError> {
        let mut files = if self.git {
            self.listed()?
        } else {
            self.walked()?
        };
        files.sort();
        Ok(files)
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, TreeError> {
        let file = self.root.join(path);
        fs::read(&file).map_err(|error| match error.kind() {
            ErrorKind::NotFound | ErrorKind::IsADirectory | ErrorKind::NotADirectory => {
                TreeError::NotFound {
                    path: path.to_owned(),
                }
            }
            _ => TreeError::Io {
                path: path.to_owned(),
                detail: error.to_string(),
            },
        })
    }

    fn kind(&self, path: &str) -> Kind {
        match fs::metadata(self.root.join(path)) {
            Ok(metadata) if metadata.is_dir() => Kind::Directory,
            Ok(_) => Kind::File,
            Err(_) => Kind::Missing,
        }
    }
}

fn failed(path: &Path, error: &std::io::Error) -> TreeError {
    TreeError::Io {
        path: path.display().to_string(),
        detail: error.to_string(),
    }
}

/// A relative path with `/` between its parts, as the Core reads paths.
fn slashed(relative: &Path) -> String {
    relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}
