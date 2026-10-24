//! Dewey: `ENG.SYN.210.403.COR` — local-only mode syncs only local-network peers.

use db_sync::{
    assert_peer_allowed, is_local_network_addr, peers_for_sync_reach, IdentityKeypair, IrohP2pNode,
    OwnerAnnouncement, SyncReach,
};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

#[tokio::test]
async fn eng_syn_210_403_local_only_mode_syncs_only_local_network_peers() {
    let owner = "owner-central";
    let phone = IrohP2pNode::spawn(IdentityKeypair::generate())
        .await
        .expect("phone");
    let travel = IrohP2pNode::spawn(IdentityKeypair::generate())
        .await
        .expect("travel");

    let mut local_peer = phone.owner_announcement(owner, "phone");
    // Keep the announcement on the private LAN.
    local_peer.local_network = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20)), 4242);
    local_peer.direct_path = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)), 4242);

    let mut remote_only = travel.owner_announcement(owner, "travel-laptop");
    remote_only.local_network =
        SocketAddr::new(IpAddr::V4(Ipv4Addr::new(198, 51, 100, 8)), 4242);
    remote_only.direct_path = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(198, 51, 100, 8)), 4242);

    assert!(is_local_network_addr(local_peer.local_network.ip()));
    assert!(!is_local_network_addr(remote_only.local_network.ip()));

    let announcements = vec![local_peer.clone(), remote_only.clone()];
    let local_only =
        peers_for_sync_reach(&announcements, owner, "desktop", SyncReach::LocalOnly);
    assert_eq!(local_only.len(), 1);
    assert_eq!(local_only[0].device_id, "phone");
    assert!(local_only[0].via_local_network);
    assert!(!local_only[0].via_direct_path);
    assert!(!local_only[0].relay_used);

    let open = peers_for_sync_reach(&announcements, owner, "desktop", SyncReach::Open);
    assert_eq!(open.len(), 2);

    assert!(assert_peer_allowed(SyncReach::LocalOnly, IpAddr::V4(Ipv4Addr::LOCALHOST)).is_ok());
    assert!(assert_peer_allowed(
        SyncReach::LocalOnly,
        IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))
    )
    .is_err());

    let _: &OwnerAnnouncement = &local_peer;
    phone.shutdown().await;
    travel.shutdown().await;
}
