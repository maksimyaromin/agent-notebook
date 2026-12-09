//! `anb setup`: what a repository already uses, and anb's own parts in
//! the files of those tools. Each part is recognised by its mark, so
//! nothing records what was installed: the hook entries by their command,
//! the instruction block by its markers, a skill and the pre-push hook by
//! a `managed-by: anb` line, a link by its name and target, a CI file by
//! its name.

mod version_0_10;

use crate::fs_storage::{FsStorage, NOTEBOOK_DIR};
use crate::git::{self, GitPath};
use crate::harness::{
    self, After, AgentsMd, Change, ClaudeCode, Codex, Directories, Edit, Harness, LinkPlace, Part,
    Pi, Repository,
};
use crate::settings;
use crate::skill::Skill;
use crate::update;
use crate::working_tree::WorkingTree;
use anb_core::config::{
    ConfigProblem, Content, Delivery, FORMAT, RulesDelivery, SettingsFile, Value,
};
use anb_core::message::{ConfigDirFailure, ConfigDirSource, Message};
use anb_core::record::{Name, Record};
use anb_core::tree::MemoryTree;
use anb_core::write::{Reply, SetupAction, SetupFact, SetupFile};
use semver::Version;
use std::fs;
use std::path::{Path, PathBuf};

/// An agent setup installs into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Agent {
    ClaudeCode,
    Codex,
    Pi,
    /// An agent that reads `AGENTS.md` and runs no hooks.
    AgentsMd,
}

impl Agent {
    pub const ALL: [Agent; 4] = [Agent::ClaudeCode, Agent::Codex, Agent::Pi, Agent::AgentsMd];

    fn harness(self) -> &'static dyn Harness {
        match self {
            Agent::ClaudeCode => &ClaudeCode,
            Agent::Codex => &Codex,
            Agent::Pi => &Pi,
            Agent::AgentsMd => &AgentsMd,
        }
    }

    /// Where the agent finds the reference skill, from the repository root.
    fn skill(self) -> Option<&'static str> {
        match self {
            Agent::ClaudeCode => Some(".claude/skills/anb"),
            Agent::Codex | Agent::Pi => Some(".agents/skills/anb"),
            Agent::AgentsMd => None,
        }
    }
}

/// A forge whose CI runs `anb check`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forge {
    Github,
    Gitlab,
}

impl Forge {
    fn file(self) -> &'static str {
        match self {
            Forge::Github => ".github/workflows/agent-notebook.yml",
            Forge::Gitlab => ".gitlab/agent-notebook.yml",
        }
    }

    /// The job, which runs the check of the anb that wrote it, so that CI
    /// and the people who ran setup check alike. It fetches every commit,
    /// because the check reads a shallower clone as having no history and
    /// then names no commit that changed bound lines.
    fn job(self) -> String {
        let version = env!("CARGO_PKG_VERSION");
        match self {
            Forge::Github => format!(
                "name: agent-notebook\non: [pull_request]\njobs:\n  check:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v7\n        with:\n          fetch-depth: 0\n      - run: npx --yes @supolka/agent-notebook@{version} check --output-format github\n"
            ),
            Forge::Gitlab => format!(
                "agent-notebook:\n  image: node:lts\n  variables:\n    GIT_DEPTH: \"0\"\n  script:\n    - npx --yes @supolka/agent-notebook@{version} check --output-format gitlab --output-file gl-code-quality-report.json\n  artifacts:\n    when: always\n    reports:\n      codequality: gl-code-quality-report.json\n"
            ),
        }
    }
}

/// The starting point `--level` writes into the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Full,
    Session,
}

/// What a repository already uses, each with what it was found by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub agents: Vec<Agent>,
    pub forges: Vec<Forge>,
    agent_marks: Vec<&'static str>,
    forge_marks: Vec<&'static str>,
}

impl Found {
    /// Each agent found, with the file or directory it was found by.
    pub fn agents_by_mark(&self) -> impl Iterator<Item = (&'static str, Agent)> {
        self.agent_marks
            .iter()
            .copied()
            .zip(self.agents.iter().copied())
    }

    /// Each forge found, with the file or directory it was found by.
    pub fn forges_by_mark(&self) -> impl Iterator<Item = (&'static str, Forge)> {
        self.forge_marks
            .iter()
            .copied()
            .zip(self.forges.iter().copied())
    }
}

/// The agents and the forges the repository at `site` already uses. Once
/// the notebook has its settings, a forge is one whose job setup installed,
/// so a run of setup leaves out a job the team declined.
#[must_use]
pub fn found(site: &Site) -> Found {
    let repository = site.repository.as_path();
    let has = |path: &str| repository.join(path).exists();
    let directory = |path: &str| repository.join(path).is_dir();
    let mut found = Found {
        agents: Vec::new(),
        forges: Vec::new(),
        agent_marks: Vec::new(),
        forge_marks: Vec::new(),
    };
    let mut agent = |agent, mark| {
        found.agents.push(agent);
        found.agent_marks.push(mark);
    };
    if directory(".claude") {
        agent(Agent::ClaudeCode, ".claude/");
    } else if has("CLAUDE.md") {
        agent(Agent::ClaudeCode, "CLAUDE.md");
    }
    if directory(".codex") {
        agent(Agent::Codex, ".codex/");
    }
    if directory(".pi") {
        agent(Agent::Pi, ".pi/");
    }
    if found.agents.is_empty() && has("AGENTS.md") {
        found.agents.push(Agent::AgentsMd);
        found.agent_marks.push("AGENTS.md");
    }
    let marks = if site.notebook.join(SETTINGS).is_file() {
        [Forge::Github, Forge::Gitlab].map(|forge| (forge, has(forge.file()), forge.file()))
    } else {
        [
            (
                Forge::Github,
                directory(".github/workflows"),
                ".github/workflows/",
            ),
            (Forge::Gitlab, has(".gitlab-ci.yml"), ".gitlab-ci.yml"),
        ]
    };
    for (forge, _, mark) in marks.into_iter().filter(|(_, present, _)| *present) {
        found.forges.push(forge);
        found.forge_marks.push(mark);
    }
    found
}

/// What the command line asks for; an option left `None` takes what was
/// found, or the settings as they stand.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    pub agents: Option<Vec<Agent>>,
    pub level: Option<Level>,
    pub rules: Option<RulesDelivery>,
    pub forges: Option<Vec<Forge>>,
    pub git_hook: bool,
    pub extends: Vec<String>,
}

/// A setup decided: what it installs, for which agents and forges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub agents: Vec<Agent>,
    pub level: Option<Level>,
    pub rules: Option<RulesDelivery>,
    pub forges: Vec<Forge>,
    pub git_hook: bool,
    pub extends: Vec<String>,
    /// What was found and taken, as it was found.
    pub found: Vec<&'static str>,
    /// Nothing was found and nothing named for an agent or a forge.
    pub found_nothing: bool,
}

