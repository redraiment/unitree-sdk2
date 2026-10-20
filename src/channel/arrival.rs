//! Coordinate valid sample observations with native history-cache drains.

use cyclonedds::{DataReader, DdsResult, DdsType};
use std::{sync::Mutex, time::Instant};
use tokio::sync::watch;

/// DDS sample states distinguish a message already observed by the listener
/// from one taken before its data-available callback could run. Both paths use
/// this short lock exclusively on native DDS threads or Tokio's blocking pool.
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

    /// Validate and mark previously unread samples without consuming them.
    pub(super) fn observe<T: DdsType>(
        &self,
        reader: &DataReader<T>,
        arrival: Instant,
    ) -> DdsResult<()> {
        // Poisoning cannot invalidate this empty guard's state. It protects
        // the ordering of DDS sample-state changes and timestamp updates.
        let _access = self
            .access
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        // NOT_READ (0x02), ANY_VIEW (0x0c), ANY_INSTANCE (0x70). The public
        // binding accepts state masks but does not export their constants.
        const UNREAD_ANY_VIEW_AND_INSTANCE: u32 = 0x02 | 0x0c | 0x70;
        loop {
            let loan = reader.read_mask(UNREAD_ANY_VIEW_AND_INSTANCE)?;
            if loan.is_empty() {
                return Ok(());
            }
            // The upstream listener tests valid_data, including valid samples
            // whose instance has since been disposed or lost its writer.
            if loan.iter_native().next().is_some() {
                record_arrival(&self.received, arrival);
            }
            // Each native loan contains at most 256 samples. Continue until
            // every currently unread sample has been observed.
        }
    }

    pub(super) fn take<T: DdsType>(&self, reader: &DataReader<T>) -> DdsResult<Vec<T>> {
        let access = self
            .access
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let loan = reader.take_loan()?;
        if loan
            .iter_native()
            .any(|sample| sample.sample_state() == 0x02)
        {
            // The receiver won the race with the listener. Record this valid
            // first observation; taking an already observed sample is silent.
            record_arrival(&self.received, Instant::now());
        }
        drop(access);
        // Match take_async: skip undecodable samples and own all decoded data
        // before returning the native loan. No raw sample pointers escape.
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
    use super::*;
    use std::time::Duration;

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
