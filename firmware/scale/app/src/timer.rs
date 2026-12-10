//! Shot timer: start, stop, resume into the same total, and reset.
//!
//! Time is passed in from outside rather than read here, so the whole thing is
//! pure and testable. `carried_ms` is what makes resume work — stopping banks
//! the elapsed total, and starting again adds to it rather than restarting.
pub const MILLIS_PER_SECOND: u64 = 1_000;
pub const SECONDS_PER_MINUTE: u64 = 60;
pub const SECONDS_PER_HOUR: u64 = 60 * SECONDS_PER_MINUTE;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerState {
    Idle,
    /// Counting. `carried_ms` is time banked by earlier runs, so resuming a
    /// stopped shot continues the total instead of starting over.
    Running {
        since_ms: u64,
        carried_ms: u64,
    },
    Stopped {
        total_ms: u64,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct ShotTimer {
    state: TimerState,
}

impl ShotTimer {
    pub const fn new() -> Self {
        Self {
            state: TimerState::Idle,
        }
    }

    pub const fn state(&self) -> TimerState {
        self.state
    }

    /// Start, stop, or resume. A stopped shot resumes rather than clearing:
    /// cutting the pump and restarting it is one shot, not two. Clearing is
    /// [`Self::reset`], on a deliberate long press.
    pub fn press(&mut self, now_ms: u64) {
        self.state = match self.state {
            TimerState::Idle => TimerState::Running {
                since_ms: now_ms,
                carried_ms: 0,
            },
            TimerState::Running {
                since_ms,
                carried_ms,
            } => TimerState::Stopped {
                total_ms: carried_ms + now_ms.saturating_sub(since_ms),
            },
            TimerState::Stopped { total_ms } => TimerState::Running {
                since_ms: now_ms,
                carried_ms: total_ms,
            },
        };
    }

    /// Clears back to zero from any state.
    pub fn reset(&mut self) {
        self.state = TimerState::Idle;
    }

    pub fn elapsed_ms(&self, now_ms: u64) -> u64 {
        match self.state {
            TimerState::Idle => 0,
            TimerState::Running {
                since_ms,
                carried_ms,
            } => carried_ms + now_ms.saturating_sub(since_ms),
            TimerState::Stopped { total_ms } => total_ms,
        }
    }

    pub const fn is_running(&self) -> bool {
        matches!(self.state, TimerState::Running { .. })
    }
}

impl Default for ShotTimer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_stops_and_reports_elapsed() {
        let mut timer = ShotTimer::new();
        assert_eq!(timer.elapsed_ms(0), 0);
        timer.press(1_000);
        assert!(timer.is_running());
        assert_eq!(timer.elapsed_ms(4_000), 3_000);
        timer.press(4_000);
        assert!(!timer.is_running());
        assert_eq!(timer.elapsed_ms(9_999), 3_000);
    }

    #[test]
    fn resuming_continues_the_total_rather_than_restarting() {
        let mut timer = ShotTimer::new();
        timer.press(0); // start
        timer.press(3_000); // stop at 3 s
        timer.press(10_000); // pump back on, 7 s later
        assert!(timer.is_running());
        // Banked 3 s plus 2 s since resuming — the gap is not counted.
        assert_eq!(timer.elapsed_ms(12_000), 5_000);
    }

    #[test]
    fn repeated_stop_resume_keeps_accumulating() {
        let mut timer = ShotTimer::new();
        timer.press(0);
        timer.press(1_000); // 1 s banked
        timer.press(5_000);
        timer.press(6_000); // 2 s banked
        timer.press(9_000);
        assert_eq!(timer.elapsed_ms(10_000), 3_000);
    }

    #[test]
    fn reset_clears_from_any_state() {
        let mut timer = ShotTimer::new();
        timer.press(0);
        timer.reset();
        assert_eq!(timer.state(), TimerState::Idle);
        assert_eq!(timer.elapsed_ms(5_000), 0);

        timer.press(0);
        timer.press(2_000);
        timer.reset();
        assert_eq!(timer.state(), TimerState::Idle);
        assert_eq!(timer.elapsed_ms(5_000), 0);
    }

    #[test]
    fn a_reset_timer_starts_from_zero_again() {
        let mut timer = ShotTimer::new();
        timer.press(0);
        timer.press(8_000);
        timer.reset();
        timer.press(20_000);
        assert_eq!(timer.elapsed_ms(21_000), 1_000);
    }
}
