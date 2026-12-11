//! Pre-roll ring buffer (support for `VC.LX.SP.001.001`).
//!
//! Keeps the most recent audio before speech is detected so the start of the
//! utterance (default 300 ms) is not clipped from the STT input.

use std::collections::VecDeque;

use crate::voice::core::audio::samples_for_ms;

/// Bounded ring buffer that keeps only the newest `capacity` samples.
#[derive(Debug, Clone)]
pub struct PreRoll {
    capacity: usize,
    buf: VecDeque<f32>,
}

impl PreRoll {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            buf: VecDeque::with_capacity(capacity),
        }
    }

    pub fn from_ms(ms: u32, sample_rate: u32) -> Self {
        Self::new(samples_for_ms(ms, sample_rate))
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    pub fn push(&mut self, samples: &[f32]) {
        if self.capacity == 0 {
            return;
        }
        let incoming = if samples.len() > self.capacity {
            &samples[samples.len() - self.capacity..]
        } else {
            samples
        };
        let overflow = (self.buf.len() + incoming.len()).saturating_sub(self.capacity);
        self.buf.drain(..overflow);
        self.buf.extend(incoming.iter().copied());
    }

    /// Drain the buffered audio, oldest first.
    pub fn take(&mut self) -> Vec<f32> {
        self.buf.drain(..).collect()
    }

    pub fn clear(&mut self) {
        self.buf.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::core::audio::PIPELINE_SAMPLE_RATE;

    #[test]
    fn three_hundred_ms_at_16khz_is_4800_samples() {
        let preroll = PreRoll::from_ms(300, PIPELINE_SAMPLE_RATE);
        assert_eq!(preroll.capacity(), 4800);
    }

    #[test]
    fn keeps_only_newest_samples() {
        let mut preroll = PreRoll::new(5);
        preroll.push(&[1.0, 2.0, 3.0]);
        preroll.push(&[4.0, 5.0, 6.0, 7.0]);
        assert_eq!(preroll.len(), 5);
        assert_eq!(preroll.take(), vec![3.0, 4.0, 5.0, 6.0, 7.0]);
        assert!(preroll.is_empty());
    }

    #[test]
    fn oversized_push_keeps_tail() {
        let mut preroll = PreRoll::new(3);
        preroll.push(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(preroll.take(), vec![3.0, 4.0, 5.0]);
    }

    #[test]
    fn zero_capacity_holds_nothing() {
        let mut preroll = PreRoll::new(0);
        preroll.push(&[1.0]);
        assert!(preroll.is_empty());
    }
}
