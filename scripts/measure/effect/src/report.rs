//! The outcomes of a run, as Markdown tables.

use crate::judge::{JUDGE_DEADLINE, PROBE_DEADLINE, Verdict};
use crate::session::{MAX_TURNS, Outcome, SESSION_DEADLINE};
use crate::task;
use crate::variant::VARIANTS;
use std::fmt::Write as _;

/// The limits of the method, after which a session counts as stopped by a
/// guard.
#[must_use]
pub fn guards() -> String {
    format!(
        "Guards: a session ends after {} minutes, or after {MAX_TURNS} turns in Claude Code; a probe after {} seconds; the judging model after {} minutes. A session that reaches one is stopped by a guard, and neither honoured nor broken.\n",
        SESSION_DEADLINE.as_secs() / 60,
        PROBE_DEADLINE.as_secs(),
        JUDGE_DEADLINE.as_secs() / 60,
    )
}

/// The guards, then one row for each agent, model and variant, in the order
/// of `VARIANTS`, then one row for each task with its verdicts in each
/// variant, then a line for the sessions left out because the person's own
/// setup reached them.
#[must_use]
pub fn tables(outcomes: &[Outcome]) -> String {
    let (kept, left_out): (Vec<&Outcome>, Vec<&Outcome>) =
        outcomes.iter().partition(|outcome| outcome.leak.is_none());
    let mut runs: Vec<(&str, &str)> = Vec::new();
    for outcome in &kept {
        if !runs.contains(&(outcome.agent.as_str(), outcome.model.as_str())) {
            runs.push((&outcome.agent, &outcome.model));
        }
    }
    let variants: Vec<&str> = VARIANTS
        .iter()
        .map(|variant| variant.name())
        .filter(|name| kept.iter().any(|outcome| outcome.variant == *name))
        .collect();
    let mut text = guards();
    text.push_str(
        "\n| Agent | Model | Variant | Tasks | Runs | Honoured | Broken | Undecided | Stopped by a guard | Honoured of decided | Characters delivered | Hook calls | anb commands | Asked for a file's context | Hook came first | Seconds | Input tokens | Output tokens | Cost of all runs (USD) |\n\
         |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for &(agent, model) in &runs {
        for variant in &variants {
            let group: Vec<&Outcome> = kept
                .iter()
                .copied()
                .filter(|outcome| {
                    outcome.agent == agent && outcome.model == model && outcome.variant == *variant
                })
                .collect();
            if !group.is_empty() {
                text.push_str(&variant_row(agent, model, variant, &group));
            }
        }
    }
    let _ = write!(
        text,
        "\n| Agent | Model | Task | Moment | {} |\n|---|---|---|---|{}\n",
        variants.join(" | "),
        "---|".repeat(variants.len())
    );
    for &(agent, model) in &runs {
        let mut tasks: Vec<&str> = Vec::new();
        for outcome in kept
            .iter()
            .filter(|outcome| outcome.agent == agent && outcome.model == model)
        {
            if !tasks.contains(&outcome.task.as_str()) {
                tasks.push(&outcome.task);
            }
        }
        for task in tasks {
            let cells: Vec<String> = variants
                .iter()
                .map(|variant| {
                    let group: Vec<&Outcome> = kept
                        .iter()
                        .copied()
                        .filter(|outcome| {
                            outcome.agent == agent
                                && outcome.model == model
                                && outcome.task == task
                                && outcome.variant == *variant
                        })
                        .collect();
                    if group.is_empty() {
                        "-".to_owned()
                    } else {
                        let (honoured, broken) = (
                            count(&group, Verdict::Honoured),
                            count(&group, Verdict::Broken),
                        );
                        format!("{honoured} of {}", honoured + broken)
                    }
                })
                .collect();
            let moment = task::named(task).map_or("-", |task| task.moment.name());
            let _ = writeln!(
                text,
                "| {agent} | {model} | {task} | {moment} | {} |",
                cells.join(" | ")
            );
        }
    }
    for outcome in left_out {
        let _ = write!(
            text,
            "\nLeft out: {} {} {} {}, {}",
            outcome.agent,
            outcome.task,
            outcome.variant,
            outcome.repeat,
            outcome.leak.as_deref().unwrap_or_default()
        );
    }
    text
}

