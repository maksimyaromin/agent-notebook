//! The result of a measurement, as a Markdown table.

use crate::distribution::Distribution;
use std::fmt::Write as _;
use std::time::Duration;

#[must_use]
pub fn table(rows: &[(String, Distribution)]) -> String {
    let mut text = String::from(
        "| Operation | Runs | Min | Median | 95th | Max | Median of first half | Median of second half |\n\
         |---|---|---|---|---|---|---|---|\n",
    );
    for (name, shape) in rows {
        let _ = writeln!(
            text,
            "| {name} | {} | {} | {} | {} | {} | {} | {} |",
            shape.runs,
            milliseconds(shape.min),
            milliseconds(shape.median),
            milliseconds(shape.p95),
            milliseconds(shape.max),
            milliseconds(shape.first_half),
            milliseconds(shape.second_half),
        );
    }
    text
}

fn milliseconds(duration: Duration) -> String {
    format!("{:.1}", duration.as_secs_f64() * 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_gives_each_figure_in_milliseconds_to_a_tenth() {
        let shape = Distribution {
            runs: 50,
            min: Duration::from_micros(1_234),
            median: Duration::from_millis(2),
            p95: Duration::from_millis(3),
            max: Duration::from_micros(4_960),
            first_half: Duration::from_millis(2),
            second_half: Duration::from_micros(2_100),
        };
        let text = table(&[("check, clean".to_owned(), shape)]);
        assert_eq!(
            text.lines().last().unwrap(),
            "| check, clean | 50 | 1.2 | 2.0 | 3.0 | 5.0 | 2.0 | 2.1 |"
        );
    }
}
