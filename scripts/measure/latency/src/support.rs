//! What the tests of this program share: the errors the check of a
//! repository finds, read through the library the command line uses.

use anb::fs_storage::FsStorage;
use anb::settings;
use anb::working_tree::WorkingTree;
use anb_core::check;
use anb_core::history::NoHistory;
use anb_core::message::{Level, Message};
use anb_core::notebook::Notebook;
use std::path::Path;

const DIRECTORY: &str = ".agent-notebook";

pub fn errors(root: &Path) -> Vec<Message> {
    let storage = FsStorage::new(root.join(DIRECTORY));
    let tree = WorkingTree::open(root.to_path_buf());
    let config = settings::load(&storage, &tree, DIRECTORY, false);
    let notebook = Notebook::load(&storage, DIRECTORY).expect("the notebook is readable");
    check::check(&notebook, &tree, &NoHistory, &config)
        .expect("the tree is readable")
        .into_iter()
        .filter(|message| check::level(message, &config) == Some(Level::Error))
        .collect()
}
