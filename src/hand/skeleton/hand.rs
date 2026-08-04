use super::{Finger, Joint, Thumb};

#[derive(Debug, Clone, Copy, Default)]
pub struct HandSkeleton {
    pub wrist: Joint,

    pub thumb: Thumb,

    pub index: Finger,
    pub middle: Finger,
    pub ring: Finger,
    pub pinky: Finger,
}
