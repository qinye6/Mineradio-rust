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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_clock_counts_frames_and_delta() {
        let start = Instant::now();
        let mut clock = FrameClock::new(start);
        let timing = clock.tick(start + Duration::from_millis(16));

        assert_eq!(timing.frame_index, 1);
        assert_eq!(timing.delta, Duration::from_millis(16));
        assert_eq!(timing.elapsed, Duration::from_millis(16));
    }
}
