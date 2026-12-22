// Copyright (c) 2026 Jeremy Ellis and contributors

//! What the translator says while it works: its log messages and the text of a panic, collected
//! per translation instead of being printed.
//!
//! The logger and the panic hook belong to this library's own copy of the log crate and of the
//! Rust runtime, so a program that loads the library keeps its own. Both only write to a record of
//! the calling thread, and only while [`collect`] runs there.

use std::cell::RefCell;
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::sync::Once;

/// The most log messages kept for one translation.
const MAX_MESSAGES: usize = 64;
/// The most bytes kept of one log message or panic text.
const MAX_MESSAGE_BYTES: usize = 4096;

#[derive(Default)]
struct Record {
    messages: Vec<String>,
    dropped: usize,
    panic_text: Option<String>,
}

thread_local! {
    static RECORD: RefCell<Option<Record>> = const { RefCell::new(None) };
}

struct RecordLogger;

impl log::Log for RecordLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Warn
    }

    fn log(&self, message: &log::Record) {
        if !self.enabled(message.metadata()) {
            return;
        }
        with_record(|record| {
            let mut text = message.args().to_string();
            truncate(&mut text, MAX_MESSAGE_BYTES);
            let text = text.trim().to_owned();
            if record.messages.contains(&text) {
                return;
            }
            if record.messages.len() < MAX_MESSAGES {
                record.messages.push(text);
            } else {
                record.dropped += 1;
            }
        });
    }

    fn flush(&self) {}
}

static LOGGER: RecordLogger = RecordLogger;

/// Runs `action` on this thread's record; false when nothing is being collected here.
fn with_record(action: impl FnOnce(&mut Record)) -> bool {
    RECORD.with(|cell| match cell.try_borrow_mut() {
        Ok(mut record) => record.as_mut().map(action).is_some(),
        Err(_) => false,
    })
}

fn panic_text(info: &PanicHookInfo) -> String {
    let mut text = info
        .payload_as_str()
        .unwrap_or("a panic without a text")
        .to_owned();
    truncate(&mut text, MAX_MESSAGE_BYTES);
    if let Some(location) = info.location() {
        text.push_str(&format!(" ({}:{})", location.file(), location.line()));
    }
    text
}

fn install() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        if log::set_logger(&LOGGER).is_ok() {
            log::set_max_level(log::LevelFilter::Warn);
        }
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            let text = panic_text(info);
            if !with_record(|record| record.panic_text = Some(text)) {
                previous(info);
            }
        }));
    });
}

/// The outcome of a collected action.
pub struct Collected<T> {
    /// What the action returned, or the text of the panic that ended it.
    pub outcome: Result<T, String>,
    /// The warnings and errors logged on the way, each once, in order.
    pub messages: Vec<String>,
}

/// Runs `action` on this thread, catching a panic and collecting the log messages.
pub fn collect<T>(action: impl FnOnce() -> T) -> Collected<T> {
    install();
    RECORD.with(|cell| *cell.borrow_mut() = Some(Record::default()));
    // The action owns or only reads what it uses, and a half-made module is dropped with it.
    let outcome = panic::catch_unwind(AssertUnwindSafe(action));
    let record = RECORD.with(|cell| cell.borrow_mut().take());
    let mut record = record.unwrap_or_default();
    if record.dropped > 0 {
        record
            .messages
            .push(format!("... and {} more messages", record.dropped));
    }
    Collected {
        outcome: outcome.map_err(|_| {
            record
                .panic_text
                .unwrap_or_else(|| "a panic without a text".to_owned())
        }),
        messages: record.messages,
    }
}

/// The messages collected so far by the [`collect`] this is called in.
pub fn messages() -> Vec<String> {
    let mut messages = Vec::new();
    with_record(|record| messages.clone_from(&record.messages));
    messages
}

/// Cuts `text` to at most `max` bytes, at a character boundary.
pub fn truncate(text: &mut String, max: usize) {
    if text.len() > max {
        text.truncate(text.floor_char_boundary(max));
        text.push_str("...");
    }
}
