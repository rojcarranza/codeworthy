//! Reads a changelog and release notes: which headings they have, and what stands under them.

use std::collections::BTreeSet;
use std::ops::Range;

use pulldown_cmark::{Event, Parser, Tag, TagEnd};

/// A Markdown text, cut at its headings. A comment or a heading in fenced code is none.
pub struct Document<'a> {
    text: &'a str,
    sections: Vec<Section>,
}

/// A heading and what stands before the next one. The first has no heading.
#[derive(Default)]
struct Section {
    level: usize,
    title: String,
    /// Whether a word stands under the heading itself.
    holds: bool,
    at: Vec<Range<usize>>,
}

impl<'a> Document<'a> {
    pub fn read(text: &'a str) -> Self {
        let mut sections = vec![Section::default()];
        let mut in_heading = false;
        for (event, range) in Parser::new(text).into_offset_iter() {
            let last = sections.last_mut().expect("there is a first section");
            match event {
                Event::Start(Tag::Heading { level, .. }) => {
                    in_heading = true;
                    sections.push(Section {
                        level: level as usize,
                        ..Section::default()
                    });
                }
                Event::End(TagEnd::Heading(_)) => in_heading = false,
                Event::Text(words) | Event::Code(words) if in_heading => last.title += &words,
                Event::Text(words) | Event::Code(words) => {
                    last.holds |= words.contains(char::is_alphanumeric);
                    last.at.push(range);
                }
                _ => {}
            }
        }
        Self { text, sections }
    }

    /// The sections under a heading: its own, and those of the smaller headings that follow it.
    fn under(&self, at: usize) -> Range<usize> {
        let level = self.sections[at].level;
        let next = |section: &Section| section.level <= level;
        let rest = &self.sections[at + 1..];
        at..rest
            .iter()
            .position(next)
            .map_or(self.sections.len(), |n| at + 1 + n)
    }

    /// Whether text stands under a heading that `is` picks, or `None` when it picks none.
    fn holds(&self, is: impl Fn(&Section) -> bool) -> Option<bool> {
        let picked = (1..self.sections.len()).filter(|at| is(&self.sections[*at]));
        picked
            .map(|at| self.sections[self.under(at)].iter().any(|s| s.holds))
            .reduce(|one, other| one || other)
    }

    /// Whether a version's entry in a changelog says anything, or `None` when no heading names it.
    pub fn entry(&self, version: &str) -> Option<bool> {
        let part = |c: char| c.is_alphanumeric() || ".-+_".contains(c);
        self.holds(|section| {
            let mut words = section.title.split(|c| !part(c));
            words.any(|word| word == version || word.strip_prefix(['v', 'V']) == Some(version))
        })
    }

    /// Whether anything stands under `## Roll back`, or `None` when there is no such heading.
    pub fn roll_back(&self) -> Option<bool> {
        self.holds(is_roll_back)
    }

    /// Whether the text says anything beside its headings and the way to roll back.
    pub fn says_more(&self) -> bool {
        let roll_back: BTreeSet<usize> = (1..self.sections.len())
            .filter(|at| is_roll_back(&self.sections[*at]))
            .flat_map(|at| self.under(at))
            .collect();
        let mut rest = (0..self.sections.len()).filter(|at| !roll_back.contains(at));
        rest.any(|at| self.sections[at].holds)
    }

    /// The lines about crash reports, or under a heading about them, with their numbers.
    pub fn crash_reports(&self) -> Vec<(usize, &'a str)> {
        let about = |words: &str| {
            let words = words.to_lowercase().replace('-', " ");
            words.contains("crash report")
        };
        let headed: BTreeSet<usize> = (1..self.sections.len())
            .filter(|at| about(&self.sections[*at].title))
            .flat_map(|at| self.under(at))
            .collect();
        let line_of = |byte: usize| self.text[..byte].matches('\n').count();
        let lines: Vec<&str> = self.text.lines().collect();
        let mut found = BTreeSet::new();
        for (at, section) in self.sections.iter().enumerate() {
            for range in &section.at {
                let last = range.end.max(range.start + 1) - 1;
                found.extend(
                    (line_of(range.start)..=line_of(last))
                        .filter(|line| headed.contains(&at) || about(lines[*line])),
                );
            }
        }
        found
            .into_iter()
            .filter(|line| lines[*line].contains(char::is_alphanumeric))
            .map(|line| (line + 1, lines[line].trim()))
            .collect()
    }
}

fn is_roll_back(section: &Section) -> bool {
    section.level == 2 && section.title.trim().eq_ignore_ascii_case("roll back")
}
