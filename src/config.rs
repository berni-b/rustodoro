//! Compiled-in durations and colors.

use std::time::Duration;

/// Durations and bar colors. Values are compiled-in defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Length of a work session.
    pub work: Duration,
    /// Length of a short break.
    pub short_break: Duration,
    /// Length of a long break.
    pub long_break: Duration,
    /// Finished work sessions that precede a long break.
    pub sessions_per_long_break: u32,
    /// `#rrggbb` color for a work session.
    pub color_work: String,
    /// `#rrggbb` color for a short break.
    pub color_short_break: String,
    /// `#rrggbb` color for a long break.
    pub color_long_break: String,
    /// `#rrggbb` color while idle.
    pub color_idle: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            work: Duration::from_secs(25 * 60),
            short_break: Duration::from_secs(5 * 60),
            long_break: Duration::from_secs(15 * 60),
            sessions_per_long_break: 4,
            color_work: "#e06c75".to_string(),
            color_short_break: "#98c379".to_string(),
            color_long_break: "#61afef".to_string(),
            color_idle: "#abb2bf".to_string(),
        }
    }
}
