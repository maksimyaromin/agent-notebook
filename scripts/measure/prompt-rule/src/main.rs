//! How often a record the prompt rule names is opened by a later tool call
//! in the same session, on the messages a person typed.
//!
//! `prompt-rule [--limit N] [--keys] TRANSCRIPTS REPOSITORY`
//!
//! TRANSCRIPTS is a directory of Claude Code session transcripts, one
//! `<session id>.jsonl` file a session, as Claude Code keeps them under
//! `~/.claude/projects/<project>/`; files in its subdirectories are not
//! read. REPOSITORY holds the notebook, in format 2. Each condition of the
//! rule runs over every message, with at most `--limit` lines a message,
//! by default the notebook's `prompt.max-records`. It prints counts and shares
//! and no text of a message. `--keys` prints instead the top-level keys of
//! the transcripts' entries, counted by the type of the entry.

mod count;
mod transcript;

use anb::fs_storage::FsStorage;
use anb::settings;
use anb::working_tree::WorkingTree;
use anb_core::context::Vocabulary;
use anb_core::notebook::Notebook;
use count::{Condition, Count};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use transcript::{Event, Session};

const DIRECTORY: &str = ".agent-notebook";

#[derive(Debug, PartialEq, Eq)]
struct Measurement {
    sessions: usize,
    /// Messages a person typed.
    messages: usize,
    /// Lines of the transcripts that are not a JSON object.
    unreadable: usize,
    limit: usize,
    counts: Vec<(Condition, Count)>,
}

fn measure(
    transcripts: &Path,
    repository: &Path,
    limit: Option<usize>,
) -> Result<Measurement, String> {
    let sessions = sessions(transcripts)?;
    let storage = FsStorage::new(repository.join(DIRECTORY));
    let tree = WorkingTree::open(repository.to_path_buf());
    let notebook = Notebook::load(&storage, DIRECTORY)
        .map_err(|error| format!("{}: {error:?}", repository.display()))?;
    let limit = limit.unwrap_or_else(|| {
        let config = settings::load(&storage, &tree, DIRECTORY, false);
        usize::try_from(config.prompt.max_records).unwrap_or(usize::MAX)
    });
    let vocabulary = Vocabulary::of(&notebook);
    Ok(Measurement {
        sessions: sessions.len(),
        messages: sessions
            .iter()
            .flat_map(|session| &session.events)
            .filter(|event| matches!(event, Event::Typed(_)))
            .count(),
        unreadable: sessions.iter().map(|session| session.unreadable).sum(),
        limit,
        counts: Condition::ALL
            .iter()
            .map(|condition| {
                (
                    *condition,
                    count::count(*condition, &vocabulary, &sessions, limit),
                )
            })
            .collect(),
    })
}

fn transcript_files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(directory)
        .map_err(|error| format!("{}: {error}", directory.display()))?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|extension| extension == "jsonl")
        })
        .collect();
    files.sort();
    Ok(files)
}

fn sessions(directory: &Path) -> Result<Vec<Session>, String> {
    transcript_files(directory)?
        .iter()
        .map(|path| {
            std::fs::read_to_string(path)
                .map(|text| transcript::session(&text))
                .map_err(|error| format!("{}: {error}", path.display()))
        })
        .collect()
}

const USAGE: &str = "usage: prompt-rule [--limit N] [--keys] TRANSCRIPTS REPOSITORY";

struct Run {
    limit: Option<usize>,
    keys: bool,
    transcripts: PathBuf,
    repository: Option<PathBuf>,
}

fn parse(arguments: &[String]) -> Result<Run, String> {
    let mut limit = None;
    let mut keys = false;
    let mut paths = Vec::new();
    let mut arguments = arguments.iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--limit" => {
                let value = arguments.next().ok_or("--limit needs a value")?;
                limit = Some(value.parse().map_err(|_| "--limit is a number")?);
            }
            "--keys" => keys = true,
            flag if flag.starts_with("--") => return Err(USAGE.to_owned()),
            path => paths.push(PathBuf::from(path)),
        }
    }
    let mut paths = paths.into_iter();
    let (Some(transcripts), repository, None) = (paths.next(), paths.next(), paths.next()) else {
        return Err(USAGE.to_owned());
    };
    if repository.is_none() && !keys {
        return Err(USAGE.to_owned());
    }
    Ok(Run {
        limit,
        keys,
        transcripts,
        repository,
    })
}

fn print_keys(directory: &Path) -> Result<(), String> {
    for path in transcript_files(directory)? {
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        for (kind, keys) in transcript::keys(&text) {
            let counted: Vec<String> = keys
                .iter()
                .map(|(key, count)| format!("{key} {count}"))
                .collect();
            println!("{}: {kind}: {}", path.display(), counted.join(", "));
        }
    }
    Ok(())
}