/// The setup `options` ask for in a repository where `found` was
/// found: each option replaces what was found for its own part.
#[must_use]
pub fn plan(found: &Found, options: Options) -> Plan {
    let mut marks = Vec::new();
    let named_agents = options.agents.is_some();
    let agents = options.agents.unwrap_or_else(|| {
        marks.extend(&found.agent_marks);
        found.agents.clone()
    });
    let named_forges = options.forges.is_some();
    let forges = options.forges.unwrap_or_else(|| {
        marks.extend(&found.forge_marks);
        found.forges.clone()
    });
    Plan {
        found_nothing: marks.is_empty()
            && agents.is_empty()
            && forges.is_empty()
            && !named_agents
            && !named_forges,
        agents,
        level: options.level,
        rules: options.rules,
        forges,
        git_hook: options.git_hook,
        extends: options.extends,
        found: marks,
    }
}

/// Where setup works: a repository, its notebook, the home directory and
/// Claude Code's configuration directory in it.
pub struct Site {
    pub repository: PathBuf,
    pub notebook: PathBuf,
    /// The notebook's directory as messages name it.
    pub name: String,
    pub home: Option<PathBuf>,
    /// `None` without a home directory.
    pub claude_config_dir: Option<ConfigDir>,
}

impl Site {
    fn directories(&self) -> Directories<'_> {
        self.directories_at(self.claude_config_dir.as_ref())
    }

    fn directories_at<'a>(&'a self, config_dir: Option<&'a ConfigDir>) -> Directories<'a> {
        Directories {
            repository: &self.repository,
            notebook: &self.notebook,
            home: self.home.as_deref(),
            config_dir: config_dir.map(|config_dir| config_dir.path.as_path()),
        }
    }

    /// `file`, from the repository root or absolute, as a reply names it:
    /// from `~` inside the home directory, which is the repository of
    /// `anb setup --global`.
    fn shown(&self, file: &Path) -> String {
        let whole = if file.is_absolute() || self.home.as_ref() != Some(&self.repository) {
            file.to_path_buf()
        } else {
            self.repository.join(file)
        };
        if let Some(home) = &self.home
            && let Ok(inside) = whole.strip_prefix(home)
        {
            return format!("~/{}", harness::shown(inside));
        }
        harness::shown(file)
    }

    fn read(&self, file: &Path) -> Result<Option<String>, Box<Message>> {
        harness::read(&self.repository.join(file), &self.shown(file))
    }
}

/// Claude Code's configuration directory, which receives the link to the
/// global notebook's rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigDir {
    /// Absolute, with `.` and `..` resolved.
    pub path: PathBuf,
    /// As `source` wrote it.
    pub given: String,
    pub source: ConfigDirSource,
}

impl ConfigDir {
    /// The directory `--claude-config-dir` names as `given`, from the home
    /// directory when it starts with `~/`, else from `working`.
    #[must_use]
    pub fn named(given: &Path, home: &Path, working: &Path) -> ConfigDir {
        let text = given.to_string_lossy();
        ConfigDir {
            path: harness::normalize(&working.join(expanded(&text, home))),
            given: text.into_owned(),
            source: ConfigDirSource::Flag,
        }
    }

    /// The directory the global notebook's settings in `home` record,
    /// else `~/.claude`. A value the settings do not take counts as none;
    /// `anb check --global` reports it.
    #[must_use]
    pub fn recorded(home: &Path) -> ConfigDir {
        let storage = FsStorage::new(home.join(NOTEBOOK_DIR));
        let name = format!("~/{NOTEBOOK_DIR}");
        match settings::load(&storage, &MemoryTree::new(), &name, true).claude_config_dir {
            Some(given) => ConfigDir {
                path: harness::normalize(&expanded(&given, home)),
                given,
                source: ConfigDirSource::Setting,
            },
            None => ConfigDir {
                path: home.join(DEFAULT_CONFIG_DIR),
                given: format!("~/{DEFAULT_CONFIG_DIR}"),
                source: ConfigDirSource::Default,
            },
        }
    }

    /// Why the directory is not Claude Code's configuration directory:
    /// such a directory holds the `.claude.json` Claude Code creates when
    /// it first starts there. Without `CLAUDE_CONFIG_DIR` Claude Code
    /// keeps that file beside `~/.claude` instead, and creates `~/.claude`
    /// itself.
    #[must_use]
    pub fn failure(&self, home: &Path) -> Option<ConfigDirFailure> {
        let beside = self.path == home.join(DEFAULT_CONFIG_DIR) && home.join(CLAUDE_JSON).is_file();
        match fs::metadata(&self.path) {
            Err(_) if beside => None,
            Err(_) => Some(ConfigDirFailure::Missing),
            Ok(metadata) if !metadata.is_dir() => Some(ConfigDirFailure::NotADirectory),
            Ok(_) if beside || self.path.join(CLAUDE_JSON).is_file() => None,
            Ok(_) => Some(ConfigDirFailure::NoClaudeJson),
        }
    }

    fn refusal(&self, failure: ConfigDirFailure) -> Box<Message> {
        Box::new(Message::NotClaudeConfigDir {
            given: self.given.clone(),
            path: harness::shown(&self.path),
            failure,
            source: self.source,
        })
    }

    /// The value `claude-config-dir` records for this directory: from `~/`
    /// inside `home`, else absolute; `None` for `~/.claude`, which is the
    /// default.
    fn setting(&self, home: &Path) -> Option<String> {
        let canonical = |path: &Path| path.canonicalize().ok();
        let inside = self
            .path
            .strip_prefix(home)
            .map(Path::to_path_buf)
            .ok()
            .or_else(|| {
                let (path, home) = (canonical(&self.path)?, canonical(home)?);
                path.strip_prefix(home).map(Path::to_path_buf).ok()
            });
        match inside {
            Some(inside) if inside == Path::new(DEFAULT_CONFIG_DIR) => None,
            Some(inside) => Some(format!("~/{}", harness::shown(&inside))),
            None => Some(harness::shown(&self.path)),
        }
    }
}

/// Claude Code's configuration directory without `CLAUDE_CONFIG_DIR`, in
/// the home directory.
const DEFAULT_CONFIG_DIR: &str = ".claude";
const CLAUDE_JSON: &str = ".claude.json";
const CLAUDE_CONFIG_DIR_KEY: &str = "claude-config-dir";

fn expanded(text: &str, home: &Path) -> PathBuf {
    match text.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None if text == "~" => home.to_path_buf(),
        None => PathBuf::from(text),
    }
}

/// What a setup does to each file, read from the files and written nowhere
/// until [`Setup::write`].
pub struct Setup {
    root: PathBuf,
    found: Vec<String>,
    found_nothing: bool,
    rows: Vec<Row>,
}

