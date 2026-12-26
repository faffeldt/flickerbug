/// The effect's time, which can be paused and moved independently of real time.
pub struct Clock {
    pub playing: bool,
    elapsed_ms: f64,
    last_tick_ms: f64,
}

impl Clock {
    pub fn new() -> Self {
        Self {
            playing: true,
            elapsed_ms: 0.0,
            last_tick_ms: 0.0,
        }
    }

    pub fn t_ms(&self) -> u32 {
        self.elapsed_ms as u32
    }

    pub fn tick(&mut self, now_ms: f64) {
        if self.playing {
            self.elapsed_ms += now_ms - self.last_tick_ms;
        }
        self.last_tick_ms = now_ms;
    }

    pub fn step(&mut self, delta_ms: f64) {
        self.seek(self.elapsed_ms + delta_ms);
    }

    pub fn seek(&mut self, t_ms: f64) {
        self.playing = false;
        self.elapsed_ms = t_ms.max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumes_where_it_was_paused() {
        let mut clock = Clock::new();
        clock.tick(100.0);
        clock.playing = false;
        clock.tick(5000.0);
        assert_eq!(clock.t_ms(), 100);
        clock.playing = true;
        clock.tick(5016.0);
        assert_eq!(clock.t_ms(), 116);
    }

    #[test]
    fn stepping_pauses_and_moves_both_ways() {
        let mut clock = Clock::new();
        clock.tick(100.0);
        clock.step(16.0);
        clock.tick(5000.0);
        assert_eq!(clock.t_ms(), 116);
        clock.step(-32.0);
        assert_eq!(clock.t_ms(), 84);
    }

    #[test]
    fn stepping_back_stops_at_zero() {
        let mut clock = Clock::new();
        clock.seek(10.0);
        clock.step(-16.0);
        assert_eq!(clock.t_ms(), 0);
    }
}
