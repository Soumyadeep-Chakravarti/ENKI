/// Extracted hand features — geometry without landmark indices.
///
/// This is what detectors consume. No landmark index knowledge required.
#[derive(Debug, Clone)]
pub struct HandFeatures {
    // Finger states
    pub thumb_extended: bool,
    pub index_extended: bool,
    pub middle_extended: bool,
    pub ring_extended: bool,
    pub pinky_extended: bool,

    // Finger curl (true if curled)
    pub thumb_curled: bool,
    pub index_curled: bool,
    pub middle_curled: bool,
    pub ring_curled: bool,
    pub pinky_curled: bool,

    // Distances
    pub thumb_index_distance: f32,
    pub index_middle_distance: f32,
    pub middle_ring_distance: f32,

    // Palm metrics
    pub palm_width: f32,
    pub has_hands: bool,
}

impl Default for HandFeatures {
    fn default() -> Self {
        Self {
            thumb_extended: false,
            index_extended: false,
            middle_extended: false,
            ring_extended: false,
            pinky_extended: false,
            thumb_curled: false,
            index_curled: false,
            middle_curled: false,
            ring_curled: false,
            pinky_curled: false,
            thumb_index_distance: 0.0,
            index_middle_distance: 0.0,
            middle_ring_distance: 0.0,
            palm_width: 0.0,
            has_hands: false,
        }
    }
}