/// One line of the reply: a file, or a skill's directory, with the changes
/// that make it so.
struct Row {
    file: String,
    target: Option<String>,
    action: SetupAction,
    facts: Vec<SetupFact>,
    /// anb's part was there before.
    present: bool,
    changes: Vec<Change>,
    executable: bool,
    /// Directories to remove when the changes leave them empty, deepest
    /// first.
    emptied: Vec<PathBuf>,
}

impl Row {
    fn new(file: String, action: SetupAction, present: bool, changes: Vec<Change>) -> Row {
        Row {
            file,
            target: None,
            action,
            facts: Vec::new(),
            present,
            changes,
            executable: false,
            emptied: Vec::new(),
        }
    }

    /// The row of one change a harness reported.
    fn of(site: &Site, change: Change) -> Row {
        let action = match (change.edit, &change.after) {
            (Edit::Wrote, After::Link(_)) => SetupAction::Linked,
            (Edit::Wrote, _) => SetupAction::Wrote,
            (Edit::Removed, _) => SetupAction::Removed,
            (Edit::Unchanged, _) => SetupAction::Unchanged,
        };
        let mut row = Row::new(site.shown(&change.file), action, change.present, Vec::new());
        row.target = match &change.after {
            After::Link(pointer) => Some(site.shown(pointer)),
            _ => None,
        };
        let stays = !matches!(change.after, After::Deleted | After::Unlinked);
        row.facts = match (&change.part, action) {
            (Part::Imports(file), _) => vec![SetupFact::Imports {
                file: (*file).to_owned(),
            }],
            (Part::HookEntries { events, .. }, SetupAction::Removed) if !stays => {
                vec![SetupFact::OnlyHookEntries {
                    events: events.clone(),
                }]
            }
            (Part::HookEntries { events, .. }, SetupAction::Removed) => {
                vec![SetupFact::HookEntries {
                    events: events.clone(),
                }]
            }
            (Part::HookEntries { events, replaced }, SetupAction::Wrote) => {
                std::iter::once(SetupFact::HookEntries {
                    events: events.clone(),
                })
                .chain(
                    replaced
                        .iter()
                        .map(|entry| SetupFact::EarlierEntryReplaced {
                            command: entry.command.clone(),
                            events: entry.events.clone(),
                        }),
                )
                .collect()
            }
            (Part::Block, SetupAction::Wrote) => vec![SetupFact::Block],
            (Part::Block, SetupAction::Removed) if stays => vec![SetupFact::Block],
            _ => Vec::new(),
        };
        row.changes.push(change);
        row
    }

    fn shown(&self) -> bool {
        self.action != SetupAction::Unchanged || self.present || !self.facts.is_empty()
    }
}

impl Setup {
    /// A setup that changes nothing in the repository at `root`.
    #[must_use]
    pub fn new(root: &Path) -> Setup {
        Setup {
            root: root.to_path_buf(),
            found: Vec::new(),
            found_nothing: false,
            rows: Vec::new(),
        }
    }

    /// Adds `row`; a file already among the rows moves to this place, so
    /// that a file several agents share is named once, after the last.
    fn push(&mut self, row: Row) {
        self.rows.retain(|earlier| earlier.file != row.file);
        self.rows.push(row);
    }

    /// The reply: what the setup did, or with `check` what it would do.
    #[must_use]
    pub fn reply(&self, check: bool) -> Reply {
        Reply::SetUp {
            found: self.found.clone(),
            found_nothing: self.found_nothing,
            files: self.files(),
            check,
        }
    }

    /// A line of the reply for each file.
    #[must_use]
    pub fn files(&self) -> Vec<SetupFile> {
        self.rows
            .iter()
            .filter(|row| row.shown())
            .map(|row| SetupFile {
                file: row.file.clone(),
                action: row.action,
                target: row.target.clone(),
                facts: row.facts.clone(),
            })
            .collect()
    }

    /// Each file inside the repository that the setup writes or removes,
    /// from the repository root, outside git's own directory.
    #[must_use]
    pub fn paths(&self) -> Vec<PathBuf> {
        self.rows
            .iter()
            .flat_map(|row| &row.changes)
            .filter(|change| change.after != After::Same)
            .map(|change| &change.file)
            .filter(|file| file.is_relative() && !file.starts_with(".git"))
            .cloned()
            .collect()
    }

    /// A diagnostic for each installed part that the setup would change.
    #[must_use]
    pub fn differing(&self) -> Vec<Message> {
        self.rows
            .iter()
            .filter(|row| row.present && row.action != SetupAction::Unchanged)
            .map(|row| Message::SetupDiffers {
                file: row.file.clone(),
            })
            .collect()
    }

    /// Writes every change, then answers with the reply.
    ///
    /// # Errors
    /// The first file that cannot be written; those before it are written.
    pub fn write(self) -> Result<Reply, Box<Message>> {
        for row in &self.rows {
            harness::write(&self.root, &row.changes)?;
            if row.executable {
                for change in &row.changes {
                    executable(&self.root.join(&change.file));
                }
            }
            for directory in &row.emptied {
                let _ = fs::remove_dir(self.root.join(directory));
            }
        }
        Ok(self.reply(false))
    }
}

#[cfg(unix)]
fn executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt as _;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
}

#[cfg(not(unix))]
fn executable(_path: &Path) {}

/// Applies `plan` at `site` and answers with what it did.
///
/// # Errors
/// As [`changes`], and a file that cannot be written.
pub fn apply(site: &Site, plan: &Plan) -> Result<Reply, Box<Message>> {
    changes(site, plan)?.write()
}

/// What applying `plan` at `site` changes. Every refusal comes from here,
/// so a refused setup writes nothing.
///
/// # Errors
/// A notebook of another format; a settings file or an extended file that
/// does not parse; a part of another tool where anb's goes; `--rules
/// native` without Claude Code, or where git makes no links; `--git-hook`
/// outside a git repository, or where git gives no path for the hook.
pub fn changes(site: &Site, plan: &Plan) -> Result<Setup, Box<Message>> {
    let mut setup = Setup::new(&site.repository);
    setup.found = plan.found.iter().map(|mark| (*mark).to_owned()).collect();
    setup.found_nothing = plan.found_nothing;
    let (settings, delivery) = settings_row(site, plan)?;
    setup.push(settings);
    setup.push(gitignore_row(site)?);
    let repository = Repository::on_disk(&site.repository);
    install(site, &repository, plan, &delivery, &mut setup)?;
    Ok(setup)
}

