use crate::hand::geometry::Vec3;

#[derive(Debug, Clone, Copy, Default)]
pub struct Joint {
    pub position: Vec3,
    pub confidence: f32,
}

impl Joint {
    pub fn new(position: Vec3, confidence: f32) -> Self {
        Self {
            position,
            confidence,
        }
    }
}
