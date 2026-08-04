use super::{CameraProvider, Frame};
use std::collections::VecDeque;

pub struct MockCamera {
    frames: VecDeque<Frame>,
}

impl MockCamera {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self {
            frames: VecDeque::new(),
        }
    }

    #[allow(dead_code)]
    pub fn push_frame(&mut self, frame: Frame) {
        self.frames.push_back(frame);
    }
}

impl CameraProvider for MockCamera {
    fn next_frame(&mut self) -> Option<Frame> {
        self.frames.pop_front()
    }
}
