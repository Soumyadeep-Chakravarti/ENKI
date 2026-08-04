#[derive(Debug, Clone)]
pub struct Landmarks(pub [f32; 63]);

impl Landmarks {
    /// Convert to Vec for serialization.
    pub fn to_vec(&self) -> Vec<f32> {
        self.0.to_vec()
    }

    /// Create from Vec (for deserialization).
    pub fn from_vec(v: Vec<f32>) -> Self {
        let mut arr = [0.0f32; 63];
        let len = v.len().min(63);
        arr[..len].copy_from_slice(&v[..len]);
        Self(arr)
    }
}

#[cfg(feature = "ml")]
pub mod tflite;

pub mod pipeline;
