//! anb — the host shell over `anb_core`: the command surface, the
//! filesystem adapter, and the two renderings of every reply. All notebook
//! logic lives in the Core; the shell owns what the Core must not touch —
//! the filesystem, the identity it acts under, and the clock.

pub mod catalog;
pub mod cli;
pub mod format1;
pub mod fs_storage;
pub mod git;
pub mod harness;
pub mod prompter;
pub mod report;
pub mod settings;
pub mod setup;
pub mod skill;
pub mod state;
pub mod update;
pub mod wizard;
pub mod working_tree;
