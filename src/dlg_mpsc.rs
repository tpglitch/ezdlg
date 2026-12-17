use std::{sync::mpsc, thread, time::Duration};

use crate::dlg::uinput;

/// A result of a user input with timeout dialog
pub enum InputResult {
    Submitted(Option<String>),
    TimedOut,
}

/// Gets user input, but sets a time limit, Returns an `InputResult`.
pub fn uinput_with_timeout(title: &str, desc: &str, timeout: Duration) -> InputResult {
    let (tx, rx) = mpsc::channel();

    // Clone strings so they can move into the spawned thread
    let title = title.to_string();
    let desc = desc.to_string();

    thread::spawn(move || {
        let res = uinput(&title, &desc);
        // Ignore send errors in case the main thread already timed out
        let _ = tx.send(res);
    });

    match rx.recv_timeout(timeout) {
        Ok(user_response) => InputResult::Submitted(user_response),
        Err(mpsc::RecvTimeoutError::Timeout) => InputResult::TimedOut,
        Err(mpsc::RecvTimeoutError::Disconnected) => InputResult::Submitted(None),
    }
}
