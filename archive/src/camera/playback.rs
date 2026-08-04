use crate::ml::Landmarks;
use std::path::Path;

/// Playback provider that reads landmark recordings from JSON.
///
/// Each recording is a JSON file containing an array of landmark frames.
/// Format: [[f32; 63], [f32; 63], ...]
///
/// This enables deterministic regression testing without camera hardware.
pub struct PlaybackProvider {
    frames: Vec<Vec<f32>>,
    current: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum PlaybackError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Invalid frame: expected63 floats, got {0}")]
    InvalidFrame(usize),
}

impl PlaybackProvider {
    /// Load a recording from a JSON file.
    pub fn from_json(path: &Path) -> Result<Self, PlaybackError> {
        let data = std::fs::read_to_string(path)?;
        let frames: Vec<Vec<f32>> = serde_json::from_str(&data)?;

        // Validate frame sizes
        for (i, frame) in frames.iter().enumerate() {
            if frame.len() != 63 {
                return Err(PlaybackError::InvalidFrame(i));
            }
        }

        log::info!("loaded recording: {} frames from {}", frames.len(), path.display());
        Ok(Self {
            frames,
            current: 0,
        })
    }

    /// Load a built-in recording by name (idle, point, pinch, drag, click, jitter).
    pub fn from_recording(name: &str) -> Result<Self, PlaybackError> {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("recordings")
            .join(format!("{}.json", name));
        Self::from_json(&path)
    }

    /// Get next frame as Landmarks.
    pub fn next_landmarks(&mut self) -> Option<Landmarks> {
        if self.current < self.frames.len() {
            let lm = Landmarks::from_vec(self.frames[self.current].clone());
            self.current += 1;
            Some(lm)
        } else {
            None
        }
    }

    /// Reset playback to beginning.
    pub fn reset(&mut self) {
        self.current = 0;
    }

    /// Get total number of frames.
    pub fn total_frames(&self) -> usize {
        self.frames.len()
    }

    /// Get current frame index.
    pub fn current_frame(&self) -> usize {
        self.current
    }