/// Adds to `setup` what installing anb's parts for `plan` changes, beside
/// the notebook's own files, with `delivery` as the settings give it. The
/// agents' files are read from `repository`.
fn install(
    site: &Site,
    repository: &Repository,
    plan: &Plan,
    delivery: &Delivery,
    setup: &mut Setup,
) -> Result<(), Box<Message>> {
    for agent in &plan.agents {
        let mut changes = agent.harness().installation(repository, delivery)?;
        let rest = changes.split_off(1);
        for change in changes {
            setup.push(Row::of(site, change));
        }
        if let Some(directory) = agent.skill() {
            setup.push(skill_row(site, directory)?);
        }
        for change in rest {
            setup.push(Row::of(site, change));
        }
    }
    for agent in Agent::ALL
        .iter()
        .filter(|agent| !plan.agents.contains(agent))
    {
        for change in agent.harness().stale_removal(repository)? {
            if change.edit != Edit::Unchanged {
                setup.push(Row::of(site, change));
            }
        }
    }
    rule_link_rows(site, plan, delivery.rules, setup)?;
    for forge in &plan.forges {
        setup.push(job_row(site, *forge)?);
    }
    if plan.git_hook {
        setup.push(pre_push_row(site)?);
    }
    for row in atlas_rows(site)? {
        setup.push(row);
    }
    Ok(())
}

/// What `anb setup --remove` takes out: the parts of `agents`, or with
/// `None` every part anb owns in the repository. A file or a skill an
/// agent that stays installed shares with one removed stays.
///
/// # Errors
/// A file that cannot be read, or whose block anb cannot find whole.
pub fn removal(site: &Site, agents: Option<&[Agent]>) -> Result<Setup, Box<Message>> {
    let removed = agents.unwrap_or(&Agent::ALL);
    let repository = Repository::on_disk(&site.repository);
    let mut kept: Vec<PathBuf> = Vec::new();
    for agent in installed(site)? {
        if removed.contains(&agent) {
            continue;
        }
        kept.extend(
            agent
                .harness()
                .removal(&repository)?
                .into_iter()
                .filter(|change| change.part == Part::Block)
                .map(|change| change.file),
        );
        kept.extend(agent.skill().map(PathBuf::from));
    }
    let mut setup = Setup::new(&site.repository);
    for agent in removed {
        for change in agent.harness().removal(&repository)? {
            if !kept.contains(&change.file) {
                setup.push(Row::of(site, change));
            }
        }
        if let Some(directory) = agent
            .skill()
            .filter(|directory| !kept.contains(&directory.into()))
        {
            setup.push(skill_removal_row(site, directory, &[])?);
        }
    }
    let all = agents.is_none();
    if all || removed.contains(&Agent::ClaudeCode) {
        let directories = site.directories();
        for change in ClaudeCode.unlinking(&directories, LinkPlace::Project) {
            setup.push(Row::of(site, change));
        }
        setup.extend(exclude_row(site, false)?);
    }
    if all {
        for forge in [Forge::Github, Forge::Gitlab] {
            let file = Path::new(forge.file());
            if site.read(file)?.is_some() {
                setup.push(deletion(site, file));
            }
        }
        if let Some(file) = git::git_path(&site.repository, "hooks/pre-push")
            && site
                .read(&file)?
                .is_some_and(|text| managed_pre_push(&text))
        {
            setup.push(deletion(site, &file));
        }
        for row in atlas_rows(site)? {
            setup.push(row);
        }
    }
    setup.rows.retain(|row| row.action == SetupAction::Removed);
    for row in &mut setup.rows {
        row.emptied = parents(&row.changes);
    }
    if site.notebook.is_dir() {
        setup.push(Row::new(
            format!("{}/", site.name),
            SetupAction::Kept,
            false,
            Vec::new(),
        ));
    }
    if all || removed.contains(&Agent::ClaudeCode) {
        for change in ClaudeCode.unlinking(&site.directories(), LinkPlace::Home) {
            let mut row = Row::new(
                site.shown(&change.file),
                SetupAction::Kept,
                false,
                Vec::new(),
            );
            if let Part::Link { target } = &change.part {
                row.target = Some(site.shown(target));
            }
            setup.push(with_variable(site, row));
        }
    }
    Ok(setup)
}

/// The directories above each file `changes` delete, deepest first, from
/// the repository root and never inside git's own directory: a removal
/// takes out the directories it empties, as `git rm` does.
fn parents(changes: &[Change]) -> Vec<PathBuf> {
    let mut directories: Vec<PathBuf> = changes
        .iter()
        .filter(|change| matches!(change.after, After::Deleted | After::Unlinked))
        .flat_map(|change| change.file.ancestors().skip(1))
        .filter(|directory| {
            directory.is_relative()
                && !directory.as_os_str().is_empty()
                && !directory.starts_with(".git")
        })
        .map(Path::to_path_buf)
        .collect();
    directories.sort_by(|a, b| {
        b.components()
            .count()
            .cmp(&a.components().count())
            .then_with(|| a.cmp(b))
    });
    directories.dedup();
    directories
}

impl Setup {
    fn extend(&mut self, row: Option<Row>) {
        if let Some(row) = row {
            self.push(row);
        }
    }
}

/// `anb setup --global`: the global notebook, and with `rules` the link
/// that hands its rules to Claude Code in every project of the machine.
/// `site` has the home directory as its repository, and Claude Code's
/// configuration directory as `--claude-config-dir` names it or the
/// settings record it. A directory the flag names is recorded, and the
/// link moves there from the directory recorded before.
///
/// # Errors
/// Something anb did not write stands where the link goes; the
/// configuration directory is not one while `rules` links into it or the
/// flag names it; the global notebook's settings do not parse.
pub fn global(site: &Site, rules: Option<RulesDelivery>) -> Result<Setup, Box<Message>> {
    let (Some(home), Some(config_dir)) = (&site.home, &site.claude_config_dir) else {
        return Ok(Setup::new(&site.repository));
    };
    let named = config_dir.source == ConfigDirSource::Flag;
    if (named || rules == Some(RulesDelivery::Native))
        && let Some(failure) = config_dir.failure(home)
    {
        return Err(config_dir.refusal(failure));
    }
    let mut setup = Setup::new(&site.repository);
    setup.extend(global_settings_row(site, named.then_some(config_dir))?);
    let before = ConfigDir::recorded(home);
    let moved = named && before.path != config_dir.path;
    let at = site.directories();
    let at_before = site.directories_at(Some(&before));
    let link_stood_before = moved
        && ClaudeCode
            .rule_links(&at_before)
            .is_some_and(|links| links.global == Some(true));
    if moved && (rules.is_some() || link_stood_before) {
        for change in ClaudeCode.unlinking(&at_before, LinkPlace::Home) {
            setup.push(link_row(site, change, LinkPlace::Home));
        }
    }
    let rows = match rules {
        Some(RulesDelivery::Native) => ClaudeCode
            .linking(&at, LinkPlace::Home)?
            .into_iter()
            .map(|change| link_row(site, change, LinkPlace::Home))
            .collect(),
        Some(_) => ClaudeCode
            .unlinking(&at, LinkPlace::Home)
            .into_iter()
            .map(|change| Row::of(site, change))
            .collect(),
        None if link_stood_before => ClaudeCode
            .linking(&at, LinkPlace::Home)?
            .into_iter()
            .map(|change| link_row(site, change, LinkPlace::Home))
            .collect(),
        None => Vec::new(),
    };
    for row in rows {
        setup.push(with_variable(site, row));
    }
    Ok(setup)
}

