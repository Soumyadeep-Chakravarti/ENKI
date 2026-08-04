use super::Landmarks;

#[allow(dead_code)]
pub fn run_pipeline(_frame: &[u8]) -> Option<Landmarks> {
    #[cfg(feature = "ml")]
    {
        // real TFLite pipeline
        None
    }

    #[cfg(not(feature = "ml"))]
    {
        // mock: return fixed landmarks for testing
        None
    }
}
