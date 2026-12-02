//! Sprint 49 — ENG.CAS.220.301–303.COR (sealed CAS chunks).

use storage_cas::{Cas, CHUNK_PLAINTEXT_MAX};
use vault_keys::{derive_account, derive_space_keys, Phrase};

fn keys() -> (vault_keys::SpaceKeys, String) {
    let phrase = Phrase::generate();
    let account = derive_account(&phrase);
    let space_id = "space-personal-vault".to_string();
    (derive_space_keys(&account, &space_id), space_id)
}

#[test]
fn eng_cas_220_301_chunks_on_disk_are_sealed() {
    let dir = tempfile::tempdir().unwrap();
    let cas = Cas::open(dir.path()).unwrap();
    let (space_keys, space_id) = keys();
    let marker = b"PLAINTEXT-MARKER-CENTRAL-S49";
    let cid = cas.put_sealed(&space_keys, &space_id, marker).unwrap();

    assert!(
        !cas.sealed_bytes_contain_marker(&cid, marker).unwrap(),
        "marker must be absent from sealed chunk bytes"
    );
    let opened = cas.get_open(&space_keys, &space_id, &cid).unwrap();
    assert_eq!(opened, marker);

    // Wrong key cannot open.
    let other = Phrase::generate();
    let bad = derive_space_keys(&derive_account(&other), &space_id);
    assert!(cas.get_open(&bad, &space_id, &cid).is_err());
}

#[test]
fn eng_cas_220_302_dedup_by_plaintext_cid() {
    let dir = tempfile::tempdir().unwrap();
    let cas = Cas::open(dir.path()).unwrap();
    let (space_keys, space_id) = keys();
    let payload = b"identical-plaintext-for-dedup";
    let cid1 = cas.put_sealed(&space_keys, &space_id, payload).unwrap();
    let cid2 = cas.put_sealed(&space_keys, &space_id, payload).unwrap();
    assert_eq!(cid1, cid2);
    // Only one chunk directory / one set of files.
    let blob_dir = dir.path().join("blobs").join(cid1.as_str());
    let files: Vec<_> = std::fs::read_dir(&blob_dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    assert!(files.iter().any(|f| f == "0"));
    assert_eq!(files.iter().filter(|f| f.parse::<u32>().is_ok()).count(), 1);
}

#[test]
fn eng_cas_220_303_range_read() {
    let dir = tempfile::tempdir().unwrap();
    let cas = Cas::open(dir.path()).unwrap();
    let (space_keys, space_id) = keys();
    // Multi-chunk object so range can span a chunk boundary.
    let mut bytes = vec![0u8; CHUNK_PLAINTEXT_MAX + 64];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = (i % 251) as u8;
    }
    let cid = cas.put_sealed(&space_keys, &space_id, &bytes).unwrap();
    assert_eq!(cas.chunk_count_for(&cid).unwrap(), Some(2));

    let start = (CHUNK_PLAINTEXT_MAX - 8) as u64;
    let end = (CHUNK_PLAINTEXT_MAX + 8) as u64;
    let span = cas
        .get_range_open(&space_keys, &space_id, &cid, start..end)
        .unwrap();
    assert_eq!(span, bytes[start as usize..end as usize]);
}
