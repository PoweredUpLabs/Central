//! Dewey: `ENG.SYN.220.201.COR` — file fetch policy.

use db_sync::{should_fetch_file, FileFetchPolicy};

#[test]
fn eng_syn_220_201_file_fetch_policy() {
    assert!(!should_fetch_file(FileFetchPolicy::Manual, 100));
    assert!(!should_fetch_file(FileFetchPolicy::Manual, 0));

    let capped = FileFetchPolicy::SizeCap {
        max_auto_bytes: 1_048_576,
    };
    assert!(should_fetch_file(capped, 1_024));
    assert!(should_fetch_file(capped, 1_048_576));
    assert!(!should_fetch_file(capped, 1_048_577));

    assert!(should_fetch_file(FileFetchPolicy::Unlimited, 50_000_000));
    assert!(FileFetchPolicy::Unlimited.allows_automatic(1));
}
