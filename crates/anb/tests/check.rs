//! `anb check` run as a person or a CI job runs it: the binary in a git
//! repository that holds a format 2 notebook.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

const OLD: &str = "src/catalog/price-list.service.ts";
const NEW: &str = "src/pricing/price-catalog.service.ts";
const RULE: &str = ".agent-notebook/rules/decision.price-change-leaves-placed-orders.md";

/// A git repository in a temporary directory, with the notebook's settings
/// saying format 2.
struct Repository {
    dir: TempDir,
}

impl Repository {
    fn new() -> Self {
        let repository = Repository {
            dir: TempDir::new().unwrap(),
        };
        repository.git(&["init", "--quiet", "--initial-branch=main"]);
        repository.write(".agent-notebook/config.toml", "format = 2\n");
        repository
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.root().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn git(&self, args: &[&str]) -> String {
        git_in(self.root(), args)
    }

    /// Commits every change as `author` on `date`, and answers the commit's
    /// abbreviated hash as git prints it.
    fn commit(&self, author: &str, date: &str, subject: &str) -> String {
        self.git(&["add", "--all"]);
        let stamp = format!("{date}T12:00:00+00:00");
        let committed = Command::new("git")
            .current_dir(self.root())
            .args(["commit", "--quiet", "--no-gpg-sign", "--message", subject])
            .env("GIT_AUTHOR_NAME", author)
            .env("GIT_AUTHOR_EMAIL", "author@example.com")
            .env("GIT_AUTHOR_DATE", &stamp)
            .env("GIT_COMMITTER_NAME", author)
            .env("GIT_COMMITTER_EMAIL", "author@example.com")
            .env("GIT_COMMITTER_DATE", &stamp)
            .output()
            .unwrap();
        assert!(committed.status.success(), "{committed:?}");
        self.git(&["log", "-1", "--format=%h"]).trim().to_owned()
    }

    fn anb(&self, args: &[&str]) -> Output {
        anb_in(self.root(), args)
    }
}

fn git_in(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("HOME", dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn anb_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_anb"))
        .current_dir(dir)
        .args(args)
        .env("HOME", dir)
        .env_remove("ANB_NOTEBOOK")
        .env_remove("NO_COLOR")
        .output()
        .expect("the binary runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

/// Ten lines of which a rename keeps seven: git reports the pair 70% similar.
fn service(first_words: [&str; 3]) -> String {
    let mut text = String::new();
    for number in 1..=10 {
        let words = first_words
            .get(number - 1)
            .map_or(format!("value number {number} of"), |words| {
                (*words).to_owned()
            });
        let _ = writeln!(
            text,
            "export const line{number} = '{words} the price list';"
        );
    }
    text
}

/// Notes that fill a notebook: `bound` of them are bound to the README,
/// which stays where it is.
fn fill(repository: &Repository, count: usize, bound: usize) {
    repository.write("README.md", "The repository.\n");
    for number in 1..=count {
        let paths = if number <= bound {
            "paths:\n  - README.md\n"
        } else {
            ""
        };
        repository.write(
            &format!(".agent-notebook/notes/note.filler-{number}.md"),
            &format!(
                "---\ntitle: Filler note {number}\nauthor: Alice Baker\ncreated: 2026-10-01\n{paths}---\nA note.\n"
            ),
        );
    }
}

/// A rule bound to a file that a later commit renamed, in a notebook of 48
/// records with 12 bindings.
fn renamed_file() -> (Repository, String) {
    let repository = Repository::new();
    fill(&repository, 47, 11);
    repository.write(
        ".agent-notebook/archive/notes/note.retired-meter.md",
        "---\ntitle: The retired meter\nauthor: Alice Baker\ncreated: 2026-09-01\npaths:\n  - README.md\n---\nAn archived note.\n",
    );
    repository.write(
        OLD,
        &service([
            "value number 1 of",
            "value number 2 of",
            "value number 3 of",
        ]),
    );
    repository.write(
        RULE,
        &format!(
            "---\ntitle: A price changed in the catalog leaves the totals of placed orders as they were\nauthor: Bob Carter\ncreated: 2026-10-26\ntags: pricing\npaths:\n  - {OLD}\n---\nA price the shop owner changes applies from the next order on.\n"
        ),
    );
    repository.commit("Bob Carter", "2026-10-26", "remember the rule");
    fs::create_dir_all(repository.root().join("src/pricing")).unwrap();
    repository.git(&["mv", OLD, NEW]);
    repository.write(
        NEW,
        &service(["changed one in", "changed two in", "changed three in"]),
    );
    let rename = repository.commit("Alice Baker", "2026-10-26", "move prices into pricing");
    (repository, rename)
}

mod a_renamed_file {
    use super::*;

    #[test]
    fn prints_the_renamed_file_the_way_rustc_prints_a_diagnostic() {
        let (repository, rename) = renamed_file();
        let checked = repository.anb(&["check"]);
        assert_eq!(
            stdout(&checked),
            format!(
                "error[moved]: the bound file was renamed
 --> {RULE}:7:5
  |
7 |   - {OLD}
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ now {NEW}
  |
  = note: renamed in {rename} (Alice Baker, 2026-10-26), 70% similar
  = help: `anb check --fix` rewrites the path; read the rule first if the rename changed what it covers

     Summary 48 records, 12 bindings: 1 error, 0 warnings
             1 error can be fixed with `anb check --fix`
"
            )
        );
    }

    #[test]
    fn prints_one_line_for_it_in_the_concise_format() {
        let (repository, _) = renamed_file();
        let checked = repository.anb(&["check", "--output-format", "concise"]);
        assert_eq!(
            stdout(&checked),
            format!(
                "{RULE}:7:5: error[moved] the bound file was renamed to {NEW}
     Summary 48 records, 12 bindings: 1 error, 0 warnings
             1 error can be fixed with `anb check --fix`
"
            )
        );
    }

    #[test]
    fn is_repaired_by_fix_which_rewrites_the_path() {
        let (repository, _) = renamed_file();
        let fixed = repository.anb(&["check", "--fix"]);
        assert_eq!(
            stdout(&fixed),
            format!(
                "       Fixed decision.price-change-leaves-placed-orders
             {OLD} -> {NEW}
     Summary 48 records, 12 bindings: no errors
"
            )
        );
        assert_eq!(fixed.status.code(), Some(0));
        let rule = fs::read_to_string(repository.root().join(RULE)).unwrap();
        assert!(rule.contains(&format!("  - {NEW}\n")), "{rule}");
    }
}

/// A decision bound to `pages/[id].tsx`, written escaped as `anb add`
/// writes it, and a later commit that renamed the file.
mod a_renamed_file_whose_name_holds_glob_characters {
    use super::*;

    const DECISION: &str = ".agent-notebook/decisions/decision.product-pages-are-routes.md";

    fn renamed() -> Repository {
        let repository = Repository::new();
        repository.write("pages/[id].tsx", "export default function Product() {}\n");
        repository.write(
            DECISION,
            "---\ntitle: Product pages are routes\nauthor: Alice Baker\ncreated: 2026-11-02\npaths:\n  - pages/\\[id\\].tsx\n---\n",
        );
        repository.commit("Alice Baker", "2026-11-02", "remember the decision");
        fs::create_dir_all(repository.root().join("routes")).unwrap();
        repository.git(&["mv", "pages/[id].tsx", "routes/[id].tsx"]);
        repository.commit("Bob Carter", "2026-11-03", "move pages into routes");
        repository
    }

    #[test]
    fn is_reported_moved() {
        let repository = renamed();
        let checked = repository.anb(&["check", "--output-format", "concise"]);
        assert!(
            stdout(&checked).starts_with(&format!(
                "{DECISION}:6:5: error[moved] the bound file was renamed to routes/[id].tsx\n"
            )),
            "{checked:?}"
        );
    }

    #[test]
    fn is_repaired_by_fix_which_writes_the_new_path_escaped() {
        let repository = renamed();
        let fixed = repository.anb(&["check", "--fix"]);
        assert_eq!(fixed.status.code(), Some(0), "{fixed:?}");
        let decision = fs::read_to_string(repository.root().join(DECISION)).unwrap();
        assert!(decision.contains("  - routes/\\[id\\].tsx\n"), "{decision}");
    }
}

/// A committed note that links to one working file of a task and is bound
/// to another, on a machine where neither exists.
mod a_committed_record_that_names_files_under_local {
    use super::*;

    const NOTE: &str = ".agent-notebook/notes/note.carrier-rates.md";
    const RATES: &str = ".agent-notebook/local/files/task.compare-carriers/rates.csv";
    const QUOTES: &str = ".agent-notebook/local/files/task.compare-carriers/quotes.md";

    #[test]
    fn is_a_local_reference_at_the_line_of_each_and_nothing_else() {
        let repository = Repository::new();
        repository.write(
            NOTE,
            &format!(
                "---\ntitle: Carrier rates\nauthor: Alice Baker\ncreated: 2026-11-21\nlinks:\n  - {RATES}\npaths:\n  - {QUOTES}\n---\n"
            ),
        );
        let checked = repository.anb(&["check", "--output-format", "concise"]);
        assert_eq!(
            stdout(&checked),
            format!(
                "{NOTE}:6:5: error[local-reference] a committed record refers to {RATES}, which exists only under local/
{NOTE}:8:5: error[local-reference] a committed record refers to {QUOTES}, which exists only under local/
     Summary 1 record, 1 binding: 2 errors, 0 warnings
"
            )
        );
    }
}

mod a_diagnostic_of_the_full_format {
    use super::*;

    const DECISION: &str = ".agent-notebook/decisions/decision.git-answers-in-two-seconds.md";

    #[test]
    fn names_the_commits_that_changed_bound_lines() {
        let repository = Repository::new();
        repository.write("crates/anb/src/git.rs", "pub const DEADLINE: u64 = 2;\n");
        repository.write(
            ".agent-notebook/tasks/task.check-asks-git-for-renames.md",
            "---\ntitle: The check asks git for renames\nauthor: Alice Baker\ncreated: 2026-12-03\n---\n",
        );
        repository.write(
            DECISION,
            "---\ntitle: A git call that does not answer in two seconds is abandoned\nauthor: Alice Baker\nagent: claude-code\ncreated: 2026-12-03\ntask: task.check-asks-git-for-renames\npaths:\n  - path: crates/anb/src/git.rs#L29-L35\n    checksum: 0e574e0c0e6a14d3\n---\nEvery git subprocess runs under one deadline of two seconds.\n",
        );
        let base = repository.commit("Alice Baker", "2026-12-03", "decide the deadline");
        repository.write("crates/anb/src/git.rs", "pub const DEADLINE: u64 = 5;\n");
        let raised = repository.commit(
            "Alice Baker",
            "2026-12-09",
            "raise the git deadline to five seconds",
        );
        let checked = repository.anb(&["check"]);
        assert_eq!(
            stdout(&checked),
            format!(
                "error[modified]: the bound lines have changed
 --> {DECISION}:9:15
  |
8 |   - path: crates/anb/src/git.rs#L29-L35
9 |     checksum: 0e574e0c0e6a14d3
  |               ^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: crates/anb/src/git.rs changed in 1 commit since the decision was written: {raised} (Alice Baker, 2026-12-09) raise the git deadline to five seconds
  = help: `git diff {base} HEAD -- crates/anb/src/git.rs` shows the change
  = help: if the decision still holds, run `anb bind decision.git-answers-in-two-seconds 'crates/anb/src/git.rs#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 2 records, 1 binding: 1 error, 0 warnings
"
            )
        );
    }

    #[test]
    fn names_the_commit_that_deleted_a_bound_file() {
        let repository = Repository::new();
        let constants = "src/currency/currency.constants.ts";
        repository.write(constants, "export const CURRENCY = 'EUR';\n");
        repository.write(
            ".agent-notebook/notes/note.currency-primitives.md",
            &format!(
                "---\ntitle: Currency primitives\nauthor: Bob Carter\ncreated: 2026-11-01\ntags: currency\npaths:\n  - {constants}\n---\nThe currency constants.\n"
            ),
        );
        repository.commit("Bob Carter", "2026-11-01", "note the primitives");
        repository.git(&["rm", "--quiet", constants]);
        let removed = repository.commit("Bob Carter", "2026-11-20", "drop the constants");
        let checked = repository.anb(&["check"]);
        assert_eq!(
            stdout(&checked),
            format!(
                "error[deleted]: the bound file no longer exists
 --> .agent-notebook/notes/note.currency-primitives.md:7:5
  |
7 |   - {constants}
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ deleted in {removed} (Bob Carter, 2026-11-20)
  |
  = help: bind the note to the code that replaced the file, or archive the note

     Summary 1 record, 1 binding: 1 error, 0 warnings
"
            )
        );
    }

    /// The two records are shown in the order the notebook reads them, by
    /// name.
    #[test]
    fn shows_the_second_record_that_supersedes_the_same_one_as_a_second_location() {
        let repository = Repository::new();
        let decision = |slug: &str, title: &str| {
            repository.write(
                &format!(".agent-notebook/decisions/decision.{slug}.md"),
                &format!(
                    "---\ntitle: {title}\nauthor: Alice Baker\ncreated: 2026-11-01\ntags: carriers\nsupersedes: decision.carrier-fallback-order\n---\nThe carriers fall back.\n"
                ),
            );
        };
        decision(
            "carriers-fall-back-by-price",
            "The carriers fall back by price",
        );
        decision(
            "carriers-fall-back-by-speed",
            "The carriers fall back by speed",
        );
        repository.write(
            ".agent-notebook/archive/decisions/decision.carrier-fallback-order.md",
            "---\ntitle: The carriers fall back in a fixed order\nauthor: Alice Baker\ncreated: 2026-10-01\n---\nA fixed order.\n",
        );
        let checked = repository.anb(&["check"]);
        assert_eq!(
            stdout(&checked),
            "error[superseded-twice]: decision.carrier-fallback-order is superseded by two records
 --> .agent-notebook/decisions/decision.carriers-fall-back-by-price.md:6:13
  |
6 | supersedes: decision.carrier-fallback-order
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
 ::: .agent-notebook/decisions/decision.carriers-fall-back-by-speed.md:6:13
  |
6 | supersedes: decision.carrier-fallback-order
  |             ------------------------------- superseded here as well
  |
  = help: decide between them, then write one decision that supersedes both, or archive one

     Summary 2 records, 0 bindings: 1 error, 0 warnings
"
        );
    }

    /// annotate-snippets draws a diagnostic with no excerpt without a gutter.
    #[test]
    fn of_the_rule_list_has_no_excerpt() {
        let repository = Repository::new();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[session-start]\nrules-max-characters = 4000\n",
        );
        for number in 1..=68 {
            // 67 titles of 59 characters and one of 55: 4,008 characters, and
            // 4,212 with the two spaces and the line end of each.
            let width = if number == 68 { 55 } else { 59 };
            let title = format!("Rule {number:02} {}", "x".repeat(width - 8));
            repository.write(
                &format!(".agent-notebook/rules/rule.number-{number}.md"),
                &format!(
                    "---\ntitle: {title}\nauthor: Alice Baker\ncreated: 2026-11-01\n---\nA rule.\n"
                ),
            );
        }
        let checked = repository.anb(&["check"]);
        assert_eq!(
            stdout(&checked),
            "error[rules-over-limit]: the titles of the rules without paths total 4,212 characters; the limit is 4,000
--> .agent-notebook/rules/
 = note: 68 rules have no paths, so every session lists all of them
 = help: bind a rule to the paths it concerns, archive a rule that no longer applies, or raise session-start.rules-max-characters in .agent-notebook/config.toml

     Summary 68 records, 0 bindings: 1 error, 0 warnings
"
        );
    }

    #[test]
    fn suggests_the_declared_field_a_mistyped_one_is_near() {
        let repository = Repository::new();
        repository.write(
            ".agent-notebook/config.toml",
            "format = 2\n\n[fields.priority]\non = [\"task\"]\n",
        );
        repository.write(
            ".agent-notebook/tasks/task.abandoned-cart-loses-coupon.md",
            "---\ntitle: An abandoned cart loses its coupon\nauthor: Alice Baker\nagent: claude-code\nassignee: Alice Baker\ncreated: 2026-11-12\nbranch: fix/abandoned-cart-coupon\ntags: coupons\npriorty: 1\n---\nThe coupon of an abandoned cart is lost.\n",
        );
        let checked = repository.anb(&["check"]);
        assert_eq!(
            stdout(&checked),
            "error[unknown-field]: `priorty` is not a field
 --> .agent-notebook/tasks/task.abandoned-cart-loses-coupon.md:9:1
  |
9 | priorty: 1
  | ^^^^^^^ neither built in nor declared in config.toml
  |
  = help: a declared field has a similar name: `priority`

     Summary 1 record, 0 bindings: 1 error, 0 warnings
"
        );
    }
}

mod the_formats_for_programs {
    use super::*;

    #[test]
    fn json_is_one_typed_message_per_line_in_the_shape_of_the_sample() {
        let (repository, rename) = renamed_file();
        let checked = repository.anb(&["check", "--output-format", "json"]);
        let lines: Vec<serde_json::Value> = stdout(&checked)
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(
            lines,
            [
                serde_json::json!({
                    "code": "moved",
                    "level": "error",
                    "record": "decision.price-change-leaves-placed-orders",
                    "file": RULE,
                    "line": 7,
                    "column": 5,
                    "from": OLD,
                    "to": [NEW],
                    "by": {"commit": rename, "author": "Alice Baker", "date": "2026-10-26"},
                    "similarity": 70,
                }),
                serde_json::json!({
                    "code": "summary",
                    "records": 48,
                    "bindings": 12,
                    "errors": 1,
                    "warnings": 0,
                    "fixable": 1,
                })
            ]
        );
    }

    #[test]
    fn json_ends_with_the_summary_and_a_clean_notebook_prints_it_alone() {
        let repository = Repository::new();
        let checked = repository.anb(&["check", "--json"]);
        assert_eq!(checked.status.code(), Some(0), "{checked:?}");
        let lines: Vec<serde_json::Value> = stdout(&checked)
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(
            lines,
            [serde_json::json!({
                "code": "summary",
                "records": 0,
                "bindings": 0,
                "errors": 0,
                "warnings": 0,
                "fixable": 0,
            })]
        );
    }

    #[test]
    fn sarif_places_the_result_on_the_record_line() {
        let (repository, _) = renamed_file();
        let checked = repository.anb(&["check", "--output-format", "sarif"]);
        let sarif: serde_json::Value = serde_json::from_slice(&checked.stdout).unwrap();
        assert_eq!(sarif["version"], "2.1.0");
        let result = &sarif["runs"][0]["results"][0];
        assert_eq!(result["ruleId"], "moved");
        assert_eq!(result["level"], "error");
        let location = &result["locations"][0]["physicalLocation"];
        assert_eq!(location["artifactLocation"]["uri"], RULE);
        assert_eq!(location["region"]["startLine"], 7);
        assert_eq!(location["region"]["startColumn"], 5);
    }

    #[test]
    fn github_is_a_workflow_command_that_annotates_the_line_then_the_full_report() {
        let (repository, rename) = renamed_file();
        let checked = repository.anb(&["check", "--output-format", "github"]);
        assert_eq!(
            stdout(&checked),
            format!(
                "::group::anb check: 1 annotation
::error file={RULE},line=7,col=5,endColumn=38,title=anb moved::the bound file was renamed to {NEW}%0Arenamed in {rename} (Alice Baker, 2026-10-26), 70%25 similar%0A`anb check --fix` rewrites the path; read the rule first if the rename changed what it covers
::endgroup::
error[moved]: the bound file was renamed
 --> {RULE}:7:5
  |
7 |   - {OLD}
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ now {NEW}
  |
  = note: renamed in {rename} (Alice Baker, 2026-10-26), 70% similar
  = help: `anb check --fix` rewrites the path; read the rule first if the rename changed what it covers

     Summary 48 records, 12 bindings: 1 error, 0 warnings
             1 error can be fixed with `anb check --fix`
"
            )
        );
    }

    #[test]
    fn github_of_a_clean_notebook_is_the_full_report_alone() {
        let repository = Repository::new();
        let checked = repository.anb(&["check", "--output-format", "github"]);
        assert_eq!(stdout(&checked), stdout(&repository.anb(&["check"])));
        assert!(!stdout(&checked).contains("::"), "{}", stdout(&checked));
    }

    #[test]
    fn github_names_the_commit_in_the_annotation() {
        let repository = history::changed_and_deleted();
        let base = repository.git(&["log", "--format=%h", "-1", "HEAD~1"]);
        let base = base.trim();
        let raised = repository.git(&["log", "--format=%h", "-1"]);
        let raised = raised.trim();
        let checked = repository.anb(&["check", "--output-format", "github"]);
        let annotation = stdout(&checked)
            .lines()
            .find(|line| line.contains("title=anb modified::"))
            .unwrap_or_default()
            .to_owned();
        assert!(
            annotation.contains(&format!(
                "::the bound lines have changed%0Asrc/deadline.rs changed in 1 commit since the decision was written: {raised} (Alice Baker, 2026-11-02) raise the deadline%0A`git diff {base} HEAD -- src/deadline.rs` shows the change%0A"
            )),
            "{}",
            stdout(&checked)
        );
    }

    #[test]
    fn gitlab_is_a_code_quality_report() {
        let (repository, rename) = renamed_file();
        let checked = repository.anb(&["check", "--output-format", "gitlab"]);
        let report: serde_json::Value = serde_json::from_slice(&checked.stdout).unwrap();
        let issue = &report[0];
        assert_eq!(
            issue["description"],
            format!(
                "the bound file was renamed\nrenamed in {rename} (Alice Baker, 2026-10-26), 70% similar\n`anb check --fix` rewrites the path; read the rule first if the rename changed what it covers"
            )
        );
        assert_eq!(issue["check_name"], "moved");
        assert_eq!(issue["severity"], "major");
        assert_eq!(issue["location"]["path"], RULE);
        assert_eq!(issue["location"]["lines"]["begin"], 7);
        assert!(
            issue["fingerprint"]
                .as_str()
                .is_some_and(|print| !print.is_empty())
        );
    }

    #[test]
    fn gitlab_fingerprint_stays_when_another_commit_changes_the_file() {
        let repository = history::changed_and_deleted();
        let fingerprints = || {
            let checked = repository.anb(&["check", "--output-format", "gitlab"]);
            let report: serde_json::Value = serde_json::from_slice(&checked.stdout).unwrap();
            report
                .as_array()
                .unwrap()
                .iter()
                .map(|issue| issue["fingerprint"].clone())
                .collect::<Vec<_>>()
        };
        let before = fingerprints();
        repository.write("src/deadline.rs", "pub const DEADLINE: u64 = 9;\n");
        repository.commit("Bob Carter", "2026-11-03", "raise the deadline again");
        assert_eq!(fingerprints(), before);
    }

    #[test]
    fn an_output_file_takes_the_format_and_standard_output_the_full_report() {
        let (repository, _) = renamed_file();
        let checked = repository.anb(&[
            "check",
            "--output-format",
            "gitlab",
            "--output-file",
            "gl-code-quality-report.json",
        ]);
        let report: serde_json::Value = serde_json::from_slice(
            &fs::read(repository.root().join("gl-code-quality-report.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(report[0]["check_name"], "moved");
        assert_eq!(stdout(&checked), stdout(&repository.anb(&["check"])));
    }
}

mod the_exit_code {
    use super::*;

    fn note(repository: &Repository, body: &str) {
        repository.write(
            ".agent-notebook/notes/note.parcel-scale.md",
            &format!("---\ntitle: The parcel scale\nauthor: Alice Baker\ncreated: 2026-11-01\n---\n{body}\n"),
        );
    }

    #[test]
    fn is_0_when_only_warnings_are_left() {
        let repository = Repository::new();
        note(&repository, "It counts what note.parcel-ledger records.");
        let checked = repository.anb(&["check"]);
        assert_eq!(checked.status.code(), Some(0), "{}", stdout(&checked));
        assert!(stdout(&checked).starts_with("warning[missing-mention]"));
        assert!(
            stdout(&checked).ends_with("     Summary 1 record, 0 bindings: 0 errors, 1 warning\n"),
            "{}",
            stdout(&checked)
        );
    }

    #[test]
    fn is_1_when_an_error_is_left() {
        let (repository, _) = renamed_file();
        assert_eq!(repository.anb(&["check"]).status.code(), Some(1));
    }

    #[test]
    fn is_2_when_there_is_no_notebook() {
        let dir = TempDir::new().unwrap();
        git_in(dir.path(), &["init", "--quiet"]);
        let checked = Command::new(env!("CARGO_BIN_EXE_anb"))
            .current_dir(dir.path())
            .arg("check")
            .output()
            .unwrap();
        assert_eq!(checked.status.code(), Some(2));
        assert!(
            String::from_utf8_lossy(&checked.stderr)
                .starts_with("error[no-notebook]: no notebook here"),
            "{checked:?}"
        );
    }

    #[test]
    fn is_2_when_the_command_line_is_wrong() {
        let repository = Repository::new();
        let checked = repository.anb(&["check", "--output-format", "xml"]);
        assert_eq!(checked.status.code(), Some(2));
    }

    #[test]
    fn is_2_when_a_record_cannot_be_read() {
        use std::os::unix::fs::PermissionsExt as _;
        let repository = Repository::new();
        note(&repository, "A note.");
        let record = repository
            .root()
            .join(".agent-notebook/notes/note.parcel-scale.md");
        fs::set_permissions(&record, fs::Permissions::from_mode(0o000)).unwrap();
        let checked = repository.anb(&["check"]);
        assert_eq!(checked.status.code(), Some(2), "{checked:?}");
    }
}

mod history {
    use super::*;

    /// A decision bound to lines that a later commit changed, and a note
    /// bound to lines of a file a later commit deleted.
    pub(super) fn changed_and_deleted() -> Repository {
        let repository = Repository::new();
        repository.write("src/deadline.rs", "pub const DEADLINE: u64 = 2;\n");
        repository.write("src/retired.rs", "pub const RETIRED: bool = true;\n");
        repository.write(
            ".agent-notebook/decisions/decision.deadline.md",
            "---\ntitle: The deadline is two seconds\nauthor: Alice Baker\ncreated: 2026-11-01\npaths:\n  - path: src/deadline.rs#L1\n    checksum: 0e574e0c0e6a14d3\n---\nTwo seconds.\n",
        );
        repository.write(
            ".agent-notebook/notes/note.retired.md",
            "---\ntitle: The retired flag\nauthor: Alice Baker\ncreated: 2026-11-01\npaths:\n  - path: src/retired.rs#L1\n    checksum: 0e574e0c0e6a14d3\n---\nRetired.\n",
        );
        repository.commit("Alice Baker", "2026-11-01", "record the deadline");
        repository.write("src/deadline.rs", "pub const DEADLINE: u64 = 5;\n");
        repository.git(&["rm", "--quiet", "src/retired.rs"]);
        repository.commit("Alice Baker", "2026-11-02", "raise the deadline");
        repository
    }

    fn codes(output: &Output) -> Vec<String> {
        stdout(output)
            .lines()
            .map(|line| {
                let message: serde_json::Value = serde_json::from_str(line).unwrap();
                message["code"].as_str().unwrap().to_owned()
            })
            .collect()
    }

    #[test]
    fn a_clone_of_depth_1_gives_the_same_statuses_without_commit_lines() {
        let full = changed_and_deleted();
        let target = TempDir::new().unwrap();
        let shallow: PathBuf = target.path().join("shallow");
        let url = format!("file://{}", full.root().display());
        git_in(
            target.path(),
            &[
                "clone",
                "--quiet",
                "--depth",
                "1",
                &url,
                shallow.to_str().unwrap(),
            ],
        );
        let in_full = full.anb(&["check", "--output-format", "json"]);
        let in_shallow = anb_in(&shallow, &["check", "--output-format", "json"]);
        assert_eq!(codes(&in_full), ["modified", "deleted", "summary"]);
        assert_eq!(codes(&in_shallow), codes(&in_full));

        let text = stdout(&anb_in(&shallow, &["check"]));
        assert!(!text.contains("deleted in"), "{text}");
        assert!(!text.contains("since the"), "{text}");
        assert_eq!(
            text.matches("= note: history is not available here, so the commit is not named")
                .count(),
            2,
            "{text}"
        );
    }
}

/// `anb check` in `repository` with a `git` first on `PATH` whose script
/// runs `body` and has `$REAL` set to the real git.
#[cfg(unix)]
fn check_with_git(repository: &Repository, body: &str) -> Output {
    use std::os::unix::fs::PermissionsExt;
    let path = std::env::var_os("PATH").unwrap();
    let real = std::env::split_paths(&path)
        .map(|directory| directory.join("git"))
        .find(|git| git.is_file())
        .unwrap();
    let tools = TempDir::new().unwrap();
    let git = tools.path().join("git");
    fs::write(
        &git,
        format!("#!/bin/sh\nREAL='{}'\n{body}\n", real.display()),
    )
    .unwrap();
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(
        std::iter::once(tools.path().to_path_buf()).chain(std::env::split_paths(&path)),
    )
    .unwrap();
    Command::new(env!("CARGO_BIN_EXE_anb"))
        .current_dir(repository.root())
        .arg("check")
        .env("HOME", repository.root())
        .env("PATH", path)
        .env_remove("ANB_NOTEBOOK")
        .env_remove("NO_COLOR")
        .output()
        .expect("the binary runs")
}

#[cfg(unix)]
mod a_git_that_is_slow_or_fails {
    use super::*;

    #[test]
    fn still_names_the_commit_when_each_question_takes_a_second_and_a_half() {
        let repository = history::changed_and_deleted();
        let checked = check_with_git(
            &repository,
            "[ \"$1\" = log ] && sleep 1.5\nexec \"$REAL\" \"$@\"",
        );
        assert!(
            stdout(&checked).contains(
                "= note: src/deadline.rs changed in 1 commit since the decision was written: "
            ) && stdout(&checked).contains(" (Alice Baker, 2026-11-02) raise the deadline\n"),
            "{}",
            stdout(&checked)
        );
    }

    #[test]
    fn reports_a_history_question_git_failed_to_answer_where_the_commit_would_be() {
        let (repository, _) = renamed_file();
        let checked = check_with_git(
            &repository,
            "[ \"$1\" = show ] && exit 128\nexec \"$REAL\" \"$@\"",
        );
        assert!(
            stdout(&checked).contains(
                "= note: git failed to answer a question about the history; the commit is not named\n"
            ),
            "{}",
            stdout(&checked)
        );
    }
}

mod without_git {
    use super::*;

    #[test]
    fn a_directory_without_git_is_walked_for_its_files() {
        let dir = TempDir::new().unwrap();
        let write = |path: &str, text: &str| {
            let file = dir.path().join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        };
        write(".agent-notebook/config.toml", "format = 2\n");
        write("src/scale.rs", "pub struct Meter;\n");
        write(
            ".agent-notebook/notes/note.meter.md",
            "---\ntitle: The meter\nauthor: Alice Baker\ncreated: 2026-11-01\npaths:\n  - \"src/*.rs\"\n---\nThe meter.\n",
        );
        let checked = anb_in(dir.path(), &["check"]);
        assert_eq!(
            stdout(&checked),
            "     Summary 1 record, 1 binding: no errors\n"
        );
    }
}

mod the_summary {
    use super::*;

    fn decision(repository: &Repository, paths: &str) {
        repository.write(
            ".agent-notebook/decisions/decision.meter.md",
            &format!("---\ntitle: The meter\nauthor: Alice Baker\ncreated: 2026-11-01\npaths:\n{paths}---\nThe meter.\n"),
        );
    }

    #[test]
    fn counts_the_errors_fix_repairs() {
        let repository = Repository::new();
        repository.write("src/lib.rs", "pub struct Meter;\n");
        decision(&repository, "  - src/\n  - src/lib.rs#L1\n");
        let checked = repository.anb(&["check"]);
        assert!(
            stdout(&checked).ends_with(
                "     Summary 1 record, 2 bindings: 2 errors, 0 warnings
             2 errors can be fixed with `anb check --fix`
"
            ),
            "{}",
            stdout(&checked)
        );
    }

    #[test]
    fn does_not_count_lines_without_a_checksum_in_a_file_that_is_gone() {
        let repository = Repository::new();
        decision(&repository, "  - src/gone.rs#L1-L2\n");
        for args in [&["check"][..], &["check", "--fix"][..]] {
            let checked = repository.anb(args);
            assert!(
                stdout(&checked)
                    .ends_with("     Summary 1 record, 1 binding: 1 error, 0 warnings\n"),
                "{args:?}: {}",
                stdout(&checked)
            );
        }
    }
}
