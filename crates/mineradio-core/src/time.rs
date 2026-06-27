use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameTiming {
    pub frame_index: u64,
    pub delta: Duration,
    pub elapsed: Duration,
}

#[derive(Debug, Clone)]
pub struct FrameClock {
    started_at: Instant,
    last_frame_at: Instant,
    frame_index: u64,
}

impl FrameClock {
    pub fn new(now: Instant) -> Self {
        Self {
            started_at: now,
            last_frame_at: now,
            frame_index: 0,
        }
    }

    pub fn tick(&mut self, now: Instant) -> FrameTiming {
        let delta = now.saturating_duration_since(self.last_frame_at);
        let elapsed = now.saturating_duration_since(self.started_at);
        self.last_frame_at = now;
        self.frame_index += 1;

        FrameTiming {
            frame_index: self.frame_index,
            delta,
            elapsed,
        }
    }
}
