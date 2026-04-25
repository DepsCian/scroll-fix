#[cfg(test)]
mod test;

use std::time::{Duration, Instant};

pub struct Filt {
    dir: i32,
    ts: Instant,
    thr: Duration,
}

impl Filt {
    pub fn new(thr: Duration) -> Self {
        Self {
            dir: 0,
            ts: Instant::now(),
            thr,
        }
    }

    pub fn check(&mut self, val: i32) -> bool {
        let s = val.signum();
        if s == 0 {
            return true;
        }
        if self.dir != 0 && s != self.dir {
            if self.ts.elapsed() < self.thr {
                return false;
            }
        }
        self.dir = s;
        self.ts = Instant::now();
        true
    }
}
