use super::{CameraProvider, Frame};
use crate::ml::Landmarks;

/// Deterministic scenario player for testing.
///
/// Emits realistic landmark sequences over time.
/// Each scenario defines a sequence of hand positions
/// that should produce specific gesture events.
impl Scenario {
    /// Convert scenario name to enum.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_lowercase().as_str() {
            "idle" => Some(Scenario::Idle),
            "point" => Some(Scenario::Point),
            "pinch" => Some(Scenario::Pinch),
            "drag" => Some(Scenario::Drag),
            "click" => Some(Scenario::Click),
            "jitter" => Some(Scenario::Jitter),
            _ => None,
        }
    }

    /// Get default total frames for this scenario.
    pub fn total_frames(&self) -> u32 {
        match self {
            Scenario::Idle => 60,
            Scenario::Point => 120,
            Scenario::Pinch => 150,
            Scenario::Drag => 200,
            Scenario::Click => 90,
            Scenario::Jitter => 120,
        }
    }
}

pub struct ScenarioPlayer {
    scenario: Scenario,
    frame: u32,
    total_frames: u32,
}

#[derive(Debug, Clone)]
pub enum Scenario {
    /// No hands — all zeros
    Idle,
    /// Index finger extended, moving right
    Point,
    /// Thumb-index pinch, hold, release
    Pinch,
    /// Point → pinch → drag → release
    Drag,
    /// Fast pinch-release cycle
    Click,
    /// Hand with slight random movement
    Jitter,
}

impl ScenarioPlayer {
    pub fn new(scenario: Scenario) -> Self {
        let total_frames = match &scenario {
            Scenario::Idle => 60,
            Scenario::Point => 120,
            Scenario::Pinch => 150,
            Scenario::Drag => 200,
            Scenario::Click => 90,
            Scenario::Jitter => 120,
        };

        Self {
            scenario,
            frame: 0,
            total_frames,
        }
    }

