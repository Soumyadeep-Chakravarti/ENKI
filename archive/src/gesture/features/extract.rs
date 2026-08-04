use crate::ml::Landmarks;
use super::types::HandFeatures;

// Landmark indices (MediaPipe convention)
const WRIST: usize = 0;
const THUMB_CMC: usize = 1;
const THUMB_MCP: usize = 2;
const THUMB_IP: usize = 3;
const THUMB_TIP: usize = 4;
const INDEX_MCP: usize = 5;
const INDEX_PIP: usize = 6;
const INDEX_DIP: usize = 7;
const INDEX_TIP: usize = 8;
const MIDDLE_MCP: usize = 9;
const MIDDLE_PIP: usize = 10;
const MIDDLE_DIP: usize = 11;
const MIDDLE_TIP: usize = 12;
const RING_MCP: usize = 13;
const RING_PIP: usize = 14;
const RING_DIP: usize = 15;
const RING_TIP: usize = 16;
const PINKY_MCP: usize = 17;
const PINKY_PIP: usize = 18;
const PINKY_DIP: usize = 19;
const PINKY_TIP: usize = 20;

/// Extracts high-level hand features from raw landmarks.
///
/// Detectors consume HandFeatures, not raw landmarks.
/// This layer owns all landmark-index knowledge.
pub struct FeatureExtractor;

impl FeatureExtractor {
    /// Extract hand features from landmarks.
    pub fn extract(landmarks: &Landmarks) -> HandFeatures {
        let lm = &landmarks.0;

        // Check if hands are present (any non-zero landmark)
        let has_hands = lm.iter().any(|&x| x != 0.0);

        if !has_hands {
            return HandFeatures::default();
        }

        HandFeatures {
            // Finger extension (tip above PIP)
            thumb_extended: Self::finger_extended(lm, THUMB_MCP, THUMB_IP, THUMB_TIP),
            index_extended: Self::finger_extended(lm, INDEX_MCP, INDEX_PIP, INDEX_TIP),
            middle_extended: Self::finger_extended(lm, MIDDLE_MCP, MIDDLE_PIP, MIDDLE_TIP),
            ring_extended: Self::finger_extended(lm, RING_MCP, RING_PIP, RING_TIP),
            pinky_extended: Self::finger_extended(lm, PINKY_MCP, PINKY_PIP, PINKY_TIP),

            // Finger curl (tip below PIP)
            thumb_curled: Self::finger_curled(lm, THUMB_MCP, THUMB_IP, THUMB_TIP),
            index_curled: Self::finger_curled(lm, INDEX_MCP, INDEX_PIP, INDEX_TIP),
            middle_curled: Self::finger_curled(lm, MIDDLE_MCP, MIDDLE_PIP, MIDDLE_TIP),
            ring_curled: Self::finger_curled(lm, RING_MCP, RING_PIP, RING_TIP),
            pinky_curled: Self::finger_curled(lm, PINKY_MCP, PINKY_PIP, PINKY_TIP),

            // Distances
            thumb_index_distance: Self::tip_distance(lm, THUMB_TIP, INDEX_TIP),
            index_middle_distance: Self::tip_distance(lm, INDEX_TIP, MIDDLE_TIP),
            middle_ring_distance: Self::tip_distance(lm, MIDDLE_TIP, RING_TIP),

            // Palm width (distance between thumb MCP and pinky MCP)
            palm_width: Self::point_distance(lm, THUMB_MCP, PINKY_MCP),

            has_hands,
        }
    }

    /// Check if finger is extended (tip above PIP in Y).
    fn finger_extended(lm: &[f32; 63], mcp: usize, pip: usize, tip_idx: usize) -> bool {
        let mcp_y = lm[mcp * 3 + 1];
        let pip_y = lm[pip * 3 + 1];
        let tip_y = lm[tip_idx * 3 + 1];

        tip_y < pip_y && pip_y < mcp_y
    }

    /// Check if finger is curled (tip below PIP in Y).
    fn finger_curled(lm: &[f32; 63], mcp: usize, pip: usize, tip_idx: usize) -> bool {
        let mcp_y = lm[mcp * 3 + 1];
        let pip_y = lm[pip * 3 + 1];
        let tip_y = lm[tip_idx * 3 + 1];

        tip_y > pip_y || pip_y > mcp_y
    }

    /// Distance between two fingertip landmarks.
    fn tip_distance(lm: &[f32; 63], a: usize, b: usize) -> f32 {
        let ax = lm[a * 3] - lm[b * 3];
        let ay = lm[a * 3 + 1] - lm[b * 3 + 1];
        let az = lm[a * 3 + 2] - lm[b * 3 + 2];
        (ax * ax + ay * ay + az * az).sqrt()
    }

    /// Distance between two arbitrary landmarks.
    fn point_distance(lm: &[f32; 63], a: usize, b: usize) -> f32 {
        Self::tip_distance(lm, a, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_landmarks() -> [f32; 63] {
        [0.0; 63]
    }

    fn set_tip(lm: &mut [f32; 63], idx: usize, x: f32, y: f32, z: f32) {
        lm[idx * 3] = x;
        lm[idx * 3 + 1] = y;
        lm[idx * 3 + 2] = z;
    }

    #[test]
    fn test_no_hands() {
        let lm = make_landmarks();
        let features = FeatureExtractor::extract(&Landmarks(lm));
        assert!(!features.has_hands);
    }

    #[test]
    fn test_point_features() {
        let mut lm = make_landmarks();
        // Index extended
        set_tip(&mut lm, INDEX_MCP, 0.5, 0.7, 0.0);
        set_tip(&mut lm, INDEX_PIP, 0.5, 0.5, 0.0);
        set_tip(&mut lm, INDEX_TIP, 0.5, 0.3, 0.0);
        // Middle curled
        set_tip(&mut lm, MIDDLE_MCP, 0.6, 0.6, 0.0);
        set_tip(&mut lm, MIDDLE_PIP, 0.6, 0.7, 0.0);
        set_tip(&mut lm, MIDDLE_TIP, 0.6, 0.75, 0.0);

        let features = FeatureExtractor::extract(&Landmarks(lm));
        assert!(features.has_hands);
        assert!(features.index_extended);
        assert!(features.middle_curled);
    }
}
