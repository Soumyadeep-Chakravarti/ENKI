use super::joint::Joint;

#[derive(Debug, Clone, Copy, Default)]
pub struct Finger {
    pub base: Joint,
    pub joint1: Joint,
    pub joint2: Joint,
    pub tip: Joint,
}
