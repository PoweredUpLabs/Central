//! Dewey: `ENG.SYN.220.401.COR` — owner devices find each other on the local
//! network and over the direct path while the relay is unreachable.

use db_sync::{
    find_owner_devices_while_relay_down, IdentityKeypair, IrohP2pNode, P2pWireRequest,
    P2pWireResponse,
};

#[tokio::test]
async fn eng_syn_220_401_owner_devices_find_each_other_without_relay() {
    let owner = "owner-central";
    let desk = IrohP2pNode::spawn(IdentityKeypair::generate())
        .await
        .expect("desk");
    let phone = IrohP2pNode::spawn(IdentityKeypair::generate())
        .await
        .expect("phone");
    let stranger = IrohP2pNode::spawn(IdentityKeypair::generate())
        .await
        .expect("stranger");

    assert!(desk.relay_unreachable());
    assert!(phone.relay_unreachable());

    let announcements = vec![
        desk.owner_announcement(owner, "desk"),
        phone.owner_announcement(owner, "phone"),
        stranger.owner_announcement("someone-else", "other"),
    ];
    let found = find_owner_devices_while_relay_down(&announcements, owner, "desk");
    assert_eq!(found.len(), 1, "only the owner's other device");
    assert_eq!(found[0].device_id, "phone");
    assert!(found[0].via_local_network);
    assert!(found[0].via_direct_path);
    assert!(!found[0].relay_used);

    let hello = P2pWireRequest::OwnerHello {
        owner_pubkey: owner.to_string(),
        device_id: "desk".to_string(),
    };
    let local = desk
        .send_request(found[0].local_dial.clone(), &hello)
        .await
        .expect("local network");
    assert!(matches!(local, P2pWireResponse::Ack));
    let direct = desk
        .send_request(found[0].direct_dial.clone(), &hello)
        .await
        .expect("direct path");
    assert!(matches!(direct, P2pWireResponse::Ack));

    desk.shutdown().await;
    phone.shutdown().await;
    stranger.shutdown().await;
}