    /// Generate landmarks for current frame.
    fn generate_landmarks(&self) -> Landmarks {
        let mut lm = [0.0f32; 63];

        match &self.scenario {
            Scenario::Idle => {
                // All zeros — no hands
            }

            Scenario::Point => {
                // Index finger extended, moving right over time
                let progress = self.frame as f32 / self.total_frames as f32;
                let x_base = 0.3 + progress * 0.4; // 0.3 → 0.7

                // Wrist (landmark 0)
                lm[0] = x_base;
                lm[1] = 0.8;
                lm[2] = 0.0;

                // Thumb: CMC(1), MCP(2), IP(3), TIP(4) — curled
                lm[3] = x_base - 0.1;  lm[4] = 0.75; lm[5] = 0.0;
                lm[6] = x_base - 0.08; lm[7] = 0.78; lm[8] = 0.0;
                lm[9] = x_base - 0.06; lm[10] = 0.8; lm[11] = 0.0;
                lm[12] = x_base - 0.05; lm[13] = 0.82; lm[14] = 0.0;

                // Index: MCP(5), PIP(6), DIP(7), TIP(8) — extended
                lm[15] = x_base;      lm[16] = 0.7;  lm[17] = 0.0;
                lm[18] = x_base;      lm[19] = 0.5;  lm[20] = 0.0;
                lm[21] = x_base;      lm[22] = 0.35; lm[23] = 0.0;
                lm[24] = x_base;      lm[25] = 0.2;  lm[26] = 0.0;

                // Middle: MCP(9), PIP(10), DIP(11), TIP(12) — curled
                lm[27] = x_base + 0.05; lm[28] = 0.65; lm[29] = 0.0;
                lm[30] = x_base + 0.05; lm[31] = 0.72; lm[32] = 0.0;
                lm[33] = x_base + 0.05; lm[34] = 0.78; lm[35] = 0.0;
                lm[36] = x_base + 0.05; lm[37] = 0.8;  lm[38] = 0.0;

                // Ring: MCP(13), PIP(14), DIP(15), TIP(16) — curled
                lm[39] = x_base + 0.08; lm[40] = 0.65; lm[41] = 0.0;
                lm[42] = x_base + 0.08; lm[43] = 0.72; lm[44] = 0.0;
                lm[45] = x_base + 0.08; lm[46] = 0.78; lm[47] = 0.0;
                lm[48] = x_base + 0.08; lm[49] = 0.8;  lm[50] = 0.0;

                // Pinky: MCP(17), PIP(18), DIP(19), TIP(20) — curled
                lm[51] = x_base + 0.12; lm[52] = 0.65; lm[53] = 0.0;
                lm[54] = x_base + 0.12; lm[55] = 0.72; lm[56] = 0.0;
                lm[57] = x_base + 0.12; lm[58] = 0.78; lm[59] = 0.0;
                lm[60] = x_base + 0.12; lm[61] = 0.8;  lm[62] = 0.0;
            }

            Scenario::Pinch => {
                // Phase 1 (0-40): hand approaches
                // Phase 2 (40-80): pinch forms
                // Phase 3 (80-120): pinch held
                // Phase 4 (120-150): pinch releases
                let phase = if self.frame < 40 {
                    0 // approach
                } else if self.frame < 80 {
                    1 // forming
                } else if self.frame < 120 {
                    2 // held
                } else {
                    3 // releasing
                };

                let x = 0.5;
                let thumb_index_dist = match phase {
                    0 => 0.2,       // far apart
                    1 => 0.2 - (self.frame - 40) as f32 / 40.0 * 0.15, // closing
                    2 => 0.02,      // very close
                    3 => 0.02 + (self.frame - 120) as f32 / 30.0 * 0.18, // opening
                    _ => 0.2,
                };

                // Wrist (0)
                lm[0] = x;
                lm[1] = 0.8;
                lm[2] = 0.0;

                // Thumb: CMC(1), MCP(2), IP(3), TIP(4)
                lm[3] = x - 0.1;   lm[4] = 0.65;  lm[5] = 0.0;
                lm[6] = x - 0.08;  lm[7] = 0.55;  lm[8] = 0.0;
                lm[9] = x - thumb_index_dist / 2.0 - 0.02; lm[10] = 0.5; lm[11] = 0.0;
                lm[12] = x - thumb_index_dist / 2.0; lm[13] = 0.48; lm[14] = 0.0;

                // Index: MCP(5), PIP(6), DIP(7), TIP(8)
                lm[15] = x + 0.1;  lm[16] = 0.65; lm[17] = 0.0;
                lm[18] = x + 0.06; lm[19] = 0.55; lm[20] = 0.0;
                lm[21] = x + thumb_index_dist / 2.0 + 0.02; lm[22] = 0.5; lm[23] = 0.0;
                lm[24] = x + thumb_index_dist / 2.0; lm[25] = 0.48; lm[26] = 0.0;

                // Middle: MCP(9), PIP(10), DIP(11), TIP(12) — curled
                lm[27] = x + 0.05; lm[28] = 0.65; lm[29] = 0.0;
                lm[30] = x + 0.05; lm[31] = 0.72; lm[32] = 0.0;
                lm[33] = x + 0.05; lm[34] = 0.78; lm[35] = 0.0;
                lm[36] = x + 0.05; lm[37] = 0.8;  lm[38] = 0.0;

                // Ring: MCP(13), PIP(14), DIP(15), TIP(16) — curled
                lm[39] = x + 0.08; lm[40] = 0.65; lm[41] = 0.0;
                lm[42] = x + 0.08; lm[43] = 0.72; lm[44] = 0.0;
                lm[45] = x + 0.08; lm[46] = 0.78; lm[47] = 0.0;
                lm[48] = x + 0.08; lm[49] = 0.8;  lm[50] = 0.0;

                // Pinky: MCP(17), PIP(18), DIP(19), TIP(20) — curled
                lm[51] = x + 0.12; lm[52] = 0.65; lm[53] = 0.0;
                lm[54] = x + 0.12; lm[55] = 0.72; lm[56] = 0.0;
                lm[57] = x + 0.12; lm[58] = 0.78; lm[59] = 0.0;
                lm[60] = x + 0.12; lm[61] = 0.8;  lm[62] = 0.0;
            }

            Scenario::Drag => {
                // Point → pinch → move right while pinched → release
                let phase = if self.frame < 40 {
                    0 // point
                } else if self.frame < 60 {
                    1 // form pinch
                } else if self.frame < 140 {
                    2 // drag (move right while pinched)
                } else {
                    3 // release
                };

                let progress = match phase {
                    2 => (self.frame - 60) as f32 / 80.0,
                    _ => 0.0,
                };
                let x_base = 0.4 + progress * 0.3;

                // Wrist
                lm[0] = x_base;
                lm[1] = 0.8;
                lm[2] = 0.0;

                let thumb_index_dist = match phase {
                    0 => 0.2,  // apart
                    1 => 0.02, // pinching
                    2 => 0.02, // still pinched
                    3 => 0.2,  // released
                    _ => 0.2,
                };

                // Thumb: CMC(1), MCP(2), IP(3), TIP(4)
                lm[3] = x_base - thumb_index_dist / 2.0 - 0.02; lm[4] = 0.5; lm[5] = 0.0;
                lm[6] = x_base - thumb_index_dist / 2.0; lm[7] = 0.45; lm[8] = 0.0;
                lm[9] = x_base - thumb_index_dist / 2.0; lm[10] = 0.4; lm[11] = 0.0;
                lm[12] = x_base - thumb_index_dist / 2.0; lm[13] = 0.38; lm[14] = 0.0;

                // Index: MCP(5), PIP(6), DIP(7), TIP(8)
                lm[15] = x_base + thumb_index_dist / 2.0 + 0.02; lm[16] = 0.5; lm[17] = 0.0;
                lm[18] = x_base + thumb_index_dist / 2.0; lm[19] = 0.45; lm[20] = 0.0;
                lm[21] = x_base + thumb_index_dist / 2.0; lm[22] = 0.4; lm[23] = 0.0;
                lm[24] = x_base + thumb_index_dist / 2.0; lm[25] = 0.38; lm[26] = 0.0;

                // Other fingers
                for &(mcp, pip, tip_idx) in &[
                    (9, 10, 12),
                    (13, 14, 16),
                    (17, 18, 20),
                ] {
                    lm[mcp * 3] = x_base + 0.05;
                    lm[mcp * 3 + 1] = 0.65;
                    lm[pip * 3] = x_base + 0.05;
                    lm[pip * 3 + 1] = 0.72;
                    lm[tip_idx * 3] = x_base + 0.05;
                    lm[tip_idx * 3 + 1] = 0.78;
                }
            }

            Scenario::Click => {
                // Fast pinch-release cycle (5 frames hold)
                let cycle = self.frame % 30;
                let thumb_index_dist = if cycle < 5 {
                    0.02 // pinched
                } else {
                    0.2  // released
                };

                let x = 0.5;

                // Wrist (0)
                lm[0] = x;
                lm[1] = 0.8;
                lm[2] = 0.0;

                // Thumb: CMC(1), MCP(2), IP(3), TIP(4)
                lm[3] = x - 0.1;   lm[4] = 0.65;  lm[5] = 0.0;
                lm[6] = x - 0.08;  lm[7] = 0.55;  lm[8] = 0.0;
                lm[9] = x - thumb_index_dist / 2.0 - 0.02; lm[10] = 0.5; lm[11] = 0.0;
                lm[12] = x - thumb_index_dist / 2.0; lm[13] = 0.48; lm[14] = 0.0;

                // Index: MCP(5), PIP(6), DIP(7), TIP(8)
                lm[15] = x + 0.1;  lm[16] = 0.65; lm[17] = 0.0;
                lm[18] = x + 0.06; lm[19] = 0.55; lm[20] = 0.0;
                lm[21] = x + thumb_index_dist / 2.0 + 0.02; lm[22] = 0.5; lm[23] = 0.0;
                lm[24] = x + thumb_index_dist / 2.0; lm[25] = 0.48; lm[26] = 0.0;

                // Middle: MCP(9), PIP(10), DIP(11), TIP(12) — curled
                lm[27] = x + 0.05; lm[28] = 0.65; lm[29] = 0.0;
                lm[30] = x + 0.05; lm[31] = 0.72; lm[32] = 0.0;
                lm[33] = x + 0.05; lm[34] = 0.78; lm[35] = 0.0;
                lm[36] = x + 0.05; lm[37] = 0.8;  lm[38] = 0.0;

                // Ring: MCP(13), PIP(14), DIP(15), TIP(16) — curled
                lm[39] = x + 0.08; lm[40] = 0.65; lm[41] = 0.0;
                lm[42] = x + 0.08; lm[43] = 0.72; lm[44] = 0.0;
                lm[45] = x + 0.08; lm[46] = 0.78; lm[47] = 0.0;
                lm[48] = x + 0.08; lm[49] = 0.8;  lm[50] = 0.0;

                // Pinky: MCP(17), PIP(18), DIP(19), TIP(20) — curled
                lm[51] = x + 0.12; lm[52] = 0.65; lm[53] = 0.0;
                lm[54] = x + 0.12; lm[55] = 0.72; lm[56] = 0.0;
                lm[57] = x + 0.12; lm[58] = 0.78; lm[59] = 0.0;
                lm[60] = x + 0.12; lm[61] = 0.8;  lm[62] = 0.0;
            }

            Scenario::Jitter => {
                // Hand with slight movement (simulates camera noise)
                let jitter = |base: f32, seed: u32| -> f32 {
                    // Deterministic "random" using frame + seed
                    let hash = self.frame.wrapping_mul(2654435761) ^ seed;
                    let noise = (hash % 1000) as f32 / 10000.0 - 0.05;
                    base + noise
                };

                lm[0] = jitter(0.5, 0);
                lm[1] = jitter(0.8, 1);

                // All fingers extended with jitter
                for &(mcp, pip, tip_idx) in &[
                    (5, 6, 8),    // Index
                    (9, 10, 12),  // Middle
                    (13, 14, 16), // Ring
                    (17, 18, 20), // Pinky
                ] {
                    lm[mcp * 3] = jitter(0.5, mcp as u32 * 3);
                    lm[mcp * 3 + 1] = jitter(0.7, mcp as u32 * 3 + 1);
                    lm[pip * 3] = jitter(0.5, pip as u32 * 3);
                    lm[pip * 3 + 1] = jitter(0.5, pip as u32 * 3 + 1);
                    lm[tip_idx * 3] = jitter(0.5, tip_idx as u32 * 3);
                    lm[tip_idx * 3 + 1] = jitter(0.3, tip_idx as u32 * 3 + 1);
                }
            }
        }

        Landmarks(lm)
    }

