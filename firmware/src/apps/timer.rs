use embassy_time::{Duration, Instant, Timer};

pub struct TimerApp {
    started: Option<Instant>,
    elapsed: Duration,
    running: bool,
}

impl TimerApp {
    pub fn new() -> Self {
        Self {
            started: None,
            elapsed: Duration::from_secs(0),
            running: false,
        }
    }

    pub async fn tick(&mut self, key: Option<char>) {
        if let Some(c) = key {
            match c {
                ' ' => self.toggle(),
                '\x08' => self.reset(),
                _ => {}
            }
        }
        if self.running {
            if let Some(start) = self.started {
                self.elapsed = start.elapsed();
            }
        }
        Timer::after(Duration::from_millis(50)).await;
    }

    fn toggle(&mut self) {
        if self.running {
            self.running = false;
            self.started = None;
        } else {
            self.running = true;
            self.started = Some(Instant::now() - self.elapsed);
        }
    }

    fn reset(&mut self) {
        self.running = false;
        self.started = None;
        self.elapsed = Duration::from_secs(0);
    }

    pub fn elapsed_display(&self) -> heapless::String<16> {
        let total = self.elapsed.as_secs();
        let h = total / 3600;
        let m = (total / 60) % 60;
        let s = total % 60;
        let mut out = heapless::String::new();
        let _ = core::fmt::write(&mut out, format_args!("{h:02}:{m:02}:{s:02}"));
        out
    }

    pub fn is_running(&self) -> bool {
        self.running
    }
}

impl Default for TimerApp {
    fn default() -> Self {
        Self::new()
    }
}
