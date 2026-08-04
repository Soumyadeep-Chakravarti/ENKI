use crate::gesture::Pose;
use crate::ml::Landmarks;

pub trait OutputProvider {
    fn emit(&mut self, landmarks: &Landmarks, poses: &[Pose]);
}

pub mod uinput;
pub mod oberon;
