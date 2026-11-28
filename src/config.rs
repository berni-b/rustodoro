use std::time::Duration;

/// Durations and bar colors. Values are compiled-in defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub work: Duration,
    pub short_break: Duration,
    pub long_break: Duration,
    pub sessions_per_long_break: u32,
    pub color_work: String,
    pub color_short_break: String,
    pub color_long_break: String,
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
