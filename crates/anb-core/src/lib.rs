//! anb-core — the rules of the game.
//!
//! The Core runs with no filesystem, git, or network access: all data flows
//! through the [`Storage`] seam, fed by the host. A host embeds it by handing
//! a [`Notebook`](notebook::Notebook) an adapter and the notebook's
//! directory:
//!
//! ```
//! use anb_core::MemoryStorage;
//! use anb_core::notebook::{Notebook, Place};
//! use anb_core::record::Name;
//!
//! let storage = MemoryStorage::from_files([(
//!     "notes/note.cart-total.md",
//!     "---\ntitle: The cart total\nauthor: Alice Baker\ncreated: 2026-12-04\n---\n",
//! )]);
//! let notebook = Notebook::load(&storage, ".agent-notebook")?;
//! let found = notebook.find(&Name::parse("note.cart-total").unwrap()).unwrap();
//! assert_eq!(found.path, ".agent-notebook/notes/note.cart-total.md");
//! assert_eq!(found.place, Place::Shared);
//! # Ok::<(), anb_core::StorageError>(())
//! ```

pub mod binding;
pub mod check;
pub mod config;
pub mod context;
pub mod history;
pub mod message;
pub mod migrate;
pub mod notebook;
pub mod record;
pub mod tree;
pub mod write;

mod storage;

pub use storage::{MemoryStorage, Storage, StorageError};
