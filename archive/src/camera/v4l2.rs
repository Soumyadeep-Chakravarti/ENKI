use super::{CameraProvider, Frame};

pub struct V4l2Camera;

impl V4l2Camera {
    pub fn new(_device: &str, _width: u32, _height: u32) -> Result<Self, String> {
        Ok(Self)
    }
}

impl CameraProvider for V4l2Camera {
    fn next_frame(&mut self) -> Option<Frame> {
        None
    }
}
