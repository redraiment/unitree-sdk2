//! 协调有效样本的观测与原生历史缓存的读取。

use crate::transport::DataReader;
use crate::transport::DdsType;
use crate::transport::TransportResult;
use std::sync::Mutex;
use std::time::Instant;
use tokio::sync::watch;

/// DDS 样本状态可区分已被监听器观测的消息和数据可用回调执行前便被取走的消息。
/// 这两条路径仅在原生 DDS 线程或 Tokio 阻塞线程池中使用此短时锁。
pub(super) struct ArrivalTracker {
    access: Mutex<()>,
    received: watch::Sender<Option<Instant>>,
}

impl ArrivalTracker {
    pub(super) fn new(received: watch::Sender<Option<Instant>>) -> Self {
        Self {
            access: Mutex::new(()),
            received,
        }
    }

    /// 验证并标记尚未读取的样本，但不移除样本。
    pub(super) fn observe<T: DdsType>(
        &self,
        reader: &DataReader<T>,
        arrival: Instant,
    ) -> TransportResult<()> {
        // 锁中毒不会破坏此空守卫的状态；它用于保证 DDS 样本状态变化与时间戳更新的顺序。
        let _access = self
            .access
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        // NOT_READ（0x02）、ANY_VIEW（0x0c）、ANY_INSTANCE（0x70）。
        // 公开绑定接受状态掩码，但未导出对应常量。
        const UNREAD_ANY_VIEW_AND_INSTANCE: u32 = 0x02 | 0x0c | 0x70;
        loop {
            let loan = reader.read_mask(UNREAD_ANY_VIEW_AND_INSTANCE)?;
            if loan.is_empty() {
                return Ok(());
            }
            // 上游监听器检查 valid_data，包括实例已被销毁或已失去写入器的有效样本。
            if loan.iter_native().next().is_some() {
                record_arrival(&self.received, arrival);
            }
            // 每次原生借用最多包含 256 个样本；继续处理，直到观测完当前所有未读样本。
        }
    }

    pub(super) fn take<T: DdsType>(&self, reader: &DataReader<T>) -> TransportResult<Vec<T>> {
        let access = self
            .access
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let loan = reader.take_loan()?;
        if loan
            .iter_native()
            .any(|sample| sample.sample_state() == 0x02)
        {
            // 接收方先于监听器取得样本。记录此次有效的首次观测；取走已观测样本时不重复记录。
            record_arrival(&self.received, Instant::now());
        }
        drop(access);
        // 与 take_async 保持一致：跳过无法解码的样本，并在归还原生借用前取得全部解码数据的所有权。
        // 不允许原始样本指针逸出。
        Ok(loan.iter().filter_map(Result::ok).map(|s| s.data).collect())
    }
}

fn record_arrival(received: &watch::Sender<Option<Instant>>, arrival: Instant) {
    received.send_if_modified(|current| {
        if current.is_none_or(|previous| arrival > previous) {
            *current = Some(arrival);
            true
        } else {
            false
        }
    });
}

#[cfg(test)]
mod tests {
    use super::record_arrival;
    use std::time::Duration;
    use std::time::Instant;
    use tokio::sync::watch;

    #[test]
    fn delayed_callback_cannot_move_the_arrival_clock_backwards() {
        let (received, _) = watch::channel(None);
        let first = Instant::now();
        record_arrival(&received, first);
        record_arrival(&received, first + Duration::from_millis(1));
        record_arrival(&received, first);
        assert_eq!(*received.borrow(), Some(first + Duration::from_millis(1)));
    }
}
