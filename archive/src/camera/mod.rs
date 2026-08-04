pub trait CameraProvider {
    fn next_frame(&mut self) -> Option<Frame>;
}

#[derive(Debug, Clone)]
pub struct Frame {
    pub buf: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub format: u32,
}

pub mod v4l2;
pub mod mock;
pub mod scenario;
pub mod playback;

pub use scenario::{Scenario, get_landmarks_for_frame};
pub use mock::MockCamera;
pub use playback::PlaybackProvider;
