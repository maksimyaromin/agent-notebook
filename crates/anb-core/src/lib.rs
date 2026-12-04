//! anb-core — the rules of the game.
//!
//! The Core runs with no filesystem, git, or network access: all data flows
//! through the [`Storage`] seam, fed by the host. A host embeds it by handing
//! a [`Notebook`](format1::Notebook) an adapter and the day's date:
//!
//! ```
//! use anb_core::MemoryStorage;
//! use anb_core::format1::{Draft, Notebook, NotebookError, RecordType};
//!
//! let today = "2026-09-02";
//! let mut storage = MemoryStorage::new();
//! let mut notebook = Notebook::new(&mut storage);
//! let created = notebook.create(&Draft::new(RecordType::Task, "Parse the fences"), today)?;
//! assert_eq!(created.id, "task.parse-the-fences");
//! notebook.start(&created.id, today)?;
//! assert_eq!(notebook.record(&created.id)?.state(), Some("active"));
//! # Ok::<(), NotebookError>(())
//! ```

pub mod binding;
pub mod check;
pub mod config;
pub mod context;
pub mod format1;
pub mod history;
pub mod message;
pub mod migrate;
pub mod notebook;
pub mod record;
pub mod tree;
pub mod write;

mod storage;

pub use storage::{MemoryStorage, Storage, StorageError};