    /// Get total frames in scenario.
    pub fn total_frames(&self) -> u32 {
        self.total_frames
    }

    /// Get current frame number.
    pub fn current_frame(&self) -> u32 {
        self.frame
    }

    /// Check if scenario is complete.
    pub fn is_done(&self) -> bool {
        self.frame >= self.total_frames
    }
}

impl CameraProvider for ScenarioPlayer {
    fn next_frame(&mut self) -> Option<Frame> {
        if self.is_done() {
            return None;
        }

        self.frame += 1;

        // Generate frame with landmarks embedded
        // (In real use, landmarks come from ML pipeline)
        Some(Frame {
            buf: vec![0u8; 640 * 480 * 3],
            width: 640,
            height: 480,
            format: 0,
        })
    }
}

/// Get landmarks for a specific frame without camera pipeline.
/// Used for direct testing of classifier/state machine.
pub fn get_landmarks_for_frame(scenario: &Scenario, frame: u32) -> Landmarks {
    let total_frames = match scenario {
        Scenario::Idle => 60,
        Scenario::Point => 120,
        Scenario::Pinch => 150,
        Scenario::Drag => 200,
        Scenario::Click => 90,
        Scenario::Jitter => 120,
    };
    let player = ScenarioPlayer {
        scenario: scenario.clone(),
        frame,
        total_frames,
    };
    player.generate_landmarks()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gesture::{PoseClassifier, GestureStateMachine, GestureEvent};

    #[test]
    fn test_idle_produces_none() {
        let scenario = Scenario::Idle;
        for frame in 0..60 {
            let lm = get_landmarks_for_frame(&scenario, frame);
            let pose = PoseClassifier::classify(&lm);
            assert_eq!(pose, crate::gesture::Pose::None, "frame {}", frame);
        }
    }

    #[test]
    fn test_point_produces_point() {
        let scenario = Scenario::Point;
        let mut sm = GestureStateMachine::new();
        let mut saw_point = false;

        for frame in 0..120 {
            let lm = get_landmarks_for_frame(&scenario, frame);
            let pose = PoseClassifier::classify(&lm);
            let event = sm.update(pose);

            if let GestureEvent::Started(crate::gesture::Pose::Point) = event {
                saw_point = true;
            }
        }

        assert!(saw_point, "Point scenario should produce Point gesture");
    }

    #[test]
    fn test_pinch_produces_pinch() {
        let scenario = Scenario::Pinch;
        let mut sm = GestureStateMachine::new();
        let mut saw_pinch = false;

        for frame in 0..150 {
            let lm = get_landmarks_for_frame(&scenario, frame);
            let pose = PoseClassifier::classify(&lm);
            let event = sm.update(pose);

            if let GestureEvent::Started(crate::gesture::Pose::Pinch { .. }) = event {
                saw_pinch = true;
            }
        }

        assert!(saw_pinch, "Pinch scenario should produce Pinch gesture");
    }
}