/// The global notebook's settings file: written when it is missing, and
/// with `named` the configuration directory recorded in it.
fn global_settings_row(
    site: &Site,
    named: Option<&ConfigDir>,
) -> Result<Option<Row>, Box<Message>> {
    let file = PathBuf::from(&site.name).join(SETTINGS);
    let existing = site.read(&file)?;
    if existing.is_none() && has_entries(&site.notebook) {
        return Err(Box::new(Message::GlobalOlderFormat));
    }
    let text = existing.as_deref().unwrap_or(NEW_SETTINGS);
    let mut document: toml_edit::DocumentMut =
        text.parse().map_err(|error: toml_edit::TomlError| {
            let line = error
                .span()
                .map_or(1, |span| text[..span.start].matches('\n').count() + 1);
            Box::new(Message::BadConfig {
                file: SettingsFile::Team,
                directory: site.name.clone(),
                problem: Box::new(ConfigProblem::Malformed { line }),
            })
        })?;
    let mut facts = Vec::new();
    if let (Some(named), Some(home)) = (named, &site.home) {
        match named.setting(home) {
            Some(value) => {
                let item = toml_edit::value(value.as_str());
                if document
                    .get(CLAUDE_CONFIG_DIR_KEY)
                    .and_then(toml_edit::Item::as_str)
                    != Some(value.as_str())
                {
                    facts.push(SetupFact::Setting {
                        key: CLAUDE_CONFIG_DIR_KEY.to_owned(),
                        value: item.to_string().trim().to_owned(),
                    });
                }
                document.insert(CLAUDE_CONFIG_DIR_KEY, item);
            }
            None => {
                if document.remove(CLAUDE_CONFIG_DIR_KEY).is_some() {
                    facts.push(SetupFact::SettingRemoved {
                        key: CLAUDE_CONFIG_DIR_KEY.to_owned(),
                    });
                }
            }
        }
    }
    let after = document.to_string();
    if existing.as_deref() == Some(after.as_str()) {
        return Ok(None);
    }
    let mut row = written(site, &file, after, existing.is_some());
    row.facts = facts;
    Ok(Some(row))
}

/// `anb setup --global --remove`: the link that hands the global
/// notebook's rules to Claude Code in every project of the machine. The
/// global notebook stays.
#[must_use]
pub fn global_removal(site: &Site) -> Setup {
    let mut setup = Setup::new(&site.repository);
    for change in ClaudeCode.unlinking(&site.directories(), LinkPlace::Home) {
        setup.push(with_variable(site, link_row(site, change, LinkPlace::Home)));
    }
    setup
}

/// For `anb migrate`: anb's parts of 0.10 rewritten as setup writes
/// them, for the agents that had them, and nothing for any other, written
/// nowhere until [`Setup::write`]. The removal of 0.10's parts is planned
/// first and the installation reads the repository as that removal leaves
/// it. The notebook's own files are the migration's to write, so no row
/// names them. No row where 0.10 had installed nothing. Every refusal
/// comes from here, so `anb migrate` plans this before it writes anything.
///
/// # Errors
/// As [`changes`].
pub fn migration(site: &Site) -> Result<Setup, Box<Message>> {
    let mut setup = Setup::new(&site.repository);
    let agents = version_0_10::installed(site)?;
    if agents.is_empty() {
        return Ok(setup);
    }
    let cleanup = version_0_10::removal(site)?;
    let repository = Repository::on_disk(&site.repository).with(&cleanup);
    let plan = Plan {
        agents,
        level: None,
        rules: None,
        forges: Vec::new(),
        git_hook: false,
        extends: Vec::new(),
        found: Vec::new(),
        found_nothing: false,
    };
    let settings = PathBuf::from(&site.name).join(SETTINGS);
    let text = site
        .read(&settings)?
        .unwrap_or_else(|| NEW_SETTINGS.to_owned());
    let delivery = settings::team(
        &text,
        &WorkingTree::open(site.repository.clone()),
        &site.name,
    )
    .delivery;
    install(site, &repository, &plan, &delivery, &mut setup)?;
    for change in cleanup.into_iter().rev() {
        let file = site.shown(&change.file);
        match setup.rows.iter_mut().find(|later| later.file == file) {
            Some(later) => {
                if change.part == Part::Block {
                    later.facts.push(SetupFact::EarlierLineRemoved);
                }
                later.changes.insert(0, change);
            }
            None => setup.rows.insert(0, Row::of(site, change)),
        }
    }
    Ok(setup)
}

/// The agents whose own parts are in the repository: Claude Code's hook
/// entries, skill or block in its own file, Codex's hook entries, Pi's
/// extension. The block in `AGENTS.md` names no agent by itself.
fn installed(site: &Site) -> Result<Vec<Agent>, Box<Message>> {
    let repository = Repository::on_disk(&site.repository);
    let mut agents = Vec::new();
    for agent in [Agent::ClaudeCode, Agent::Codex, Agent::Pi] {
        let own = agent
            .harness()
            .removal(&repository)?
            .into_iter()
            .any(|change| {
                change.present
                    && (change.part != Part::Block || change.file != Path::new("AGENTS.md"))
            });
        let skill = agent == Agent::ClaudeCode
            && agent
                .skill()
                .is_some_and(|directory| managed_skill(site, directory));
        if own || skill {
            agents.push(agent);
        }
    }
    Ok(agents)
}

const SETTINGS: &str = "config.toml";
const NEW_SETTINGS: &str = "format = 2\n";

