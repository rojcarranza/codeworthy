//! The one line that says what dod is doing while it works, on a terminal alone. It goes to the
//! error output and is gone before the result prints.

use std::io::{IsTerminal, Write};
use std::sync::Mutex;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

struct Step {
    says: String,
    since: Instant,
    /// How many checks started, out of how many there may be. 0 while that is not known.
    at: usize,
    of: usize,
}

static STEP: Mutex<Option<Step>> = Mutex::new(None);

/// How often the seconds are drawn again.
const TICK: Duration = Duration::from_millis(250);

/// Draws the line until it is dropped.
pub struct Progress {
    stop: Option<Sender<()>>,
    drawing: Option<JoinHandle<()>>,
}

impl Progress {
    /// `None` where nobody would see the line, or where it could not be taken back.
    pub fn start() -> Option<Self> {
        if !std::io::stderr().is_terminal() || crate::terminal::is_dumb() {
            return None;
        }
        set(Some(Step {
            says: "reading the project".into(),
            since: Instant::now(),
            at: 0,
            of: 0,
        }));
        let (stop, stopped) = channel();
        draw();
        let drawing = std::thread::spawn(move || {
            while stopped.recv_timeout(TICK) == Err(RecvTimeoutError::Timeout) {
                draw();
            }
        });
        Some(Self {
            stop: Some(stop),
            drawing: Some(drawing),
        })
    }
}

impl Drop for Progress {
    fn drop(&mut self) {
        self.stop.take();
        if let Some(drawing) = self.drawing.take() {
            drawing.join().ok();
        }
        set(None);
        say("");
    }
}

/// How many checks may run.
pub fn expect(checks: usize) {
    if let Ok(mut step) = STEP.lock()
        && let Some(step) = step.as_mut()
    {
        step.of = checks;
    }
}

/// A check begins.
pub fn on(rule: &str, tool: &str) {
    let mut has_step = false;
    if let Ok(mut step) = STEP.lock()
        && let Some(step) = step.as_mut()
    {
        has_step = true;
        step.says = format!("checking {rule} with {tool}");
        step.since = Instant::now();
        step.at += 1;
        if step.of > 0 {
            step.of = step.of.max(step.at);
        }
    }
    if has_step {
        draw();
    }
}

fn set(new: Option<Step>) {
    if let Ok(mut step) = STEP.lock() {
        *step = new;
    }
}

fn draw() {
    let line = STEP.lock().ok().and_then(|step| {
        let Step {
            says,
            since,
            at,
            of,
        } = step.as_ref()?;
        let count = if *at > 0 && *of > 0 {
            format!(", {at} of {of}")
        } else {
            String::new()
        };
        Some(format!("{says}{count}, {} s", since.elapsed().as_secs()))
    });
    if let Some(line) = line {
        say(&line);
    }
}

/// Puts a line in place of the one before it. One that wrapped could not be taken back.
fn say(line: &str) {
    let width = crossterm::terminal::size().map_or(80, |(width, _)| usize::from(width));
    let line: String = line.chars().take(width.saturating_sub(1)).collect();
    let mut out = std::io::stderr().lock();
    write!(out, "\r{line}\x1b[K")
        .and_then(|()| out.flush())
        .ok();
}