#[allow(clippy::cast_precision_loss, reason = "counts far below 2^52")]
fn share(part: usize, whole: usize) -> String {
    if whole == 0 {
        return "-".to_owned();
    }
    format!("{:.1}%", 100.0 * part as f64 / whole as f64)
}

fn print(measurement: &Measurement, out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "sessions: {}", measurement.sessions)?;
    writeln!(out, "messages typed by a person: {}", measurement.messages)?;
    writeln!(out, "lines a message, at most: {}", measurement.limit)?;
    writeln!(
        out,
        "lines of the transcripts that are not JSON: {}",
        measurement.unreadable
    )?;
    for (condition, count) in &measurement.counts {
        writeln!(out, "{}", condition.label())?;
        writeln!(
            out,
            "  messages the rule would print a line for: {} of {} ({})",
            count.messages,
            measurement.messages,
            share(count.messages, measurement.messages)
        )?;
        writeln!(out, "  lines the rule would print: {}", count.lines)?;
        writeln!(
            out,
            "  lines whose record a later tool call opened: {} ({})",
            count.opened,
            share(count.opened, count.lines)
        )?;
        writeln!(
            out,
            "  of them, named earlier in the session by a hook's text: {}",
            count.named_by_hook
        )?;
    }
    Ok(())
}

