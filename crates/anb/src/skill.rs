//! The reference skill: `SKILL.md`, a text of the catalog, and the two
//! references rendered beside it.

use crate::catalog;
use std::io;
use std::path::Path;

mod commands;
mod messages;

/// The files of the skill, each a path inside the skill's directory and
/// its text.
pub struct Skill {
    files: [(&'static str, String); 3],
}

impl Skill {
    #[must_use]
    pub fn render() -> Skill {
        Skill {
            files: [
                ("SKILL.md", catalog::SKILL.to_owned()),
                ("references/commands.md", commands::render()),
                ("references/messages.md", messages::render()),
            ],
        }
    }

    pub fn files(&self) -> impl Iterator<Item = (&'static str, &str)> {
        self.files.iter().map(|(file, text)| (*file, text.as_str()))
    }

    /// The text of `SKILL.md`.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.files[0].1
    }

    /// The files of the skill that are missing from `directory` or differ
    /// there, each as a path inside it.
    ///
    /// # Errors
    /// The path that could not be read, with the reason.
    pub fn differences(&self, directory: &Path) -> Result<Vec<&'static str>, (String, io::Error)> {
        let mut differing = Vec::new();
        for (file, text) in &self.files {
            let path = directory.join(file);
            match std::fs::read(&path) {
                Ok(written) if written == text.as_bytes() => {}
                Ok(_) => differing.push(*file),
                Err(error) if error.kind() == io::ErrorKind::NotFound => differing.push(*file),
                Err(error) => return Err((path.display().to_string(), error)),
            }
        }
        Ok(differing)
    }

    /// Writes every file of the skill into `directory`. A file the skill
    /// does not have stays in the directory as it is.
    ///
    /// # Errors
    /// The path that could not be written, with the reason.
    pub fn write(&self, directory: &Path) -> Result<(), (String, io::Error)> {
        for (file, text) in &self.files {
            let path = directory.join(file);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| (parent.display().to_string(), error))?;
            }
            std::fs::write(&path, text).map_err(|error| (path.display().to_string(), error))?;
        }
        Ok(())
    }
}
