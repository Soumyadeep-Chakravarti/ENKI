use super::OutputProvider;
use crate::gesture::Pose;
use crate::ml::Landmarks;

pub struct UinputSink;

#[allow(dead_code)]
impl UinputSink {
    pub fn new() -> Result<Self, String> {
        Ok(Self)
    }
}

impl OutputProvider for UinputSink {
    fn emit(&mut self, _landmarks: &Landmarks, _poses: &[Pose]) {}
}
