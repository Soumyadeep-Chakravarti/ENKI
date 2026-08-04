use super::classifier::Pose;

/// Gesture lifecycle event — what the orchestrator consumes.
#[derive(Debug, Clone, PartialEq)]
pub enum GestureEvent {
    None,
    Started(Pose),
    Held(Pose),
    Ended(Pose),
}

/// State machine that tracks gesture lifecycle over time.
///
/// Converts raw poses into started/held/ended events.
/// Handles debounce, idle timeout, and transition detection.
pub struct GestureStateMachine {
    // Current state
    current_pose: Pose,
    event_count: u32,

    // Config
    min_hold_frames: u32,
}

impl GestureStateMachine {
    pub fn new() -> Self {
        Self {
            current_pose: Pose::None,
            event_count: 0,
            min_hold_frames: 3, // ~100ms at 30fps
        }
    }

    /// Get current event count (frames since gesture started).
    pub fn event_count(&self) -> u32 {
        self.event_count
    }

    /// Process a new pose and return the lifecycle event.
    pub fn update(&mut self, pose: Pose) -> GestureEvent {
        let event = if pose == self.current_pose {
            // Same pose — hold
            self.event_count += 1;
            if self.event_count >= self.min_hold_frames {
                GestureEvent::Held(pose)
            } else {
                GestureEvent::None
            }
        } else if self.current_pose == Pose::None && pose != Pose::None {
            // New gesture started
            self.current_pose = pose;
            self.event_count = 1;
            GestureEvent::Started(pose)
        } else if self.current_pose != Pose::None && pose == Pose::None {
            // Gesture ended
            let ended = self.current_pose;
            self.current_pose = Pose::None;
            self.event_count = 0;
            GestureEvent::Ended(ended)
        } else {
            // Different gesture — end old, start new
            let _ended = self.current_pose;
            self.current_pose = pose;
            self.event_count = 1;
            GestureEvent::Started(pose)
        };

        event
    }

    /// Reset state machine.
    pub fn reset(&mut self) {
        self.current_pose = Pose::None;
        self.event_count = 0;
    }

    /// Get current pose.
    pub fn current(&self) -> &Pose {
        &self.current_pose
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::classifier::Pose;

    #[test]
    fn test_no_gesture() {
        let mut sm = GestureStateMachine::new();
        assert_eq!(sm.update(Pose::None), GestureEvent::None);
    }

    #[test]
    fn test_gesture_started() {
        let mut sm = GestureStateMachine::new();
        let event = sm.update(Pose::Point);
        assert_eq!(event, GestureEvent::Started(Pose::Point));
    }

    #[test]
    fn test_gesture_held() {
        let mut sm = GestureStateMachine::new();
        sm.update(Pose::Point); // frame 1 — started
        // Hold for min_hold_frames (3 frames)
        let e1 = sm.update(Pose::Point);
        assert_eq!(e1, GestureEvent::None); // frame 2 — building up
        let e2 = sm.update(Pose::Point);
        assert_eq!(e2, GestureEvent::Held(Pose::Point)); // frame 3 — held
        let e3 = sm.update(Pose::Point);
        assert_eq!(e3, GestureEvent::Held(Pose::Point)); // frame 4 — still held
    }

    #[test]
    fn test_gesture_ended() {
        let mut sm = GestureStateMachine::new();
        sm.update(Pose::Point);
        sm.update(Pose::Point);
        sm.update(Pose::Point);
        let event = sm.update(Pose::None);
        assert_eq!(event, GestureEvent::Ended(Pose::Point));
    }

    #[test]
    fn test_gesture_replaced() {
        let mut sm = GestureStateMachine::new();
        sm.update(Pose::Point);
        sm.update(Pose::Point);
        // Switch to different gesture
        let event = sm.update(Pose::Fist);
        assert_eq!(event, GestureEvent::Started(Pose::Fist));
    }
}
