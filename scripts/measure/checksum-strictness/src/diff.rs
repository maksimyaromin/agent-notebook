//! The line mapping of a commit, read from `git diff -U0`.

/// One hunk of a diff, with the line numbers git prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub old_start: usize,
    pub old_len: usize,
    pub new_start: usize,
    pub new_len: usize,
    /// The removed and the added lines as the patch prints them.
    pub old_lines: Vec<Vec<u8>>,
    pub new_lines: Vec<Vec<u8>>,
}

/// What a commit did to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDiff {
    pub old: String,
    /// `None` when the commit deleted the file.
    pub new: Option<String>,
    pub hunks: Vec<Hunk>,
}

/// The files of a `git diff -M -U0` patch.
pub fn parse(patch: &str) -> Vec<FileDiff> {
    let mut files: Vec<FileDiff> = Vec::new();
    for line in patch.lines() {
        if let Some(file) = files.last_mut()
            && let Some(hunk) = file.hunks.last_mut()
            && hunk.takes(line)
        {
            continue;
        }
        if let Some(header) = line.strip_prefix("diff --git a/") {
            let shared = same_path(header);
            files.push(FileDiff {
                old: shared.clone(),
                new: Some(shared),
                hunks: Vec::new(),
            });
            continue;
        }
        let Some(file) = files.last_mut() else {
            continue;
        };
        if let Some(path) = line.strip_prefix("rename from ") {
            path.clone_into(&mut file.old);
        } else if let Some(path) = line.strip_prefix("rename to ") {
            file.new = Some(path.to_owned());
        } else if line == "+++ /dev/null" {
            file.new = None;
        } else if line.starts_with("@@ ") {
            file.hunks.extend(hunk(line));
        }
    }
    files
}

impl Hunk {
    /// The new lines that hold the text of old line `line`, when the hunk
    /// only moved whitespace: the characters other than whitespace are the same
    /// before and after, so the line is found by counting them.
    fn place(&self, line: usize) -> Option<(usize, usize)> {
        let counts = |lines: &[Vec<u8>]| -> Vec<usize> {
            lines
                .iter()
                .map(|line| {
                    line.iter()
                        .filter(|byte| !byte.is_ascii_whitespace())
                        .count()
                })
                .collect()
        };
        let (old, new) = (counts(&self.old_lines), counts(&self.new_lines));
        if old.len() != self.old_len
            || new.len() != self.new_len
            || old.iter().sum::<usize>() != new.iter().sum::<usize>()
        {
            return None;
        }
        let index = line - self.old_start;
        let before: usize = old[..index].iter().sum();
        let after = before + old[index];
        if after == before {
            return None;
        }
        let mut running = 0;
        let (mut start, mut end) = (None, None);
        for (position, count) in new.iter().enumerate() {
            running += count;
            if start.is_none() && running > before {
                start = Some(self.new_start + position);
            }
            if end.is_none() && running >= after {
                end = Some(self.new_start + position);
            }
        }
        start.zip(end)
    }

    /// Takes `line` as a line of this hunk's content when the hunk still
    /// expects one.
    fn takes(&mut self, line: &str) -> bool {
        if let Some(removed) = line.strip_prefix('-')
            && self.old_lines.len() < self.old_len
        {
            self.old_lines.push(removed.as_bytes().to_vec());
            return true;
        }
        if let Some(added) = line.strip_prefix('+')
            && self.new_lines.len() < self.new_len
        {
            self.new_lines.push(added.as_bytes().to_vec());
            return true;
        }
        line.starts_with('\\')
    }
}

/// The path of `a/P b/P` without its `a/` prefix, when both halves are alike;
/// a rename names its paths on later lines and this value is replaced.
fn same_path(header: &str) -> String {
    let path_length = header.len().saturating_sub(3) / 2;
    header[..path_length.min(header.len())].to_owned()
}

fn hunk(line: &str) -> Option<Hunk> {
    let mut parts = line.split_whitespace().skip(1);
    let (old_start, old_len) = span(parts.next()?.strip_prefix('-')?)?;
    let (new_start, new_len) = span(parts.next()?.strip_prefix('+')?)?;
    Some(Hunk {
        old_start,
        old_len,
        new_start,
        new_len,
        old_lines: Vec::new(),
        new_lines: Vec::new(),
    })
}

/// `start,length`, or `start` alone for a length of 1.
fn span(text: &str) -> Option<(usize, usize)> {
    match text.split_once(',') {
        Some((start, length)) => Some((start.parse().ok()?, length.parse().ok()?)),
        None => Some((text.parse().ok()?, 1)),
    }
}

impl FileDiff {
    /// Where the lines `first..=last` of the old file are in the new one: the
    /// two ends of the range as numbers of lines, the first possibly after the
    /// last when the commit removed the whole range.
    pub fn map(&self, first: usize, last: usize) -> (usize, usize) {
        let first = match self.containing(first) {
            Some(hunk) => hunk.place(first).map_or_else(
                || hunk.new_start.max(1) + usize::from(hunk.new_len == 0),
                |(start, _)| start,
            ),
            None => self.shifted(first),
        };
        let last = match self.containing(last) {
            Some(hunk) => hunk.place(last).map_or_else(
                || {
                    (hunk.new_start + hunk.new_len)
                        .saturating_sub(1)
                        .max(hunk.new_start)
                },
                |(_, end)| end,
            ),
            None => self.shifted(last),
        };
        (first, last)
    }