/// The row of the team's settings file with the keys the options name,
/// and the delivery those settings give.
fn settings_row(site: &Site, plan: &Plan) -> Result<(Row, Delivery), Box<Message>> {
    let file = PathBuf::from(&site.name).join(SETTINGS);
    let existing = site.read(&file)?;
    if existing.is_none() && has_entries(&site.notebook) {
        return Err(Box::new(Message::OlderFormat));
    }
    let mut document = settings_document(site, existing.as_deref().unwrap_or(NEW_SETTINGS))?;
    let tree = WorkingTree::open(site.repository.clone());
    let mut facts: Vec<SetupFact> = raise_min_version(&mut document).into_iter().collect();
    facts.extend(level_settings(&mut document, plan.level));
    if let Some(rules) = plan.rules {
        let word = match rules {
            RulesDelivery::List => "list",
            RulesDelivery::Native => "native",
            RulesDelivery::Off => "off",
        };
        set_delivery(&mut document, RULES, toml_edit::value(word));
        facts.push(SetupFact::Setting {
            key: format!("{DELIVERY}.{RULES}"),
            value: format!("\"{word}\""),
        });
    }
    for path in &plan.extends {
        let refused = |problem| {
            Box::new(Message::BadConfig {
                file: SettingsFile::Extended(path.clone()),
                directory: site.name.clone(),
                problem: Box::new(problem),
            })
        };
        let table = match settings::extended(&tree, path) {
            Content::Table { table, .. } => table,
            Content::Malformed { line } => return Err(refused(ConfigProblem::Malformed { line })),
            Content::Missing | Content::Unreadable => return Err(refused(ConfigProblem::Missing)),
        };
        let extends = document[EXTENDS].or_insert(toml_edit::value(toml_edit::Array::new()));
        if let Some(list) = extends.as_array_mut()
            && !list.iter().any(|item| item.as_str() == Some(path))
        {
            list.push(path.as_str());
            facts.push(SetupFact::Setting {
                key: EXTENDS.to_owned(),
                value: list.to_string().trim().to_owned(),
            });
            if let Some(Value::Table(fields)) = table.get(FIELDS)
                && !fields.is_empty()
            {
                facts.push(SetupFact::FieldsDeclared {
                    fields: fields.keys().cloned().collect(),
                });
            }
        }
    }
    let after = document.to_string();
    let delivery = settings::team(&after, &tree, &site.name).delivery;
    let row = if existing.as_deref() == Some(after.as_str()) {
        Row::new(site.shown(&file), SetupAction::Unchanged, true, Vec::new())
    } else {
        let mut row = written(site, &file, after, existing.is_some());
        row.facts = facts;
        row
    };
    Ok((row, delivery))
}

/// The team's settings `text`, refused unless it parses and names this
/// format.
fn settings_document(site: &Site, text: &str) -> Result<toml_edit::DocumentMut, Box<Message>> {
    let document: toml_edit::DocumentMut =
        text.parse().map_err(|error: toml_edit::TomlError| {
            let line = error
                .span()
                .map_or(1, |span| text[..span.start].matches('\n').count() + 1);
            Box::new(Message::BadConfig {
                file: SettingsFile::Team,
                directory: site.name.clone(),
                problem: Box::new(ConfigProblem::Malformed { line }),
            })
        })?;
    match document.get("format").and_then(toml_edit::Item::as_integer) {
        Some(format) if format > i64::from(FORMAT) => Err(Box::new(Message::NewerFormat {
            format: u32::try_from(format).unwrap_or(u32::MAX),
        })),
        Some(format) if format == i64::from(FORMAT) => Ok(document),
        _ => Err(Box::new(Message::OlderFormat)),
    }
}

/// Whether the directory `notebook` holds anything. A notebook that holds
/// something and no `config.toml` is one 0.10 wrote, since every notebook
/// of format 2 has `config.toml` from its first `setup` or `migrate`.
fn has_entries(notebook: &Path) -> bool {
    fs::read_dir(notebook).is_ok_and(|mut entries| entries.next().is_some())
}

/// Sets `min-version` in `document` to this anb's version where it is
/// missing, older or not a version. A newer one never reaches here: a
/// setup by an older anb is refused before it plans anything.
fn raise_min_version(document: &mut toml_edit::DocumentMut) -> Option<SetupFact> {
    let version = update::version();
    let was = document.get(MIN_VERSION).map(|item| {
        item.as_str()
            .map_or_else(|| item.to_string(), str::to_owned)
    });
    if was.as_deref().and_then(|was| Version::parse(was).ok()) == Some(version.clone()) {
        return None;
    }
    document.insert(MIN_VERSION, toml_edit::value(version.to_string()));
    Some(SetupFact::MinVersion {
        version: version.to_string(),
        was,
    })
}

/// Writes the starting point `level` into `document`: `session` switches
/// the first touch off, `full` removes that key. Both remove the prompt's
/// key, which is off by default.
fn level_settings(document: &mut toml_edit::DocumentMut, level: Option<Level>) -> Vec<SetupFact> {
    let Some(level) = level else {
        return Vec::new();
    };
    let removed = |key: &str| SetupFact::SettingRemoved {
        key: format!("{DELIVERY}.{key}"),
    };
    let mut facts = Vec::new();
    match level {
        Level::Session => {
            set_delivery(document, FIRST_TOUCH, toml_edit::value(false));
            facts.push(SetupFact::Setting {
                key: format!("{DELIVERY}.{FIRST_TOUCH}"),
                value: "false".to_owned(),
            });
        }
        Level::Full if remove_setting(document, FIRST_TOUCH) => facts.push(removed(FIRST_TOUCH)),
        Level::Full => {}
    }
    if remove_setting(document, PROMPT) {
        facts.push(removed(PROMPT));
    }
    facts
}

/// The level the team's settings at `site` hold while the prompt is unset
/// or `false`: `full` where the first touch is unset, `session` where it
/// is `false`. Any other mix is `None`, which no level writes.
#[must_use]
pub fn level(site: &Site) -> Option<Level> {
    let file = PathBuf::from(&site.name).join(SETTINGS);
    let text = site.read(&file).ok()?.unwrap_or_default();
    let document: toml_edit::DocumentMut = text.parse().ok()?;
    let value = |key: &str| {
        document
            .get(DELIVERY)
            .and_then(|delivery| delivery.get(key))
            .map(toml_edit::Item::as_bool)
    };
    match (value(FIRST_TOUCH), value(PROMPT)) {
        (None, None | Some(Some(false))) => Some(Level::Full),
        (Some(Some(false)), None | Some(Some(false))) => Some(Level::Session),
        _ => None,
    }
}

const MIN_VERSION: &str = "min-version";
const DELIVERY: &str = "delivery";
const FIRST_TOUCH: &str = "first-touch";
const PROMPT: &str = "prompt";
const RULES: &str = "rules";
const EXTENDS: &str = "extends";
const FIELDS: &str = "fields";

/// Sets `delivery.<key>`, in a `[delivery]` table where the file has
/// none.
fn set_delivery(document: &mut toml_edit::DocumentMut, key: &str, value: toml_edit::Item) {
    let delivery = document.entry(DELIVERY).or_insert(toml_edit::table());
    if let Some(table) = delivery.as_table_like_mut() {
        table.insert(key, value);
    }
}

/// Removes `delivery.<key>`, and the `delivery` table when it is left
/// empty. Whether the key was there.
fn remove_setting(document: &mut toml_edit::DocumentMut, key: &str) -> bool {
    let Some(delivery) = document
        .get_mut(DELIVERY)
        .and_then(toml_edit::Item::as_table_like_mut)
    else {
        return false;
    };
    let removed = delivery.remove(key).is_some();
    if delivery.is_empty() {
        document.remove(DELIVERY);
    }
    removed
}

