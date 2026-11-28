//! Desktop notification via `notify-send` when a phase ends.

use std::process::Command;
use std::process::Stdio;

use crate::timer::Phase;

/// Tell the desktop that a phase ended and the next one is waiting.
///
/// Missing `notify-send` is ignored so the bar keeps updating.
pub fn phase_changed(phase: Phase) {
    let body = match phase {
        Phase::Idle => "Idle",
        Phase::Work => "Time to work",
        Phase::ShortBreak => "Short break",
        Phase::LongBreak => "Long break",
    };
    let _ = Command::new("notify-send")
        .args(["-a", "rustodoro", "Pomodoro", body])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
