use crate::input::InputProvider;
use crate::ml::Landmarks;
use crate::gesture::{PoseClassifier, GestureStateMachine, GestureEvent, Pose};

// Constants matching C++ reference
const K_CURSOR_SENSITIVITY: f32 = 10.0;
const K_CURSOR_SENSITIVITY_MULTIPLIER: f32 = 100.0;
const K_DEFAULT_SMOOTHING: f32 = 0.3;
const K_DEFAULT_IDLE_TIMEOUT_SECS: u32 = 30;
const K_DEFAULT_CLICK_DEBOUNCE_MS: u64 = 300;
const K_FPS_TARGET: u32 = 30;

/// Orchestrator — processes hand landmarks into mouse movements and clicks.
///
/// Uses PoseClassifier for spatial classification and GestureStateMachine
/// for temporal lifecycle tracking.
pub struct Orchestrator {
    input: Box<dyn InputProvider>,

    // Gesture pipeline
    state_machine: GestureStateMachine,

    // State
    running: bool,
    initialized: bool,

    // Idle timeout
    idle_timeout_seconds: u32,
    idle_counter: u32,

    // Click debounce
    click_debounce_ms: u64,
    last_click_time: u64,

    // Cursor tracking
    smooth_x: f32,
    smooth_y: f32,
    last_x: f32,
    last_y: f32,
    tracking_initialized: bool,
    smoothing_factor: f32,
}

impl Orchestrator {
    pub fn new(input: Box<dyn InputProvider>) -> Self {
        Self {
            input,
            state_machine: GestureStateMachine::new(),
            running: false,
            initialized: false,
            idle_timeout_seconds: K_DEFAULT_IDLE_TIMEOUT_SECS,
            idle_counter: 0,
            click_debounce_ms: K_DEFAULT_CLICK_DEBOUNCE_MS,
            last_click_time: 0,
            smooth_x: 0.0,
            smooth_y: 0.0,
            last_x: 0.0,
            last_y: 0.0,
            tracking_initialized: false,
            smoothing_factor: K_DEFAULT_SMOOTHING,
        }
    }

    /// Initialize the orchestrator. Returns true on success.
    pub fn initialize(&mut self) -> bool {
        if self.initialized {
            return false;
        }
        self.running = true;
        self.initialized = true;
        log::info!("orchestrator initialized (idle_timeout={}s, smoothing={})",
            self.idle_timeout_seconds, self.smoothing_factor);
        true
    }

    /// Process one frame of landmarks.
    ///
    /// Classifies pose, updates state machine, and acts on gesture events.
    pub fn process_frame(&mut self, landmarks: &Landmarks) {
        if !self.initialized || !self.running {
            return;
        }

        // Classify pose from landmarks
        let pose = PoseClassifier::classify(landmarks);

        // Update state machine to get lifecycle event
        let event = self.state_machine.update(pose);

        // Act on gesture events
        match event {
            GestureEvent::Started(p) => self.on_gesture_started(p, landmarks),
            GestureEvent::Held(p) => self.on_gesture_held(p, landmarks),
            GestureEvent::Ended(p) => self.on_gesture_ended(p),
            GestureEvent::None => {
                // No event — check idle timeout
                if pose == Pose::None {
                    self.idle_counter += 1;
                    let idle_threshold = self.idle_timeout_seconds * K_FPS_TARGET;
                    if self.idle_counter >= idle_threshold {
                        self.on_idle_timeout();
                    }
                } else {
                    self.idle_counter = 0;
                }
            }
        }
    }

    /// Handle gesture start.
    fn on_gesture_started(&mut self, pose: Pose, landmarks: &Landmarks) {
        self.idle_counter = 0;
        log::debug!("gesture started: {:?}", pose);

        match pose {
            Pose::Point => {
                self.init_cursor_tracking(landmarks);
            }
            Pose::Pinch { .. } => {}
            Pose::Fist => {}
            _ => {}
        }
    }

    /// Handle gesture hold (continuous).
    fn on_gesture_held(&mut self, pose: Pose, landmarks: &Landmarks) {
        self.idle_counter = 0;

        match pose {
            Pose::Point => {
                self.process_mouse_move(landmarks);
            }
            Pose::Fist => {
                self.process_mouse_move(landmarks);
            }
            _ => {}
        }
    }

    /// Handle gesture end.
    fn on_gesture_ended(&mut self, pose: Pose) {
        log::debug!("gesture ended: {:?}", pose);

        match pose {
            Pose::Pinch { .. } => {
                let hold_frames = self.state_machine.event_count();
                let now_ms = self.current_time_ms();
                if hold_frames < 10 && now_ms - self.last_click_time > self.click_debounce_ms {
                    self.last_click_time = now_ms;
                    self.process_click();
                }
            }
            Pose::Fist => {}
            Pose::Point => {
                self.tracking_initialized = false;
            }
            _ => {}
        }
    }

    /// Shutdown the orchestrator.
    pub fn shutdown(&mut self) {
        self.running = false;
        self.initialized = false;
        log::info!("orchestrator shutdown");
    }

    /// Reset tracking state.
    fn reset_tracking(&mut self) {
        self.tracking_initialized = false;
    }

    /// Initialize cursor tracking from current landmark position.
    fn init_cursor_tracking(&mut self, landmarks: &Landmarks) {
        let base_idx = 8 * 3;
        let raw_x = landmarks.0[base_idx];
        let raw_y = landmarks.0[base_idx + 1];

        self.smooth_x = raw_x;
        self.smooth_y = raw_y;
        self.last_x = raw_x;
        self.last_y = raw_y;
        self.tracking_initialized = true;
    }

    /// Convert hand landmarks to mouse movement.
    fn process_mouse_move(&mut self, landmarks: &Landmarks) {
        if !self.tracking_initialized {
            return;
        }

        let base_idx = 8 * 3;
        let raw_x = landmarks.0[base_idx];
        let raw_y = landmarks.0[base_idx + 1];

        self.smooth_x = self.smooth_x * (1.0 - self.smoothing_factor)
            + raw_x * self.smoothing_factor;
        self.smooth_y = self.smooth_y * (1.0 - self.smoothing_factor)
            + raw_y * self.smoothing_factor;

        let dx = (self.smooth_x - self.last_x) * K_CURSOR_SENSITIVITY * K_CURSOR_SENSITIVITY_MULTIPLIER;
        let dy = (self.smooth_y - self.last_y) * K_CURSOR_SENSITIVITY * K_CURSOR_SENSITIVITY_MULTIPLIER;

        self.last_x = self.smooth_x;
        self.last_y = self.smooth_y;

        if dx.abs() > 0.5 || dy.abs() > 0.5 {
            self.input.inject_mouse_move(dx as i32, dy as i32);
        }
    }

    /// Handle idle timeout.
    fn on_idle_timeout(&mut self) {
        log::debug!("idle timeout — releasing input");
        self.input.inject_mouse_move(0, 0);
        self.reset_tracking();
    }

    /// Inject mouse click.
    fn process_click(&mut self) {
        log::info!("click");
        self.input.inject_mouse_click(true, false);
    }

    /// Get current time in milliseconds.
    fn current_time_ms(&self) -> u64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }
}
