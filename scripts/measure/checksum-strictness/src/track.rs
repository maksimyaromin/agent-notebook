//! Following ranges through history and counting what the check reports.

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;

use anb_core::binding::{Checksum, Lines, checksum, locate};

use crate::blocks::{Block, blocks};
use crate::classify::{classify, has_unrelated_pair};
use crate::diff::{FileDiff, parse};
use crate::git;
use crate::lines::{Line, split};
use crate::report::{Case, Stats};

/// What a run is asked to measure.
pub struct Run {
    pub repo: PathBuf,
    pub dir: String,
    pub start: String,
    pub end: String,
    pub commits: Option<usize>,
    pub band: Option<(usize, usize)>,
    pub cases: usize,
    pub mask: bool,
    pub lengths: bool,
}

/// The deepest nesting of a block that counts as a range: a function in an
/// impl or a method in a class is at depth 1.
const MAX_DEPTH: usize = 1;

/// A block of a file that a person might bind, followed through history.
struct Tracked {
    kind: String,
    first: usize,
    last: usize,
    sum: Checksum,
    text: Vec<Vec<u8>>,
    reported: bool,
    reported_whitespace_only: bool,
}

pub fn measure(run: &Run) -> Result<(), String> {
    let files = text_files_at_start(run)?;
    if run.lengths {
        print_lengths(&files);
        return Ok(());
    }
    let band = run.band.unwrap_or_else(|| typical_band(&files));
    println!("function-sized: {} to {} lines", band.0, band.1);
    let mut stats = Stats::default();
    let mut tracked: Vec<Tracked> = Vec::new();
    let mut by_path: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (path, text) in &files {
        for block in blocks(text).into_iter().filter(|block| counts(block, band)) {
            let Some(range) = Range::read(text, block.first, block.last) else {
                continue;
            };
            let kind = kind_of(path);
            *stats.ranges.entry(kind.clone()).or_default() += 1;
            stats.states += 1;
            if has_unrelated_pair(&range.text) {
                *stats.unrelated_ranges.entry(kind.clone()).or_default() += 1;
                stats.unrelated_states += 1;
            }
            by_path.entry(path.clone()).or_default().push(tracked.len());
            tracked.push(Tracked {
                kind,
                first: range.first,
                last: range.last,
                sum: range.sum,
                text: range.text,
                reported: false,
                reported_whitespace_only: false,
            });
        }
    }
    replay(run, &mut tracked, by_path, &mut stats)?;
    stats.ranges_reported = tracked.iter().filter(|range| range.reported).count();
    stats.ranges_reported_whitespace_only = tracked
        .iter()
        .filter(|range| range.reported_whitespace_only)
        .count();
    stats.print(run.mask, run.cases);
    Ok(())
}

fn counts(block: &Block, band: (usize, usize)) -> bool {
    let length = block.last - block.first + 1;
    block.depth <= MAX_DEPTH && (band.0..=band.1).contains(&length)
}

/// The extension of a path, or its file name when it has none.
fn kind_of(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => extension.to_ascii_lowercase(),
        _ => name.to_owned(),
    }
}

/// The text files of the directory at the start commit, as paths and bytes.
/// A file is left out when it holds a NUL byte, is larger than 512 KiB, has a
/// line longer than 500 bytes, or is a lock file or a leftover copy (.bak, .orig): those are binaries,
/// generated, minified or duplicates.
fn text_files_at_start(run: &Run) -> Result<Vec<(String, Vec<u8>)>, String> {
    let listing = git::run(
        &run.repo,
        &[
            "ls-tree",
            "-r",
            "-z",
            "--name-only",
            &run.start,
            "--",
            &run.dir,
        ],
    )?;
    let mut files = Vec::new();
    for path in listing
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
    {
        let path = String::from_utf8_lossy(path).into_owned();
        if is_lock_file(&path) {
            continue;
        }
        let text = git::run(&run.repo, &["show", &format!("{}:{path}", run.start)])?;
        if is_text(&text) {
            files.push((path, text));
        }
    }
    Ok(files)
}

