use super::InputProvider;

/// Logs mouse events instead of injecting them.
/// Used for testing and development without hardware.
pub struct LoggingInput;

impl LoggingInput {
    pub fn new() -> Self {
        Self
    }
}

impl InputProvider for LoggingInput {
    fn inject_mouse_move(&mut self, delta_x: i32, delta_y: i32) {
        log::debug!("mouse_move dx={} dy={}", delta_x, delta_y);
    }

    fn inject_mouse_click(&mut self, left: bool, right: bool) {
        let button = match (left, right) {
            (true, _) => "left",
            (_, true) => "right",
            _ => "none",
        };
        log::debug!("mouse_click button={}", button);
    }
}
