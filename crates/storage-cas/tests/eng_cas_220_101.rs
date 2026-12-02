//! Dewey: `ENG.CAS.220.101.COR` — serve a thumbnail or the full bytes, and
//! honor a playback range so a scrub fetches the requested span.

use async_trait::async_trait;
use image::{ImageBuffer, ImageFormat, Rgb};
use std::io::Cursor;
use std::sync::Mutex;
use storage_cas::Blake3Hash;
use storage_cas::{CasError, DeviceFileCache, MediaPeers, MediaRequest};

struct SpanPeer {
    full: Vec<u8>,
    cid: Blake3Hash,
    ranges: Mutex<Vec<(u64, u64)>>,
}

#[async_trait]
impl MediaPeers for SpanPeer {
    async fn fetch_full(&self, cid: &Blake3Hash) -> Result<Vec<u8>, CasError> {
        if cid != &self.cid {
            return Err(CasError::PeerFetchFailed(cid.clone(), "missing".into()));
        }
        Ok(self.full.clone())
    }

    async fn fetch_range(
        &self,
        cid: &Blake3Hash,
        start: u64,
        end: u64,
    ) -> Result<Vec<u8>, CasError> {
        if cid != &self.cid {
            return Err(CasError::PeerFetchFailed(cid.clone(), "missing".into()));
        }
        self.ranges.lock().expect("ranges").push((start, end));
        Ok(self.full[start as usize..end as usize].to_vec())
    }
}

fn sample_png() -> Vec<u8> {
    let image: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(320, 200, |x, y| {
        Rgb([
            ((x * 13 + y * 7) % 256) as u8,
            ((x * 3 + y * 11) % 256) as u8,
            ((x ^ y) % 256) as u8,
        ])
    });
    let dynamic = image::DynamicImage::ImageRgb8(image);
    let mut png = Vec::new();
    dynamic
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("png");
    png
}

#[tokio::test]
async fn eng_cas_220_101_thumbnail_full_bytes_and_playback_range() {
    let dir = tempfile::tempdir().expect("cache");
    let phrase = vault_keys::Phrase::generate();
    let keys =
        vault_keys::derive_space_keys(&vault_keys::derive_account(&phrase), "space-personal-vault");
    let cache = storage_cas::DeviceFileCache::open_sealed(dir.path(), keys, "space-personal-vault")
        .await
        .expect("open");
    let png = sample_png();
    let cid = cache.put_media(&png).await.expect("media");

    let idle = SpanPeer {
        full: png.clone(),
        cid: cid.clone(),
        ranges: Mutex::new(Vec::new()),
    };

    let thumb = cache
        .serve(&cid, MediaRequest::Thumbnail, &idle)
        .await
        .expect("thumbnail");
    assert!(thumb.thumbnail);
    assert!(thumb.bytes.len() < png.len());
    assert!(thumb.bytes.len() < storage_cas::MAX_THUMBNAIL_BYTES);

    let full = cache
        .serve(&cid, MediaRequest::Full, &idle)
        .await
        .expect("full");
    assert!(!full.thumbnail);
    assert_eq!(full.bytes, png);
    assert!(idle.ranges.lock().expect("ranges").is_empty());

    let local_span = cache
        .serve(
            &cid,
            MediaRequest::PlaybackRange { start: 4, end: 12 },
            &idle,
        )
        .await
        .expect("local span");
    assert_eq!(local_span.bytes, png[4..12]);
    assert!(
        idle.ranges.lock().expect("ranges").is_empty(),
        "a local file does not fetch the span"
    );

    let remote_dir = tempfile::tempdir().expect("remote cache");
    let remote = DeviceFileCache::open(remote_dir.path())
        .await
        .expect("remote");
    remote
        .remember_remote(&cid, png.len() as u64)
        .await
        .expect("remember");
    let served = remote
        .serve(
            &cid,
            MediaRequest::PlaybackRange { start: 10, end: 18 },
            &idle,
        )
        .await
        .expect("scrub");
    assert_eq!(served.bytes, png[10..18]);
    assert_eq!(served.start, 10);
    assert_eq!(served.end, 18);
    assert_eq!(*idle.ranges.lock().expect("ranges"), vec![(10, 18)]);
    assert!(
        !remote.has_local_bytes(&cid).await,
        "a scrub fetches the span without storing the full file"
    );
}
