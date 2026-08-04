use super::joint::Joint;

#[derive(Debug, Clone, Copy, Default)]
pub struct Thumb {
    pub base: Joint,
    pub joint: Joint,
    pub tip: Joint,
}
