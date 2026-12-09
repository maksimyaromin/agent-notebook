//! The counts of a run and their printing.

use std::collections::BTreeMap;

use crate::classify::Kind;

/// One report of `modified`, kept to be looked at; `kind` is empty when the
/// change is more than whitespace.
pub struct Case {
    pub kind: Option<Kind>,
    pub old: Vec<Vec<u8>>,
    pub new: Vec<Vec<u8>>,
}

/// What a run counted.
#[derive(Default)]
pub struct Stats {
    /// Ranges at the start commit, by kind of file.
    pub ranges: BTreeMap<String, usize>,
    /// Ranges at the start commit that hold an unrelated pair, by kind of file.
    pub unrelated_ranges: BTreeMap<String, usize>,
    /// The start states and the state after each report.
    pub states: usize,
    pub unrelated_states: usize,
    pub commits: usize,
    pub unchanged: usize,
    pub moved: usize,
    pub deleted: usize,
    pub vanished: usize,
    /// Every report of `modified`, by kind of file.
    pub reports: BTreeMap<String, usize>,
    /// Whitespace-only reports, by kind of file.
    pub whitespace_only_by_file: BTreeMap<String, usize>,
    /// Reports whose old or new text holds an unrelated pair.
    pub reports_with_pair: usize,
    pub ranges_reported: usize,
    pub ranges_reported_whitespace_only: usize,
    pub whitespace_only: BTreeMap<Kind, usize>,
    pub whitespace_only_with_pair: BTreeMap<Kind, usize>,
    pub cases: Vec<Case>,
}

pub fn share(part: usize, whole: usize) -> String {
    if whole == 0 {
        return "n/a".to_owned();
    }
    let tenths = (part * 1000 + whole / 2) / whole;
    format!("{}.{}%", tenths / 10, tenths % 10)
}

fn total(counts: &BTreeMap<String, usize>) -> usize {
    counts.values().sum()
}

impl Stats {
    pub fn print(&self, mask: bool, cases: usize) {
        let ranges = total(&self.ranges);
        let reports = total(&self.reports);
        let whitespace_only: usize = self.whitespace_only.values().sum();
        println!("commits replayed: {}", self.commits);
        println!("ranges at the start commit: {ranges}");
        println!(
            "range states over the history (start states and the state after each report): {}",
            self.states
        );
        println!(
            "outcomes of checks: unchanged {} (of which found elsewhere in the file {}), modified {reports}, file deleted {}, range gone {}",
            self.unchanged, self.moved, self.deleted, self.vanished
        );
        println!(
            "ranges reported modified at least once: {} ({} of the ranges)",
            self.ranges_reported,
            share(self.ranges_reported, ranges)
        );
        println!(
            "ranges with at least one whitespace-only report: {}",
            self.ranges_reported_whitespace_only
        );
        println!(
            "reports that are whitespace only: {whitespace_only} of {reports} ({})",
            share(whitespace_only, reports)
        );
        for kind in Kind::ALL {
            let count = self.whitespace_only.get(&kind).copied().unwrap_or(0);
            let with_pair = self
                .whitespace_only_with_pair
                .get(&kind)
                .copied()
                .unwrap_or(0);
            println!(
                "  {}: {count}, of which with an unrelated pair {with_pair}",
                kind.label()
            );
        }
        println!();
        println!("ranges holding an unrelated pair of neighbouring lines:");
        println!(
            "  at the start commit: {} of {ranges} ({})",
            total(&self.unrelated_ranges),
            share(total(&self.unrelated_ranges), ranges)
        );
        println!(
            "  over the history: {} of {} states ({})",
            self.unrelated_states,
            self.states,
            share(self.unrelated_states, self.states)
        );
        println!(
            "  reports involving such a pair: {} of {reports} ({})",
            self.reports_with_pair,
            share(self.reports_with_pair, reports)
        );
        println!(
            "  by kind of file: kind, ranges, with a pair, share, reports, of which whitespace only"
        );
        for (kind, count) in &self.ranges {
            let whitespace = self.whitespace_only_by_file.get(kind).copied().unwrap_or(0);
            let pairs = self.unrelated_ranges.get(kind).copied().unwrap_or(0);
            let reported = self.reports.get(kind).copied().unwrap_or(0);
            println!(
                "    {kind}: {count}, {pairs}, {}, {reported}, {whitespace}",
                share(pairs, *count)
            );
        }
        self.print_cases(mask, cases);
    }

    fn print_cases(&self, mask: bool, wanted: usize) {
        let (whitespace_only, other): (Vec<&Case>, Vec<&Case>) =
            self.cases.iter().partition(|case| case.kind.is_some());
        let mut number = 0;
        for group in [whitespace_only, other] {
            let step = (group.len() / wanted.max(1)).max(1);
            for case in group.into_iter().step_by(step).take(wanted) {
                number += 1;
                let label = case.kind.map_or("more than whitespace", Kind::label);
                println!("\ncase {number}: {label}");
                for (title, lines) in [("before", &case.old), ("after", &case.new)] {
                    println!("  {title}:");
                    for line in lines {
                        println!("    |{}", visible(line, mask));
                    }
                }
            }
        }
    }
}

/// A line with its whitespace made visible; `mask` hides every other character.
fn visible(line: &[u8], mask: bool) -> String {
    String::from_utf8_lossy(line)
        .chars()
        .map(|character| match character {
            '\t' => '\u{2192}',
            ' ' => '\u{b7}',
            other if mask => {
                if other.is_whitespace() {
                    other
                } else {
                    'x'
                }
            }
            other => other,
        })
        .collect()
}
