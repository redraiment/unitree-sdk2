//! 无需输出流或专用线程的频率采样。

use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

/// 统计调用方指定采样窗口内的事件数。
/// 使用 Tokio interval 按选定周期调用 [`Self::sample_hz`]。
#[derive(Debug)]
pub struct FrequencySampler {
    count: AtomicU64,
    interval: Duration,
}

impl FrequencySampler {
    /// 间隔为零时使用上游默认值一秒。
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
    /// 返回并重置计数，返回值为计数除以配置窗口的秒数。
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
