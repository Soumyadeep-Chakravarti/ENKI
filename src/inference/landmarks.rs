pub struct Landmark {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub confidence: f32,
}

pub struct HandLandmarks {
    pub points: [Landmark; 21],
}