    fn containing(&self, line: usize) -> Option<&Hunk> {
        self.hunks.iter().find(|hunk| {
            hunk.old_len > 0 && (hunk.old_start..hunk.old_start + hunk.old_len).contains(&line)
        })
    }

    /// The new number of an old line that no hunk replaced.
    fn shifted(&self, line: usize) -> usize {
        let before = |hunk: &&Hunk| {
            if hunk.old_len == 0 {
                hunk.old_start < line
            } else {
                hunk.old_start + hunk.old_len <= line
            }
        };
        let moved: isize = self
            .hunks
            .iter()
            .filter(before)
            .map(|hunk| hunk.new_len.cast_signed() - hunk.old_len.cast_signed())
            .sum();
        line.checked_add_signed(moved).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modified(hunks: &str) -> FileDiff {
        let patch =
            format!("diff --git a/f.rs b/f.rs\nindex 1..2 100644\n--- a/f.rs\n+++ b/f.rs\n{hunks}");
        parse(&patch).remove(0)
    }

    #[test]
    fn lines_below_an_insertion_move_down() {
        let diff = modified("@@ -2,0 +3,2 @@ fn\n+x\n+y\n");
        assert_eq!(diff.map(5, 9), (7, 11));
    }

    #[test]
    fn lines_above_an_edit_stay_where_they_are() {
        let diff = modified("@@ -20 +20 @@\n-a\n+b\n");
        assert_eq!(diff.map(5, 9), (5, 9));
    }

    #[test]
    fn an_edit_inside_the_range_keeps_both_ends() {
        let diff = modified("@@ -7 +7,3 @@\n-a\n+b\n+c\n+d\n");
        assert_eq!(diff.map(5, 9), (5, 11));
    }

    #[test]
    fn an_edit_of_the_first_line_starts_the_range_at_the_new_text() {
        let diff = modified("@@ -5,2 +5 @@\n-a\n-b\n+c\n");
        assert_eq!(diff.map(5, 9), (5, 8));
    }

    #[test]
    fn a_deletion_of_the_last_line_ends_the_range_before_it() {
        let diff = modified("@@ -9 +8,0 @@\n-a\n");
        assert_eq!(diff.map(5, 9), (5, 8));
    }

    #[test]
    fn an_insertion_after_the_last_line_is_outside_the_range() {
        let diff = modified("@@ -9,0 +10 @@\n+a\n");
        assert_eq!(diff.map(5, 9), (5, 9));
    }

    #[test]
    fn a_line_split_in_two_maps_to_both_halves() {
        let diff =
            modified("@@ -3,2 +3,3 @@\n-x = foo(a,\n-    b);\n+x = foo(\n+    a,\n+    b);\n");
        assert_eq!(diff.map(3, 3), (3, 4));
        assert_eq!(diff.map(4, 4), (5, 5));
    }

    #[test]
    fn lines_joined_map_to_the_line_that_holds_them() {
        let diff =
            modified("@@ -3,3 +3,2 @@\n-x = foo(\n-    a,\n-    b);\n+x = foo(a,\n+    b);\n");
        assert_eq!(diff.map(4, 4), (3, 3));
        assert_eq!(diff.map(3, 5), (3, 4));
    }

    #[test]
    fn a_reindented_line_stays_one_line() {
        let diff = modified("@@ -10,3 +10,3 @@\n-a\n-    b\n-c\n+a\n+        b\n+c\n");
        assert_eq!(diff.map(11, 11), (11, 11));
    }

    #[test]
    fn a_rename_carries_both_paths() {
        let patch = "diff --git a/a.rs b/b.rs\nsimilarity index 90%\nrename from a.rs\nrename to b.rs\n--- a/a.rs\n+++ b/b.rs\n@@ -1 +1 @@\n-x\n+y\n";
        let diff = parse(patch).remove(0);
        assert_eq!(
            (diff.old.as_str(), diff.new.as_deref()),
            ("a.rs", Some("b.rs"))
        );
    }

    #[test]
    fn a_deleted_file_has_no_new_path() {
        let patch = "diff --git a/a.rs b/a.rs\ndeleted file mode 100644\nindex 1..0\n--- a/a.rs\n+++ /dev/null\n@@ -1,2 +0,0 @@\n-x\n-y\n";
        assert_eq!(parse(patch).remove(0).new, None);
    }

    #[test]
    fn a_pure_rename_has_no_hunks() {
        let patch =
            "diff --git a/a.rs b/b.rs\nsimilarity index 100%\nrename from a.rs\nrename to b.rs\n";
        let diff = parse(patch).remove(0);
        assert!(diff.hunks.is_empty());
        assert_eq!(diff.map(3, 4), (3, 4));
    }
}
