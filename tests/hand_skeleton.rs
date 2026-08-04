use enki::hand::skeleton::HandSkeleton;

#[test]
fn creates_empty_hand() {
    let hand = HandSkeleton::default();

    assert_eq!(hand.wrist.confidence, 0.0);
}
