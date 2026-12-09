//! The shape of a set of timings.

use std::time::Duration;

/// The timings of one operation, the slowest of them included: the
/// deadlines are chosen from the slowest run.
#[derive(Debug, PartialEq, Eq)]
pub struct Distribution {
    pub runs: usize,
    pub min: Duration,
    pub median: Duration,
    pub p95: Duration,
    pub max: Duration,
    /// The medians of the runs before and after the middle one. A
    /// difference between them means the machine was changing while the
    /// runs went by, and the number of runs says little.
    pub first_half: Duration,
    pub second_half: Duration,
}

impl Distribution {
    #[must_use]
    pub fn of(samples: &[Duration]) -> Option<Self> {
        let sorted = sorted(samples);
        let median = nearest_rank(&sorted, 50)?;
        let (first, second) = samples.split_at(samples.len() / 2);
        Some(Self {
            runs: samples.len(),
            min: *sorted.first()?,
            median,
            p95: nearest_rank(&sorted, 95)?,
            max: *sorted.last()?,
            first_half: nearest_rank(&sorted_or(first, &sorted), 50)?,
            second_half: nearest_rank(&sorted_or(second, &sorted), 50)?,
        })
    }
}

fn sorted(samples: &[Duration]) -> Vec<Duration> {
    let mut sorted = samples.to_vec();
    sorted.sort();
    sorted
}

fn sorted_or(half: &[Duration], whole: &[Duration]) -> Vec<Duration> {
    if half.is_empty() {
        whole.to_vec()
    } else {
        sorted(half)
    }
}

/// The nearest-rank percentile: the sample at rank `ceil(percent * n / 100)`.
fn nearest_rank(sorted: &[Duration], percent: usize) -> Option<Duration> {
    let rank = (percent * sorted.len()).div_ceil(100).max(1);
    sorted.get(rank - 1).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn milliseconds(range: std::ops::RangeInclusive<u64>) -> Vec<Duration> {
        range.map(Duration::from_millis).collect()
    }

    #[test]
    fn a_hundred_runs_give_the_nearest_rank_percentiles() {
        let distribution = Distribution::of(&milliseconds(1..=100)).unwrap();
        assert_eq!(distribution.runs, 100);
        assert_eq!(distribution.min, Duration::from_millis(1));
        assert_eq!(distribution.median, Duration::from_millis(50));
        assert_eq!(distribution.p95, Duration::from_millis(95));
        assert_eq!(distribution.max, Duration::from_millis(100));
    }

    #[test]
    fn the_rank_of_a_percentile_rounds_up() {
        let distribution = Distribution::of(&milliseconds(1..=10)).unwrap();
        assert_eq!(distribution.median, Duration::from_millis(5));
        assert_eq!(distribution.p95, Duration::from_millis(10));
    }

    #[test]
    fn the_order_of_the_runs_does_not_change_the_percentiles() {
        let mut samples = milliseconds(1..=100);
        samples.reverse();
        let distribution = Distribution::of(&samples).unwrap();
        assert_eq!(distribution.median, Duration::from_millis(50));
        assert_eq!(distribution.max, Duration::from_millis(100));
    }

    #[test]
    fn the_halves_are_the_runs_before_and_after_the_middle_one() {
        let distribution = Distribution::of(&milliseconds(1..=100)).unwrap();
        assert_eq!(distribution.first_half, Duration::from_millis(25));
        assert_eq!(distribution.second_half, Duration::from_millis(75));
    }

    #[test]
    fn one_run_is_every_percentile() {
        let distribution = Distribution::of(&milliseconds(7..=7)).unwrap();
        assert_eq!(distribution.min, Duration::from_millis(7));
        assert_eq!(distribution.p95, Duration::from_millis(7));
        assert_eq!(distribution.first_half, Duration::from_millis(7));
        assert_eq!(distribution.second_half, Duration::from_millis(7));
    }

    #[test]
    fn no_runs_have_no_distribution() {
        assert_eq!(Distribution::of(&[]), None);
    }
}
