pub struct TfLiteInterpreter;

impl TfLiteInterpreter {
    #[allow(dead_code)]
    pub fn new(_model_path: &str) -> Result<Self, String> {
        Ok(Self)
    }

    #[allow(dead_code)]
    pub fn run_inference(&self, _input: &[u8]) -> Result<Vec<f32>, String> {
        Ok(Vec::new())
    }
}
