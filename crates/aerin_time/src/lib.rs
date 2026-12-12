use std::time::Instant;

pub struct Time {
    startup: Instant,
    last_frame: Instant,
    delta: f32,
    elapsed: f32,
}

impl Default for Time {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            startup: now,
            last_frame: now,
            delta: 0.0,
            elapsed: 0.0,
        }
    }
}

impl Time {
    pub fn update(&mut self) {
        let now = Instant::now();
        self.delta = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.elapsed = now.duration_since(self.startup).as_secs_f32();
        self.last_frame = now;
    }

    #[inline]
    pub fn delta(&self) -> f32 {
        self.delta
    }

    #[inline]
    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }
}
