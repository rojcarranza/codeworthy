//! Where dod prints: how wide a window is, whether it takes color, and lines made of parts that
//! each have a look of their own.

use std::io::IsTerminal;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Plain,
    Bold,
    Dim,
    /// It refuses.
    Red,
    /// It waits, or it is noted.
    Yellow,
    Green,
    /// The words of the verdict.
    NotDone,
    Done,
    /// The line that the keys act on.
    Picked,
}

impl Look {
    fn code(self) -> &'static str {
        match self {
            Self::Plain => "",
            Self::Bold => "1",
            Self::Dim => "2",
            Self::Red => "31",
            Self::Yellow => "33",
            Self::Green => "32",
            Self::NotDone => "1;31",
            Self::Done => "1;32",
            Self::Picked => "7",
        }
    }
}

#[derive(Clone, Default)]
pub struct Line(pub Vec<(String, Look)>);

impl Line {
    pub fn new(text: impl Into<String>, look: Look) -> Self {
        Self::default().and(text, look)
    }

    pub fn plain(text: impl Into<String>) -> Self {
        Self::new(text, Look::Plain)
    }

    pub fn and(mut self, text: impl Into<String>, look: Look) -> Self {
        self.0.push((text.into(), look));
        self
    }

    /// In letters.
    pub fn len(&self) -> usize {
        self.0.iter().map(|(text, _)| length(text)).sum()
    }

    /// The line with no letter that would move the cursor or change how the window looks, cut at
    /// the window's edge.
    pub fn shown(&self, width: usize) -> Self {
        let mut room = width;
        let parts = self.0.iter().map(|(text, look)| {
            let text = text.replace('\t', "    ");
            let text: String = text.chars().filter(|c| !c.is_control()).collect();
            let text = clip(&text, room);
            room -= length(&text);
            (text, *look)
        });
        Self(parts.collect())
    }

    /// The line on as many rows as it takes, none of them wider than the window.
    pub fn folded(&self, width: usize) -> Vec<Self> {
        let mut rows = vec![Self::default()];
        let mut room = width.max(1);
        for (text, look) in &self.shown(usize::MAX).0 {
            let mut text = text.as_str();
            while !text.is_empty() {
                if room == 0 {
                    rows.push(Self::default());
                    room = width.max(1);
                }
                let end = text
                    .char_indices()
                    .nth(room)
                    .map_or(text.len(), |(at, _)| at);
                let (now, rest) = text.split_at(end);
                room -= length(now);
                let row = rows.last_mut().expect("there is a first row");
                row.0.push((now.into(), *look));
                text = rest;
            }
        }
        rows
    }

    pub fn text(&self, color: bool) -> String {
        let parts = self.0.iter().filter(|(text, _)| !text.is_empty());
        let parts = parts.map(|(text, look)| match look.code() {
            code if color && !code.is_empty() => format!("\x1b[{code}m{text}\x1b[0m"),
            _ => text.clone(),
        });
        parts.collect::<String>()
    }
}

pub fn length(text: &str) -> usize {
    text.chars().count()
}

/// The text, or as much of it as there is room for and a mark that it goes on.
pub fn clip(text: &str, room: usize) -> String {
    if length(text) <= room {
        return text.into();
    }
    let kept = text.chars().take(room.saturating_sub(1));
    kept.chain((room > 0).then_some('…')).collect()
}

/// Every line at most `room` letters long, unless one word is longer. No room stands for no edge.
pub fn wrap(text: &str, room: Option<usize>) -> Vec<String> {
    let Some(room) = room else {
        return vec![text.into()];
    };
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let line = lines.last_mut().expect("there is a first line");
        if line.is_empty() {
            line.push_str(word);
        } else if length(line) + 1 + length(word) > room {
            lines.push(word.into());
        } else {
            line.push(' ');
            line.push_str(word);
        }
    }
    lines
}

/// What the output takes.
#[derive(Clone, Copy)]
pub struct Paper {
    /// `None` where it is no terminal, so that nothing is wrapped, cut or colored.
    pub width: Option<usize>,
    pub color: bool,
    /// Whether dod can read keys and draw over the window.
    pub has_keys: bool,
}

impl Paper {
    pub fn of_output() -> Self {
        let is_terminal = std::io::stdout().is_terminal();
        let size = || crossterm::terminal::size().map_or(80, |(width, _)| usize::from(width));
        let no_color = std::env::var_os("NO_COLOR").is_some_and(|set| !set.is_empty());
        Self {
            // A window that says nothing of its size has 0.
            width: is_terminal.then(|| match size() {
                0 => 80,
                width => width,
            }),
            color: is_terminal && !no_color && !is_dumb(),
            has_keys: is_terminal && std::io::stdin().is_terminal() && !is_dumb(),
        }
    }

    pub fn print(&self, lines: &[Line]) {
        use std::io::Write;
        let mut out = String::new();
        for line in lines {
            let line = match self.width {
                // What is long here is not in the list, such as a path or a command to copy.
                Some(_) => line.shown(usize::MAX).text(self.color),
                None => line.text(false),
            };
            out.push_str(&line);
            out.push('\n');
        }
        // Whoever reads may have closed the pipe, as `head` does, and that is no fault.
        std::io::stdout().write_all(out.as_bytes()).ok();
    }
}

/// A terminal that can draw no line over another.
pub fn is_dumb() -> bool {
    std::env::var_os("TERM").is_none_or(|term| term.is_empty() || term == "dumb")
}