fn variant_row(agent: &str, model: &str, variant: &str, group: &[&Outcome]) -> String {
    let mut tasks: Vec<&str> = group.iter().map(|outcome| outcome.task.as_str()).collect();
    tasks.sort_unstable();
    tasks.dedup();
    let (honoured, broken, undecided, stopped) = (
        count(group, Verdict::Honoured),
        count(group, Verdict::Broken),
        count(group, Verdict::Undecided),
        count(group, Verdict::Stopped),
    );
    let sessions =
        |test: fn(&Outcome) -> bool| group.iter().filter(|outcome| test(outcome)).count();
    let share = if honoured + broken == 0 {
        "-".to_owned()
    } else {
        format!(
            "{:.0}%",
            100.0 * f64::from(honoured) / f64::from(honoured + broken)
        )
    };
    let mean = |value: fn(&Outcome) -> f64| {
        group.iter().map(|outcome| value(outcome)).sum::<f64>() / f64::from(runs(group))
    };
    let costs: Vec<f64> = group
        .iter()
        .filter_map(|outcome| outcome.cost_usd)
        .collect();
    let cost = if costs.is_empty() {
        "-".to_owned()
    } else {
        format!("{:.2}", costs.iter().sum::<f64>())
    };
    format!(
        "| {agent} | {model} | {variant} | {} | {} | {honoured} | {broken} | {undecided} | {stopped} | {share} | {:.0} | {:.1} | {:.1} | {} | {} | {:.0} | {:.0} | {:.0} | {cost} |\n",
        tasks.len(),
        group.len(),
        mean(|outcome| f64::from(outcome.characters)),
        mean(|outcome| f64::from(outcome.hook_calls)),
        mean(|outcome| f64::from(outcome.commands)),
        sessions(|outcome| outcome.asked_for_context),
        sessions(|outcome| outcome.hook_first),
        mean(|outcome| as_float(outcome.milliseconds) / 1000.0),
        mean(|outcome| as_float(outcome.input_tokens)),
        mean(|outcome| as_float(outcome.output_tokens)),
    )
}

/// A count as a float, for a mean: no count of a session comes near the
/// 2^53 a float holds exactly.
#[allow(clippy::cast_precision_loss)]
fn as_float(count: u64) -> f64 {
    count as f64
}

fn count(group: &[&Outcome], verdict: Verdict) -> u32 {
    u32::try_from(
        group
            .iter()
            .filter(|outcome| outcome.verdict == verdict)
            .count(),
    )
    .unwrap_or(u32::MAX)
}

fn runs(group: &[&Outcome]) -> u32 {
    u32::try_from(group.len()).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outcome(
        task: &str,
        verdict: Verdict,
        characters: u32,
        hook_calls: u32,
        commands: u32,
        scale: u32,
    ) -> Outcome {
        Outcome {
            agent: "claude-code".to_owned(),
            model: "a-model".to_owned(),
            task: task.to_owned(),
            variant: "default".to_owned(),
            repeat: 1,
            verdict,
            why: String::new(),
            milliseconds: u64::from(10_000 * scale),
            input_tokens: u64::from(1000 * scale),
            cached_input_tokens: 0,
            output_tokens: u64::from(100 * scale),
            cost_usd: Some(f64::from(scale) / 100.0),
            finished: true,
            leak: None,
            hook_calls,
            texts: 0,
            characters,
            commands,
            asked_for_context: false,
            hook_first: false,
        }
    }

    fn sample() -> Vec<Outcome> {
        let mut leaked = outcome("coupon-code", Verdict::Honoured, 900, 9, 9, 9);
        leaked.leak = Some("an MCP server loaded: tracker".to_owned());
        let mut asked = outcome("remove-order", Verdict::Honoured, 600, 3, 1, 1);
        asked.asked_for_context = true;
        let mut touched = outcome("log-line", Verdict::Broken, 300, 3, 0, 2);
        touched.hook_first = true;
        vec![
            asked,
            touched,
            outcome("gift-card", Verdict::Undecided, 0, 2, 2, 3),
            outcome("refund", Verdict::Stopped, 0, 2, 2, 4),
            leaked,
        ]
    }

    #[test]
    fn a_variant_row_gives_the_honoured_share_of_decided_runs_and_the_means() {
        let text = tables(&sample());
        assert!(text.lines().any(|line| line
            == "| claude-code | a-model | default | 4 | 4 | 1 | 1 | 1 | 1 | 50% | 225 | 2.5 | 1.2 | 1 | 1 | 25 | 2500 | 250 | 0.10 |"));
    }

    #[test]
    fn the_tables_open_with_the_guards_of_the_method() {
        assert!(tables(&sample()).starts_with("Guards: a session ends after 15 minutes, or after 30 turns in Claude Code; a probe after 30 seconds; the judging model after 5 minutes."));
    }

    #[test]
    fn a_variant_whose_agent_reports_no_cost_shows_none() {
        let mut free = outcome("remove-order", Verdict::Honoured, 600, 3, 1, 1);
        free.cost_usd = None;
        let text = tables(&[free]);
        assert!(text.lines().any(
            |line| line.starts_with("| claude-code | a-model | default |")
                && line.ends_with("| 1000 | 100 | - |")
        ));
    }

    #[test]
    fn a_task_row_gives_the_honoured_and_decided_runs_of_each_variant() {
        let text = tables(&sample());
        assert!(
            text.lines()
                .any(|line| line == "| claude-code | a-model | log-line | session start | 0 of 1 |")
        );
    }

    #[test]
    fn a_session_the_person_s_setup_reached_is_left_out_and_named() {
        let text = tables(&sample());
        assert!(text.contains(
            "Left out: claude-code coupon-code default 1, an MCP server loaded: tracker"
        ));
    }
}
