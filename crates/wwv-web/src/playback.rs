//! Direct Rust translation of the upstream globe animation-loop timekeeping.

#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackClock {
    smoothed_sim_ms: f64,
    last_perf_ms: f64,
    last_store_update_perf_ms: f64,
    performance_origin_ms: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaybackTick {
    pub now_ms: f64,
    pub store_update_due: bool,
    pub still_playing: bool,
}

impl PlaybackClock {
    pub fn new(now_perf_ms: f64, system_now_ms: f64) -> Self {
        Self {
            smoothed_sim_ms: system_now_ms,
            last_perf_ms: now_perf_ms,
            last_store_update_perf_ms: now_perf_ms,
            performance_origin_ms: system_now_ms - now_perf_ms,
        }
    }

    /// Advance playback-mode time exactly as the upstream animation loop:
    /// scrub jumps resync immediately, playback advances by frame delta times
    /// speed, the end of the range clamps and pauses, and store writes are
    /// throttled to roughly 15fps.
    pub fn tick_playback(
        &mut self,
        now_perf_ms: f64,
        store_time_ms: f64,
        is_playing: bool,
        playback_speed: f64,
        range_end_ms: f64,
    ) -> PlaybackTick {
        let delta_perf = now_perf_ms - self.last_perf_ms;
        self.last_perf_ms = now_perf_ms;
        let mut still_playing = is_playing;

        if (self.smoothed_sim_ms - store_time_ms).abs() > 100.0 {
            self.smoothed_sim_ms = store_time_ms;
        } else if is_playing {
            self.smoothed_sim_ms += delta_perf * playback_speed;
            if self.smoothed_sim_ms >= range_end_ms {
                self.smoothed_sim_ms = range_end_ms;
                still_playing = false;
            }
        }

        let store_update_due = is_playing && now_perf_ms - self.last_store_update_perf_ms > 66.0;
        if store_update_due {
            self.last_store_update_perf_ms = now_perf_ms;
        }
        PlaybackTick {
            now_ms: self.smoothed_sim_ms,
            store_update_due,
            still_playing,
        }
    }

    /// Advance live-mode time using high-resolution performance time while
    /// re-anchoring when the coarse system clock drifts, as upstream does.
    pub fn tick_live(&mut self, now_perf_ms: f64, system_now_ms: f64) -> f64 {
        self.last_perf_ms = now_perf_ms;
        let perf_now_unix = self.performance_origin_ms + now_perf_ms;
        if (system_now_ms - perf_now_unix).abs() > 50.0 {
            self.performance_origin_ms = system_now_ms - now_perf_ms;
        }
        let now_ms = self.performance_origin_ms + now_perf_ms;
        self.smoothed_sim_ms = now_ms;
        now_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_advances_by_speed_and_throttles_store_updates() {
        let mut clock = PlaybackClock::new(0.0, 1_000.0);
        clock.tick_playback(0.0, 10_000.0, false, 1.0, 20_000.0);
        let tick = clock.tick_playback(33.0, 10_000.0, true, 10.0, 20_000.0);
        assert_eq!(tick.now_ms, 10_330.0);
        assert!(!tick.store_update_due);
        let tick = clock.tick_playback(100.0, 10_000.0, true, 10.0, 20_000.0);
        assert!(tick.store_update_due);
    }

    #[test]
    fn playback_clamps_end_and_stops() {
        let mut clock = PlaybackClock::new(0.0, 0.0);
        clock.tick_playback(0.0, 9_000.0, false, 1.0, 10_000.0);
        let tick = clock.tick_playback(2_000.0, 9_000.0, true, 1.0, 10_000.0);
        assert_eq!(tick.now_ms, 10_000.0);
        assert!(!tick.still_playing);
    }

    #[test]
    fn live_time_reanchors_on_system_clock_drift() {
        let mut clock = PlaybackClock::new(1_000.0, 10_000.0);
        assert_eq!(clock.tick_live(1_100.0, 10_100.0), 10_100.0);
        assert_eq!(clock.tick_live(1_200.0, 11_000.0), 11_000.0);
    }
}
