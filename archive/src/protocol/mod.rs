pub struct Frame {
    pub timestamp: u64,
    pub hands: Vec<Hand>,
    pub gestures: Vec<Gesture>,
}

pub struct Hand {
    pub landmarks: [f32; 63],
    pub handedness: f32,
}

pub enum Gesture {
    Pinch { strength: f32 },
    Point { x: f32, y: f32 },
}
