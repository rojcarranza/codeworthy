//! What the report opens of an issue.

use crate::common::Run;

pub trait Opened {
    /// The report opens an issue by this name at this place. Not every tool gives a column, and
    /// the place may leave it out.
    fn opens(&self, code: i32, place: &str, name: &str);
    /// The same, where what was seen holds these words.
    fn opens_as(&self, code: i32, place: &str, name: &str, words: &str);
}

impl Opened for Run {
    fn opens(&self, code: i32, place: &str, name: &str) {
        self.opens_as(code, place, name, "");
    }

    fn opens_as(&self, code: i32, place: &str, name: &str, words: &str) {
        self.ended(code);
        let opens = |line: &str| {
            let (number, rest) = line.split_once(" of ")?;
            number.parse::<usize>().ok()?;
            let (_, rest) = rest.split_once("  ")?;
            let (at, named) = rest.split_once("  ").unwrap_or((rest, ""));
            let column = at.strip_prefix(place)?;
            let is_there = column.is_empty() || column.starts_with(':');
            (is_there && named == name).then_some(())
        };
        let lines: Vec<&str> = self.out.lines().collect();
        let saw = |rest: &[&str]| {
            let saw = rest.iter().find(|line| line.starts_with("  saw: "));
            saw.is_some_and(|saw| saw.contains(words))
        };
        assert!(
            (0..lines.len()).any(|at| opens(lines[at]).is_some() && saw(&lines[at..])),
            "no {name:?} at {place:?} in:\n{}",
            self.out
        );
    }
}
