//! What 0.10's `anb setup` installed, which `anb migrate` rewrites: a
//! hook entry whose command was `anb hook`, one line between the markers
//! below in `AGENTS.md` and `CLAUDE.md`, a receipt naming those files,
//! and two skills marked `managed-by: anb`.

use super::{Agent, Site, managed_skill};
use crate::harness::{After, Change, Edit, Part, Repository};
use std::path::Path;

const BEGIN: &str = "<!-- anb:begin -->";
const END: &str = "<!-- anb:end -->";

/// The files 0.10 put its line into.
const INSTRUCTIONS: [&str; 3] = ["AGENTS.md", "CLAUDE.md", ".claude/CLAUDE.md"];

/// 0.10's list of the files it put its line into, at the repository root.
const RECEIPT: &str = ".anb-setup.json";

/// The files of 0.10's reference skill that the skill no longer has.
pub(super) const SKILL_FILES: [&str; 2] = ["references/session.md", "references/refusals.md"];

/// Where 0.10 installed its atlas skill, which has no successor.
pub(super) const ATLAS_DIRECTORIES: [&str; 2] =
    [".agents/skills/anb-atlas", ".claude/skills/anb-atlas"];
pub(super) const ATLAS_FILES: [&str; 3] = [
    "SKILL.md",
    "references/drawing.md",
    "references/intent-loop.md",
];

/// The agents 0.10 installed into: Claude Code where its hook entry, its
/// line in `CLAUDE.md` or its skill is; Codex where its hook entry is; an
/// agent that reads `AGENTS.md` where the line or the shared skill is and
/// Codex is not.
pub(super) fn installed(site: &Site) -> Result<Vec<Agent>, Box<anb_core::message::Message>> {
    let has_line = |file: &str| -> Result<bool, Box<anb_core::message::Message>> {
        Ok(site
            .read(Path::new(file))?
            .is_some_and(|text| text.contains(BEGIN)))
    };
    let repository = Repository::on_disk(&site.repository);
    let hooks = |agent: Agent| -> Result<bool, Box<anb_core::message::Message>> {
        Ok(agent
            .harness()
            .removal(&repository)?
            .first()
            .is_some_and(|change| change.present))
    };
    let mut agents = Vec::new();
    if hooks(Agent::ClaudeCode)?
        || has_line("CLAUDE.md")?
        || has_line(".claude/CLAUDE.md")?
        || managed_skill(site, ".claude/skills/anb")
    {
        agents.push(Agent::ClaudeCode);
    }
    if hooks(Agent::Codex)? {
        agents.push(Agent::Codex);
    } else if has_line("AGENTS.md")? || managed_skill(site, ".agents/skills/anb") {
        agents.push(Agent::AgentsMd);
    }
    Ok(agents)
}

/// The removal of 0.10's line from each file that has it, and of its
/// receipt.
pub(super) fn removal(site: &Site) -> Result<Vec<Change>, Box<anb_core::message::Message>> {
    let mut changes = Vec::new();
    for file in INSTRUCTIONS {
        let Some(text) = site.read(Path::new(file))? else {
            continue;
        };
        if let Some(left) = without_line(&text) {
            changes.push(Change {
                file: file.into(),
                edit: Edit::Removed,
                present: true,
                part: Part::Block,
                after: if left.is_empty() {
                    After::Deleted
                } else {
                    After::Text(left)
                },
            });
        }
    }
    if site.read(Path::new(RECEIPT))?.is_some() {
        changes.push(Change {
            file: RECEIPT.into(),
            edit: Edit::Removed,
            present: true,
            part: Part::File,
            after: After::Deleted,
        });
    }
    Ok(changes)
}

/// `text` without 0.10's markers and what stands between them; `None`
/// where it has none. 0.10 set its line apart as a paragraph of its own, so
/// a line that held nothing else goes with the blank line before it.
fn without_line(text: &str) -> Option<String> {
    let start = text.find(BEGIN)?;
    let end = start + text[start..].find(END)? + END.len();
    let line_start = text[..start].rfind('\n').map_or(0, |newline| newline + 1);
    let line_end = text[end..]
        .find('\n')
        .map_or(text.len(), |newline| end + newline + 1);
    let alone = text[line_start..start].trim().is_empty() && text[end..line_end].trim().is_empty();
    if !alone {
        return Some(format!("{}{}", &text[..start], &text[end..]));
    }
    let mut before = &text[..line_start];
    let after = &text[line_end..];
    if before.ends_with("\n\n") && (after.is_empty() || after.starts_with('\n')) {
        before = &before[..before.len() - 1];
    }
    Some(format!("{before}{after}"))
}
