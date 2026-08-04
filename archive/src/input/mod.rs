/// Input provider trait — maps to C++ IInputProvider.
///
/// Implementations inject synthetic mouse events.
pub trait InputProvider {
    fn inject_mouse_move(&mut self, delta_x: i32, delta_y: i32);
    fn inject_mouse_click(&mut self, left: bool, right: bool);
}

pub mod logging;
