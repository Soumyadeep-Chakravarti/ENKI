use enki::hand::{
    geometry::Vec3,
    skeleton::{HandSkeleton, Joint},
};

#[test]
fn creates_empty_hand() {
    let hand = HandSkeleton::default();

    assert_eq!(hand.wrist.confidence, 0.0);
    assert_eq!(hand.thumb.tip.confidence, 0.0);
    assert_eq!(hand.index.tip.confidence, 0.0);
    assert_eq!(hand.middle.tip.confidence, 0.0);
    assert_eq!(hand.ring.tip.confidence, 0.0);
    assert_eq!(hand.pinky.tip.confidence, 0.0);
}

#[test]
fn calculates_euclidean_distance() {
    let origin = Vec3::default();
    let point = Vec3::new(2.0, 3.0, 6.0);

    assert_eq!(origin.distance(origin), 0.0);
    assert_eq!(origin.distance(point), 7.0);
    assert_eq!(point.distance(origin), 7.0);
}

#[test]
fn creates_joint_from_landmark_data() {
    let position = Vec3::new(0.1, 0.2, -0.3);
    let joint = Joint::new(position, 0.95);

    assert_eq!(joint.position, position);
    assert_eq!(joint.confidence, 0.95);
}
