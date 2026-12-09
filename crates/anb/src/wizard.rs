//! The wizard of `anb setup` on a terminal: three questions and a
//! confirmation. Each question opens with what `anb setup --yes` would
//! install selected, and the wizard closes with the command that installs
//! the same without questions.

use crate::catalog;
use crate::prompter::{Choice, Prompter};
use crate::setup::{self, Agent, Forge, Found, Level, Options, Plan, Site};
use anb_core::message::Message;

/// What runs the check: a forge's CI, or this clone's pre-push hook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Runner {
    Ci(Forge),
    PrePush,
}

/// Asks for a setup of the repository at `site`, where `found` was found.
/// `None` when the person cancelled: nothing is written then.
///
/// # Errors
/// What [`setup::changes`] refuses, found before the files are listed.
pub fn ask(
    found: &Found,
    site: &Site,
    prompter: &mut impl Prompter,
) -> Result<Option<Plan>, Box<Message>> {
    prompter.open(catalog::WIZARD_TITLE);
    prompter.note(catalog::WIZARD_FOUND, &catalog::found_note(found));
    let Some(agents) =
        prompter.choose_several(catalog::WIZARD_AGENTS, &agent_choices(), &found.agents)
    else {
        return Ok(None);
    };
    let level = if agents.iter().any(|agent| *agent != Agent::AgentsMd) {
        let current = setup::level(site);
        let Some(level) = prompter.choose_one(
            catalog::WIZARD_LEVEL,
            &level_choices(),
            &current.unwrap_or(Level::Full),
        ) else {
            return Ok(None);
        };
        (Some(level) != current).then_some(level)
    } else {
        None
    };
    let found_runners: Vec<Runner> = found.forges.iter().copied().map(Runner::Ci).collect();
    let Some(runners) =
        prompter.choose_several(catalog::WIZARD_CHECK, &runner_choices(), &found_runners)
    else {
        return Ok(None);
    };
    let options = Options {
        agents: Some(agents),
        level,
        forges: Some(
            runners
                .iter()
                .filter_map(|runner| match runner {
                    Runner::Ci(forge) => Some(*forge),
                    Runner::PrePush => None,
                })
                .collect(),
        ),
        git_hook: runners.contains(&Runner::PrePush),
        ..Options::default()
    };
    let plan = setup::plan(found, options);
    let files = setup::changes(site, &plan)?.files();
    prompter.note(catalog::WIZARD_WRITES, &catalog::writes_note(&files));
    match prompter.confirm(catalog::WIZARD_WRITE) {
        Some(true) => {
            prompter.close(&catalog::setup_command(&plan));
            Ok(Some(plan))
        }
        Some(false) => {
            prompter.cancel(catalog::WIZARD_CANCELLED);
            Ok(None)
        }
        None => Ok(None),
    }
}

fn agent_choices() -> Vec<Choice<Agent>> {
    Agent::ALL
        .into_iter()
        .map(|agent| {
            let (label, hint) = catalog::agent_option(agent);
            Choice {
                value: agent,
                label,
                hint: hint.to_owned(),
            }
        })
        .collect()
}

fn level_choices() -> [Choice<Level>; 2] {
    [
        Choice {
            value: Level::Full,
            label: catalog::WIZARD_LEVEL_FULL,
            hint: String::new(),
        },
        Choice {
            value: Level::Session,
            label: catalog::WIZARD_LEVEL_SESSION,
            hint: String::new(),
        },
    ]
}

fn runner_choices() -> [Choice<Runner>; 3] {
    [
        Choice {
            value: Runner::Ci(Forge::Github),
            label: catalog::forge_name(Forge::Github),
            hint: String::new(),
        },
        Choice {
            value: Runner::Ci(Forge::Gitlab),
            label: catalog::forge_name(Forge::Gitlab),
            hint: String::new(),
        },
        Choice {
            value: Runner::PrePush,
            label: catalog::WIZARD_GIT_HOOK,
            hint: String::new(),
        },
    ]
}
