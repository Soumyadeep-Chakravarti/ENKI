use crate::ml::Landmarks;
use super::features::{FeatureExtractor, HandFeatures};

/// Spatial gesture — no timing, just geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pose {
    OpenPalm,
    Fist,
    Point,
    Pinch { strength: f32 },
    Peace,
    Spread,
    None,
}

/// Pure geometry classifier.
///
/// Orchestrates detectors that consume HandFeatures.
/// No state, no timing — just spatial classification.
pub struct PoseClassifier;

impl PoseClassifier {
    /// Classify landmarks into a pose.
    pub fn classify(landmarks: &Landmarks) -> Pose {
        let features = FeatureExtractor::extract(landmarks);
        Self::classify_features(&features)
    }

    /// Classify pre-extracted features into a pose.
    pub fn classify_features(features: &HandFeatures) -> Pose {
        if !features.has_hands {
            return Pose::None;
        }

        // Check gestures in priority order
        if let Some(pose) = Self::detect_pinch(features) {
            return pose;
        }
        if Self::detect_point(features) {
            return Pose::Point;
        }
        if Self::detect_peace(features) {
            return Pose::Peace;
        }
        if Self::detect_fist(features) {
            return Pose::Fist;
        }
        if Self::detect_spread(features) {
            return Pose::Spread;
        }
        if Self::detect_open_palm(features) {
            return Pose::OpenPalm;
        }

        Pose::None
    }

    /// Pinch: thumb tip close to index tip.
    fn detect_pinch(f: &HandFeatures) -> Option<Pose> {
        // Skip if tips are at origin (no hand data)
        if f.thumb_index_distance == 0.0 {
            return None;
        }

        if f.thumb_index_distance < 0.05 {
            let strength = (1.0 - f.thumb_index_distance / 0.05).clamp(0.0, 1.0);
            Some(Pose::Pinch { strength })
        } else {
            None
        }
    }

    /// Point: index extended, others curled.
    fn detect_point(f: &HandFeatures) -> bool {
        f.index_extended && f.middle_curled && f.ring_curled && f.pinky_curled
    }

    /// Peace: index and middle extended, others curled.
    fn detect_peace(f: &HandFeatures) -> bool {
        f.index_extended && f.middle_extended && f.ring_curled && f.pinky_curled
    }

    /// Fist: all fingers curled.
    fn detect_fist(f: &HandFeatures) -> bool {
        f.index_curled && f.middle_curled && f.ring_curled && f.pinky_curled
    }

    /// Open palm: all fingers extended.
    fn detect_open_palm(f: &HandFeatures) -> bool {
        f.index_extended && f.middle_extended && f.ring_extended && f.pinky_extended
    }

    /// Spread: fingers extended and spread apart.
    fn detect_spread(f: &HandFeatures) -> bool {
        if !Self::detect_open_palm(f) {
            return false;
        }

        f.index_middle_distance > 0.08 && f.middle_ring_distance > 0.08
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_features() -> HandFeatures {
        HandFeatures::default()
    }

    #[test]
    fn test_no_hands() {
        let f = make_features();
        assert_eq!(PoseClassifier::classify_features(&f), Pose::None);
    }

    #[test]
    fn test_pinch() {
        let mut f = make_features();
        f.has_hands = true;
        f.thumb_index_distance = 0.02;
        assert!(matches!(PoseClassifier::classify_features(&f), Pose::Pinch { .. }));
    }

    #[test]
    fn test_point() {
        let mut f = make_features();
        f.has_hands = true;
        f.index_extended = true;
        f.middle_curled = true;
        f.ring_curled = true;
        f.pinky_curled = true;
        assert_eq!(PoseClassifier::classify_features(&f), Pose::Point);
    }

    #[test]
    fn test_fist() {
        let mut f = make_features();
        f.has_hands = true;
        f.index_curled = true;
        f.middle_curled = true;
        f.ring_curled = true;
        f.pinky_curled = true;
        assert_eq!(PoseClassifier::classify_features(&f), Pose::Fist);
    }

    #[test]
    fn test_open_palm() {
        let mut f = make_features();
        f.has_hands = true;
        f.index_extended = true;
        f.middle_extended = true;
        f.ring_extended = true;
        f.pinky_extended = true;
        assert_eq!(PoseClassifier::classify_features(&f), Pose::OpenPalm);
    }

    #[test]
    fn test_peace() {
        let mut f = make_features();
        f.has_hands = true;
        f.index_extended = true;
        f.middle_extended = true;
        f.ring_curled = true;
        f.pinky_curled = true;
        assert_eq!(PoseClassifier::classify_features(&f), Pose::Peace);
    }

    #[test]
    fn test_spread() {
        let mut f = make_features();
        f.has_hands = true;
        f.index_extended = true;
        f.middle_extended = true;
        f.ring_extended = true;
        f.pinky_extended = true;
        f.index_middle_distance = 0.1;
        f.middle_ring_distance = 0.1;
        assert_eq!(PoseClassifier::classify_features(&f), Pose::Spread);
    }
}