/// The notebook's `.gitignore`, written when it is missing.
fn gitignore_row(site: &Site) -> Result<Row, Box<Message>> {
    let file = PathBuf::from(&site.name).join(".gitignore");
    Ok(match site.read(&file)? {
        Some(_) => Row::new(site.shown(&file), SetupAction::Unchanged, true, Vec::new()),
        None => written(site, &file, "local/\n".to_owned(), false),
    })
}

/// The row of `file` written whole with `text`.
fn written(site: &Site, file: &Path, text: String, present: bool) -> Row {
    Row::new(
        site.shown(file),
        SetupAction::Wrote,
        present,
        vec![Change {
            file: file.to_path_buf(),
            edit: Edit::Wrote,
            present,
            part: Part::File,
            after: After::Text(text),
        }],
    )
}

/// The row of `file` removed whole.
fn deletion(site: &Site, file: &Path) -> Row {
    Row::new(
        site.shown(file),
        SetupAction::Removed,
        true,
        vec![Change {
            file: file.to_path_buf(),
            edit: Edit::Removed,
            present: true,
            part: Part::File,
            after: After::Deleted,
        }],
    )
}

/// Whether `text` has the line `managed-by: anb` in its frontmatter.
fn managed(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("---\n") else {
        return false;
    };
    rest.lines()
        .take_while(|line| *line != "---")
        .any(|line| line.trim() == "managed-by: anb")
}

fn managed_skill(site: &Site, directory: &str) -> bool {
    fs::read_to_string(site.repository.join(directory).join("SKILL.md"))
        .is_ok_and(|text| managed(&text))
}

/// The reference skill in `directory`, written where it is anb's or
/// missing. A file of the skill of 0.10 that the skill no longer has is
/// removed.
fn skill_row(site: &Site, directory: &str) -> Result<Row, Box<Message>> {
    let root = Path::new(directory);
    let present = match site.read(&root.join("SKILL.md"))? {
        Some(text) if !managed(&text) => {
            return Err(Box::new(Message::SkillNotManaged {
                directory: format!("{directory}/"),
            }));
        }
        existing => existing.is_some(),
    };
    let mut changes = Vec::new();
    for (file, text) in Skill::render().files() {
        let path = root.join(file);
        if site.read(&path)?.as_deref() != Some(text) {
            changes.push(Change {
                file: path,
                edit: Edit::Wrote,
                present,
                part: Part::File,
                after: After::Text(text.to_owned()),
            });
        }
    }
    for file in version_0_10::SKILL_FILES {
        let path = root.join(file);
        if present && site.read(&path)?.is_some() {
            changes.push(Change {
                file: path,
                edit: Edit::Removed,
                present,
                part: Part::File,
                after: After::Deleted,
            });
        }
    }
    let action = if changes.is_empty() {
        SetupAction::Unchanged
    } else {
        SetupAction::Wrote
    };
    Ok(Row::new(format!("{directory}/"), action, present, changes))
}

/// The removal of the skill in `directory` when it is anb's: the files
/// `files` names, or with none the reference skill's, then the directory
/// where nothing else is left in it.
fn skill_removal_row(site: &Site, directory: &str, files: &[&str]) -> Result<Row, Box<Message>> {
    let root = Path::new(directory);
    let mut row = Row::new(
        format!("{directory}/"),
        SetupAction::Unchanged,
        false,
        Vec::new(),
    );
    if !managed_skill(site, directory) {
        return Ok(row);
    }
    let skill = Skill::render();
    let mut names: Vec<&str> = if files.is_empty() {
        skill.files().map(|(file, _)| file).collect()
    } else {
        files.to_vec()
    };
    names.extend(version_0_10::SKILL_FILES);
    for file in names {
        let path = root.join(file);
        if site.read(&path)?.is_some() {
            row.changes.push(Change {
                file: path,
                edit: Edit::Removed,
                present: true,
                part: Part::File,
                after: After::Deleted,
            });
        }
    }
    row.action = SetupAction::Removed;
    row.present = true;
    row.emptied = vec![root.join("references"), root.to_path_buf()];
    Ok(row)
}

/// The removal of the atlas skill of 0.10 wherever it is anb's.
fn atlas_rows(site: &Site) -> Result<Vec<Row>, Box<Message>> {
    let mut rows = Vec::new();
    for directory in version_0_10::ATLAS_DIRECTORIES {
        let row = skill_removal_row(site, directory, &version_0_10::ATLAS_FILES)?;
        if row.action == SetupAction::Removed {
            rows.push(row);
        }
    }
    Ok(rows)
}

/// The links that hand the rule directories to Claude Code, written with
/// `delivery.rules = "native"`, taken out when `--rules` names another
/// value; and the line that keeps the link to personal rules out of git.
fn rule_link_rows(
    site: &Site,
    plan: &Plan,
    rules: RulesDelivery,
    setup: &mut Setup,
) -> Result<(), Box<Message>> {
    let directories = site.directories();
    match (plan.rules, rules) {
        (Some(RulesDelivery::List | RulesDelivery::Off), _) => {
            for change in ClaudeCode.unlinking(&directories, LinkPlace::Project) {
                setup.push(Row::of(site, change));
            }
            setup.extend(exclude_row(site, false)?);
        }
        (_, RulesDelivery::Native) => {
            let claude = plan.agents.contains(&Agent::ClaudeCode)
                || installed(site)?.contains(&Agent::ClaudeCode);
            if !claude {
                return match plan.rules {
                    Some(_) => Err(Box::new(Message::NoClaudeCode)),
                    None => Ok(()),
                };
            }
            if !git::makes_links(&site.repository) {
                return Err(Box::new(Message::NoLinks));
            }
            for change in ClaudeCode.linking(&directories, LinkPlace::Project)? {
                setup.push(link_row(site, change, LinkPlace::Project));
            }
            setup.extend(exclude_row(site, true)?);
            let failure = site
                .claude_config_dir
                .as_ref()
                .zip(site.home.as_deref())
                .and_then(|(config_dir, home)| config_dir.failure(home));
            for change in ClaudeCode.linking(&directories, LinkPlace::Home)? {
                let row = match failure {
                    Some(failure) => skipped_row(site, &change, failure),
                    None => link_row(site, change, LinkPlace::Home),
                };
                setup.push(with_variable(site, row));
            }
        }
        _ => {}
    }
    Ok(())
}

