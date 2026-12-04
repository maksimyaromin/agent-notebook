//! An agent that reads `AGENTS.md` and runs no hooks: the instruction
//! block alone, which tells it to run `anb context` itself.

use super::{Edits, Harness, block};
use anb_core::config::Delivery;
use anb_core::message::Message;
use std::path::Path;

pub struct AgentsMd;

pub(super) const AGENTS_MD: &str = "AGENTS.md";

impl Harness for AgentsMd {
    fn install(&self, repository: &Path, delivery: &Delivery) -> Result<Edits, Box<Message>> {
        Ok(vec![(
            AGENTS_MD.into(),
            block::write(repository, AGENTS_MD, delivery)?,
        )])
    }

    fn remove(&self, repository: &Path) -> Result<Edits, Box<Message>> {
        Ok(vec![(
            AGENTS_MD.into(),
            block::remove(repository, AGENTS_MD)?,
        )])
    }
}
