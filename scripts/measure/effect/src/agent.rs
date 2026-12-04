//! The agents a session runs in.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Agent {
    ClaudeCode,
    Codex,
}

impl Agent {
    /// The name `anb setup --agent` and `anb hook --agent` take.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Agent::ClaudeCode => "claude-code",
            Agent::Codex => "codex",
        }
    }

    #[must_use]
    pub fn program(self) -> &'static str {
        match self {
            Agent::ClaudeCode => "claude",
            Agent::Codex => "codex",
        }
    }

    /// Where `anb setup` writes the reference skill for this agent, from
    /// the repository root.
    #[must_use]
    pub fn skill_directory(self) -> &'static str {
        match self {
            Agent::ClaudeCode => ".claude/skills/anb",
            Agent::Codex => ".agents/skills/anb",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Agent> {
        [Agent::ClaudeCode, Agent::Codex]
            .into_iter()
            .find(|agent| agent.name() == name)
    }
}
