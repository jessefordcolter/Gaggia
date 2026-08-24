pub const MILLIS_PER_SECOND: u64 = 1_000;
pub const SECONDS_PER_MINUTE: u64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerState {
    Idle,
    Running { started_ms: u64 },
    Stopped { total_ms: u64 },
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

    pub fn press(&mut self, now_ms: u64) {
        self.state = match self.state {
            TimerState::Idle => TimerState::Running { started_ms: now_ms },
            TimerState::Running { started_ms } => TimerState::Stopped {
                total_ms: now_ms.saturating_sub(started_ms),
            },
            TimerState::Stopped { .. } => TimerState::Idle,
        };
    }

    pub fn elapsed_ms(&self, now_ms: u64) -> u64 {
        match self.state {
            TimerState::Idle => 0,
            TimerState::Running { started_ms } => now_ms.saturating_sub(started_ms),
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
