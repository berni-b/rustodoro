use std::time::Duration;
use std::time::Instant;

use crate::config::Config;
use crate::protocol::Block;

const BLOCK_NAME: &str = "pomodoro";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Work,
    ShortBreak,
    LongBreak,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Phase::Idle => "idle",
            Phase::Work => "work",
            Phase::ShortBreak => "break",
            Phase::LongBreak => "long break",
        }
    }
}

/// A phase change caused by the deadline elapsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transition {
    pub from: Phase,
    pub to: Phase,
}

/// Deadline-based Pomodoro state machine.
///
/// Remaining time is always `deadline - now`. A finished phase waits, shown as
/// urgent, until a left click starts the next one.
pub struct Timer {
    config: Config,
    phase: Phase,
    deadline: Option<Instant>,
    paused_remaining: Option<Duration>,
    completed_work: u32,
    waiting: bool,
}

impl Timer {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            phase: Phase::Idle,
            deadline: None,
            paused_remaining: None,
            completed_work: 0,
            waiting: false,
        }
    }

    pub fn on_click(&mut self, button: u8, now: Instant) {
        match button {
            1 => self.primary_click(now),
            3 => self.skip(),
            _ => {}
        }
    }

    /// Advance one phase when the deadline has passed.
    pub fn poll(&mut self, now: Instant) -> Option<Transition> {
        let deadline = self.deadline?;
        if now < deadline {
            return None;
        }
        let from = self.phase;
        self.advance();
        Some(Transition {
            from,
            to: self.phase,
        })
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        if let Some(deadline) = self.deadline {
            return deadline.saturating_duration_since(now);
        }
        if let Some(paused) = self.paused_remaining {
            return paused;
        }
        self.duration_of(self.phase)
    }

    pub fn block(&self, now: Instant) -> Block {
        let phase = self.phase;
        Block {
            full_text: format!(
                "{} {}",
                format_remaining(self.remaining(now)),
                phase.label()
            ),
            name: BLOCK_NAME.to_string(),
            color: self.color_of(phase),
            urgent: self.phase == Phase::Idle || self.waiting,
        }
    }

    fn primary_click(&mut self, now: Instant) {
        if self.deadline.is_some() {
            self.pause(now);
        } else {
            self.start(now);
        }
    }

    fn start(&mut self, now: Instant) {
        if self.phase == Phase::Idle {
            self.phase = Phase::Work;
        }
        let duration = self
            .paused_remaining
            .take()
            .unwrap_or_else(|| self.duration_of(self.phase));
        self.deadline = Some(now + duration);
        self.waiting = false;
    }

    fn pause(&mut self, now: Instant) {
        if let Some(deadline) = self.deadline.take() {
            self.paused_remaining = Some(deadline.saturating_duration_since(now));
            self.waiting = false;
        }
    }

    fn skip(&mut self) {
        self.advance();
    }

    fn advance(&mut self) {
        self.deadline = None;
        self.paused_remaining = None;
        self.phase = match self.phase {
            Phase::Idle => Phase::Work,
            Phase::Work => {
                self.completed_work = self.completed_work.saturating_add(1);
                if self.completed_work >= self.config.sessions_per_long_break {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            Phase::ShortBreak => Phase::Work,
            Phase::LongBreak => {
                self.completed_work = 0;
                Phase::Work
            }
        };
        self.waiting = true;
    }

    fn duration_of(&self, phase: Phase) -> Duration {
        match phase {
            Phase::Idle | Phase::Work => self.config.work,
            Phase::ShortBreak => self.config.short_break,
            Phase::LongBreak => self.config.long_break,
        }
    }

    fn color_of(&self, phase: Phase) -> String {
        match phase {
            Phase::Idle => self.config.color_idle.clone(),
            Phase::Work => self.config.color_work.clone(),
            Phase::ShortBreak => self.config.color_short_break.clone(),
            Phase::LongBreak => self.config.color_long_break.clone(),
        }
    }
}

fn format_remaining(duration: Duration) -> String {
    let secs = duration.as_millis().div_ceil(1000);
    let mins = secs / 60;
    let secs = secs % 60;
    format!("{mins:02}:{secs:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        Config::default()
    }

    #[test]
    fn left_click_starts_work_from_idle() {
        let mut timer = Timer::new(config());
        let now = Instant::now();

        assert_eq!(timer.phase, Phase::Idle);
        assert!(timer.block(now).urgent);
        assert_eq!(timer.block(now).full_text, "25:00 idle");

        timer.on_click(1, now);

        assert_eq!(timer.phase, Phase::Work);
        assert_eq!(timer.remaining(now), config().work);
        assert!(!timer.block(now).urgent);
        assert_eq!(timer.block(now).full_text, "25:00 work");
    }

    #[test]
    fn pause_and_resume_preserve_remaining() {
        let mut timer = Timer::new(config());
        let start = Instant::now();
        timer.on_click(1, start);

        let paused_at = start + Duration::from_secs(60);
        timer.on_click(1, paused_at);
        let left = config().work - Duration::from_secs(60);
        assert_eq!(timer.remaining(paused_at), left);
        assert_eq!(
            timer.remaining(paused_at + Duration::from_secs(30)),
            left,
            "paused time does not tick"
        );

        let resume_at = paused_at + Duration::from_secs(30);
        timer.on_click(1, resume_at);
        assert_eq!(timer.remaining(resume_at), left);
        assert!(
            timer
                .poll(resume_at + left - Duration::from_secs(1))
                .is_none()
        );
        assert!(timer.poll(resume_at + left).is_some());
    }

    #[test]
    fn right_click_skips_work_to_short_break() {
        let mut timer = Timer::new(config());
        let now = Instant::now();
        timer.on_click(1, now);
        timer.on_click(3, now);

        assert_eq!(timer.phase, Phase::ShortBreak);
        assert!(timer.waiting);
        assert!(timer.block(now).urgent);
        assert_eq!(timer.remaining(now), config().short_break);
        assert_eq!(timer.block(now).full_text, "05:00 break");
    }

    #[test]
    fn work_completion_enters_short_break() {
        let mut timer = Timer::new(config());
        let start = Instant::now();
        timer.on_click(1, start);
        let end = start + config().work;

        assert!(timer.poll(end - Duration::from_millis(1)).is_none());
        let transition = timer.poll(end).expect("work ends");
        assert_eq!(
            transition,
            Transition {
                from: Phase::Work,
                to: Phase::ShortBreak,
            }
        );
        assert!(timer.waiting);
        assert!(timer.block(end).urgent);
        assert_eq!(timer.block(end).full_text, "05:00 break");
        assert!(timer.poll(end).is_none(), "a finished phase waits");
    }

    #[test]
    fn fourth_work_session_rolls_into_long_break() {
        let mut timer = Timer::new(config());
        let mut now = Instant::now();

        for session in 1..=4 {
            timer.on_click(1, now);
            assert_eq!(timer.phase, Phase::Work);
            now += config().work;
            let transition = timer.poll(now).expect("work ends");
            assert_eq!(transition.from, Phase::Work);

            if session < 4 {
                assert_eq!(transition.to, Phase::ShortBreak);
                timer.on_click(1, now);
                now += config().short_break;
                let finished_break = timer.poll(now).expect("break ends");
                assert_eq!(finished_break.to, Phase::Work);
                assert!(timer.waiting);
            } else {
                assert_eq!(transition.to, Phase::LongBreak);
                assert!(timer.waiting);
                assert_eq!(timer.block(now).full_text, "15:00 long break");
            }
        }
    }
}
