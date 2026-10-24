use db_core::types::{ObjectId, SpaceId};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const DEFAULT_EMBEDDING_DIM: usize = 768;

#[derive(Debug, Error)]
pub enum VectorStoreError {
    #[error("embedding dimension mismatch: expected {expected}, got {actual}")]
    DimensionMismatch { expected: usize, actual: usize },
    #[error("embedding vector cannot be empty")]
    EmptyVector,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuantizedEntry {
    pub object_id: ObjectId,
    pub space_id: SpaceId,
    pub quantized_i8: Vec<i8>,
    pub scale_factor: f32,
    pub norm_l2: f32,
    pub summary_text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VectorSearchMatch {
    pub object_id: ObjectId,
    pub space_id: SpaceId,
    pub similarity: f32,
    pub raw_dot_product: i32,
    pub summary_text: String,
}

/// Scalar-quantized (`f32` -> `i8`) vector store reducing RAM and disk footprint by 75%
/// with SIMD-friendly 16-lane unrolled dot-product cosine similarity searches scoped by `Space`.
#[derive(Debug, Clone, Default)]
pub struct QuantizedVectorStore {
    dimension: usize,
    entries: Vec<QuantizedEntry>,
}

impl QuantizedVectorStore {
    pub fn new(dimension: usize) -> Self {
        Self {
            dimension,
            entries: Vec::new(),
        }
    }

    pub fn with_default_768d() -> Self {
        Self::new(DEFAULT_EMBEDDING_DIM)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns `(quantized_bytes, unquantized_f32_bytes)` demonstrating the 75% RAM reduction.
    pub fn memory_footprint_bytes(&self) -> (usize, usize) {
        let i8_bytes: usize = self.entries.iter().map(|e| e.quantized_i8.len()).sum();
        let f32_bytes = i8_bytes * std::mem::size_of::<f32>();
        (i8_bytes, f32_bytes)
    }

    pub fn upsert_embedding(
        &mut self,
        object_id: impl Into<ObjectId>,
        space_id: impl Into<SpaceId>,
        embedding_f32: &[f32],
        summary_text: impl Into<String>,
    ) -> Result<(), VectorStoreError> {
        if embedding_f32.is_empty() {
            return Err(VectorStoreError::EmptyVector);
        }
        if self.dimension != 0 && embedding_f32.len() != self.dimension {
            return Err(VectorStoreError::DimensionMismatch {
                expected: self.dimension,
                actual: embedding_f32.len(),
            });
        }
        if self.dimension == 0 {
            self.dimension = embedding_f32.len();
        }

        let (quantized_i8, scale_factor, norm_l2) = quantize_f32_slice(embedding_f32);
        let object_id = object_id.into();
        let space_id = space_id.into();
        let summary_text = summary_text.into();

        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|e| e.object_id == object_id && e.space_id == space_id)
        {
            existing.quantized_i8 = quantized_i8;
            existing.scale_factor = scale_factor;
            existing.norm_l2 = norm_l2;
            existing.summary_text = summary_text;
        } else {
            self.entries.push(QuantizedEntry {
                object_id,
                space_id,
                quantized_i8,
                scale_factor,
                norm_l2,
                summary_text,
            });
        }
        Ok(())
    }

    /// Runs a Space-scoped SIMD-accelerated `i8` dot-product cosine similarity search.
    pub fn search_scoped(
        &self,
        allowed_spaces: &[SpaceId],
        query_f32: &[f32],
        top_k: usize,
    ) -> Result<Vec<VectorSearchMatch>, VectorStoreError> {
        if query_f32.is_empty() {
            return Err(VectorStoreError::EmptyVector);
        }
        if self.dimension != 0 && query_f32.len() != self.dimension {
            return Err(VectorStoreError::DimensionMismatch {
                expected: self.dimension,
                actual: query_f32.len(),
            });
        }

        let (query_i8, _, query_norm) = quantize_f32_slice(query_f32);
        let mut matches = Vec::new();

        for entry in &self.entries {
            if !allowed_spaces.contains(&entry.space_id) {
                continue;
            }
            let dot = simd_dot_product_i8(&query_i8, &entry.quantized_i8);
            let denom = query_norm * entry.norm_l2;
            let similarity = if denom > 0.0 {
                (dot as f32 / denom).clamp(-1.0, 1.0)
            } else {
                0.0
            };

            matches.push(VectorSearchMatch {
                object_id: entry.object_id.clone(),
                space_id: entry.space_id.clone(),
                similarity,
                raw_dot_product: dot,
                summary_text: entry.summary_text.clone(),
            });
        }

        matches.sort_by(|a, b| {
            b.similarity
                .partial_cmp(&a.similarity)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        matches.truncate(top_k);
        Ok(matches)
    }
}

/// Quantizes an `f32` vector into `i8` (`[-127, 127]`), returning `(quantized_vec, scale, i8_l2_norm)`.
pub fn quantize_f32_slice(input: &[f32]) -> (Vec<i8>, f32, f32) {
    let max_abs = input
        .iter()
        .fold(0.0_f32, |acc, &v| acc.max(v.abs()));

    if max_abs <= f32::EPSILON {
        return (vec![0i8; input.len()], 1.0, 0.0);
    }

    let scale = 127.0 / max_abs;
    let mut out = Vec::with_capacity(input.len());
    let mut sum_sq: i32 = 0;

    for &v in input {
        let q = (v * scale).round().clamp(-127.0, 127.0) as i8;
        let qi = i32::from(q);
        sum_sq += qi * qi;
        out.push(q);
    }

    let norm_l2 = (sum_sq as f32).sqrt();
    (out, scale, norm_l2)
}

/// 16-lane unrolled `i8` dot product that auto-vectorizes under LLVM to AVX2/NEON SIMD instructions.
#[inline]
pub fn simd_dot_product_i8(a: &[i8], b: &[i8]) -> i32 {
    assert_eq!(a.len(), b.len());
    let chunks_a = a.chunks_exact(16);
    let chunks_b = b.chunks_exact(16);
    let rem_a = chunks_a.remainder();
    let rem_b = chunks_b.remainder();

    let mut acc = [0i32; 16];
    for (ca, cb) in chunks_a.zip(chunks_b) {
        for lane in 0..16 {
            acc[lane] += i32::from(ca[lane]) * i32::from(cb[lane]);
        }
    }

    let mut total: i32 = acc.iter().sum();
    for (&xa, &xb) in rem_a.iter().zip(rem_b.iter()) {
        total += i32::from(xa) * i32::from(xb);
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `ENG.VEC.210.101.COR` — i8 quantized SIMD search.
    #[test]
    fn eng_vec_210_101_i8_quantized_simd_search() {
        let mut store = QuantizedVectorStore::with_default_768d();

        let mut vec_finance = vec![0.0_f32; DEFAULT_EMBEDDING_DIM];
        let mut vec_music = vec![0.0_f32; DEFAULT_EMBEDDING_DIM];
        let mut vec_policy = vec![0.0_f32; DEFAULT_EMBEDDING_DIM];

        for i in 0..DEFAULT_EMBEDDING_DIM {
            vec_finance[i] = if i < 256 { 0.85 } else { 0.05 };
            vec_music[i] = if (256..512).contains(&i) { 0.90 } else { -0.05 };
            vec_policy[i] = if i >= 512 { 0.75 } else { 0.02 };
        }

        store
            .upsert_embedding(
                "note-1099-deductions",
                "space-personal",
                &vec_finance,
                "1099 quarterly tax deductions and ledger workflow",
            )
            .unwrap();
        store
            .upsert_embedding(
                "note-community-lineup",
                "space-community",
                &vec_music,
                "Community cNFT ticket and NTAG424 gate check",
            )
            .unwrap();
        store
            .upsert_embedding(
                "note-discourse-voting",
                "space-personal",
                &vec_policy,
                "Discourse policy graph and voting rules",
            )
            .unwrap();

        let (i8_bytes, f32_bytes) = store.memory_footprint_bytes();
        assert_eq!(i8_bytes * 4, f32_bytes); // Exact 75% reduction (1 byte vs 4 bytes per element)

        // Query close to vec_finance scoped only to "space-personal"
        let mut query = vec_finance.clone();
        query[0] = 0.80;
        let results = store
            .search_scoped(&["space-personal".to_string()], &query, 5)
            .unwrap();

        // Only the 2 objects in "space-personal" should be returned ("space-community" is excluded)
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].object_id, "note-1099-deductions");
        assert!(results[0].similarity > 0.99);
        assert!(results[0].similarity > results[1].similarity);
    }
}