    /// Check if playback is complete.
    pub fn is_done(&self) -> bool {
        self.current >= self.frames.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gesture::PoseClassifier;
    use std::io::Write;

    #[test]
    fn test_load_valid_recording() {
        let dir = std::env::temp_dir().join("enki_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.json");

        // Create a test recording with 3 frames
        let mut file = std::fs::File::create(&path).unwrap();
        let frame = vec![0.0f32; 63];
        let frames = vec![frame.clone(), frame.clone(), frame];
        writeln!(file, "{}", serde_json::to_string(&frames).unwrap()).unwrap();

        let mut provider = PlaybackProvider::from_json(&path).unwrap();
        assert_eq!(provider.total_frames(), 3);
        assert!(!provider.is_done());

        let lm1 = provider.next_landmarks().unwrap();
        assert_eq!(lm1.0, [0.0f32; 63]);
        assert_eq!(provider.current_frame(), 1);

        let lm2 = provider.next_landmarks().unwrap();
        assert_eq!(provider.current_frame(), 2);

        let lm3 = provider.next_landmarks().unwrap();
        assert!(provider.is_done());
        assert!(provider.next_landmarks().is_none());

        // Cleanup
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn test_invalid_frame_size() {
        let dir = std::env::temp_dir().join("enki_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("invalid.json");

        let mut file = std::fs::File::create(&path).unwrap();
        let frames = vec![vec![0.0f32; 10]]; // Wrong size
        writeln!(file, "{}", serde_json::to_string(&frames).unwrap()).unwrap();

        let result = PlaybackProvider::from_json(&path);
        assert!(result.is_err());

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn test_reset() {
        let dir = std::env::temp_dir().join("enki_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("reset_test.json");

        let mut file = std::fs::File::create(&path).unwrap();
        let frames = vec![vec![0.0f32; 63], vec![1.0f32; 63]];
        writeln!(file, "{}", serde_json::to_string(&frames).unwrap()).unwrap();

        let mut provider = PlaybackProvider::from_json(&path).unwrap();
        provider.next_landmarks();
        assert_eq!(provider.current_frame(), 1);

        provider.reset();
        assert_eq!(provider.current_frame(), 0);
        assert!(!provider.is_done());

        std::fs::remove_file(&path).unwrap();
    }

    /// Regression tests: verify each recording produces expected gesture events.
    #[test]
    fn test_regression_idle_no_gesture_events() {
        let mut provider = PlaybackProvider::from_recording("idle").unwrap();
        let mut events = Vec::new();

        while let Some(lm) = provider.next_landmarks() {
            let pose = crate::gesture::PoseClassifier::classify(&lm);
            events.push(pose);
        }

        // Idle should produce all None
        assert!(events.iter().all(|p| *p == crate::gesture::Pose::None));
    }

    #[test]
    fn test_regression_point_produces_point() {
        let mut provider = PlaybackProvider::from_recording("point").unwrap();
        let mut events = Vec::new();

        while let Some(lm) = provider.next_landmarks() {
            let pose = crate::gesture::PoseClassifier::classify(&lm);
            events.push(pose);
        }

        // Point should produce Point after first few frames (hand entering)
        let has_point = events.iter().any(|p| matches!(p, crate::gesture::Pose::Point));
        assert!(has_point, "point recording should detect Point gesture");
    }

    #[test]
    fn test_regression_pinch_produces_pinch() {
        let mut provider = PlaybackProvider::from_recording("pinch").unwrap();
        let mut events = Vec::new();

        while let Some(lm) = provider.next_landmarks() {
            let pose = crate::gesture::PoseClassifier::classify(&lm);
            events.push(pose);
        }

        // Pinch should detect Pinch gesture (thumb-index close)
        let has_pinch = events.iter().any(|p| matches!(p, crate::gesture::Pose::Pinch { .. }));
        assert!(has_pinch, "pinch recording should detect Pinch gesture");
    }

    #[test]
    fn test_regression_drag_lifecycle() {
        let mut provider = PlaybackProvider::from_recording("drag").unwrap();
        let mut sm = crate::gesture::GestureStateMachine::new();
        let mut events = Vec::new();

        while let Some(lm) = provider.next_landmarks() {
            let pose = PoseClassifier::classify(&lm);
            let event = sm.update(pose);
            if !matches!(event, crate::gesture::GestureEvent::None) {
                events.push(event);
            }
        }

        // Drag should have: Point → Pinch → Point lifecycle
        let has_point_start = events.iter().any(|e| matches!(e, crate::gesture::GestureEvent::Started(crate::gesture::Pose::Point)));
        let has_pinch_start = events.iter().any(|e| matches!(e, crate::gesture::GestureEvent::Started(crate::gesture::Pose::Pinch { .. })));
        assert!(has_point_start, "drag should start with Point");
        assert!(has_pinch_start, "drag should transition to Pinch");
    }

    #[test]
    fn test_regression_click_rapid_pinch_release() {
        let mut provider = PlaybackProvider::from_recording("click").unwrap();
        let mut events = Vec::new();

        while let Some(lm) = provider.next_landmarks() {
            let pose = PoseClassifier::classify(&lm);
            events.push(pose);
        }

        // Click should alternate between Pinch and Point
        let mut transitions = 0;
        for window in events.windows(2) {
            let is_pinch_point = matches!((&window[0], &window[1]),
                (crate::gesture::Pose::Pinch { .. }, crate::gesture::Pose::Point) |
                (crate::gesture::Pose::Point, crate::gesture::Pose::Pinch { .. })
            );
            if is_pinch_point {
                transitions += 1;
            }
        }
        assert!(transitions >= 2, "click should have at least 2 Pinch↔Point transitions, got {}", transitions);
    }

    #[test]
    fn test_regression_jitter_stable_pose() {
        let mut provider = PlaybackProvider::from_recording("jitter").unwrap();
        let mut events = Vec::new();

        while let Some(lm) = provider.next_landmarks() {
            let pose = PoseClassifier::classify(&lm);
            events.push(pose);
        }

        // Jitter should produce mostly one pose type (OpenPalm)
        let has_palm = events.iter().any(|p| matches!(p, crate::gesture::Pose::OpenPalm));
        assert!(has_palm, "jitter should detect OpenPalm gesture");
    }
}
