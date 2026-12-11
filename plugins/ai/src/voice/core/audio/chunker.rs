//! Fixed-size chunking of 16 kHz PCM for VAD (support for `VC.LX.SP.001.001`).

/// Re-blocks arbitrary-length input into fixed-size chunks (512 samples for VAD).
#[derive(Debug, Clone)]
pub struct Chunker {
    size: usize,
    pending: Vec<f32>,
}

impl Chunker {
    pub fn new(size: usize) -> Self {
        assert!(size > 0, "chunk size must be positive");
        Self {
            size,
            pending: Vec::with_capacity(size),
        }
    }

    pub fn chunk_size(&self) -> usize {
        self.size
    }

    /// Append samples and return every complete chunk now available.
    pub fn push(&mut self, samples: &[f32]) -> Vec<Vec<f32>> {
        self.pending.extend_from_slice(samples);
        let complete = self.pending.len() / self.size;
        let mut chunks = Vec::with_capacity(complete);
        for chunk in self.pending.chunks_exact(self.size) {
            chunks.push(chunk.to_vec());
        }
        self.pending.drain(..complete * self.size);
        chunks
    }

    /// Samples held back waiting for a full chunk.
    pub fn pending(&self) -> &[f32] {
        &self.pending
    }

    /// Drain the partial chunk (used on manual commit).
    pub fn take_pending(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.pending)
    }

    pub fn clear(&mut self) {
        self.pending.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::core::audio::VAD_CHUNK_SAMPLES;

    #[test]
    fn emits_512_sample_chunks_and_keeps_remainder() {
        let mut chunker = Chunker::new(VAD_CHUNK_SAMPLES);
        assert!(chunker.push(&[0.0; 300]).is_empty());
        let chunks = chunker.push(&[0.0; 1000]);
        assert_eq!(chunks.len(), 2);
        assert!(chunks.iter().all(|c| c.len() == VAD_CHUNK_SAMPLES));
        assert_eq!(chunker.pending().len(), 1300 - 2 * VAD_CHUNK_SAMPLES);
    }

    #[test]
    fn preserves_sample_order() {
        let mut chunker = Chunker::new(4);
        let input: Vec<f32> = (0..10).map(|i| i as f32).collect();
        let chunks = chunker.push(&input);
        assert_eq!(
            chunks,
            vec![vec![0.0, 1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0, 7.0]]
        );
        assert_eq!(chunker.take_pending(), vec![8.0, 9.0]);
        assert!(chunker.pending().is_empty());
    }
}