fn run(run: &Run) -> Result<(), String> {
    match &run.repository {
        _ if run.keys => print_keys(&run.transcripts),
        Some(repository) => print(
            &measure(&run.transcripts, repository, run.limit)?,
            &mut io::stdout().lock(),
        )
        .map_err(|error| error.to_string()),
        None => Err(USAGE.to_owned()),
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match parse(&arguments).and_then(|parsed| run(&parsed)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn record(root: &Path, path: &str, title: &str, created: &str) {
        let file = root.join(DIRECTORY).join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            file,
            format!("---\ntitle: {title}\nauthor: Alice Baker\ncreated: {created}\n---\n\nWhy.\n"),
        )
        .unwrap();
    }

    /// The shop of the composed transcripts. Four records carry the word
    /// `decision`, so it is common; the rule without paths is no
    /// candidate.
    fn shop() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join(DIRECTORY)).unwrap();
        fs::write(
            root.path().join(DIRECTORY).join("config.toml"),
            "format = 2\n",
        )
        .unwrap();
        record(
            root.path(),
            "decisions/decision.refunds-go-to-the-card.md",
            "Refunds go to the card that paid",
            "2026-11-01",
        );
        record(
            root.path(),
            "decisions/decision.a-cart-holds-fifty-items.md",
            "A cart holds at most fifty items",
            "2026-11-02",
        );
        record(
            root.path(),
            "notes/note.webhooks-retry-for-a-day.md",
            "Payment webhooks are retried for a day",
            "2026-12-01",
        );
        record(
            root.path(),
            "rules/decision.prices-are-integers-in-cents.md",
            "Prices are integers in cents",
            "2026-10-01",
        );
        record(
            root.path(),
            "decisions/decision.orders-are-never-deleted.md",
            "Orders are never deleted",
            "2026-12-02",
        );
        root
    }

    fn transcripts() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/transcripts")
    }

    fn one_session(lines: &[&str]) -> tempfile::TempDir {
        let directory = tempfile::tempdir().unwrap();
        fs::write(
            directory
                .path()
                .join("0f1e2d3c-4b5a-4968-8776-655443322110.jsonl"),
            lines.join("\n"),
        )
        .unwrap();
        directory
    }

    fn opened(measurement: &Measurement) -> Vec<usize> {
        measurement
            .counts
            .iter()
            .map(|(_, count)| count.opened)
            .collect()
    }

    /// Each message names one record under every condition: the refund
    /// question shares five words with the refunds decision, the cart
    /// question three with the cart decision.
    #[test]
    fn a_tool_call_that_only_mentions_a_record_s_name_does_not_open_it() {
        let shop = shop();
        let transcripts = one_session(&[
            r#"{"type":"user","message":{"role":"user","content":"Do refunds go to the card that paid?"},"origin":{"kind":"human"}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"toolu_21","name":"Bash","input":{"command":"git commit -m 'Refund to the wallet, superseding decision.refunds-go-to-the-card'"}}]}}"#,
            r#"{"type":"user","message":{"role":"user","content":"Can a cart hold more than fifty items?"},"origin":{"kind":"human"}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"toolu_22","name":"Agent","input":{"prompt":"Raise the limit that decision.a-cart-holds-fifty-items sets"}}]}}"#,
        ]);
        assert_eq!(
            opened(&measure(transcripts.path(), shop.path(), None).unwrap()),
            [0, 0, 0]
        );
    }

    #[test]
    fn an_opened_line_whose_record_a_hook_named_earlier_in_the_session_is_counted_apart() {
        let shop = shop();
        let transcripts = one_session(&[
            r#"{"type":"attachment","attachment":{"type":"hook_additional_context","content":["agent-notebook: decisions","  decision.refunds-go-to-the-card: Refunds go to the card that paid"],"hookEvent":"SessionStart"}}"#,
            r#"{"type":"user","message":{"role":"user","content":"Do refunds go to the card that paid?"},"origin":{"kind":"human"}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"toolu_25","name":"Bash","input":{"command":"anb show decision.refunds-go-to-the-card"}}]}}"#,
            r#"{"type":"user","message":{"role":"user","content":"Can a cart hold more than fifty items?"},"origin":{"kind":"human"}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"toolu_26","name":"Bash","input":{"command":"anb show decision.a-cart-holds-fifty-items"}}]}}"#,
        ]);
        let measurement = measure(transcripts.path(), shop.path(), None).unwrap();
        let counted: Vec<(usize, usize)> = measurement
            .counts
            .iter()
            .map(|(_, count)| (count.opened, count.named_by_hook))
            .collect();
        assert_eq!(counted, [(2, 1), (2, 1), (2, 1)]);
    }

    #[test]
    fn show_with_options_before_the_name_and_a_read_of_the_file_by_any_tool_open_the_record() {
        let shop = shop();
        let transcripts = one_session(&[
            r#"{"type":"user","message":{"role":"user","content":"Do refunds go to the card that paid?"},"origin":{"kind":"human"}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"toolu_23","name":"Bash","input":{"command":"cargo run --quiet -- show --all 'decision.refunds-go-to-the-card'"}}]}}"#,
            r#"{"type":"user","message":{"role":"user","content":"Can a cart hold more than fifty items?"},"origin":{"kind":"human"}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"toolu_24","name":"Bash","input":{"command":"sed -n 1,20p .agent-notebook/decisions/decision.a-cart-holds-fifty-items.md"}}]}}"#,
        ]);
        assert_eq!(
            opened(&measure(transcripts.path(), shop.path(), None).unwrap()),
            [2, 2, 2]
        );
    }

    /// Worked by hand. In the first session the refund question shares four
    /// words with the refunds decision, which a read opens next, and one,
    /// `for`, with the webhooks note, whose name is opened only as the
    /// start of a longer one. The cart question shares three words with the
    /// cart decision. The synthetic message, the subagent's and the
    /// notification are not typed. The question on orders shares two words
    /// with the webhooks note, under a third of its eight, and two of four
    /// with the orders decision, which `anb show` opens next. The thanks
    /// names only records named before, and after the compaction the refunds
    /// decision is named again and not opened again. In the second session
    /// the cart decision is named again and opened, the question on
    /// webhooks shares one word with the webhooks note, and the last
    /// question shares two of five words with the refunds decision, which
    /// the condition of one word named in this session already.
    #[test]
    fn each_condition_counts_the_messages_with_a_line_the_lines_and_the_lines_whose_record_was_opened_later()
     {
        let shop = shop();
        let counted = |messages, lines, opened| Count {
            messages,
            lines,
            opened,
            named_by_hook: 0,
        };
        assert_eq!(
            measure(&transcripts(), shop.path(), None),
            Ok(Measurement {
                sessions: 2,
                messages: 8,
                unreadable: 1,
                limit: 3,
                counts: vec![
                    (Condition::OneWord, counted(6, 8, 3)),
                    (Condition::TwoWords, counted(6, 7, 3)),
                    (Condition::TwoWordsAndAThird, counted(6, 6, 3)),
                ],
            })
        );
    }

    #[test]
    fn the_report_names_each_condition_with_the_messages_the_rule_would_print_a_line_for() {
        let shop = shop();
        let measurement = measure(&transcripts(), shop.path(), None).unwrap();
        let mut report = Vec::new();
        print(&measurement, &mut report).unwrap();
        assert_eq!(
            String::from_utf8(report).unwrap(),
            "sessions: 2
messages typed by a person: 8
lines a message, at most: 3
lines of the transcripts that are not JSON: 1
one word
  messages the rule would print a line for: 6 of 8 (75.0%)
  lines the rule would print: 8
  lines whose record a later tool call opened: 3 (37.5%)
  of them, named earlier in the session by a hook's text: 0
two words
  messages the rule would print a line for: 6 of 8 (75.0%)
  lines the rule would print: 7
  lines whose record a later tool call opened: 3 (42.9%)
  of them, named earlier in the session by a hook's text: 0
two words, and at least a third of the record's words
  messages the rule would print a line for: 6 of 8 (75.0%)
  lines the rule would print: 6
  lines whose record a later tool call opened: 3 (50.0%)
  of them, named earlier in the session by a hook's text: 0
"
        );
    }
}
