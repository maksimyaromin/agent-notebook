//! The Tree seam: the files of the repository a notebook stands in.
//!
//! The Core reads code through a [`Tree`] it is handed, as it reads records
//! through a [`Storage`](crate::Storage). Paths are relative to the
//! repository root, with `/` between their parts.

use std::collections::BTreeMap;

/// git calls a file binary when its first this many bytes hold a zero byte
/// (`FIRST_FEW_BYTES` in its `xdiff-interface.c`).
const FIRST_FEW_BYTES: usize = 8000;

/// Whether a file is text: no zero byte in its first `FIRST_FEW_BYTES`
/// bytes, the test git applies. A file of any adapter is searched for bound
/// lines only when it passes.
#[must_use]
pub fn is_text(bytes: &[u8]) -> bool {
    !bytes.iter().take(FIRST_FEW_BYTES).any(|byte| *byte == 0)
}

/// What a path names in the repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Directory,
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeError {
    NotFound {
        path: String,
    },
    /// `detail` is human-readable and adapter-specific.
    Io {
        path: String,
        detail: String,
    },
    /// The adapter lists no files, because the program that lists them
    /// failed; `detail` is what it said, when it said anything.
    Unlisted {
        detail: Option<String>,
    },
}

impl std::fmt::Display for TreeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TreeError::NotFound { path } => write!(f, "not found: {path}"),
            TreeError::Io { path, detail } => write!(f, "tree error on {path}: {detail}"),
            TreeError::Unlisted {
                detail: Some(detail),
            } => write!(f, "no files listed: {detail}"),
            TreeError::Unlisted { detail: None } => write!(f, "no files listed"),
        }
    }
}

impl std::error::Error for TreeError {}

pub trait Tree {
    /// Every file of the repository that git does not ignore, sorted.
    ///
    /// # Errors
    /// [`TreeError::Io`] when the adapter cannot list the files, and
    /// [`TreeError::Unlisted`] when it lists none.
    fn files(&self) -> Result<Vec<String>, TreeError>;

    /// The bytes of the file at `path`.
    ///
    /// # Errors
    /// [`TreeError::NotFound`] when no file is at `path`, and
    /// [`TreeError::Io`] when the file cannot be read.
    fn read(&self, path: &str) -> Result<Vec<u8>, TreeError>;

    /// What `path` names, whether git ignores it or not.
    fn kind(&self, path: &str) -> Kind;
}

/// In-memory adapter: a repository of the files it is given.
#[derive(Debug, Default, Clone)]
pub struct MemoryTree {
    files: BTreeMap<String, Vec<u8>>,
}

impl MemoryTree {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn from_files<I, P, C>(files: I) -> Self
    where
        I: IntoIterator<Item = (P, C)>,
        P: Into<String>,
        C: Into<Vec<u8>>,
    {
        Self {
            files: files
                .into_iter()
                .map(|(path, content)| (path.into(), content.into()))
                .collect(),
        }
    }
}

impl Tree for MemoryTree {
    fn files(&self) -> Result<Vec<String>, TreeError> {
        Ok(self.files.keys().cloned().collect())
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, TreeError> {
        self.files
            .get(path)
            .cloned()
            .ok_or_else(|| TreeError::NotFound {
                path: path.to_owned(),
            })
    }

    fn kind(&self, path: &str) -> Kind {
        if self.files.contains_key(path) {
            return Kind::File;
        }
        let directory = format!("{}/", path.trim_end_matches('/'));
        if self.files.keys().any(|file| file.starts_with(&directory)) {
            Kind::Directory
        } else {
            Kind::Missing
        }
    }
}
