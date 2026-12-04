//! What the Core reports. The Core never formats text: a host turns each
//! variant into its sentence.

use crate::config::{ConfigProblem, SettingsFile};

#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// A settings file has a key or a value the format does not take; the
    /// value that applied before it stays in force.
    BadConfig {
        file: SettingsFile,
        problem: Box<ConfigProblem>,
    },
    /// The notebook is written in a format newer than this build writes.
    NewerFormat { format: u32 },
}
