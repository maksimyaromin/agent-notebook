//! An agent that reads `AGENTS.md` and runs no hooks: the instruction
//! block alone, which tells it to run `anb context` itself.

use super::{Change, Harness, block};
use anb_core::config::Delivery;
use anb_core::message::Message;
use std::path::Path;

pub struct AgentsMd;

pub(super) const AGENTS_MD: &str = "AGENTS.md";

impl Harness for AgentsMd {
    fn installation(
        &self,
        repository: &Path,
        delivery: &Delivery,
    ) -> Result<Vec<Change>, Box<Message>> {
        Ok(vec![block::written(repository, AGENTS_MD, delivery)?])
    }

    fn removal(&self, repository: &Path) -> Result<Vec<Change>, Box<Message>> {
        Ok(vec![block::removed(repository, AGENTS_MD)?])
    }
}