/// The row of the link `change` would write into Claude Code's
/// configuration directory, which setup leaves out because the directory
/// is not one: a teammate who does not use Claude Code gets no `~/.claude`.
fn skipped_row(site: &Site, change: &Change, failure: ConfigDirFailure) -> Row {
    let mut row = Row::new(
        site.shown(&change.file),
        SetupAction::Skipped,
        false,
        Vec::new(),
    );
    if let Some(config_dir) = &site.claude_config_dir {
        row.facts.push(SetupFact::NotClaudeConfigDir {
            directory: site.shown(&config_dir.path),
            failure,
        });
    }
    row
}

/// `row`, of the link in Claude Code's configuration directory, with the
/// fact that `CLAUDE_CONFIG_DIR` names another directory. Setup never links
/// where the variable points; this fact is the one place it is read.
fn with_variable(site: &Site, mut row: Row) -> Row {
    let value = std::env::var(CLAUDE_CONFIG_DIR_VARIABLE).unwrap_or_default();
    let (Some(home), Some(config_dir), Ok(working)) = (
        site.home.as_deref(),
        site.claude_config_dir.as_ref(),
        std::env::current_dir(),
    ) else {
        return row;
    };
    if !value.is_empty()
        && ConfigDir::named(Path::new(&value), home, &working).path != config_dir.path
    {
        row.facts.push(SetupFact::ConfigDirVariable { value });
    }
    row
}

const CLAUDE_CONFIG_DIR_VARIABLE: &str = "CLAUDE_CONFIG_DIR";

/// The row of a link at `place`, with the rules behind it when it is
/// written.
fn link_row(site: &Site, change: Change, place: LinkPlace) -> Row {
    let Part::Link { target } = &change.part else {
        return Row::of(site, change);
    };
    let target = target.clone();
    let personal = target.ends_with("local/rules");
    let mut row = Row::of(site, change);
    if row.action == SetupAction::Linked {
        row.facts = rule_facts(&target, personal, place == LinkPlace::Home);
    }
    row
}

/// What Claude Code loads from the rules in `directory`: the rules that
/// name no path in every session, with the characters of their files, and
/// those that name one with the files they name.
fn rule_facts(directory: &Path, personal: bool, home: bool) -> Vec<SetupFact> {
    let (mut without, mut characters, mut with) = (0, 0, 0);
    for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
        let path = entry.path();
        let (Some(stem), Some("md")) = (
            path.file_stem().and_then(|stem| stem.to_str()),
            path.extension().and_then(|extension| extension.to_str()),
        ) else {
            continue;
        };
        let (Ok(name), Ok(text)) = (Name::parse(stem), fs::read_to_string(&path)) else {
            continue;
        };
        let Ok(record) = Record::parse(name, &text) else {
            continue;
        };
        if record.paths().is_empty() {
            without += 1;
            characters += text.chars().count();
        } else {
            with += 1;
        }
    }
    let mut facts = Vec::new();
    if without > 0 {
        facts.push(SetupFact::RulesWithoutPaths {
            count: without,
            characters,
            home,
        });
    }
    if with > 0 {
        facts.push(SetupFact::RulesWithPaths { count: with });
    }
    if facts.is_empty() {
        facts.push(SetupFact::NoRules { personal });
    }
    facts
}

/// The line of `.git/info/exclude` that keeps this machine's link to
/// personal rules out of git, added with `add`, else taken out. `None`
/// without git.
fn exclude_row(site: &Site, add: bool) -> Result<Option<Row>, Box<Message>> {
    let Some(file) = git::git_path(&site.repository, "info/exclude") else {
        return Ok(None);
    };
    let existing = site.read(&file)?.unwrap_or_default();
    let present = existing.lines().any(|line| line.trim() == EXCLUDED);
    let text = match (add, present) {
        (true, false) if existing.is_empty() || existing.ends_with('\n') => {
            format!("{existing}{EXCLUDED}\n")
        }
        (true, false) => format!("{existing}\n{EXCLUDED}\n"),
        (false, true) => existing
            .split_inclusive('\n')
            .filter(|line| line.trim() != EXCLUDED)
            .collect(),
        _ => {
            return Ok(Some(Row::new(
                site.shown(&file),
                SetupAction::Unchanged,
                present,
                Vec::new(),
            )));
        }
    };
    let mut row = written(site, &file, text, present);
    row.facts = vec![SetupFact::Line {
        line: EXCLUDED.to_owned(),
    }];
    if !add {
        row.action = SetupAction::Removed;
    }
    Ok(Some(row))
}

/// The link to the notebook's personal rules, from the repository root.
const EXCLUDED: &str = "/.claude/rules/agent-notebook-local";

/// The CI job of `forge`, which is anb's by its name.
fn job_row(site: &Site, forge: Forge) -> Result<Row, Box<Message>> {
    let file = Path::new(forge.file());
    let job = forge.job();
    let existing = site.read(file)?;
    let mut row = if existing.as_deref() == Some(job.as_str()) {
        Row::new(site.shown(file), SetupAction::Unchanged, true, Vec::new())
    } else {
        written(site, file, job, existing.is_some())
    };
    if forge == Forge::Gitlab {
        row.facts.push(SetupFact::Include {
            line: format!("include: {}", forge.file()),
        });
    }
    Ok(row)
}

/// The line by which the pre-push hook is anb's.
const PRE_PUSH_MARK: &str = "# managed-by: anb";

/// The hook git runs before a push: the check, whose exit code of 1 on an
/// error stops the push.
const PRE_PUSH: &str = "#!/bin/sh\n# managed-by: anb\nexec anb check\n";

fn managed_pre_push(text: &str) -> bool {
    text.lines().any(|line| line.trim() == PRE_PUSH_MARK)
}

/// What a hook anb did not write needs to run the check as well.
const PRE_PUSH_LINE: &str = "anb check || exit 1";

/// The pre-push hook of this clone, refused where a hook anb did not write
/// stands.
fn pre_push_row(site: &Site) -> Result<Row, Box<Message>> {
    let directory = || site.repository.display().to_string();
    let file = match git::hook_path(&site.repository, "hooks/pre-push") {
        GitPath::Found(file) => file,
        GitPath::NoRepository => {
            return Err(Box::new(Message::NoRepositoryForHook {
                directory: directory(),
            }));
        }
        GitPath::Unanswered { detail } => {
            return Err(Box::new(Message::GitUnansweredForHook {
                directory: directory(),
                detail,
            }));
        }
    };
    let existing = site.read(&file)?;
    if let Some(text) = &existing
        && !managed_pre_push(text)
    {
        return Err(Box::new(Message::NotManaged {
            file: site.shown(&file),
            entry: PRE_PUSH_LINE.to_owned(),
        }));
    }
    if existing.as_deref() == Some(PRE_PUSH) {
        return Ok(Row::new(
            site.shown(&file),
            SetupAction::Unchanged,
            true,
            Vec::new(),
        ));
    }
    let mut row = written(site, &file, PRE_PUSH.to_owned(), existing.is_some());
    row.executable = true;
    Ok(row)
}