fn is_lock_file(path: &str) -> bool {
    const LOCK_FILES: [&str; 3] = ["package-lock.json", "npm-shrinkwrap.json", "pnpm-lock.yaml"];
    let name = path.rsplit('/').next().unwrap_or(path);
    let extension = std::path::Path::new(name)
        .extension()
        .map(std::ffi::OsStr::to_ascii_lowercase);
    let by_extension = extension
        .is_some_and(|ext| ext == "lock" || ext == "lockb" || ext == "bak" || ext == "orig");
    by_extension || LOCK_FILES.contains(&name)
}

fn is_text(bytes: &[u8]) -> bool {
    const LARGEST_FILE: usize = 512 * 1024;
    const LONGEST_LINE: usize = 500;
    bytes.len() <= LARGEST_FILE
        && !bytes.contains(&0)
        && split(bytes).iter().all(|line| line.len() <= LONGEST_LINE)
}

/// The first and third quartile of the lengths of blocks at depth
/// `MAX_DEPTH` or less that span at least three lines: the opener, a body line
/// and the end.
fn typical_band(files: &[(String, Vec<u8>)]) -> (usize, usize) {
    let mut lengths = block_lengths(files, |block| block.depth <= MAX_DEPTH);
    lengths.retain(|length| *length >= 3);
    lengths.sort_unstable();
    (percentile(&lengths, 25), percentile(&lengths, 75))
}

fn block_lengths(files: &[(String, Vec<u8>)], keep: impl Fn(&Block) -> bool) -> Vec<usize> {
    files
        .iter()
        .flat_map(|(_, text)| blocks(text))
        .filter(|block| keep(block))
        .map(|block| block.last - block.first + 1)
        .collect()
}

/// The value below which `percent` percent of the sorted `values` fall.
fn percentile(values: &[usize], percent: usize) -> usize {
    if values.is_empty() {
        return 0;
    }
    values[(values.len() - 1) * percent / 100]
}

type Selection = fn(&Block) -> bool;

fn print_lengths(files: &[(String, Vec<u8>)]) {
    println!("files {}", files.len());
    let groups: [(&str, Selection); 4] = [
        ("depth 0", |block| block.depth == 0),
        ("depth 1", |block| block.depth == 1),
        ("depth 2 or more", |block| block.depth >= 2),
        ("all depths", |_| true),
    ];
    for (name, keep) in groups {
        let mut lengths = block_lengths(files, keep);
        lengths.sort_unstable();
        let marks: Vec<String> = [10, 25, 50, 75, 90]
            .iter()
            .map(|percent| format!("P{percent}={}", percentile(&lengths, *percent)))
            .collect();
        println!("{name}: {} blocks, {}", lengths.len(), marks.join(" "));
    }
}

/// A range of lines of a file at one commit.
struct Range {
    first: usize,
    last: usize,
    sum: Checksum,
    text: Vec<Vec<u8>>,
}

impl Range {
    /// The range `first..=last` of `text` trimmed to non-blank ends, or `None`
    /// when it is empty or reaches past the file.
    fn read(text: &[u8], first: usize, last: usize) -> Option<Self> {
        let file: Vec<Line> = split(text).into_iter().map(Line::read).collect();
        let mut first = first.max(1);
        let mut last = last.min(file.len());
        while first <= last && file[first - 1].is_blank() {
            first += 1;
        }
        while first <= last && file[last - 1].is_blank() {
            last -= 1;
        }
        if first > last {
            return None;
        }
        let sum = checksum(text, Lines::new(first, last)?).ok()?;
        let text = split(text)[first - 1..last]
            .iter()
            .map(|line| line.to_vec())
            .collect();
        Some(Self {
            first,
            last,
            sum,
            text,
        })
    }
}

