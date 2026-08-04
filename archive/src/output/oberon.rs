use super::OutputProvider;
use crate::gesture::Pose;
use crate::ml::Landmarks;

pub struct OberonSink;

#[allow(dead_code)]
impl OberonSink {
    pub fn new(_socket_path: &str) -> Result<Self, String> {
        Ok(Self)
    }
}

impl OutputProvider for OberonSink {
    fn emit(&mut self, _landmarks: &Landmarks, _poses: &[Pose]) {}
}
