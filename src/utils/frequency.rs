//! Frequency sampling without an output stream or a dedicated thread.

use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

/// Counts events in a caller-defined sampling window.
/// Use a Tokio interval to call [`Self::sample_hz`] at the selected period.
#[derive(Debug)]
pub struct FrequencySampler {
    count: AtomicU64,
    interval: Duration,
}

impl FrequencySampler {
    /// A zero interval uses the upstream default of one second.
    pub fn new(interval: Duration) -> Self {
        Self {
            count: AtomicU64::new(0),
            interval: if interval.is_zero() {
                Duration::from_secs(1)
            } else {
                interval
            },
        }
    }
    pub fn sample(&self) {
        self.count.fetch_add(1, Ordering::Relaxed);
    }
    pub fn interval(&self) -> Duration {
        self.interval
    }
    /// Return and reset the count, divided by the configured window in seconds.
    pub fn sample_hz(&self) -> f64 {
        self.count.swap(0, Ordering::Relaxed) as f64 / self.interval.as_secs_f64()
    }
}
impl Default for FrequencySampler {
    fn default() -> Self {
        Self::new(Duration::from_secs(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scales_and_resets_each_window() {
        let sampler = FrequencySampler::new(Duration::from_millis(500));
        for _ in 0..10 {
            sampler.sample();
        }
        assert_eq!(sampler.sample_hz(), 20.0);
        assert_eq!(sampler.sample_hz(), 0.0);
        assert_eq!(
            FrequencySampler::new(Duration::ZERO).interval(),
            Duration::from_secs(1)
        );
    }
}
