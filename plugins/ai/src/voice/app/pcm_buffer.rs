//! Shared PCM capture buffer for push-to-talk (tests inject samples).

use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct ListenPcmBuffer {
    inner: Arc<Mutex<Vec<f32>>>,
}

impl ListenPcmBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&self) {
        self.inner.lock().expect("pcm buffer").clear();
    }

    pub fn push_samples(&self, samples: &[f32]) {
        self.inner
            .lock()
            .expect("pcm buffer")
            .extend_from_slice(samples);
    }

    pub fn take(&self) -> Vec<f32> {
        self.inner.lock().expect("pcm buffer").clone()
    }

    pub fn synthetic_utterance_if_empty(&self) -> Vec<f32> {
        let pcm = self.take();
        if !pcm.is_empty() {
            return pcm;
        }
        (0..16_000)
            .map(|i| ((i as f32) * 0.003).sin() * 0.08)
            .collect()
    }
}