fn replay(
    run: &Run,
    tracked: &mut [Tracked],
    mut by_path: BTreeMap<String, Vec<usize>>,
    stats: &mut Stats,
) -> Result<(), String> {
    let span = format!("{}..{}", run.start, run.end);
    let listing = git::run_text(
        &run.repo,
        &[
            "rev-list",
            "--first-parent",
            "--reverse",
            &span,
            "--",
            &run.dir,
        ],
    )?;
    let mut commits: Vec<&str> = listing.lines().collect();
    if let Some(limit) = run.commits {
        commits.truncate(limit);
    }
    let mut previous = run.start.clone();
    for commit in commits {
        let patch = String::from_utf8_lossy(&git::run(
            &run.repo,
            &[
                "diff",
                "-M",
                "-U0",
                "--no-color",
                "--no-ext-diff",
                &previous,
                commit,
                "--",
                &run.dir,
            ],
        )?)
        .into_owned();
        let mut arrivals: Vec<(String, Vec<usize>)> = Vec::new();
        for file in parse(&patch) {
            let Some(ids) = by_path.remove(&file.old) else {
                continue;
            };
            let Some(new_path) = file.new.clone() else {
                stats.deleted += ids.len();
                continue;
            };
            let text = git::run(&run.repo, &["show", &format!("{commit}:{new_path}")])?;
            let alive: Vec<usize> = ids
                .into_iter()
                .filter(|id| check(&mut tracked[*id], &file, &text, stats, run.cases > 0))
                .collect();
            arrivals.push((new_path, alive));
        }
        for (path, ids) in arrivals {
            by_path.entry(path).or_default().extend(ids);
        }
        stats.commits += 1;
        commit.clone_into(&mut previous);
    }
    Ok(())
}

/// Checks one range against the new text of its file, as the check of a
/// binding does, and follows it. Returns whether the range still exists.
fn check(
    range: &mut Tracked,
    file: &FileDiff,
    text: &[u8],
    stats: &mut Stats,
    keep_cases: bool,
) -> bool {
    let (first, last) = file.map(range.first, range.last);
    let length = range.last - range.first + 1;
    let in_place = Lines::new(first, last).and_then(|lines| checksum(text, lines).ok());
    if in_place == Some(range.sum) {
        stats.unchanged += 1;
        range.first = first;
        range.last = last;
        return true;
    }
    let wanted = HashSet::from([range.sum]);
    let found = locate(text, length, &wanted);
    if let Some((lines, _)) = found
        .iter()
        .min_by_key(|(lines, _)| lines.first().abs_diff(first))
    {
        stats.unchanged += 1;
        stats.moved += 1;
        range.first = lines.first();
        range.last = lines.last();
        return true;
    }
    let Some(new) = Range::read(text, first, last) else {
        stats.vanished += 1;
        return false;
    };
    report_modified(range, &new, stats, keep_cases);
    range.first = new.first;
    range.last = new.last;
    range.sum = new.sum;
    range.text = new.text;
    true
}

fn report_modified(range: &mut Tracked, new: &Range, stats: &mut Stats, keep_cases: bool) {
    *stats.reports.entry(range.kind.clone()).or_default() += 1;
    stats.states += 1;
    let pair = has_unrelated_pair(&range.text) || has_unrelated_pair(&new.text);
    if has_unrelated_pair(&new.text) {
        stats.unrelated_states += 1;
    }
    if pair {
        stats.reports_with_pair += 1;
    }
    range.reported = true;
    let kind = classify(&range.text, &new.text);
    if keep_cases {
        stats.cases.push(Case {
            kind,
            old: range.text.clone(),
            new: new.text.clone(),
        });
    }
    if let Some(kind) = kind {
        range.reported_whitespace_only = true;
        *stats
            .whitespace_only_by_file
            .entry(range.kind.clone())
            .or_default() += 1;
        *stats.whitespace_only.entry(kind).or_default() += 1;
        if pair {
            *stats.whitespace_only_with_pair.entry(kind).or_default() += 1;
        }
    }
}
